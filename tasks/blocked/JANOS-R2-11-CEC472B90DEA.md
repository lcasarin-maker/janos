---
id: "JANOS-R2-11-CEC472B90DEA"
kind: "debt"
title: "Goal stops: a number of cycles, and cycles that make no progress (R5.3's stops). A time limit counts active time, not time waiting for the person's an…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "tasks/blocked/JANOS-R2-11-CEC472B90DEA.md"]
roadmap_group: "R2.11"
roadmap_line: 2891
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2891` (R2.11)

> Goal stops: a number of cycles, and cycles that make no progress (R5.3's stops). A time limit counts active time, not time waiting for the person's answer; a spending limit follows R5.3's decision

## Triaje

Depende de ejecución de goal 2885 y decisión R5.3 sobre gastos.

## Criterio de cierre

Stops por ciclos, falta de avance y tiempo activo excluyen espera, límite monetario sigue regla aprobada.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
