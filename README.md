# ARA 1059 — Recycling Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="ARA 1059 logo">

**Move participation and sorting sliders and watch recovered tonnes and avoided CO₂e — locally, in three languages.**

Trilingual interface: English by default, with PT/ES selector (preference saved in your browser).

## What it does

- Simulates recycling scenarios for a city: population, waste per person, household participation and sorting efficiency.
- Projects recovered tonnes per material (paper, plastic, glass, metal, organics), landfill diversion and avoided CO₂e as an explicit estimate.
- Dark teal dashboard with live sliders; CLI and JSON API for your own scenario files.
- Rust, standard library only, zero crates; everything runs on 127.0.0.1:10590.

## Demo (deterministic, offline)

```console
$ ./bin/ara1059 demo
Recycling Lab — scenario simulation (estimate)
Population: 120000 · waste: 1.05 kg/person/day · participation: 62% · sorting: 78%
Total waste: 45990.0 t/year
Recovered:   15746.5 t/year (34.2% diverted from landfill)
To landfill: 30243.5 t/year
CO2e avoided (estimate): 12503.8 t/year

Material                Generated t  Recovered t   CO2e av. t
Paper & cardboard           10117.8       4159.0       3743.1
Plastic                      7358.4       1957.2       2935.8
Glass                        3679.2       1601.3        480.4
Metal                        2299.5       1023.1       1841.5
Organics (compost)          20695.5       7005.8       3502.9

Note: planning estimate with fixed factors — not a measured emissions inventory.
```

Example input: [`exemplo/cenario.json`](exemplo/cenario.json) — `./bin/ara1059 simulate exemplo/cenario.json`

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run it

```console
./bin/ara1059 demo
./bin/ara1059 simulate exemplo/cenario.json
./bin/ara1059 serve
```

Then open <http://127.0.0.1:10590>.

## JSON API

- `GET /api/health` → `{"ok":true,"agente":"ara1059","porta":10590}`
- `GET /api/demo` → demo scenario + result
- `POST /api/simulate` with a scenario JSON (see `exemplo/cenario.json`) → totals + per-material results

## Tests

```console
make check   # cargo test + deterministic chart diff + demo + example
```

## Privacy

Local and private by design: the server binds only to 127.0.0.1, there is no cloud, no account, no telemetry and no external request. Your scenarios never leave this machine.

## Honest limits

The model is deliberately simple: fixed per-material recovery and CO₂e factors, no transport/process emissions, no seasonality, no informal-sector collection. Treat outputs as order-of-magnitude planning estimates and calibrate factors with local data before deciding.

> Environmental estimate only — it does not replace official waste statistics, a licensed environmental assessment or your municipality's data.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
