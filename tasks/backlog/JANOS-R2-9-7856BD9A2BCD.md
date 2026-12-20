---
id: "JANOS-R2-9-7856BD9A2BCD"
kind: "debt"
title: "A move is recorded only when the turn that made it finishes: a turn cut off (a stop, a crash) and then retried with no message keeps the old stack, so…"
status: "open"
severity: "P2"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "crates/ai/src/rebuild/stacks.rs", "crates/ai/src/rebuild/tests.rs", "tasks/backlog/JANOS-R2-9-7856BD9A2BCD.md"]
roadmap_group: "R2.9"
roadmap_line: 2711
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2711` (R2.9)

> A move is recorded only when the turn that made it finishes: a turn cut off (a stop, a crash) and then retried with no message keeps the old stack, so the check can still use the old language's manifest (review of #2099). Keep the requested stack until a turn ends, or read it from the files the build left

## Triaje

Reintento sin mensaje tras cambio de stack y turno interrumpido es simulable.

## Criterio de cierre

Fixture cambio de stack, interrupción y retry conserva stack solicitado o deducido de archivos.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
