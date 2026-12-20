---
id: "JANOS-R5-2-DDE2A4CA4A87"
kind: "debt"
title: "`capture::console_tests::reads_what_the_program_drew_and_stops_at_the_deadline` failed once with the whole platform suite running and passes alone (pa…"
status: "blocked"
severity: "P2"
efecto: "real"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/platform/src/**", "tasks/blocked/JANOS-R5-2-DDE2A4CA4A87.md"]
roadmap_group: "R5.2"
roadmap_line: 266
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:266` (R5.2)

> `capture::console_tests::reads_what_the_program_drew_and_stops_at_the_deadline` failed once with the whole platform suite running and passes alone (passed 3 whole-suite runs on Windows 11 on 2026-11-04). Find what it depends on

## Triaje

Fallo intermitente de consola en Windows no reproducido en tres suites posteriores.

## Criterio de cierre

Reproducir y aislar condición; demostrar no dependencia temporal.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
