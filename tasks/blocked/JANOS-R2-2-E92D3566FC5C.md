---
id: "JANOS-R2-2-E92D3566FC5C"
kind: "debt"
title: "Check live that a Clean room chat with Claude Code can't read a file outside its folder, and that an ACP chat in Clean room still reaches our tools (i…"
status: "blocked"
severity: "P1"
efecto: "real"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/blocked/JANOS-R2-2-E92D3566FC5C.md"]
roadmap_group: "R2.2"
roadmap_line: 1708
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:1708` (R2.2)

> Check live that a Clean room chat with Claude Code can't read a file outside its folder, and that an ACP chat in Clean room still reaches our tools (its permission requests for them are allowed, only its own read/write/command/fetch are refused)

## Triaje

Comprobación real Clean room Claude Code/ACP en proyecto desechable y archivos señuelo fuera de él; requiere agente real y aislamiento.

## Criterio de cierre

Comprobación real Clean room Claude Code/ACP en proyecto desechable y archivos señuelo fuera de él; requiere agente real y aislamiento.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
