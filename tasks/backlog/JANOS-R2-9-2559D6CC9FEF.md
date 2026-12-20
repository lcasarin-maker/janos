---
id: "JANOS-R2-9-2559D6CC9FEF"
kind: "debt"
title: "**decision** A program started from the CLI (`project_play`) keeps the shell's output pipe open, so the command doesn't return until it closes (#207).…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["apps/craft-anything-cli/src/main.rs", "crates/platform/src/process.rs", "tasks/backlog/JANOS-R2-9-2559D6CC9FEF.md"]
roadmap_group: "R2.9"
roadmap_line: 2338
triage: "decision"
bloqueada_por: "operador"
---

## Fuente

`docs/ROADMAP.md:2338` (R2.9)

> **decision** A program started from the CLI (`project_play`) keeps the shell's output pipe open, so the command doesn't return until it closes (#207). Every fix found needs `unsafe` or an unstable API: an exception to rule 9, or a limit we document. Meanwhile a reproducing test marked `#[ignore]` and a line in the CLI docs are welcome

## Triaje

La decisión sobre excepción unsafe o documentar límite está explícitamente reservada.

## Criterio de cierre

Decisión aprobada, regresión de salida CLI sin romper regla 9.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
