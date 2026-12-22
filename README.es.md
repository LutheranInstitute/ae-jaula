# æ jaula · una jaula para el código de los agentes

El JavaScript que escribe un agente corre dentro de [openai/jillclimb](https://github.com/openai/jillclimb) (fijado en `0ebfe1c`): sin red, sin sistema, con tope de combustible y un snapshot sellado como recibo. El anfitrión decide; el invitado propone. HUMAN://ROOT.

English: [README.md](README.md)

## Lo que muestra la prueba (medido 2026-12-22, aarch64)
| caso | resultado |
| --- | --- |
| el agente arma un plan `ae.walk/0.1` | 103 caracteres; `fetch`, `XMLHttpRequest`, `process` y `require` no existen; 1.972 de 1.000.000 de combustible |
| `while (true) {}` con 50.000 de combustible | se pausa (la tarea sigue pendiente en 3 sondeos); el anfitrión nunca queda bloqueado y decide si da más |
| snapshot del realm | 142.959 bytes, sha256 en [receipt.json](receipt.json) |

## Correrla
1. Cloná jillclimb en `0ebfe1cd020ea3e119eb54b6032e7ad606cece77` e instalá sus herramientas fijadas (`mise install --locked`).
2. Copiá `tests/suites/jaula/` de este repo a la misma ruta en jillclimb.
3. `bazel test //tests/suites/jaula:jaula`

En una máquina chica: `--jobs=1 --run_validations=false --host_jvm_args=-Xmx768m`. La primera compilación son ~12.900 acciones.

## Límites honestos
- jillclimb es experimental y sus autores lo comparten "tal cual".
- El hash del snapshot es la huella de esta corrida, no una firma.
- Todavía no está conectado a Hermes.

## Créditos
jillclimb © OpenAI, Apache-2.0. Esta prueba: Apache-2.0. L:// Instituto Luterano Latinoamericano · Yæl Méndez · #opensourceware
