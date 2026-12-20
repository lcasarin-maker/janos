---
id: "JANOS-R3-11-D66BB0B5D091"
kind: "debt"
title: "The walk's limits are chosen, not measured (4,000,000 entries at most, 256 path bytes an entry): time a walk at the ceiling on a real disk and measure…"
status: "blocked"
severity: "P3"
efecto: "real"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/blocked/JANOS-R3-11-D66BB0B5D091.md"]
roadmap_group: "R3.11"
roadmap_line: 3181
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:3181` (R3.11)

> The walk's limits are chosen, not measured (4,000,000 entries at most, 256 path bytes an entry): time a walk at the ceiling on a real disk and measure what it holds

## Triaje

Benchmark de 4 millones de entradas es pesado en disco y incompatible con respaldo activo.

## Criterio de cierre

Medición tiempo y memoria de walk en disco real al techo fuera de respaldo.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
