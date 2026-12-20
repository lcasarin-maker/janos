---
id: "JANOS-R5-3-F6BF8B96531A"
kind: "debt"
title: "Both limits ship with a `docs/changes/` note"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "mecanico"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["docs/changes/**", "tasks/backlog/JANOS-R5-3-F6BF8B96531A.md"]
roadmap_group: "R5.3"
roadmap_line: 630
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:630` (R5.3)

> Both limits ship with a `docs/changes/` note

## Triaje

Nota de release solo cuando ambos límites estén terminados (520, 604, 610).

## Criterio de cierre

Nota docs/changes describe defaults, migración y alcance.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
