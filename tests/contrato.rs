//! Suíte de contrato do modelo Tekó (ticket #4).
//!
//! Este arquivo é o **contrato executável** do crate: qualquer consumidor
//! (Trama, Muiraquitã, terceiros) pode copiar esta suíte para a própria
//! árvore e rodá-la contra a versão do `teko` que consome — se ela passa, a
//! versão respeita o contrato descrito em `docs/contrato.md` e na SPEC-001.
//! Os testes usam **só a API pública** do crate.
//!
//! O contrato cobre quatro frentes:
//! 1. Serialização canônica — o JSON de cada enum bate com o seu `as_str()`;
//!    campos vazios não aparecem; JSON de payload antigo continua legível.
//! 2. Round-trips estáveis — entrada e reação completas voltam idênticas.
//! 3. Invariantes do validador — incluindo a parametrização do conjunto de
//!    slugs reservados (D3): o mesmo slug é recusado com o conjunto de um
//!    chamador e aceito com o de outro.
//! 4. Os três acréscimos de primeira classe (Autor, CW, `syndicated`).

use teko::{
    Author, CoreError, EntryType, EntryValidator, IncomingReactionCandidate, InteractionContext,
    MediaAttachment, MediaKind, Protocol, ReactionActor, ReactionType, UniversalEntry,
    UniversalReaction, Visibility,
};

fn entrada() -> UniversalEntry {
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
        interaction: InteractionContext::default(),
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

// ---------- 1. serialização canônica ----------

#[test]
fn contrato_enums_serializam_no_nome_canonico() {
    for (valor, nome) in [
        (
            serde_json::to_string(&Protocol::IndieWeb).unwrap(),
            "\"indie_web\"",
        ),
        (
            serde_json::to_string(&EntryType::Article).unwrap(),
            "\"article\"",
        ),
        (
            serde_json::to_string(&Visibility::Followers).unwrap(),
            "\"followers\"",
        ),
        (
            serde_json::to_string(&ReactionType::Quote).unwrap(),
            "\"quote\"",
        ),
    ] {
        assert_eq!(valor, nome);
    }
    // E cada nome canônico volta ao mesmo valor na leitura.
    let lido: EntryType = serde_json::from_str("\"repost\"").unwrap();
    assert_eq!(lido, EntryType::Repost);
    let lido: Visibility = serde_json::from_str("\"followers\"").unwrap();
    assert_eq!(lido, Visibility::Followers);
}

#[test]
fn contrato_campos_vazios_sao_omitidos() {
    let mut e = entrada();
    e.author = None;
    e.content_warning = None;
    e.syndicated = vec![];
    let json = serde_json::to_string(&e).unwrap();
    for ausente in ["\"author\"", "\"content_warning\"", "\"syndicated\""] {
        assert!(!json.contains(ausente), "{ausente} vazou: {json}");
    }
}

#[test]
fn contrato_payload_minimo_antigo_segue_legivel() {
    let json = r#"{"id":"x","slug":"a","canonical_url":"https://e.org/a",
        "entry_type":"note","published_at":"2026-01-01T00:00:00Z",
        "body_markdown":"oi"}"#;
    let e: UniversalEntry = serde_json::from_str(json).unwrap();
    assert!(e.author.is_none() && e.content_warning.is_none() && e.syndicated.is_empty());
    assert_eq!(e.visibility, Visibility::Public);
    assert_eq!(e.language, "pt-BR");
}

// ---------- 2. round-trips ----------

#[test]
fn contrato_round_trip_da_entrada_completa() {
    let e = entrada();
    let volta: UniversalEntry = serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
    assert_eq!(volta, e);
}

#[test]
fn contrato_round_trip_da_reacao() {
    let r = UniversalReaction {
        id: "019354a2-7c10-7b20-8f12-3456789abcdf".to_string(),
        entry_id: entrada().id.clone(),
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
    };
    let volta: UniversalReaction =
        serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
    assert_eq!(volta, r);
    // A candidata de ingestão também faz round-trip pela API pública.
    let c = IncomingReactionCandidate {
        protocol: Protocol::ActivityPub,
        external_id: "https://mastodon.exemplo/@bia/9".to_string(),
        target_identifiers: vec![entrada().canonical_url.clone()],
        parent_external_id: None,
        reaction_type: ReactionType::Repost,
        actor: r.actor.clone(),
        raw_content_html: None,
        created_at: "2026-12-20T10:05:00-03:00".to_string(),
        raw_payload: None,
    };
    let volta: IncomingReactionCandidate =
        serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    assert_eq!(volta, c);
}

// ---------- 3. invariantes do validador ----------

#[test]
fn contrato_validador_aceita_a_entrada_do_contrato() {
    assert!(EntryValidator::validate(&entrada(), &["admin"]).is_ok());
}

#[test]
fn contrato_conjunto_de_reservados_e_do_chamador() {
    let e = entrada();
    // Com o conjunto do chamador A, o slug "contrato" é livre...
    assert!(EntryValidator::validate(&e, &["admin", "inbox"]).is_ok());
    // ...e com o do chamador B, que reserva "contrato", a mesma entrada cai.
    assert!(matches!(
        EntryValidator::validate(&e, &["contrato"]),
        Err(CoreError::InvalidSlug { .. })
    ));
}

#[test]
fn contrato_invariantes_estruturais() {
    let mut e = entrada();
    e.body_markdown = " ".to_string();
    e.attachments = vec![];
    assert!(matches!(
        EntryValidator::validate(&e, &[]),
        Err(CoreError::MissingField {
            field: "body_markdown",
            ..
        })
    ));
    let mut e = entrada();
    e.slug = "Com Espaço".to_string();
    assert!(matches!(
        EntryValidator::validate(&e, &[]),
        Err(CoreError::InvalidSlug { .. })
    ));
    // Tipo fora da primeira fatia é recusado inteiro, não gravado pela metade.
    let mut e = entrada();
    e.entry_type = EntryType::Review;
    assert!(matches!(
        EntryValidator::validate(&e, &[]),
        Err(CoreError::UnsupportedEntryType(EntryType::Review))
    ));
}

// ---------- 4. acréscimos de primeira classe ----------

#[test]
fn contrato_autor_cw_e_syndicated_sao_do_modelo() {
    let e = entrada();
    let autor = e.author.as_ref().expect("autor presente");
    assert_eq!(autor.name.as_deref(), Some("Lumen"));
    assert_eq!(e.content_warning.as_deref(), Some("aviso"));
    assert_eq!(e.syndicated.len(), 1);
    // E o validador confere as URLs dos três.
    let mut ruim = entrada();
    ruim.syndicated = vec!["sem-esquema".to_string()];
    assert!(EntryValidator::validate(&ruim, &[]).is_err());
}

// ---------- 5. kit de conformidade referenciável ----------

#[test]
fn contrato_kit_de_conformidade_do_crate() {
    // O consumidor não copia esta suíte: ele chama o kit que viaja no
    // próprio crate e roda as mesmas frentes contra a versão fixada.
    teko::contract::check().expect("o kit de conformidade deve passar");
    let referencia = teko::contract::reference_entry();
    assert!(EntryValidator::validate(&referencia, &["admin"]).is_ok());
    let volta: UniversalEntry =
        serde_json::from_str(&serde_json::to_string(&referencia).unwrap()).unwrap();
    assert_eq!(volta, referencia);
}
