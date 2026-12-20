---
id: "JANOS-R5-4-B2EB5297AE4C"
kind: "debt"
title: "A chat sent while a llama.cpp router is still loading the model ended after 31 s with \"The answer stream ended early.\" and no next step (seen once liv…"
status: "open"
severity: "P2"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd":"set -o pipefail; output=$(cargo +stable test --offline -p craft-anything-ai openai::tests::early_stream_end_is_reported_with_remediation -- --exact 2>&1); rc=$?; printf '%s\n' \"$output\"; test $rc -eq 0 && printf '%s\n' \"$output\" | grep -Eq 'test result: ok[.] [1-9][0-9]* passed'","expect":"exit_zero"}
owns: ["crates/ai/src/openai.rs", "tasks/backlog/JANOS-R5-4-B2EB5297AE4C.md"]
roadmap_group: "R5.4"
roadmap_line: 839
triage: "unclear"
---

## Fuente

`docs/ROADMAP.md:839` (R5.4)

> A chat sent while a llama.cpp router is still loading the model ended after 31 s with "The answer stream ended early." and no next step (seen once live, 27B model); say the server may still be loading it and to try again in a minute — claimed: yashpatadiya1724-cmyk, branch bugfix/r5.4-stream-loading-remediation

## Triaje

La prueba local positiva cubre la respuesta truncada y el consejo de reintento. El claim `yashpatadiya1724-cmyk` y la rama `bugfix/r5.4-stream-loading-remediation` siguen pendientes de reconciliar antes de cerrar; no declarar integrado por el test local.

## Criterio de cierre

Reconciliar el candidato/merge del claim y ejecutar la prueba focal positiva; cerrar sólo si la prueba pasa y la reconciliación confirma el estado del claim.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
