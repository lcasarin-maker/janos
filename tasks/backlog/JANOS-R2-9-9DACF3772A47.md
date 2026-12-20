---
id: "JANOS-R2-9-9DACF3772A47"
kind: "debt"
title: "Show a command's output while it runs: Claude Code reports a tool's result only when it ends, so a long `cargo build` is one quiet line until then. Wa…"
status: "open"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/cli_agents/mod.rs", "crates/platform/src/process.rs", "tasks/backlog/JANOS-R2-9-9DACF3772A47.md"]
roadmap_group: "R2.9"
roadmap_line: 2352
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2352` (R2.9)

> Show a command's output while it runs: Claude Code reports a tool's result only when it ends, so a long `cargo build` is one quiet line until then. Watching the agent's child processes from outside could say what's running and for how long

## Triaje

Mejora independiente detectable mediante proceso sintético largo.

## Criterio de cierre

Un subprocess controlado muestra actividad durante ejecución y deja de mostrarla al terminar.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
