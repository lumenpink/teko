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

