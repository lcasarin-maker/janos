---
id: "JANOS-R5-5-0FA038EB40CE"
kind: "debt"
title: "**decision**: should an API-model build ask the person (a card, as coding-agent builds do through the project's inbox) before a tool that needs consen…"
status: "blocked"
severity: "P1"
efecto: "codigo"
tipo_tarea: "arquitectura_critica"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R5-5-0FA038EB40CE.md"]
roadmap_group: "R5.5"
roadmap_line: 1011
triage: "decision"
bloqueada_por: "operador"
---

## Fuente

`docs/ROADMAP.md:1011` (R5.5)

> **decision**: should an API-model build ask the person (a card, as coding-agent builds do through the project's inbox) before a tool that needs consent, or follow a setting, instead of refusing every one outside the Build tools (#1938)

## Triaje

Debe definirse aprobación para API-model fuera Build tools; afecta superficie de ejecución.

## Criterio de cierre

Elegir inbox o setting y documentar política antes de implementar.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
