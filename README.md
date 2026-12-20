# Tekó

**Tekó** (pronúncia **te-KÓ**), do guarani: modo de ser, o jeito de existir.

Crate do modelo universal de mensagens — **UniversalEntry** + **UniversalReaction** —
agnóstico de protocolo: protocolos moram só na borda, em adapters e tradutores.

## Origem

O Tekó nasceu no [Trama](https://gambi.2lp.in/lumen/trama), onde o modelo viveu
primeiro no `trama-core`. O Trama é a implementação de referência; este repo é a
casa própria do modelo, para consumo com pin exato pelo Trama (servidor) e pelo
Muiraquitã (cliente), e por quem mais adote o modelo.

## Cláusulas do projeto

1. **Modelo interno único** — um só modelo de mensagem; formatos de fio
   (JF2, ActivityStreams, mf2) são conhecidos apenas pelo adapter do seu protocolo.
2. **Sem campos ignoráveis** — fato sobre a entrada pode ser modelo; estado de
   processo (fila, tentativas, erros) é do sistema que o executa.

## Documentação

- [SPEC-001 — o modelo universal](docs/spec/SPEC-001-modelo.md): tipos,
  vocabulário completo, cláusulas e fronteira do crate.
- [O contrato do modelo](docs/contrato.md): a suíte executável e o kit
  `teko::contract` para conferir a versão fixada.

## Estado

Modelo extraído do `trama-core` (#2), acréscimos Autor, CW e `syndicated`
(#3), suíte de contrato e kit de conformidade (#4) e SPEC consolidada (#6).
Publicação no registro da Gambi e processo de release em
`docs/publicacao.md` (#5). Na fila: o consumo com pin exato pelos
tickets-espelho no Trama e no Muiraquitã.

## Conformidade GOST

Este projeto adota a norma **[GOST](https://gost.2lp.in)** e o perfil
**[Lilya](https://lilya.2lp.in)** (`2.3.0`).

- **Linguagem:** `rust`
- **Licença:** `Apache-2.0`

```bash
cccp check --strict
```

Desenvolvido com carinho travesti e rigor de engenharia no ecossistema [lumen.pink](https://lumen.pink).
