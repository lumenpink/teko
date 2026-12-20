//! Invariantes do validador pela API pública, incluindo a parametrização
//! do conjunto de slugs reservados (D3, SPEC-001 §4): o crate não conhece
//! lista concreta nenhuma — quem chama fornece a sua.

use teko::{CoreError, EntryType, EntryValidator, InteractionContext, UniversalEntry, Visibility};

/// Conjunto de reservados de mentira, como um servidor qualquer passaria.
const RESERVADOS: &[&str] = &["admin", "webmention", "inbox", "painel"];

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
}

#[test]
fn interacao_exige_alvo() {
    let mut like = entrada(EntryType::Like);
    like.body_markdown.clear();
    assert!(EntryValidator::validate(&like, RESERVADOS).is_err());
    like.interaction
        .like_of
        .push("https://exemplo.org/post".to_string());
    assert!(EntryValidator::validate(&like, RESERVADOS).is_ok());
}

#[test]
fn tipo_fora_da_fatia_e_recusado() {
    assert!(matches!(
        EntryValidator::validate(&entrada(EntryType::Event), RESERVADOS),
        Err(CoreError::UnsupportedEntryType(EntryType::Event))
    ));
}

#[test]
fn slug_reservado_so_no_conjunto_de_quem_chama() {
    // "admin" está no conjunto injetado: recusado.
    assert!(matches!(
        EntryValidator::validate_slug("admin", RESERVADOS),
        Err(CoreError::InvalidSlug { .. })
    ));
    // O mesmo slug, com conjunto vazio, passa: o crate não embute lista.
    assert!(EntryValidator::validate_slug("admin", &[]).is_ok());
    // E um slug comum passa nos dois mundos.
    assert!(EntryValidator::validate_slug("primeiro-post", RESERVADOS).is_ok());
    assert!(EntryValidator::validate_slug("primeiro-post", &[]).is_ok());
}

#[test]
fn slug_regras_de_forma_valem_sem_conjunto() {
    for ruim in [
        "",
        "Maiúscula",
        "com_underscore",
        "com espaço",
        "-comeca-com-hifen",
        "termina-com-hifen-",
        "hifen--dobrado",
    ] {
        assert!(
            matches!(
                EntryValidator::validate_slug(ruim, &[]),
                Err(CoreError::InvalidSlug { .. })
            ),
            "{ruim}"
        );
    }
    assert!(EntryValidator::validate_slug(&"a".repeat(129), &[]).is_err());
    assert!(EntryValidator::validate_slug(&"a".repeat(128), &[]).is_ok());
}

#[test]
fn slug_reservado_da_entrada_e_recusado_na_validacao_completa() {
    let mut e = entrada(EntryType::Note);
    e.slug = "painel".to_string();
    assert!(matches!(
        EntryValidator::validate(&e, RESERVADOS),
        Err(CoreError::InvalidSlug { .. })
    ));
    assert!(EntryValidator::validate(&e, &[]).is_ok());
}
