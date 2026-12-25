---
id: "JANOS-R5-2-FE0C2DA2E3FC"
kind: "debt"
title: "**decision** First-time contributors' CI: GitHub holds their runs for approval, so their PRs show no `gate` run (#490 and #413 were among them). Appro…"
status: "done"
closed_at: "2026-12-24"
closure_type: "duplicate"
severity: "P2"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R5-2-FE0C2DA2E3FC.md"]
roadmap_group: "R5.2"
roadmap_line: 251
triage: "decision"
bloqueada_por: "operador"
---

## Fuente

`docs/ROADMAP.md:251` (R5.2)

> **decision** First-time contributors' CI: GitHub holds their runs for approval, so their PRs show no `gate` run (#490 and #413 were among them). Approve each push, or change the repository's approval setting

## Triaje

Aprobar cada primera contribución o cambiar política CI del repo.

## Criterio de cierre

Decisión humana registrada y gate resultante configurado.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.

## Cierre

Cerrada como duplicada: upstream ya resolvió este punto del roadmap en `e28f2c1e` (#2878): se decidió mantener la aprobación de CI para quien contribuye por primera vez.
