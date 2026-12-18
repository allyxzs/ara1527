# ARA 1527 · Calculadora de Partilha de Herança

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Veja os ramos da árvore familiar antes da reunião do inventário.

## O que faz

Estima quotas de herança a partir do valor do espólio, dívidas, cônjuge, filhos e pais, separando a metade reservada aos herdeiros necessários da parte disponível dirigida por testamento.

Requer apenas o runtime Rust; zero dependências, só biblioteca padrão. O servidor escuta em 127.0.0.1:15270 e não faz requisições externas.

![Interface](assets/print.png)

## Demo (determinística, dados fictícios)

```bash
./bin/ara1527 demo
./bin/ara1527 calculate exemplo/heranca.json
```

![Gráfico gerado pelo próprio código](assets/grafico.svg)

## Como rodar

```bash
make check
./bin/ara1527 serve   # http://127.0.0.1:15270
```

The web interface is complete in English, Portuguese and Spanish, with a visible EN/PT/ES selector, saved preference (localStorage) and English by default.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1527","porta":15270}`
- `GET /api/demo`
- `POST /api/calculate` with the JSON shape of `exemplo/heranca.json`

## Testes

```bash
make check
```

Tests cover the core calculation, the three languages (same i18n key set in EN/PT/ES, selector, saved preference) and that the three READMEs exist and link each other. `make check` also diffs `assets/grafico.svg` against a fresh `grafico` run.

## Privacidade

Local and private by design: binds only to `127.0.0.1:15270`, no account, no cloud, no telemetry, no CDN. Your family and legal planning data never leaves your machine.

## Limites honestos

Isto é apenas uma estimativa simplificada de planejamento, não é aconselhamento jurídico. A sucessão real depende de regime de bens, testamentos, dívidas, impostos, doações anteriores e lei local, que este modelo não captura; inventário exige advogado qualificado e, quando aplicável, cartório ou juízo.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
