---
id: "JANOS-R2-12-8BF08B294B7A"
kind: "debt"
title: "A Scenario provider (pictures), its dry run checked against Scenario's documented responses"
status: "blocked"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engines/src/assets/mod.rs", "tasks/backlog/JANOS-R2-12-8BF08B294B7A.md"]
roadmap_group: "R2.12"
roadmap_line: 2910
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2910` (R2.12)

> A Scenario provider (pictures), its dry run checked against Scenario's documented responses

## Triaje

Requiere consultar API oficial Scenario y contrato verificado externamente.

## Criterio de cierre

Dry run coincide con respuesta documentada y no realiza llamada pagada.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
