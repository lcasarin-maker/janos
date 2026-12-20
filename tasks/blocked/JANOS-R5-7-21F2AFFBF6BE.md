---
id: "JANOS-R5-7-21F2AFFBF6BE"
kind: "debt"
title: "A live Windows build whose check stalls (Codex, a Godot project, as in the reports): the feed names the check it is in, the builder's own checks stop…"
status: "blocked"
severity: "P2"
efecto: "real"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/blocked/JANOS-R5-7-21F2AFFBF6BE.md"]
roadmap_group: "R5.7"
roadmap_line: 1058
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:1058` (R5.7)

> A live Windows build whose check stalls (Codex, a Godot project, as in the reports): the feed names the check it is in, the builder's own checks stop at their 30-minute limit, Pause acts between checks and stops a running build step, and a caught bug leaves "Needs you"

## Triaje

Necesita Windows, Codex, Godot y stall reproducido.

## Criterio de cierre

Feed identifica check, timeout 30 min, Pause y Needs you.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
