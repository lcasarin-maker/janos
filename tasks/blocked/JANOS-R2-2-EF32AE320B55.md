---
id: "JANOS-R2-2-EF32AE320B55"
kind: "debt"
title: "ZCode: run the real app on Windows (detection, a chat, a build); read a sample of `--json` events and parse them; take the message on stdin or from a…"
status: "blocked"
severity: "P3"
efecto: "real"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/blocked/JANOS-R2-2-EF32AE320B55.md"]
roadmap_group: "R2.2"
roadmap_line: 1827
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:1827` (R2.2)

> ZCode: run the real app on Windows (detection, a chat, a build); read a sample of `--json` events and parse them; take the message on stdin or from a file if ZCode adds a way (a build's brief is usually longer than its command line holds); pass a model once it has a `--model` flag or variable; hand it our tool server per run and resume with `--resume`, both once a run shows how; find where the app lives on macOS and Linux

## Triaje

Inspeccionar ZCode real Windows/macOS/Linux y eventos json, opciones de transporte, modelo, tool server y resume; no asumir flags.

## Criterio de cierre

Inspeccionar ZCode real Windows/macOS/Linux y eventos json, opciones de transporte, modelo, tool server y resume; no asumir flags.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
