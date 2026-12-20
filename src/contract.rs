//! Kit de conformidade do contrato do modelo (SPEC-001, `docs/contrato.md`).
//!
//! A suíte de contrato em `tests/contrato.rs` é a forma legível e copiável
//! do contrato; este módulo é a forma **referenciável**: o consumidor fixa o
//! `teko` com pin exato e, num teste próprio de uma linha, roda
//! [`check`] contra a versão que consome — sem copiar arquivo nenhum.
//! As frentes são as mesmas da suíte: serialização canônica, round-trips,
//! invariantes do validador (com a parametrização D3) e os acréscimos de
//! primeira classe. Se [`check`] falhar, a versão em mãos não respeita o
//! contrato publicado: pare e leia o CHANGELOG e a SPEC-001.

use crate::error::CoreError;
use crate::model::{
    Author, EntryType, GardenStage, MediaAttachment, MediaKind, Protocol, RsvpStatus,
    UniversalEntry, Visibility,
};
use crate::reaction::{ReactionActor, ReactionType, UniversalReaction};
use crate::validator::EntryValidator;

/// Primeira violação encontrada pelo kit, com o contexto da frente.
#[derive(Debug, thiserror::Error)]
pub enum ContractViolation {
    /// Um enum não serializou no seu nome canônico.
    #[error("serialização de {tipo}: esperado {esperado}, obtido {obtido}")]
    Serialization {
        tipo: &'static str,
        esperado: String,
        obtido: String,
    },
    /// Um tipo não voltou idêntico do round-trip JSON.
    #[error("round-trip de {tipo} não é estável")]
    RoundTrip { tipo: &'static str },
    /// O validador divergiu do contrato (aceitou o proibido, recusou o
    /// válido ou errou a variante).
    #[error("validador: {detalhe}")]
    Validator { detalhe: String },
    /// Um JSON que o contrato manda ler não leu, ou um campo que o
    /// contrato manda omitir apareceu.
    #[error("serialização: {detalhe}")]
    Shape { detalhe: String },
}

/// A entrada de referência do contrato: completa, válida, exercitando
/// anexo, extensão, autor, CW e `syndicated`.
pub fn reference_entry() -> UniversalEntry {
    UniversalEntry {
        id: "019354a2-7c10-7b20-8f12-3456789abcde".to_string(),
        slug: "contrato".to_string(),
        canonical_url: "https://exemplo.org/notes/contrato".to_string(),
        entry_type: EntryType::Note,
        visibility: Visibility::Public,
        published_at: "2026-12-20T10:00:00-03:00".to_string(),
        updated_at: None,
        language: "pt-BR".to_string(),
        title: None,
        summary: None,
        body_markdown: "corpo".to_string(),
        tags: vec!["teko".to_string()],
        wikilinks: vec![],
        attachments: vec![MediaAttachment {
            kind: MediaKind::Image,
            url: "https://exemplo.org/media/foto.jpg".to_string(),
            mime_type: "image/jpeg".to_string(),
            alt_text: Some("uma foto".to_string()),
            width: None,
            height: None,
            duration_secs: None,
            sha256: None,
            blurhash: None,
        }],
        interaction: Default::default(),
        location: None,
        metadata: Default::default(),
        author: Some(Author {
            name: Some("Lumen".to_string()),
            url: Some("https://exemplo.org".to_string()),
            photo: None,
        }),
        content_warning: Some("aviso".to_string()),
        syndicated: vec!["https://mastodon.exemplo/@lumen/1".to_string()],
        extensions: [(
            "activity_pub".to_string(),
            serde_json::json!({"sensitive": false}),
        )]
        .into_iter()
        .collect(),
    }
}

/// A reação de referência do contrato.
pub fn reference_reaction() -> UniversalReaction {
    UniversalReaction {
        id: "019354a2-7c10-7b20-8f12-3456789abcdf".to_string(),
        entry_id: reference_entry().id,
        protocol: Protocol::ActivityPub,
        external_id: "https://mastodon.exemplo/@bia/9".to_string(),
        reaction_type: ReactionType::Repost,
        actor: ReactionActor {
            native_id: Some("https://mastodon.exemplo/@bia".to_string()),
            name: Some("Bia".to_string()),
            handle: Some("@bia@mastodon.exemplo".to_string()),
            profile_url: None,
            avatar_url: None,
        },
        content_html: None,
        parent_reaction_id: None,
        created_at: "2026-12-20T10:05:00-03:00".to_string(),
        ingested_at: "2026-12-20T10:05:01-03:00".to_string(),
    }
}

/// Roda todas as frentes do contrato contra esta compilação do crate.
pub fn check() -> Result<(), ContractViolation> {
    check_serialization()?;
    check_round_trips()?;
    check_validator()?;
    Ok(())
}

fn nome<T: serde::Serialize>(
    tipo: &'static str,
    valor: &T,
    canonico: &str,
) -> Result<(), ContractViolation> {
    let obtido = serde_json::to_string(valor).map_err(|e| ContractViolation::Shape {
        detalhe: format!("{tipo}: {e}"),
    })?;
    let esperado = format!("\"{canonico}\"");
    if obtido != esperado {
        return Err(ContractViolation::Serialization {
            tipo,
            esperado,
            obtido,
        });
    }
    Ok(())
}

fn check_serialization() -> Result<(), ContractViolation> {
    nome("Protocol", &Protocol::IndieWeb, Protocol::IndieWeb.as_str())?;
    nome(
        "Protocol",
        &Protocol::ActivityPub,
        Protocol::ActivityPub.as_str(),
    )?;
    nome(
        "EntryType",
        &EntryType::Article,
        EntryType::Article.as_str(),
    )?;
    nome(
        "Visibility",
        &Visibility::Followers,
        Visibility::Followers.as_str(),
    )?;
    nome(
        "ReactionType",
        &ReactionType::Quote,
        ReactionType::Quote.as_str(),
    )?;
    nome("MediaKind", &MediaKind::Model3d, "model3d")?;
    nome("RsvpStatus", &RsvpStatus::Interested, "interested")?;
    nome("GardenStage", &GardenStage::Evergreen, "evergreen")?;

    // Campos vazios por natureza não aparecem no JSON.
    let mut e = reference_entry();
    e.author = None;
    e.content_warning = None;
    e.syndicated = vec![];
    let json = serde_json::to_string(&e).map_err(|e| ContractViolation::Shape {
        detalhe: e.to_string(),
    })?;
    for ausente in ["\"author\"", "\"content_warning\"", "\"syndicated\""] {
        if json.contains(ausente) {
            return Err(ContractViolation::Shape {
                detalhe: format!("campo vazio vazou no JSON: {ausente}"),
            });
        }
    }

    // O payload mínimo de antes dos acréscimos continua legível.
    let antigo = r#"{"id":"x","slug":"a","canonical_url":"https://e.org/a",
        "entry_type":"note","published_at":"2026-01-01T00:00:00Z",
        "body_markdown":"oi"}"#;
    let lida: UniversalEntry =
        serde_json::from_str(antigo).map_err(|e| ContractViolation::Shape {
            detalhe: format!("payload mínimo antigo não leu: {e}"),
        })?;
    if lida.author.is_some() || lida.content_warning.is_some() || !lida.syndicated.is_empty() {
        return Err(ContractViolation::Shape {
            detalhe: "payload antigo ganhou acréscimo na leitura".to_string(),
        });
    }
    Ok(())
}

