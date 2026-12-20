# SPEC-001 — O modelo universal (extração)

Estado: vigente. Esta é a SPEC permanente do modelo do Tekó; ela cresce por
emendas datadas a cada ticket que altera o modelo, e é a referência que os
testes de contrato (#4) verificam.

## 1. O que é o Tekó

O Tekó é o crate do modelo universal de mensagens: `UniversalEntry` e
`UniversalReaction`, agnósticos de protocolo. Nasceu no `trama-core` do Trama
e foi extraído para este repo (ticket #2) para consumo com pin exato pelo
Trama, pelo Muiraquitã e por quem mais adote o modelo.

Duas cláusulas pétreas regem o crate (grill de desenho de 2026-12-19):

1. **Modelo interno único** — protocolos moram só na borda, em adapters e
   tradutores. Formatos de fio (JF2, ActivityStreams, mf2) são conhecidos
   apenas pelo adapter do seu protocolo; o Tekó não conhece nenhum deles.
2. **Sem campos ignoráveis** — cada consumidor recebe o que usa. A régua é
   **fato sobre a entrada × estado do processo**: fato sobre a entrada pode
   ser modelo; estado de processo (fila, tentativas, erros, contabilidade de
   pipeline) é do sistema que o executa e nunca entra no crate.

## 2. O que a extração traz

Do `trama-core` (`crates/trama-core/src/`), vêm:

| Arquivo | Conteúdo |
|---|---|
| `model.rs` | `UniversalEntry` e tipos: `Protocol`, `EntryType`, `Visibility`, `RsvpStatus`, `GardenStage`, `MediaKind`, `MediaAttachment`, `GeoLocation`, `ReviewMeta`, `EventMeta`, `AudioMeta`, `EntryMetadata`, `InteractionContext` |
| `reaction.rs` | `UniversalReaction`, `ReactionType`, `ReactionActor`, `IncomingReactionCandidate` |
| `validator.rs` | `EntryValidator` — o mecanismo de validação (ver §4) |
| `error.rs` | `CoreError` — erros tipados do domínio |

Os testes unitários originais viajam com os arquivos. A serialização é a
mesma do modelo original: nomes `snake_case` idênticos aos de
`Protocol::as_str` / `EntryType::as_str` — a forma serializada é canônica e
não ganha sinônimos na extração.

Pureza do core preservada: o crate depende só de `serde`, `serde_json` e
`thiserror`. Sem I/O, sem tokio, sem banco, sem HTTP, sem renderização.

## 3. Podas (o que NÃO vem)

Decisões D2 e D3 do grill de 2026-12-19:

- **`ports.rs` não vem.** As traits de fronteira são contratos do servidor
  Trama, não modelo. Ficam no Trama.
- **`SyndicationRecord` não vem.** O registro monolítico (protocolo,
  `external_id`, `external_cid`, `public_url`, status, `synced_at`) é
  contabilidade do pipeline de sindicação do servidor — estado de processo.
  Junto dele fica `SyndicationStatus`. O campo `syndications` sai do
  `UniversalEntry`. O que é fato público da entrada — as URLs onde ela foi
  sindicada — volta como campo próprio `syndicated` no ticket de acréscimos
  (#3), na forma da propriedade `syndication` do h-entry. `syndicate-to`
  (intenção de composição) não é dado da entrada e não entra no crate.
- **A lista `RESERVED_SLUGS` não vem embutida.** A lista concreta é a tabela
  de rotas do servidor Trama, não invariante de mensagem (ver §4).

## 4. Validador burro (D3)

O mecanismo de validação mora no crate; o conjunto de slugs reservados é
**parâmetro de quem chama**:

```rust
EntryValidator::validate(entry, reserved_slugs: &[&str])
EntryValidator::validate_slug(slug, reserved_slugs: &[&str])
```

- O crate não conhece nenhuma lista concreta: sem parâmetro, nenhum slug é
  reservado além das regras de forma (ASCII kebab-case, 1–128, sem hífen nas
  pontas nem dobrado).
- Quem serve fornece o seu conjunto: o Trama passa as rotas dele; um cliente
  pode passar conjunto vazio ou os seus próprios nomes protegidos.
- As demais invariantes são as do modelo original: os sete tipos da primeira
  fatia (note, article, photo, reply, like, repost, bookmark) têm regras
  próprias; tipo fora da fatia é recusado com
  `CoreError::UnsupportedEntryType`.

## 5. Fora desta SPEC (tickets seguintes)

- Publicação e pin nos consumidores — ticket #5 e tickets-espelho.

O contrato executável desta SPEC mora em `docs/contrato.md`: a suíte
`tests/contrato.rs` e o kit referenciável `teko::contract` (ticket #4).

## 6. Acréscimos: Autor, CW e `syndicated` (ticket #3, D5/D2)

Emenda de 2026-12-20. Três conceitos entram no modelo como cidadãos de
primeira classe — nenhum deles em `extensions`, porque nenhum é
particularidade de protocolo (cláusula pétrea 2):

- **`Author`** — a autora da entrada: `name`, `url` e `photo`, todos
  opcionais (um h-card pode ser conhecido por partes). O `UniversalEntry`
  ganha o campo `author: Option<Author>`. O modelo original não tinha autor
  porque nasceu num servidor single-tenant, onde a autora é implícita; num
  cliente de timelines de terceiros, autoria é o dado central da leitura.
  Não confundir com `ReactionActor`, que é quem reagiu, no vocabulário das
  reações. Quando presentes e não vazios, `url` e `photo` do autor devem ser
  URLs http(s) absolutas — invariante conferida pelo validador.
- **`content_warning: Option<String>`** — o aviso de conteúdo da entrada.
  É o `summary` do ActivityPub e o aviso que o mf2 carrega: conceito de
  mensagem, não de fio. Não confundir com `summary`, que neste modelo é o
  resumo/excerto da entrada (o `p-summary`): são campos distintos, com
  donos distintos.
- **`syndicated: Vec<String>`** — as URLs onde a entrada foi sindicada: o
  fato público da entrada, na forma da propriedade `syndication` do
  h-entry (D2). Cada item deve ser URL http(s) absoluta, conferida pelo
  validador. O que continua fora: `syndicate-to` (intenção de composição,
  mora no pedido de quem compõe) e a contabilidade do pipeline (registros,
  status, tentativas — estado de processo do servidor).

Os três campos têm default na leitura (`None`/vazio): JSON gravado antes
deles existirem continua legível, e campo vazio não aparece na serialização.

## 7. Vocabulário completo (consolidação, ticket #6)

O vocabulário inteiro do modelo, como serializado. Nomes de campo e de
variante são os do JSON (`snake_case`); timestamps são texto RFC 3339 e
ids são texto (UUID v7 onde o sistema gera).

### `UniversalEntry` — a entrada

| Campo | Tipo | Sentido |
|---|---|---|
| `id` | texto | identificador da entrada |
| `slug` | texto | segmento de URL, kebab-case ASCII (regras na §4) |
| `canonical_url` | texto | URL canônica absoluta http(s) |
| `entry_type` | `EntryType` | o tipo da entrada |
| `visibility` | `Visibility` | quem alcança a entrada |
| `published_at` | texto RFC 3339 | publicação |
| `updated_at` | texto RFC 3339, opcional | última edição |
| `language` | texto | idioma (default `pt-BR`) |
| `title` | texto, opcional | título (exigido em `article`) |
| `summary` | texto, opcional | resumo/excerto da entrada |
| `body_markdown` | texto | corpo em Markdown |
| `tags` | lista de texto | etiquetas |
| `wikilinks` | lista de texto | alvos de wikilink citados no corpo |
| `attachments` | lista de `MediaAttachment` | anexos de mídia |
| `interaction` | `InteractionContext` | alvos de interação (resposta, like…) |
| `location` | `GeoLocation`, opcional | lugar associado |
| `metadata` | `EntryMetadata` | metadados tipados por nicho |
| `author` | `Author`, opcional | autora (§6) |
| `content_warning` | texto, opcional | aviso de conteúdo (§6) |
| `syndicated` | lista de texto | URLs onde a entrada foi sindicada (§6) |
| `extensions` | mapa texto → JSON | nicho de um único adapter, sem tocar o modelo |

Tipos de apoio da entrada:

- **`Author`** — `name`, `url`, `photo`, todos opcionais (§6).
- **`MediaAttachment`** — `kind` (`MediaKind`), `url`, `mime_type`,
  `alt_text`, `width`, `height`, `duration_secs`, `sha256`, `blurhash`
  (os sete últimos, opcionais).
- **`GeoLocation`** — `name`, `latitude`, `longitude`, `locality`,
  `region`, `country_name`, todos opcionais; latitude em −90..=90 e
  longitude em −180..=180 quando presentes.
- **`InteractionContext`** — listas de URLs alvo por gesto: `in_reply_to`,
  `like_of`, `repost_of`, `bookmark_of`, `read_of`, `listen_of`,
  `watch_of`; mais `rsvp_status` (`RsvpStatus`, opcional) e
  `community_group` (opcional).
- **`EntryMetadata`** — quatro gavetas opcionais e tipadas: `review`
  (`ReviewMeta`: `item_title`, `item_uri`, `rating`, `status`), `event`
  (`EventMeta`: `start_time`, `end_time`, `is_online`, `external_url`),
  `audio` (`AudioMeta`: `artist`, `album`, `track_number`) e
  `garden_stage` (`GardenStage`).

### Reações

- **`UniversalReaction`** — a interação já resolvida e deduplicada:
  `id`, `entry_id`, `protocol`, `external_id`, `reaction_type`, `actor`
  (`ReactionActor`), `content_html` (já sanitizado, opcional),
  `parent_reaction_id` (opcional), `created_at`, `ingested_at`.
- **`ReactionActor`** — quem reagiu: `native_id` (identidade estável no
  protocolo de origem), `name`, `handle`, `profile_url`, `avatar_url`,
  todos opcionais.
- **`IncomingReactionCandidate`** — a reação como o adapter a entrega,
  antes de resolver a entrada e sanitizar: `protocol`, `external_id`,
  `target_identifiers` (os identificadores do alvo como vieram),
  `parent_external_id`, `reaction_type`, `actor`, `raw_content_html`
  (cru, opcional), `created_at`, `raw_payload` (opcional). A conversão de
  candidata em reação é do pipeline de quem ingere, não do crate.

### Enums e nomes canônicos

| Enum | Valores (nome canônico = serializado) |
|---|---|
| `Protocol` | `activity_pub`, `indie_web`, `nostr`, `at_proto`, `twtxt`, `garden`, `local` |
| `EntryType` | `note`, `article`, `photo`, `audio`, `video`, `reply`, `like`, `repost`, `bookmark`, `review`, `read`, `event`, `rsvp`, `checkin` |
| `Visibility` | `public`, `unlisted`, `private`, `federated_only`, `followers` |
| `ReactionType` | `like`, `reply`, `repost`, `quote`, `bookmark`, `mention`, `rsvp` |
| `MediaKind` | `image`, `audio`, `video`, `document`, `model3d` |
| `RsvpStatus` | `yes`, `no`, `maybe`, `interested` |
| `GardenStage` | `seedling`, `budding`, `evergreen` |

Da `EntryType`, só a primeira fatia tem comportamento e validação
(`note`, `article`, `photo`, `reply`, `like`, `repost`, `bookmark`); os
demais são recusados pelo validador com `UnsupportedEntryType` até
entrarem em uso real.

### `CoreError` — os erros do domínio

`InvalidSlug`, `MissingField`, `UnsupportedEntryType`, `InvalidValue`
(produzidos pelo validador); `NotFound`, `Conflict`, `Storage`,
`Transport`, `Signing`, `Adapter` (a forma comum de as fronteiras
reportarem falha sem vazar tipos concretos).

## 8. Fronteira do crate

**Dentro:** o modelo (§7), o validador burro (§4), os erros tipados e o
kit de conformidade do contrato (`teko::contract`, `docs/contrato.md`).
Dependências: `serde`, `serde_json`, `thiserror` — nada mais.

**Fora, por decisão:** formatos de fio e tradutores (JF2,
ActivityStreams, mf2 — moram nos adapters de quem consome); contratos de
fronteira do servidor (`ports`); estado de processo (fila de federação,
pipeline de sindicação e de ingestão, tentativas e erros de entrega);
armazenamento, transporte, assinatura, renderização e qualquer I/O. Quem
precisa de alguma dessas coisas constrói sobre o modelo — não dentro dele.


