//! Acréscimos do #3 (SPEC-001 §6): Autor, CW e `syndicated` de primeira
//! classe — serialização estável (round-trip), leitura de JSON anterior aos
//! campos e invariantes do validador.

use teko::{
    Author, CoreError, EntryType, EntryValidator, InteractionContext, UniversalEntry, Visibility,
};

fn entrada() -> UniversalEntry {
    UniversalEntry {
        id: "019354a2-7c10-7b20-8f12-3456789abcde".to_string(),
        slug: "primeiro-post".to_string(),
        canonical_url: "https://lumen.pink/notes/primeiro-post".to_string(),
        entry_type: EntryType::Note,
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

#[test]
fn acrescimos_round_trip() {
    let mut e = entrada();
    e.author = Some(Author {
        name: Some("Lumen".to_string()),
        url: Some("https://lumen.pink".to_string()),
        photo: Some("https://lumen.pink/avatar.jpg".to_string()),
    });
    e.content_warning = Some("foto de aranha".to_string());
    e.syndicated = vec![
        "https://mastodon.exemplo/@lumen/123".to_string(),
        "https://bsky.app/profile/lumen/post/abc".to_string(),
    ];
    let json = serde_json::to_string(&e).unwrap();
    assert!(
        json.contains("\"content_warning\":\"foto de aranha\""),
        "{json}"
    );
    assert!(json.contains("\"syndicated\""), "{json}");
    let volta: UniversalEntry = serde_json::from_str(&json).unwrap();
    assert_eq!(volta, e);
}

#[test]
fn acrescimos_vazios_nao_aparecem_no_json() {
    let json = serde_json::to_string(&entrada()).unwrap();
    assert!(!json.contains("author"), "{json}");
    assert!(!json.contains("content_warning"), "{json}");
    assert!(!json.contains("syndicated"), "{json}");
}

#[test]
fn json_anterior_aos_acrescimos_continua_legivel() {
    let json = r#"{
        "id": "019354a2-7c10-7b20-8f12-3456789abcde",
        "slug": "nota",
        "canonical_url": "https://lumen.pink/notes/nota",
        "entry_type": "note",
        "published_at": "2026-12-13T12:00:00-03:00",
        "body_markdown": "oi"
    }"#;
    let e: UniversalEntry = serde_json::from_str(json).unwrap();
    assert!(e.author.is_none());
    assert!(e.content_warning.is_none());
    assert!(e.syndicated.is_empty());
}

#[test]
fn autor_so_com_nome_e_valido() {
    let mut e = entrada();
    e.author = Some(Author {
        name: Some("Maria".to_string()),
        url: None,
        photo: None,
    });
    assert!(EntryValidator::validate(&e, &[]).is_ok());
}

#[test]
fn autor_com_urls_validas_passa() {
    let mut e = entrada();
    e.author = Some(Author {
        name: Some("Maria".to_string()),
        url: Some("https://exemplo.org/@maria".to_string()),
        photo: Some("http://exemplo.org/avatar.jpg".to_string()),
    });
    assert!(EntryValidator::validate(&e, &[]).is_ok());
}

#[test]
fn autor_com_url_relativa_e_recusado() {
    let mut e = entrada();
    e.author = Some(Author {
        name: None,
        url: Some("/perfil/maria".to_string()),
        photo: None,
    });
    assert!(matches!(
        EntryValidator::validate(&e, &[]),
        Err(CoreError::InvalidValue {
            field: "author.url",
            ..
        })
    ));
    e.author = Some(Author {
        name: None,
        url: None,
        photo: Some("avatar.jpg".to_string()),
    });
    assert!(matches!(
        EntryValidator::validate(&e, &[]),
        Err(CoreError::InvalidValue {
            field: "author.photo",
            ..
        })
    ));
}

#[test]
fn syndicated_exige_urls_absolutas() {
    let mut e = entrada();
    e.syndicated = vec!["https://mastodon.exemplo/@lumen/123".to_string()];
    assert!(EntryValidator::validate(&e, &[]).is_ok());
    e.syndicated = vec!["mastodon.exemplo/@lumen/123".to_string()];
    assert!(matches!(
        EntryValidator::validate(&e, &[]),
        Err(CoreError::InvalidValue {
            field: "syndicated",
            ..
        })
    ));
}
