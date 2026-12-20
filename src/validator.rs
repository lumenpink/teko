//! Validador de entradas: invariantes internas antes de gravar ou federar.

use crate::error::CoreError;
use crate::model::{EntryType, MediaKind, UniversalEntry};

/// Impõe a consistência interna de uma [`UniversalEntry`].
///
/// Só os sete tipos da primeira fatia têm invariantes próprias; tipo fora da
/// fatia é recusado com [`CoreError::UnsupportedEntryType`] em vez de ser
/// gravado pela metade, até entrar em uso real (SPEC-001 §4).
///
/// Validador burro (D3): o conjunto de slugs reservados é **parâmetro de
/// quem chama** — a lista concreta é a tabela de rotas de quem serve, não
/// invariante de mensagem, e o crate não embute lista nenhuma.
pub struct EntryValidator;

impl EntryValidator {
    pub fn validate(entry: &UniversalEntry, reserved_slugs: &[&str]) -> Result<(), CoreError> {
        Self::validate_slug(&entry.slug, reserved_slugs)?;

        if entry.id.trim().is_empty() {
            return Err(CoreError::InvalidValue {
                field: "id",
                reason: "não pode ser vazio".to_string(),
            });
        }
        if !(entry.canonical_url.starts_with("https://")
            || entry.canonical_url.starts_with("http://"))
        {
            return Err(CoreError::InvalidValue {
                field: "canonical_url",
                reason: "deve ser URL http(s) absoluta".to_string(),
            });
        }
        if entry.published_at.trim().is_empty() {
            return Err(CoreError::InvalidValue {
                field: "published_at",
                reason: "não pode ser vazio".to_string(),
            });
        }
        // Acréscimos do #3 (SPEC-001 §6): URLs do autor e das sindicações,
        // quando presentes, são http(s) absolutas como a canônica.
        if let Some(author) = &entry.author {
            for (field, value) in [("author.url", &author.url), ("author.photo", &author.photo)] {
                if let Some(value) = value
                    && !value.trim().is_empty()
                    && !(value.starts_with("https://") || value.starts_with("http://"))
                {
                    return Err(CoreError::InvalidValue {
                        field,
                        reason: "deve ser URL http(s) absoluta".to_string(),
                    });
                }
            }
        }
        for url in &entry.syndicated {
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return Err(CoreError::InvalidValue {
                    field: "syndicated",
                    reason: "deve ser URL http(s) absoluta".to_string(),
                });
            }
        }
        if let Some(location) = &entry.location {
            if let Some(lat) = location.latitude
                && !(-90.0..=90.0).contains(&lat)
            {
                return Err(CoreError::InvalidValue {
                    field: "location.latitude",
                    reason: "fora do intervalo -90..=90".to_string(),
                });
            }
            if let Some(lon) = location.longitude
                && !(-180.0..=180.0).contains(&lon)
            {
                return Err(CoreError::InvalidValue {
                    field: "location.longitude",
                    reason: "fora do intervalo -180..=180".to_string(),
                });
            }
        }

