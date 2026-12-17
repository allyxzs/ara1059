# ARA 1059 — Laboratorio de Reciclaje

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="ARA 1059 logo">

**Mueve los controles de participación y clasificación y mira toneladas recuperadas y CO₂e evitado — localmente, en tres idiomas.**

Interfaz trilingüe: inglés por defecto, con selector PT/ES (preferencia guardada en el navegador).

## Qué hace

- Simula escenarios de reciclaje de una ciudad: población, residuo por persona, participación de hogares y eficiencia de clasificación.
- Proyecta toneladas recuperadas por material (papel, plástico, vidrio, metal, orgánicos), desvío de vertedero y CO₂e evitado como estimación explícita.
- Panel oscuro teal con controles en vivo; CLI y API JSON para tus archivos de escenario.
- Rust, solo biblioteca estándar, cero crates; todo corre en 127.0.0.1:10590.

## Demo (determinista, sin conexión)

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

Ejemplo de entrada: [`exemplo/cenario.json`](exemplo/cenario.json) — `./bin/ara1059 simulate exemplo/cenario.json`

## Captura de la interfaz

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```console
./bin/ara1059 demo
./bin/ara1059 simulate exemplo/cenario.json
./bin/ara1059 serve
```

Then open <http://127.0.0.1:10590>.

## API JSON

- `GET /api/health` → `{"ok":true,"agente":"ara1059","porta":10590}`
- `GET /api/demo` → escenario demo + resultado
- `POST /api/simulate` con un JSON de escenario (ver `exemplo/cenario.json`) → totales + resultados por material

## Pruebas

```console
make check   # cargo test + diff del gráfico determinista + demo + ejemplo
```

## Privacidad

Local y privado por diseño: el servidor escucha solo en 127.0.0.1, sin nube, sin cuenta, sin telemetría y sin peticiones externas. Tus escenarios nunca salen de esta máquina.

## Límites honestos

El modelo es deliberadamente simple: factores fijos de recuperación y CO₂e por material, sin emisiones de transporte/proceso, sin estacionalidad, sin recolección informal. Trata los resultados como estimaciones de orden de magnitud y calibra los factores con datos locales antes de decidir.

> Solo una estimación ambiental — no reemplaza estadísticas oficiales de residuos, una evaluación ambiental licenciada ni los datos de tu municipio.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
