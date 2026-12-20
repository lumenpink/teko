# Publicação e consumo

Como o Tekó é publicado e como se consome. A versão publicada é sempre a
versão canônica do commit: a do arquivo `VERSION` (e do `Cargo.toml`) na
`main`, calculada pelo ciclo cccp — nunca editada à mão.

## Os dois registros

| Registro | Nome do pacote | O que vai |
|---|---|---|
| Registro da Gambi (`gambi.2lp.in`) | `teko` | toda versão: dev, prerelease e estável |
| crates.io | `teko-social` | **só tag estável** |

A regra da casa: dev e prerelease vivem no registro da Gambi, sem beta
manual; o crates.io recebe apenas a versão estável, sob o nome
`teko-social` (o nome `teko` lá é de outro projeto). O nome da biblioteca
não muda: com `[lib] name = "teko"` declarado na publicação do crates.io,
quem consome escreve `teko-social = "=X.Y.Z"` na dependência e
`use teko::...` no código.

## Publicar uma versão dev (Gambi)

Na `main` limpa e sincronizada, com o token do registro no ambiente
(`CARGO_REGISTRIES_GAMBI_TOKEN`):

```bash
cargo publish --registry gambi --dry-run   # confere o pacote sem publicar
cargo publish --registry gambi             # publica a versão do Cargo.toml
```

O pacote publicado inclui `src/`, `tests/` (a suíte de contrato viaja
junto) e os documentos. Depois de publicar, prove o consumo: um projeto
qualquer com a dependência fixada abaixo tem que compilar e rodar o
contrato (`teko::contract::check()`).

## Publicar a versão estável (Gambi + crates.io)

A tag estável nasce pelo ciclo (`cccp tag`), que calcula a versão. Com a
tag na `main`:

1. Publique no registro da Gambi como `teko`, pelo passo anterior.
2. Para o crates.io, gere a cópia de publicação com o pacote renomeado:
   `name = "teko-social"` no `[package]` e `[lib] name = "teko"`, e
   confira com `cargo publish --dry-run` antes do `cargo publish`.
   O conteúdo é o mesmo commit; só o nome do pacote muda.

Nunca publique conteúdo diferente sob uma versão que já existe, em
registro nenhum: versão republicada com outro conteúdo quebra o pin de
quem já consome.

## Consumir

Pin exato, sempre — o modelo é contrato, e contrato não flutua:

```toml
[dependencies]
teko = { version = "=0.1.0-dev.1", registry = "gambi" }
```

E o teste de conformidade de uma linha, na suíte do consumidor:

```rust
#[test]
fn contrato_do_teko() {
    teko::contract::check().expect("a versão fixada respeita o contrato");
}
```

Ver também: [o contrato do modelo](contrato.md) e a
[SPEC-001](spec/SPEC-001-modelo.md).
