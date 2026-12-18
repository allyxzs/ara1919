# ARA 1919 — Seafood Freshness Guide

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Olhos brilhantes, cheiro de mar, gelo frio — julgue o peixe antes da frigideira.**

Um guia de peixaria: a partir da forma (inteiro, filé, marisco), dias desde a captura, temperatura de armazenamento e suas notas de olhos/cheiro, estima uma pontuação de frescor, um veredito direto, horas seguras restantes e a temperatura de cozimento alvo.

Local e privado: roda só em `127.0.0.1:19190`, com zero dependências
(só biblioteca padrão), sem nuvem, sem telemetria.
A interface web é trilíngue (inglês padrão, português, espanhol) com
seletor visível e preferência salva.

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

## Como rodar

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

## Testes

```sh
make check   # testes (incl. paridade EN/PT/ES) + diff do gráfico + demo + exemplo
```

## Privacidade

Tudo fica na sua máquina. Sem chamadas de rede, sem contas, sem rastreio.

## Limites honestos

Limites honestos: este guia não cheira seu peixe. Frutos do mar estragados podem causar doença grave — se cheirar a amônia, estiver viscoso ou houver dúvida, descarte. Cozinhe peixe a 63 °C e mariscos a 74 °C; mantenha pescado cru a 0–2 °C, longe de comida pronta.

## Licença

MIT © 2026 allyxzs
