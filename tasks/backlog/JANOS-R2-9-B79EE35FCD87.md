---
id: "JANOS-R2-9-B79EE35FCD87"
kind: "debt"
title: "Coding agents in the raw stream: their tool results in full and their own compactions. Today it gets what their events carry (text, tool calls with in…"
status: "blocked"
severity: "P3"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/cli_agents/mod.rs", "crates/ai/src/raw.rs", "tasks/backlog/JANOS-R2-9-B79EE35FCD87.md"]
roadmap_group: "R2.9"
roadmap_line: 2801
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2801` (R2.9)

> Coding agents in the raw stream: their tool results in full and their own compactions. Today it gets what their events carry (text, tool calls with input, a result's one-line summary); only the built-in API loop sends full results and summaries. Part of #547.

## Triaje

Eventos de agentes pueden no exponer resultados/compactions completos; depende del protocolo por agente y redactación.

## Criterio de cierre

Fixtures por agente demuestran campos completos disponibles y no incluyen secretos.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
