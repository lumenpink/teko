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

## Estado

Modelo extraído do `trama-core` (#2): tipos, validador parametrizado e erros
neste crate, com a SPEC-001 em `docs/spec/`. Na fila: acréscimos Autor, CW e
`syndicated` (#3), testes de contrato (#4), publicação (#5) e a consolidação
da SPEC (#6).

## Conformidade GOST

Este projeto adota a norma **[GOST](https://gost.2lp.in)** e o perfil
**[Lilya](https://lilya.2lp.in)** (`2.3.0`).

- **Linguagem:** `rust`
- **Licença:** `Apache-2.0`

```bash
cccp check --strict
```

Desenvolvido com carinho travesti e rigor de engenharia no ecossistema [lumen.pink](https://lumen.pink).
