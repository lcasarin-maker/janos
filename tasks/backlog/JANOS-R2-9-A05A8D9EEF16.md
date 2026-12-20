---
id: "JANOS-R2-9-A05A8D9EEF16"
kind: "debt"
title: "Check #1639 live on a Mac with a display wider than 8192 px (built and checked by CI only)"
status: "blocked"
severity: "P3"
efecto: "real"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["apps/craft-anything/src/main.rs", "tasks/backlog/JANOS-R2-9-A05A8D9EEF16.md"]
roadmap_group: "R2.9"
roadmap_line: 2407
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:2407` (R2.9)

> Check #1639 live on a Mac with a display wider than 8192 px (built and checked by CI only)

## Triaje

CI no acredita la pantalla Mac >8192 px.

## Criterio de cierre

Abrir app en Mac con pantalla >8192 px, sin fallo de render.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