        let has_body = !entry.body_markdown.trim().is_empty();
        let missing = |field: &'static str| CoreError::MissingField {
            entry_type: entry.entry_type,
            field,
        };

        match entry.entry_type {
            EntryType::Note => {
                if !has_body && entry.attachments.is_empty() {
                    return Err(missing("body_markdown"));
                }
            }
            EntryType::Article => {
                if entry.title.as_deref().is_none_or(|t| t.trim().is_empty()) {
                    return Err(missing("title"));
                }
                if !has_body {
                    return Err(missing("body_markdown"));
                }
            }
            EntryType::Photo => {
                let images: Vec<_> = entry
                    .attachments
                    .iter()
                    .filter(|a| a.kind == MediaKind::Image)
                    .collect();
                if images.is_empty() {
                    return Err(missing("attachments"));
                }
                // Foto que federa sem texto alternativo é foto inacessível.
                if images
                    .iter()
                    .any(|a| a.alt_text.as_deref().is_none_or(|t| t.trim().is_empty()))
                {
                    return Err(missing("attachments.alt_text"));
                }
            }
            EntryType::Reply => {
                if entry.interaction.in_reply_to.is_empty() {
                    return Err(missing("interaction.in_reply_to"));
                }
                if !has_body {
                    return Err(missing("body_markdown"));
                }
            }
            EntryType::Like => {
                if entry.interaction.like_of.is_empty() {
                    return Err(missing("interaction.like_of"));
                }
            }
            EntryType::Repost => {
                if entry.interaction.repost_of.is_empty() {
                    return Err(missing("interaction.repost_of"));
                }
            }
            EntryType::Bookmark => {
                if entry.interaction.bookmark_of.is_empty() {
                    return Err(missing("interaction.bookmark_of"));
                }
            }
            other => return Err(CoreError::UnsupportedEntryType(other)),
        }
        Ok(())
    }

    /// Slug ASCII kebab-case, 1 a 128 caracteres, sem hífen nas pontas nem
    /// dobrado, fora do conjunto de reservados de quem chama.
    pub fn validate_slug(slug: &str, reserved_slugs: &[&str]) -> Result<(), CoreError> {
        let invalid = |reason: &str| CoreError::InvalidSlug {
            slug: slug.to_string(),
            reason: reason.to_string(),
        };
        if slug.is_empty() || slug.len() > 128 {
            return Err(invalid("deve ter entre 1 e 128 caracteres"));
        }
        if !slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(invalid("deve ser ASCII kebab-case (a-z, 0-9, hífen)"));
        }
        if slug.starts_with('-') || slug.ends_with('-') || slug.contains("--") {
            return Err(invalid("hífen não pode abrir, fechar nem dobrar"));
        }
        if reserved_slugs.contains(&slug) {
            return Err(invalid("segmento reservado (conjunto de quem chama)"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{InteractionContext, MediaAttachment, Visibility};

    /// Conjunto de reservados de teste, como um servidor qualquer passaria:
    /// a lista concreta é de quem chama, nunca do crate (D3).
    const RESERVADOS: &[&str] = &["admin", "webmention", "inbox"];

    fn entrada(entry_type: EntryType) -> UniversalEntry {
        UniversalEntry {
            id: "019354a2-7c10-7b20-8f12-3456789abcde".to_string(),
            slug: "primeiro-post".to_string(),
            canonical_url: "https://lumen.pink/notes/primeiro-post".to_string(),
            entry_type,
            visibility: Visibility::Public,
            published_at: "2026-12-13T12:00:00-03:00".to_string(),
            updated_at: None,
            language: "pt-BR".to_string(),
            title: None,
            summary: None,
            body_markdown: "Olá, fediverso.".to_string(),
            tags: vec![],
            wikilinks: vec![],
            attachments: vec![],
            interaction: InteractionContext::default(),
            location: None,
            metadata: Default::default(),
            author: None,
            content_warning: None,
            syndicated: vec![],
            extensions: Default::default(),
        }
    }

    fn foto_com_alt() -> MediaAttachment {
        MediaAttachment {
            kind: MediaKind::Image,
            url: "https://lumen.pink/media/abc.jpg".to_string(),
            mime_type: "image/jpeg".to_string(),
            alt_text: Some("Tobias dormindo no sofá".to_string()),
            width: None,
            height: None,
            duration_secs: None,
            sha256: None,
            blurhash: None,
        }
    }

    #[test]
    fn nota_com_corpo_passa_e_sem_corpo_nem_anexo_falha() {
        assert!(EntryValidator::validate(&entrada(EntryType::Note), RESERVADOS).is_ok());
        let mut vazia = entrada(EntryType::Note);
        vazia.body_markdown = "   ".to_string();
        assert!(matches!(
            EntryValidator::validate(&vazia, RESERVADOS),
            Err(CoreError::MissingField {
                field: "body_markdown",
                ..
            })
        ));
        vazia.attachments.push(foto_com_alt());
        assert!(EntryValidator::validate(&vazia, RESERVADOS).is_ok());
    }

    #[test]
    fn artigo_exige_titulo_e_corpo() {
        let mut artigo = entrada(EntryType::Article);
        assert!(matches!(
            EntryValidator::validate(&artigo, RESERVADOS),
            Err(CoreError::MissingField { field: "title", .. })
        ));
        artigo.title = Some("Por que um actor só".to_string());
        assert!(EntryValidator::validate(&artigo, RESERVADOS).is_ok());
        artigo.body_markdown.clear();
        assert!(matches!(
            EntryValidator::validate(&artigo, RESERVADOS),
            Err(CoreError::MissingField {
                field: "body_markdown",
                ..
            })
        ));
    }

    #[test]
    fn foto_exige_imagem_com_texto_alternativo() {
        let mut foto = entrada(EntryType::Photo);
        foto.body_markdown.clear();
        assert!(matches!(
            EntryValidator::validate(&foto, RESERVADOS),
            Err(CoreError::MissingField {
                field: "attachments",
                ..
            })
        ));
        let mut sem_alt = foto_com_alt();
        sem_alt.alt_text = None;
        foto.attachments.push(sem_alt);
        assert!(matches!(
            EntryValidator::validate(&foto, RESERVADOS),
            Err(CoreError::MissingField {
                field: "attachments.alt_text",
                ..
            })
        ));
        foto.attachments[0].alt_text = Some("Tobias dormindo no sofá".to_string());
        assert!(EntryValidator::validate(&foto, RESERVADOS).is_ok());
    }

    #[test]
    fn interacoes_exigem_alvo() {
        let mut reply = entrada(EntryType::Reply);
        assert!(EntryValidator::validate(&reply, RESERVADOS).is_err());
        reply
            .interaction
            .in_reply_to
            .push("https://mastodon.exemplo/@maria/123".to_string());
        assert!(EntryValidator::validate(&reply, RESERVADOS).is_ok());

        let mut like = entrada(EntryType::Like);
        like.body_markdown.clear();
        assert!(EntryValidator::validate(&like, RESERVADOS).is_err());
        like.interaction
            .like_of
            .push("https://exemplo.org/post".to_string());
        assert!(EntryValidator::validate(&like, RESERVADOS).is_ok());

        let mut repost = entrada(EntryType::Repost);
        repost.body_markdown.clear();
        assert!(EntryValidator::validate(&repost, RESERVADOS).is_err());
        repost
            .interaction
            .repost_of
            .push("https://exemplo.org/post".to_string());
        assert!(EntryValidator::validate(&repost, RESERVADOS).is_ok());

        let mut bookmark = entrada(EntryType::Bookmark);
        bookmark.body_markdown.clear();
        assert!(EntryValidator::validate(&bookmark, RESERVADOS).is_err());
        bookmark
            .interaction
            .bookmark_of
            .push("https://exemplo.org/artigo".to_string());
        assert!(EntryValidator::validate(&bookmark, RESERVADOS).is_ok());
    }

    #[test]
    fn tipo_fora_da_fatia_e_recusado() {
        for tipo in [EntryType::Event, EntryType::Review, EntryType::Rsvp] {
            assert!(matches!(
                EntryValidator::validate(&entrada(tipo), RESERVADOS),
                Err(CoreError::UnsupportedEntryType(t)) if t == tipo
            ));
        }
    }

    #[test]
    fn slug_regras() {
        for bom in ["a", "primeiro-post", "post-2026-12-13", "abc123"] {
            assert!(
                EntryValidator::validate_slug(bom, RESERVADOS).is_ok(),
                "{bom}"
            );
        }
        for ruim in [
            "",
            "Maiúscula",
            "com_underscore",
            "com espaço",
            "acentuação",
            "-comeca-com-hifen",
            "termina-com-hifen-",
            "hifen--dobrado",
            "admin",
            "webmention",
            "inbox",
        ] {
            assert!(
                matches!(
                    EntryValidator::validate_slug(ruim, RESERVADOS),
                    Err(CoreError::InvalidSlug { .. })
                ),
                "{ruim}"
            );
        }
        assert!(EntryValidator::validate_slug(&"a".repeat(129), RESERVADOS).is_err());
        assert!(EntryValidator::validate_slug(&"a".repeat(128), RESERVADOS).is_ok());
    }

    #[test]
    fn url_canonica_e_localizacao_sao_conferidas() {
        let mut e = entrada(EntryType::Note);
        e.canonical_url = "/notes/primeiro-post".to_string();
        assert!(EntryValidator::validate(&e, RESERVADOS).is_err());

        // Localização válida (Florianópolis) passa nas duas faixas.
        let mut e = entrada(EntryType::Note);
        e.location = Some(crate::model::GeoLocation {
            latitude: Some(-27.59),
            longitude: Some(-48.54),
            ..Default::default()
        });
        assert!(EntryValidator::validate(&e, RESERVADOS).is_ok());

        let mut e = entrada(EntryType::Note);
        e.location = Some(crate::model::GeoLocation {
            latitude: Some(-91.0),
            ..Default::default()
        });
        assert!(matches!(
            EntryValidator::validate(&e, RESERVADOS),
            Err(CoreError::InvalidValue {
                field: "location.latitude",
                ..
            })
        ));

        let mut e = entrada(EntryType::Note);
        e.location = Some(crate::model::GeoLocation {
            longitude: Some(-181.0),
            ..Default::default()
        });
        assert!(matches!(
            EntryValidator::validate(&e, RESERVADOS),
            Err(CoreError::InvalidValue {
                field: "location.longitude",
                ..
            })
        ));
    }
}
