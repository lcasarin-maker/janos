---
id: "JANOS-R2-9-9DACF3772A47"
kind: "debt"
title: "Show a command's output while it runs: Claude Code reports a tool's result only when it ends, so a long `cargo build` is one quiet line until then. Wa…"
status: "done"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-ai claude_tool_reports_activity_before_completion -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok\\. [1-9][0-9]* passed\")", "expect": "exit_zero"}
owns: ["crates/ai/src/cli_agents/mod.rs", "crates/ai/src/cli_agents/shared.rs", "crates/platform/src/process.rs", "tasks/backlog/JANOS-R2-9-9DACF3772A47.md"]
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

Mostrar la salida de un comando mientras aún se ejecuta; la supervisión de procesos hijos es una alternativa de instrumentación, no requisito adicional.

## Prueba focal propuesta

Un proceso sintético emite una línea y espera; comprobar que la salida aparece antes de terminar y que cesa la actividad al terminar.

Las pruebas indicadas en `close_check` aún deben implementarse. El comando falla si no se ejecuta al menos una prueba para cada filtro. Registra el rojo conductual en la base y el verde del candidato.
