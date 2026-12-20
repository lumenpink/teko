//! Modelo canônico de entradas ([`UniversalEntry`]).
//!
//! A entrada nasce agnóstica de protocolo, em Markdown, e cada adapter de
//! borda a traduz para o formato nativo do seu protocolo na saída e coleta
//! reações na entrada (SPEC-001). Transformação destrutiva (truncar, resumir,
//! achatar) acontece no adapter, nunca aqui.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

/// Protocolo de borda (ou a própria casa, no caso de [`Protocol::Local`]).
///
/// A forma serializada é `snake_case` e é canônica: ver [`Protocol::as_str`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    ActivityPub,
    IndieWeb,
    Nostr,
    AtProto,
    Twtxt,
    Garden,
    Local,
}

impl Protocol {
    /// Nome canônico do protocolo, idêntico ao serializado.
    pub fn as_str(&self) -> &'static str {
        match self {
            Protocol::ActivityPub => "activity_pub",
            Protocol::IndieWeb => "indie_web",
            Protocol::Nostr => "nostr",
            Protocol::AtProto => "at_proto",
            Protocol::Twtxt => "twtxt",
            Protocol::Garden => "garden",
            Protocol::Local => "local",
        }
    }
}

impl fmt::Display for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Tipo da entrada. O enum é completo de propósito — o modelo genérico já
/// nasce pensado para adaptar a outros protocolos — mas só os sete tipos da
/// primeira fatia têm comportamento e validação (SPEC-001 §4); os demais são
/// recusados pelo [`crate::EntryValidator`] até entrarem em uso real.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryType {
    Note,
    Article,
    Photo,
    Audio,
    Video,
    Reply,
    Like,
    Repost,
    Bookmark,
    Review,
    Read,
    Event,
    Rsvp,
    Checkin,
    Listen,
    Watch,
}

impl EntryType {
    /// Nome canônico do tipo, idêntico ao serializado.
    pub fn as_str(&self) -> &'static str {
        match self {
            EntryType::Note => "note",
            EntryType::Article => "article",
            EntryType::Photo => "photo",
            EntryType::Audio => "audio",
            EntryType::Video => "video",
            EntryType::Reply => "reply",
            EntryType::Like => "like",
            EntryType::Repost => "repost",
            EntryType::Bookmark => "bookmark",
            EntryType::Review => "review",
            EntryType::Read => "read",
            EntryType::Event => "event",
            EntryType::Rsvp => "rsvp",
            EntryType::Checkin => "checkin",
            EntryType::Listen => "listen",
            EntryType::Watch => "watch",
        }
    }

    /// Verdadeiro para os sete tipos da primeira fatia (ADR-006).
    pub fn is_first_slice(&self) -> bool {
        matches!(
            self,
            EntryType::Note
                | EntryType::Article
                | EntryType::Photo
                | EntryType::Reply
                | EntryType::Like
                | EntryType::Repost
                | EntryType::Bookmark
        )
    }
}

impl fmt::Display for EntryType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Visibilidade da entrada. Moderação e visibilidade existem desde a saída
/// (SPEC-001), não como fase futura.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    #[default]
    Public,
    Unlisted,
    Private,
    /// Só para as redes federadas, fora da página pública.
    FederatedOnly,
    /// Só para as seguidoras: federa endereçado à coleção de
    /// seguidoras e não aparece na página pública (SPEC-011, #13).
    Followers,
}

impl Visibility {
    /// Nome canônico, idêntico ao serializado.
    pub fn as_str(&self) -> &'static str {
        match self {
            Visibility::Public => "public",
            Visibility::Unlisted => "unlisted",
            Visibility::Private => "private",
            Visibility::FederatedOnly => "federated_only",
            Visibility::Followers => "followers",
        }
    }
}

/// Resposta a um evento (tipo `rsvp`, fora da primeira fatia).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RsvpStatus {
    Yes,
    No,
    Maybe,
    Interested,
}

/// Estágio de maturação no jardim digital.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GardenStage {
    Seedling,
    Budding,
    Evergreen,
}

/// Natureza de um anexo de mídia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Image,
    Audio,
    Video,
    Document,
    Model3d,
}

/// Anexo de mídia da entrada. A `url` é a pública e o `sha256` identifica
/// o conteúdo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MediaAttachment {
    pub kind: MediaKind,
    pub url: String,
    pub mime_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt_text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blurhash: Option<String>,
}

/// Localização associada à entrada (checkin, evento, nota com lugar).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct GeoLocation {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locality: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_name: Option<String>,
}

/// Metadados de resenha/leitura (tipos `review`/`read`, fora da fatia).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewMeta {
    pub item_title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_uri: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// Metadados de evento (tipo `event`, fora da fatia).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventMeta {
    /// Início em RFC 3339.
    pub start_time: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    #[serde(default)]
    pub is_online: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_url: Option<String>,
}

/// Metadados de faixa de áudio (tipo `audio`/`listen`, fora da fatia).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct AudioMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_number: Option<u32>,
}

