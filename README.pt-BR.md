# ARA 1059 — Laboratório de Reciclagem

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="ARA 1059 logo">

**Mova os controles de adesão e triagem e veja toneladas recuperadas e CO₂e evitado — localmente, em três idiomas.**

Interface trilíngue: inglês como padrão, com seletor PT/ES (preferência salva no navegador).

## O que faz

- Simula cenários de reciclagem de uma cidade: população, resíduo por pessoa, adesão dos domicílios e eficiência da triagem.
- Projeta toneladas recuperadas por material (papel, plástico, vidro, metal, orgânicos), desvio de aterro e CO₂e evitado como estimativa explícita.
- Painel escuro teal com controles ao vivo; CLI e API JSON para os seus arquivos de cenário.
- Rust, só biblioteca padrão, zero crates; tudo roda em 127.0.0.1:10590.

## Demo (determinística, offline)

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

Exemplo de entrada: [`exemplo/cenario.json`](exemplo/cenario.json) — `./bin/ara1059 simulate exemplo/cenario.json`

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

```console
./bin/ara1059 demo
./bin/ara1059 simulate exemplo/cenario.json
./bin/ara1059 serve
```

Then open <http://127.0.0.1:10590>.

## API JSON

- `GET /api/health` → `{"ok":true,"agente":"ara1059","porta":10590}`
- `GET /api/demo` → cenário demo + resultado
- `POST /api/simulate` com um JSON de cenário (veja `exemplo/cenario.json`) → totais + resultados por material

## Testes

```console
make check   # cargo test + diff do gráfico determinístico + demo + exemplo
```

## Privacidade

Local e privado por desenho: o servidor escuta só em 127.0.0.1, sem nuvem, sem conta, sem telemetria e sem requisições externas. Seus cenários nunca saem desta máquina.

## Limites honestos

O modelo é deliberadamente simples: fatores fixos de recuperação e CO₂e por material, sem emissões de transporte/processo, sem sazonalidade, sem coleta informal. Trate os resultados como estimativas de ordem de grandeza e calibre os fatores com dados locais antes de decidir.

> Apenas estimativa ambiental — não substitui estatísticas oficiais de resíduos, avaliação ambiental licenciada nem os dados do seu município.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
