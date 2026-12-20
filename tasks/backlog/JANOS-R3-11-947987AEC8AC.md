---
id: "JANOS-R3-11-947987AEC8AC"
kind: "debt"
title: "Start a stand-in backend from a recording automatically when a build begins"
status: "blocked"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "crates/ai/src/rebuild/stand_in.rs", "tasks/backlog/JANOS-R3-11-947987AEC8AC.md"]
roadmap_group: "R3.11"
roadmap_line: 3046
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:3046` (R3.11)

> Start a stand-in backend from a recording automatically when a build begins

## Triaje

Arranque automático depende de política y reset de 3036; debe evitar exposición/externalización.

## Criterio de cierre

Build con grabación inicia stand-in por defecto, limpia al finalizar y baseline de check correcto.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
