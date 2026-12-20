---
id: "JANOS-R5-3-D1E8B4DD208C"
kind: "debt"
title: "Hold the limit in each backend: the built-in API loop reserves each request's worst case (estimated input plus `max_tokens`, compaction and retries in…"
status: "blocked"
severity: "P1"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/agent.rs", "crates/ai/src/billing.rs", "crates/ai/src/cli_agents/**", "crates/ai/src/openai.rs", "tasks/backlog/JANOS-R5-3-D1E8B4DD208C.md"]
roadmap_group: "R5.3"
roadmap_line: 526
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:526` (R5.3)

> Hold the limit in each backend: the built-in API loop reserves each request's worst case (estimated input plus `max_tokens`, compaction and retries included) in a per-project ledger under a file lock (builds run in their own process, #1972), and settles it against the real cost. Claude Code on an API key gets the rest of the budget as `--max-budget-usd`. Other agents are checked between turns, and the app says one turn may go over

## Triaje

Depende del contrato de presupuesto línea 520; contabilidad concurrente, reserva y adaptadores requieren integración coordinada.

## Criterio de cierre

Ledger por proyecto bajo lock, reserva peor caso, liquidación real y Claude max-budget; documentar otros agentes.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