/// Metadados de nicho da entrada. O que for de um único adapter e não couber
/// aqui vai em [`UniversalEntry::extensions`], sem poluir o modelo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct EntryMetadata {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<ReviewMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<EventMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub garden_stage: Option<GardenStage>,
}

/// Contexto de interação: a que a entrada responde, curte, reposta etc.
/// Os alvos são identificadores como aparecem no mundo — URL canônica, URI
/// ActivityPub, `at://`, id de evento Nostr, hash twtxt — e quem resolve é o
/// adapter do protocolo de origem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct InteractionContext {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub in_reply_to: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub like_of: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repost_of: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bookmark_of: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub read_of: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub listen_of: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub watch_of: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rsvp_status: Option<RsvpStatus>,
    /// Grupo/comunidade de destino (ex.: Lemmy), quando houver.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_group: Option<String>,
}

/// A autora da entrada: o h-card despido de protocolo (SPEC-001 §6).
/// Cada campo é conhecido por partes — uma autora pode ter nome sem URL,
/// URL sem foto. Não confundir com `ReactionActor`, que é quem reagiu, no
/// vocabulário das reações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Author {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
}

/// A entidade canônica: fonte única de verdade de uma publicação
/// (SPEC-001).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniversalEntry {
    /// UUID v7 em texto, gerado por quem cria a entrada.
    pub id: String,
    /// Slug ASCII kebab-case, estável: não muda ao editar o título.
    pub slug: String,
    pub canonical_url: String,
    pub entry_type: EntryType,
    #[serde(default)]
    pub visibility: Visibility,
    /// Publicação em RFC 3339.
    pub published_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Corpo em Markdown, íntegro. Quem renderiza é o sistema que consome;
    /// quem trunca para caber num protocolo é o adapter.
    #[serde(default)]
    pub body_markdown: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wikilinks: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<MediaAttachment>,
    #[serde(default)]
    pub interaction: InteractionContext,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<GeoLocation>,
    #[serde(default)]
    pub metadata: EntryMetadata,
    /// Autora da entrada (SPEC-001 §6). `None` onde a autoria é implícita
    /// pelo contexto (ex.: a dona da casa num servidor single-tenant).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<Author>,
    /// Aviso de conteúdo (SPEC-001 §6): o `summary` do ActivityPub, o aviso
    /// do mf2. Não é o `summary` acima — esse é o resumo/excerto da entrada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_warning: Option<String>,
    /// URLs onde a entrada foi sindicada — a propriedade `syndication` do
    /// h-entry, fato público da entrada (D2, SPEC-001 §6). A contabilidade
    /// do pipeline que produziu estas URLs fica no servidor.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub syndicated: Vec<String>,
    /// Extensões de nicho de um único adapter, sem alterar o modelo
    /// (árvore de decisão da SPEC-000, seção 5).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extensions: BTreeMap<String, serde_json::Value>,
}

fn default_language() -> String {
    "pt-BR".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nomes_canonicos_batem_com_a_serializacao() {
        for protocol in [
            Protocol::ActivityPub,
            Protocol::IndieWeb,
            Protocol::Nostr,
            Protocol::AtProto,
            Protocol::Twtxt,
            Protocol::Garden,
            Protocol::Local,
        ] {
            let json = serde_json::to_string(&protocol).unwrap();
            assert_eq!(json, format!("{:?}", protocol.as_str()));
        }
        for entry_type in [
            EntryType::Note,
            EntryType::Article,
            EntryType::Photo,
            EntryType::Reply,
            EntryType::Like,
            EntryType::Repost,
            EntryType::Bookmark,
            EntryType::Review,
            EntryType::Rsvp,
            EntryType::Checkin,
        ] {
            let json = serde_json::to_string(&entry_type).unwrap();
            assert_eq!(json, format!("{:?}", entry_type.as_str()));
        }
        for visibility in [
            Visibility::Public,
            Visibility::Unlisted,
            Visibility::Private,
            Visibility::FederatedOnly,
            Visibility::Followers,
        ] {
            let json = serde_json::to_string(&visibility).unwrap();
            assert_eq!(json, format!("{:?}", visibility.as_str()));
        }
    }

    #[test]
    fn display_usa_o_nome_canonico() {
        assert_eq!(Protocol::ActivityPub.to_string(), "activity_pub");
        assert_eq!(Protocol::AtProto.to_string(), "at_proto");
        assert_eq!(EntryType::Note.to_string(), "note");
        assert_eq!(EntryType::Bookmark.to_string(), "bookmark");
    }

    #[test]
    fn primeira_fatia_tem_sete_tipos() {
        let fatia = [
            EntryType::Note,
            EntryType::Article,
            EntryType::Photo,
            EntryType::Reply,
            EntryType::Like,
            EntryType::Repost,
            EntryType::Bookmark,
        ];
        assert!(fatia.iter().all(|t| t.is_first_slice()));
        assert!(!EntryType::Event.is_first_slice());
        assert!(!EntryType::Review.is_first_slice());
    }
}
