---
id: "JANOS-R5-3-ECBE888C6B09"
kind: "debt"
title: "The Try again line is kept in memory only: after a restart the error card has no line, and the CLI and MCP see each turn's `TurnDone` but no run total"
status: "done"
severity: "P2"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-ai run_usage_survives_restart_and_exposes_total 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/**", "crates/engine/src/tools/**", "crates/mcp/src/**", "crates/ui-egui/src/project.rs", "crates/ui-egui/src/usage.rs", "tasks/backlog/JANOS-R5-3-ECBE888C6B09.md"]
roadmap_group: "R5.3"
roadmap_line: 512
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:512` (R5.3)

> The Try again line is kept in memory only: after a restart the error card has no line, and the CLI and MCP see each turn's `TurnDone` but no run total

## Triaje

UI calcula uso por run en usage.rs; smoke R5.3 prueba la línea, no evidencia de total persistente ni CLI/MCP.

## Criterio de cierre

Después de reiniciar restaurar uso del run, exponer total CLI/MCP con costo desconocido cuando corresponda.

La prueba focal propuesta debe existir y fallar en la base antes de acreditar el candidato.
