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
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/openai.rs", "tasks/backlog/JANOS-R5-4-B2EB5297AE4C.md"]
roadmap_group: "R5.4"
roadmap_line: 839
triage: "unclear"
---

## Fuente

`docs/ROADMAP.md:839` (R5.4)

> A chat sent while a llama.cpp router is still loading the model ended after 31 s with "The answer stream ended early." and no next step (seen once live, 27B model); say the server may still be loading it and to try again in a minute — claimed: yashpatadiya1724-cmyk, branch bugfix/r5.4-stream-loading-remediation

## Triaje

Claim yashpatadiya1724-cmyk; openai.rs:684 emite explicación y reintento, test en 1493. Reconciliar claim.

## Criterio de cierre

Verificar candidato/merge del claim y regresión de respuesta truncada.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
