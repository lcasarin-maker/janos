---
id: "JANOS-R2-9-ADE42800B1EE"
kind: "debt"
title: "Read an agent's raw stream over MCP. The record lives in `crates/ai` (L5), so it needs a way for that layer to register tools (R1.7) or a home in the…"
status: "blocked"
severity: "P3"
efecto: "codigo"
tipo_tarea: "arquitectura_critica"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/raw.rs", "crates/engine/src/lib.rs", "tasks/backlog/JANOS-R2-9-ADE42800B1EE.md"]
roadmap_group: "R2.9"
roadmap_line: 2809
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2809` (R2.9)

> Read an agent's raw stream over MCP. The record lives in `crates/ai` (L5), so it needs a way for that layer to register tools (R1.7) or a home in the engine. Part of #547.

## Triaje

Requiere elegir solución de registro de herramientas entre capas (R1.7) y acceso redactado.

## Criterio de cierre

MCP autorizado lee raw del agente correcto, rechaza stream ajeno y secretos.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
