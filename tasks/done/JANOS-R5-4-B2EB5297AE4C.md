---
id: "JANOS-R5-4-B2EB5297AE4C"
kind: "debt"
title: "A chat sent while a llama.cpp router is still loading the model ended after 31 s with \"The answer stream ended early.\" and no next step (seen once liv…"
status: "done"
closed_at: "2026-12-20"
severity: "P2"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "lista"
depende_de: []
close_check: {"cmd":"set -o pipefail; output=$(cargo +stable test --offline -p craft-anything-ai openai::tests::early_stream_end_is_reported_with_remediation -- --exact 2>&1); rc=$?; printf '%s\n' \"$output\"; test $rc -eq 0 && printf '%s\n' \"$output\" | grep -Eq 'test result: ok[.] [1-9][0-9]* passed'","expect":"exit_zero"}
owns: ["crates/ai/src/openai.rs", "tasks/done/JANOS-R5-4-B2EB5297AE4C.md"]
roadmap_group: "R5.4"
roadmap_line: 839
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:839` (R5.4)

> A chat sent while a llama.cpp router is still loading the model ended after 31 s with "The answer stream ended early." and no next step (seen once live, 27B model); say the server may still be loading it and to try again in a minute — claimed: yashpatadiya1724-cmyk, branch bugfix/r5.4-stream-loading-remediation

## Triaje

El claim `yashpatadiya1724-cmyk` y la rama `bugfix/r5.4-stream-loading-remediation` corresponden al cambio integrado en `e85e6acf5c60b1f4a81495c2a78a0d0f13f642e9` (PR #1040). La prueba focal verifica la respuesta truncada y el consejo de reintento.

## Criterio de cierre

Reconciliar el candidato/merge del claim y ejecutar la prueba focal positiva; cerrar sólo si la prueba pasa y la reconciliación confirma el estado del claim.

## Evidencia de cierre

La prueba focal pasó en la suite agrupada de AI del candidato `f7acc444ae0b2c24f411b4b5428c9da6752f4647`. Se comprobó que el árbol de AI es idéntico en la base `6bd8da9e1c51d82a16fd49b5419147e172538268` y que el cambio del claim es antecesor de esa base. Véase [la conciliación y la evidencia literal](../evidence/JANOS-R5-4-B2EB5297AE4C/validation.md).
