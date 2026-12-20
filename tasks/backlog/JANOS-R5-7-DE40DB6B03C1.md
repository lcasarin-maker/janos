---
id: "JANOS-R5-7-DE40DB6B03C1"
kind: "debt"
title: "fal bills pictures \"by rounding up to the nearest megapixel\"; estimates use the exact size. Confirm on a real invoice whether a 1024×1024 picture bill…"
status: "blocked"
severity: "P1"
efecto: "real"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engines/src/assets/fal.rs", "tasks/backlog/JANOS-R5-7-DE40DB6B03C1.md"]
roadmap_group: "R5.7"
roadmap_line: 1114
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:1114` (R5.7)

> fal bills pictures "by rounding up to the nearest megapixel"; estimates use the exact size. Confirm on a real invoice whether a 1024×1024 picture bills as 1 or 2 megapixels, then round in the table (needs a key)

## Triaje

Redondeo de fal necesita invoice real; implementación depende de unidad confirmada.

## Criterio de cierre

Confirmar 1024x1024 1/2 MP y aplicar tabla con regresión.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
