---
id: "JANOS-R2-9-EB9C904AA804"
kind: "debt"
title: "The carry-over list is only in the feed after a ready website build: show it in the project's summary too, and offer to fetch a picture the person con…"
status: "blocked"
severity: "P3"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/kinds/carry_over.rs", "crates/ui-egui/src/project.rs", "tasks/backlog/JANOS-R2-9-EB9C904AA804.md"]
roadmap_group: "R2.9"
roadmap_line: 2693
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2693` (R2.9)

> The carry-over list is only in the feed after a ready website build: show it in the project's summary too, and offer to fetch a picture the person confirms they own

## Triaje

Resumen es local; descargar imagen exige autorización de propiedad y UX de confirmación.

## Criterio de cierre

Lista visible en resumen y fetch bloqueado hasta confirmación explícita de derechos.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
