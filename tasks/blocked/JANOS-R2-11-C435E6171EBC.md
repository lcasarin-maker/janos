---
id: "JANOS-R2-11-C435E6171EBC"
kind: "debt"
title: "A request after a goal is complete marks it paused, so it's checked again before it counts as done"
status: "blocked"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "crates/engine/src/project.rs", "tasks/blocked/JANOS-R2-11-C435E6171EBC.md"]
roadmap_group: "R2.11"
roadmap_line: 2889
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2889` (R2.11)

> A request after a goal is complete marks it paused, so it's checked again before it counts as done

## Triaje

Depende del modelo y ejecución de goal 2881/2885.

## Criterio de cierre

Petición posterior a goal completo pausa estado y obliga recheck.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
