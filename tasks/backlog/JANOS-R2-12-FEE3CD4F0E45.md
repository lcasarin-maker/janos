---
id: "JANOS-R2-12-FEE3CD4F0E45"
kind: "debt"
title: "Limits for each asset type, in the unit the provider bills (dollars or credits), after R5.3's spending decision. `project_assets_budget` keeps working…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engines/src/assets/mod.rs", "tasks/backlog/JANOS-R2-12-FEE3CD4F0E45.md"]
roadmap_group: "R2.12"
roadmap_line: 2913
triage: "decision"
bloqueada_por: "operador"
---

## Fuente

`docs/ROADMAP.md:2913` (R2.12)

> Limits for each asset type, in the unit the provider bills (dollars or credits), after R5.3's spending decision. `project_assets_budget` keeps working: it maps onto the new limits, or is deprecated in a step of its own

## Triaje

Depende explícitamente de decisión R5.3 y estrategia de compatibilidad project_assets_budget.

## Criterio de cierre

Límites por unidad del proveedor y compatibilidad/deprecación aprobada.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
