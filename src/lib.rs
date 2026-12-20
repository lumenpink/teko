//! Tekó — o modelo universal de mensagens.
//!
//! Contém o modelo canônico ([`UniversalEntry`] e [`UniversalReaction`]), o
//! [`EntryValidator`] e os erros tipados do domínio ([`CoreError`]). Nada de
//! I/O mora aqui: sem tokio, sem banco, sem cliente HTTP, sem renderização —
//! e nenhum protocolo é conhecido deste crate. Protocolos moram só na borda,
//! em adapters e tradutores de quem consome (SPEC-001, cláusula pétrea 1).
//!
//! Os nomes serializados são `snake_case` e são a forma canônica do modelo:
//! a serialização de [`Protocol`] é exatamente [`Protocol::as_str`] e a de
//! [`EntryType`] é [`EntryType::as_str`]. Não inventar sinônimos na borda
//! (nada de `bluesky` onde o enum diz `at_proto`, nada de `webmention` onde
//! o enum diz `indie_web`).
//!
//! O modelo nasceu no `trama-core` do Trama e foi extraído para este crate
//! (SPEC-001 §2), com as podas de desenho registradas na SPEC-001 §3:
//! contratos de servidor, contabilidade de pipeline e listas concretas de
//! quem serve ficam com quem serve — nunca no modelo.

pub mod contract;
pub mod error;
pub mod model;
pub mod reaction;
pub mod validator;

pub use error::CoreError;
pub use model::{
    AudioMeta, Author, EntryMetadata, EntryType, EventMeta, GardenStage, GeoLocation,
    InteractionContext, MediaAttachment, MediaKind, Protocol, ReviewMeta, RsvpStatus,
    UniversalEntry, Visibility,
};
pub use reaction::{IncomingReactionCandidate, ReactionActor, ReactionType, UniversalReaction};
pub use validator::EntryValidator;

/// Versão do crate, a mesma do manifesto.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
