# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Inicialização do repositório em conformidade com a norma GOST v3.
- Processo de publicação documentado (#5) em `docs/publicacao.md`:
  registro da Gambi como `teko` para toda versão; crates.io só em tag
  estável, como `teko-social` com a biblioteca `teko`; pin exato para
  consumidores. Dry-runs dos dois registros limpos.
- SPEC-001 consolidada (#6): §7 com o vocabulário completo do modelo
  (todos os tipos, campos e nomes canônicos dos enums) e §8 com a
  fronteira do crate; README ganhou seção de documentação.
- Suíte de contrato do modelo (#4): `tests/contrato.rs` (forma legível,
  copiável, só API pública) e o kit referenciável `teko::contract`
  (`check()` + fixtures de referência) para o consumidor rodar o contrato
  contra a versão fixada sem copiar arquivo. Documento em
  `docs/contrato.md`, índice em `docs/README.md`.
- Acréscimos ao modelo (#3, SPEC-001 §6): tipo `Author` (nome, URL, foto) e
  campo `author` no `UniversalEntry`; campo `content_warning` de primeira
  classe; campo `syndicated` com as URLs de sindicação da entrada (D2).
  Validador confere URLs http(s) absolutas nos três.
- Extração do modelo universal a partir do `trama-core` (#2): `UniversalEntry`,
  `UniversalReaction` e tipos, `EntryValidator` com o conjunto de slugs
  reservados como parâmetro de quem chama (D3) e `CoreError`. Podas da
  extração: `ports` e `SyndicationRecord` ficam no Trama (D2); SPEC-001 em
  `docs/spec/`.
