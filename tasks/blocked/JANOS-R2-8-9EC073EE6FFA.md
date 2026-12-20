---
id: "JANOS-R2-8-9EC073EE6FFA"
kind: "debt"
title: "A remote builder's `craft-anything-cli` should know `CRAFT_ANYTHING_AGENT` (#1022), which no release up to 0.5.0 reads: there, a CLI the builder start…"
status: "blocked"
severity: "P1"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/blocked/JANOS-R2-8-9EC073EE6FFA.md"]
roadmap_group: "R2.8"
roadmap_line: 2056
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2056` (R2.8)

> A remote builder's `craft-anything-cli` should know `CRAFT_ANYTHING_AGENT` (#1022), which no release up to 0.5.0 reads: there, a CLI the builder starts calls tools as the person. Today that loosens nothing of the build's (the remote tool server has no project or inbox). Check it before a build once a release has it: version numbers can't tell (`main` says 0.4.0), so ask the CLI itself

## Triaje

Depende de release CLI remoto que lea CRAFT_ANYTHING_AGENT y capacidad de consultarlo por CLI; prueba real remoto posterior.

## Criterio de cierre

Depende de release CLI remoto que lea CRAFT_ANYTHING_AGENT y capacidad de consultarlo por CLI; prueba real remoto posterior.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
