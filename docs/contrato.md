# O contrato do modelo

A suíte de contrato é o compromisso executável do Tekó com quem o consome:
se ela passa contra a versão que você fixou, aquela versão respeita o
modelo descrito na [SPEC-001](spec/SPEC-001-modelo.md). Ela vive em
`tests/contrato.rs`, viaja **dentro do pacote publicado** e usa só a API
pública do crate.

## O que o contrato garante

1. **Serialização canônica.** O JSON de cada enum bate com o seu nome
   canônico (`as_str()`); campos vazios ou ausentes por natureza
   (`author`, `content_warning`, `syndicated`, opcionais) não aparecem no
   JSON; e o payload mínimo de antes dos acréscimos continua legível —
   campo novo entra sempre com default, nunca quebrando leitura antiga.
2. **Round-trips estáveis.** Uma `UniversalEntry` completa e uma
   `UniversalReaction` derivada de candidata serializam e voltam idênticas.
3. **Invariantes do validador.** A entrada de referência passa; corpo
   vazio, slug fora do kebab-case e tipo fora da primeira fatia são
   recusados com o erro tipado correspondente. E a parametrização do
   validador burro (D3) é parte do contrato: o mesmo slug é recusado com o
   conjunto de reservados de um chamador e aceito com o de outro — o crate
   não embute conjunto nenhum.
4. **Acréscimos de primeira classe.** Autor, CW e `syndicated` existem no
   modelo (não em `extensions`) e têm as suas URLs conferidas pelo
   validador.

## Como um consumidor referencia a suíte

A via principal é o **kit de conformidade** que viaja dentro do crate, no
módulo `teko::contract`:

```rust
#[test]
fn contrato_do_teko() {
    teko::contract::check().expect("a versão fixada respeita o contrato");
}
```

`check()` roda as mesmas quatro frentes contra a versão exata que você
fixou, e `reference_entry()`/`reference_reaction()` expõem as fixtures de
referência. Se um dia ela falhar após uma troca de versão, a diferença é
uma mudança de contrato — para e lê o CHANGELOG e a SPEC antes de ajustar
qualquer expectativa.

Duas vias complementares, conforme o seu ciclo:

- **Rodar a suíte do pacote.** O pacote publicado inclui `tests/`; no fonte
  desempacotado, `cargo test --test contrato` executa a forma legível do
  contrato daquela versão exata.
- **Copiar para a sua árvore.** Copie `tests/contrato.rs` para os testes
  do seu projeto, contra a dependência `teko` fixada com pin exato.

## Mudança de contrato

Contrato não muda em silêncio: alteração de serialização, de invariante ou
de vocabulário exige emenda na SPEC-001, entrada no CHANGELOG e versão nova
calculada pelo ciclo. Consumidor fixa a versão com pin exato e só anda
quando decide.
