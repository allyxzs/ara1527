# ARA 1527 · Calculadora de Cuotas Hereditarias

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Mira las ramas del árbol familiar antes de la reunión del inventario.

## Qué hace

Estima cuotas hereditarias desde el valor del caudal, deudas, cónyuge, hijos y padres, separando la mitad reservada a herederos necesarios de la parte disponible dirigida por testamento.

Requiere solo el runtime Rust; cero dependencias, solo biblioteca estándar. El servidor escucha en 127.0.0.1:15270 y no hace peticiones externas.

![Interfaz](assets/print.png)

## Demo (determinista, datos ficticios)

```bash
./bin/ara1527 demo
./bin/ara1527 calculate exemplo/heranca.json
```

![Gráfico generado por el propio código](assets/grafico.svg)

## Cómo ejecutarlo

```bash
make check
./bin/ara1527 serve   # http://127.0.0.1:15270
```

The web interface is complete in English, Portuguese and Spanish, with a visible EN/PT/ES selector, saved preference (localStorage) and English by default.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1527","porta":15270}`
- `GET /api/demo`
- `POST /api/calculate` with the JSON shape of `exemplo/heranca.json`

## Pruebas

```bash
make check
```

Tests cover the core calculation, the three languages (same i18n key set in EN/PT/ES, selector, saved preference) and that the three READMEs exist and link each other. `make check` also diffs `assets/grafico.svg` against a fresh `grafico` run.

## Privacidad

Local and private by design: binds only to `127.0.0.1:15270`, no account, no cloud, no telemetry, no CDN. Your family and legal planning data never leaves your machine.

## Límites honestos

Esto es solo una estimación simplificada de planificación, no es asesoramiento legal. La sucesión real depende del régimen matrimonial, testamentos, deudas, impuestos, donaciones previas y ley local, que este modelo no captura; el inventario requiere un abogado calificado y, cuando aplique, notario o juzgado.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
