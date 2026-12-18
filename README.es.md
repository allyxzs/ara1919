# ARA 1919 — Seafood Freshness Guide

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Ojos brillantes, olor a mar, hielo frío: juzga el pescado antes de la sartén.**

Una guía de pescadería: desde la forma (entero, filete, marisco), días desde la captura, temperatura de almacenamiento y tus notas de ojos/olor, estima una puntuación de frescura, un veredicto claro, horas seguras restantes y la temperatura de cocción objetivo.

Local y privado: corre solo en `127.0.0.1:19190`, con cero dependencias
(solo biblioteca estándar), sin nube, sin telemetría.
La interfaz web es trilingüe (inglés por defecto, portugués, español) con
selector visible y preferencia guardada.

## Demo

```
ARA 1919 — Seafood Freshness Guide (demo, 2026-12-18)
sea bass (whole) — excellent — cook today
Eyes             9/10                         Bright, clear, bulging eyes = fresh. Cloudy or sunken = old.
Smell            9/10                         Should smell of the sea. Ammonia or sour smell: throw it out.
Storage          1 °C · 1 d since catch       Keep at 0-2 °C on ice, away from ready-to-eat food.
Safe window      48 h left                    Estimate only — your nose outranks this guide.
Cook to          63 °C internal               Fish flakes and turns opaque; shellfish shells open (discard closed ones).
Freeze option    -18 °C                       Freeze on day one if plans change; quality drops after thawing.
freshness 77/100 · excellent — cook today · safe 48 h · cook to 63 °C
```

![print](assets/print.png)

![gráfico](assets/grafico.svg)

## Cómo ejecutar

```sh
make demo        # deterministic offline demo
./bin/ara1919 freshness exemplo/pescado.json
./bin/ara1919 grafico assets/grafico.svg
./bin/ara1919 serve   # http://127.0.0.1:19190
./bin/ara1919 --version
```

Campos de entrada: `species, form (whole|fillet|shellfish), days_since_catch, storage_temp_c, eyes_score (0-10), smell_score (0-10)` (exemplo/pescado.json).

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1919","porta":19190}`
- `GET /api/demo` → demo result as JSON
- `POST /api/freshness` with the example JSON → result as JSON

## Pruebas

```sh
make check   # pruebas (incl. paridad EN/PT/ES) + diff del gráfico + demo + ejemplo
```

## Privacidad

Todo queda en tu máquina. Sin llamadas de red, sin cuentas, sin rastreo.

## Límites honestos

Límites honestos: esta guía no puede oler tu pescado. El marisco en mal estado puede enfermarte gravemente: si huele a amoníaco, está viscoso o dudas, deséchalo. Cocina el pescado a 63 °C y el marisco a 74 °C; mantén el pescado crudo a 0–2 °C, lejos de comida lista.

## Licencia

MIT © 2026 allyxzs
