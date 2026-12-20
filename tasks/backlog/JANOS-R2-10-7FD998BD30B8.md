---
id: "JANOS-R2-10-7FD998BD30B8"
kind: "debt"
title: "Bring a running pin's window to the front on Windows and Linux too (they still show \"It's already open\"), and for a pin whose window belongs to a chil…"
status: "blocked"
severity: "P3"
efecto: "real"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/pins.rs", "crates/platform/src/window.rs", "crates/platform/src/window/x11.rs", "tasks/backlog/JANOS-R2-10-7FD998BD30B8.md"]
roadmap_group: "R2.10"
roadmap_line: 2866
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:2866` (R2.10)

> Bring a running pin's window to the front on Windows and Linux too (they still show "It's already open"), and for a pin whose window belongs to a child of the process it started

## Triaje

Para acreditar Windows y Linux requiere ventanas reales y procesos descendientes.

## Criterio de cierre

Ventana de pin directo o hijo toma foco en ambos OS sin afectar ventana ajena.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