fn check_round_trips() -> Result<(), ContractViolation> {
    let e = reference_entry();
    let volta: UniversalEntry =
        serde_json::from_str(
            &serde_json::to_string(&e).map_err(|e| ContractViolation::Shape {
                detalhe: e.to_string(),
            })?,
        )
        .map_err(|e| ContractViolation::Shape {
            detalhe: e.to_string(),
        })?;
    if volta != e {
        return Err(ContractViolation::RoundTrip {
            tipo: "UniversalEntry",
        });
    }
    let r = reference_reaction();
    let volta: UniversalReaction = serde_json::from_str(&serde_json::to_string(&r).map_err(
        |e| ContractViolation::Shape {
            detalhe: e.to_string(),
        },
    )?)
    .map_err(|e| ContractViolation::Shape {
        detalhe: e.to_string(),
    })?;
    if volta != r {
        return Err(ContractViolation::RoundTrip {
            tipo: "UniversalReaction",
        });
    }
    Ok(())
}

fn check_validator() -> Result<(), ContractViolation> {
    let e = reference_entry();
    if EntryValidator::validate(&e, &["admin"]).is_err() {
        return Err(ContractViolation::Validator {
            detalhe: "a entrada de referência foi recusada".to_string(),
        });
    }
    // Parametrização (D3): o slug da referência é livre num conjunto e
    // reservado no outro — o crate não embute conjunto nenhum.
    match EntryValidator::validate(&e, &["contrato"]) {
        Err(CoreError::InvalidSlug { .. }) => {}
        outro => {
            return Err(ContractViolation::Validator {
                detalhe: format!("parametrização dos reservados divergiu: {outro:?}"),
            });
        }
    }
    // Invariantes estruturais com a variante certa.
    let mut sem_corpo = reference_entry();
    sem_corpo.body_markdown = " ".to_string();
    sem_corpo.attachments = vec![];
    match EntryValidator::validate(&sem_corpo, &[]) {
        Err(CoreError::MissingField {
            field: "body_markdown",
            ..
        }) => {}
        outro => {
            return Err(ContractViolation::Validator {
                detalhe: format!("corpo vazio divergiu: {outro:?}"),
            });
        }
    }
    let mut fora_da_fatia = reference_entry();
    fora_da_fatia.entry_type = EntryType::Review;
    match EntryValidator::validate(&fora_da_fatia, &[]) {
        Err(CoreError::UnsupportedEntryType(EntryType::Review)) => {}
        outro => {
            return Err(ContractViolation::Validator {
                detalhe: format!("tipo fora da fatia divergiu: {outro:?}"),
            });
        }
    }
    // Acréscimos: URL de sindicação sem esquema é recusada.
    let mut sindicacao_ruim = reference_entry();
    sindicacao_ruim.syndicated = vec!["sem-esquema".to_string()];
    if EntryValidator::validate(&sindicacao_ruim, &[]).is_ok() {
        return Err(ContractViolation::Validator {
            detalhe: "syndicated sem URL absoluta foi aceito".to_string(),
        });
    }
    Ok(())
}
