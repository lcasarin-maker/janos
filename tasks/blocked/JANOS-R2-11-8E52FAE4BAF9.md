---
id: "JANOS-R2-11-8E52FAE4BAF9"
kind: "debt"
title: "Resume: the rebuild worker drives the goal's turns, each check round checks the earlier milestones again, and a fresh baseline can't skip a milestone…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "arquitectura_critica"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "crates/ai/src/rebuild/project.rs", "tasks/blocked/JANOS-R2-11-8E52FAE4BAF9.md"]
roadmap_group: "R2.11"
roadmap_line: 2885
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2885` (R2.11)

> Resume: the rebuild worker drives the goal's turns, each check round checks the earlier milestones again, and a fresh baseline can't skip a milestone not yet tried. It holds the project's one build lock (R2.9) for the whole run and lets go only after the builder's last transcript write (the P1 in #416's review)

## Triaje

Depende del modelo goal 2881; integración de lock y milestones de largo alcance.

## Criterio de cierre

No salta milestone, revalida previos y lock único dura hasta última escritura.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
