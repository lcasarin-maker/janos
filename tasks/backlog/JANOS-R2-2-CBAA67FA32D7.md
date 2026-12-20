---
id: "JANOS-R2-2-CBAA67FA32D7"
kind: "debt"
title: "**decision** One approval behaviour across agents, and whether we want an auto-approve mode apart from Clean room and Deep (Auto mode only governs wha…"
status: "blocked"
severity: "P1"
efecto: "codigo"
tipo_tarea: "arquitectura_critica"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R2-2-CBAA67FA32D7.md"]
roadmap_group: "R2.2"
roadmap_line: 1694
triage: "decision"
bloqueada_por: "operador"
---

## Fuente

`docs/ROADMAP.md:1694` (R2.2)

> **decision** One approval behaviour across agents, and whether we want an auto-approve mode apart from Clean room and Deep (Auto mode only governs what's asked through us). Today it differs by agent: Claude Code asks our approval tool; OpenCode's builder runs with `--auto`; Hermes's `-z` turns its approvals off on every run, chats included. Clean room's approval rule doesn't reach an agent that never asks us

## Triaje

Decidir comportamiento de aprobaciones común y modo auto-approve antes de implementar.

## Criterio de cierre

Decidir comportamiento de aprobaciones común y modo auto-approve antes de implementar.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
