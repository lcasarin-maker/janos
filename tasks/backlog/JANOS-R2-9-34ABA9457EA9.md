---
id: "JANOS-R2-9-34ABA9457EA9"
kind: "debt"
title: "Ask about one row inside a saved record (one function of a saved functions list, one string), not only the whole record (#57)"
status: "open"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/tools/evidence_groups.rs", "crates/ui-egui/src/evidence_ui.rs", "tasks/backlog/JANOS-R2-9-34ABA9457EA9.md"]
roadmap_group: "R2.9"
roadmap_line: 2816
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2816` (R2.9)

> Ask about one row inside a saved record (one function of a saved functions list, one string), not only the whole record (#57)

## Triaje

Seleccionar fila de registro es comportamiento local; necesita comprobar esquema de registros existente.

## Criterio de cierre

Una pregunta sobre función/string usa identificador persistente de fila en lugar de registro completo.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
