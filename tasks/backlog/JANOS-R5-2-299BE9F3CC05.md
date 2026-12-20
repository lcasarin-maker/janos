---
id: "JANOS-R5-2-299BE9F3CC05"
kind: "debt"
title: "**decision** Replies don't reach people who file through the ticket relay (each such ticket says so), yet the bot asks them for details. About half th…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R5-2-299BE9F3CC05.md"]
roadmap_group: "R5.2"
roadmap_line: 261
triage: "decision"
bloqueada_por: "operador"
---

## Fuente

`docs/ROADMAP.md:261` (R5.2)

> **decision** Replies don't reach people who file through the ticket relay (each such ticket says so), yet the bot asks them for details. About half the open issues came that way. Get replies back to them, or stop asking

## Triaje

Relay no devuelve respuestas; decidir canal de respuestas o dejar de solicitar detalles.

## Criterio de cierre

Política de relay acordada y comportamiento alineado.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
