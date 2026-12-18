# ARA 1919 — Seafood Freshness Guide

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Bright eyes, sea smell, cold ice — judge the fish before the pan.**

A fish-market guide: from form (whole, fillet, shellfish), days since catch, storage temperature and your eyes/smell scores it estimates a freshness score, a plain verdict, remaining safe storage hours and the cooking temperature to aim for.

Local-first and private: it runs only on `127.0.0.1:19190`, with zero
dependencies (standard library only), no cloud, no telemetry.
The web interface is trilingual (English by default, Português, Español)
with a visible selector and a saved preference.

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

![chart](assets/grafico.svg)

## Run

```sh
make demo        # deterministic offline demo
./bin/ara1919 freshness exemplo/pescado.json
./bin/ara1919 grafico assets/grafico.svg
./bin/ara1919 serve   # http://127.0.0.1:19190
./bin/ara1919 --version
```

Input fields: `species, form (whole|fillet|shellfish), days_since_catch, storage_temp_c, eyes_score (0-10), smell_score (0-10)` (exemplo/pescado.json).

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1919","porta":19190}`
- `GET /api/demo` → demo result as JSON
- `POST /api/freshness` with the example JSON → result as JSON

## Tests

```sh
make check   # tests (incl. EN/PT/ES parity) + chart byte-diff + demo + example
```

## Privacy

Everything stays on your machine. No network calls, no accounts, no tracking.

## Honest limits

Honest limits: this guide cannot smell your fish. Spoiled seafood can make you seriously ill — if it smells of ammonia, feels slimy or you are unsure, throw it out. Cook fish to 63 °C and shellfish to 74 °C; keep raw seafood at 0–2 °C and away from ready-to-eat food.

## License

MIT © 2026 allyxzs
