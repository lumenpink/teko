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
//!
//! As frentes vivem em ajudantes parametrizados (`nome`,
//! `assert_empty_fields_omitted`, `minimal_payload_additions`,
//! `assert_round_trip_entry`, `assert_round_trip_reaction`,
//! `validate_contract`) para serem exercitáveis com fixtures quebradas nos
//! testes internos — um kit que só se chama com o mundo conforme não prova
//! que detecta o mundo quebrado.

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
    // 1. Serialização canônica dos enums.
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

    // 2. Forma: campos vazios omitidos; payload antigo sem acréscimos.
    let mut vazia = reference_entry();
    vazia.author = None;
    vazia.content_warning = None;
    vazia.syndicated = vec![];
    assert_empty_fields_omitted(&vazia)?;
    minimal_payload_additions(MINIMAL_PAYLOAD)?;

    // 3. Round-trips das fixtures de referência.
    assert_round_trip_entry(&reference_entry())?;
    assert_round_trip_reaction(&reference_reaction())?;

    // 4. Validador: invariantes e parametrização.
    validate_contract(&reference_entry())?;
    Ok(())
}

/// O payload mínimo de antes dos acréscimos (#3), como o contrato o lê.
const MINIMAL_PAYLOAD: &str = r#"{"id":"x","slug":"a","canonical_url":"https://e.org/a",
    "entry_type":"note","published_at":"2026-01-01T00:00:00Z",
    "body_markdown":"oi"}"#;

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

/// Os três acréscimos, quando vazios, não aparecem no JSON da entrada.
fn assert_empty_fields_omitted(e: &UniversalEntry) -> Result<(), ContractViolation> {
    let json = serde_json::to_string(e).map_err(|e| ContractViolation::Shape {
        detalhe: e.to_string(),
    })?;
    for ausente in ["\"author\"", "\"content_warning\"", "\"syndicated\""] {
        if json.contains(ausente) {
            return Err(ContractViolation::Shape {
                detalhe: format!("campo vazio vazou no JSON: {ausente}"),
            });
        }
    }
    Ok(())
}

/// O payload mínimo antigo lê sem ganhar nenhum dos acréscimos.
fn minimal_payload_additions(json: &str) -> Result<(), ContractViolation> {
    let lida: UniversalEntry =
        serde_json::from_str(json).map_err(|e| ContractViolation::Shape {
            detalhe: format!("payload mínimo antigo não leu: {e}"),
        })?;
    if lida.author.is_some() {
        return Err(ContractViolation::Shape {
            detalhe: "payload antigo ganhou author na leitura".to_string(),
        });
    }
    if lida.content_warning.is_some() {
        return Err(ContractViolation::Shape {
            detalhe: "payload antigo ganhou content_warning na leitura".to_string(),
        });
    }
    if !lida.syndicated.is_empty() {
        return Err(ContractViolation::Shape {
            detalhe: "payload antigo ganhou syndicated na leitura".to_string(),
        });
    }
    Ok(())
}

fn assert_round_trip_entry(e: &UniversalEntry) -> Result<(), ContractViolation> {
    let json = serde_json::to_string(e).map_err(|e| ContractViolation::Shape {
        detalhe: e.to_string(),
    })?;
    let volta: UniversalEntry =
        serde_json::from_str(&json).map_err(|e| ContractViolation::Shape {
            detalhe: e.to_string(),
        })?;
    if volta != *e {
        return Err(ContractViolation::RoundTrip {
            tipo: "UniversalEntry",
        });
    }
    Ok(())
}

fn assert_round_trip_reaction(r: &UniversalReaction) -> Result<(), ContractViolation> {
    let json = serde_json::to_string(r).map_err(|e| ContractViolation::Shape {
        detalhe: e.to_string(),
    })?;
    let volta: UniversalReaction =
        serde_json::from_str(&json).map_err(|e| ContractViolation::Shape {
            detalhe: e.to_string(),
        })?;
    if volta != *r {
        return Err(ContractViolation::RoundTrip {
            tipo: "UniversalReaction",
        });
    }
    Ok(())
}

/// As frentes do validador sobre uma entrada: ela passa sem reservados,
/// cai quando o próprio slug é reservado (parametrização D3), e as
/// invariantes estruturais respondem com a variante certa.
fn validate_contract(e: &UniversalEntry) -> Result<(), ContractViolation> {
    if let Err(erro) = EntryValidator::validate(e, &[]) {
        return Err(ContractViolation::Validator {
            detalhe: format!("a entrada foi recusada sem reservados: {erro}"),
        });
    }
    match EntryValidator::validate(e, &[e.slug.as_str()]) {
        Err(CoreError::InvalidSlug { .. }) => {}
        outro => {
            return Err(ContractViolation::Validator {
                detalhe: format!("parametrização dos reservados divergiu: {outro:?}"),
            });
        }
    }
    let mut sem_corpo = e.clone();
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
    let mut fora_da_fatia = e.clone();
    fora_da_fatia.entry_type = EntryType::Review;
    match EntryValidator::validate(&fora_da_fatia, &[]) {
        Err(CoreError::UnsupportedEntryType(EntryType::Review)) => {}
        outro => {
            return Err(ContractViolation::Validator {
                detalhe: format!("tipo fora da fatia divergiu: {outro:?}"),
            });
        }
    }
    let mut sindicacao_ruim = e.clone();
    sindicacao_ruim.syndicated = vec!["sem-esquema".to_string()];
    if EntryValidator::validate(&sindicacao_ruim, &[]).is_ok() {
        return Err(ContractViolation::Validator {
            detalhe: "syndicated sem URL absoluta foi aceito".to_string(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nome_errado_e_detectado() {
        assert!(matches!(
            nome("Protocol", &Protocol::Local, "bogus"),
            Err(ContractViolation::Serialization { .. })
        ));
        assert!(nome("Protocol", &Protocol::Local, "local").is_ok());
    }

    #[test]
    fn payload_com_qualquer_acrescimo_e_detectado() {
        assert!(minimal_payload_additions(MINIMAL_PAYLOAD).is_ok());
        for adicao in [
            r#""author":{"name":"X"}"#,
            r#""content_warning":"aviso""#,
            r#""syndicated":["https://e.org/1"]"#,
        ] {
            let json = MINIMAL_PAYLOAD.replacen(
                "\"body_markdown\":\"oi\"",
                &format!("\"body_markdown\":\"oi\",{adicao}"),
                1,
            );
            assert!(
                minimal_payload_additions(&json).is_err(),
                "adição não detectada: {adicao}"
            );
        }
    }

    #[test]
    fn campo_preenchido_nao_e_omitido() {
        assert!(assert_empty_fields_omitted(&reference_entry()).is_err());
    }

    #[test]
    fn round_trip_com_nan_e_detectado() {
        // f32 NaN não serializa em JSON: o round-trip tem que acusar, não
        // engolir.
        let mut e = reference_entry();
        e.metadata.review = Some(crate::model::ReviewMeta {
            item_title: "Livro".to_string(),
            item_uri: None,
            rating: Some(f32::NAN),
            status: None,
        });
        assert!(assert_round_trip_entry(&e).is_err());
    }

    #[test]
    fn validate_contract_detecta_fixture_quebrada() {
        assert!(validate_contract(&reference_entry()).is_ok());
        let mut ruim = reference_entry();
        ruim.slug = "Com Espaço".to_string();
        assert!(validate_contract(&ruim).is_err());
    }
}
