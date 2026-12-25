---
id: "JANOS-R5-3-A15756ED43AD"
kind: "debt"
title: "The spending limit: `build_budget_usd` on the project (a manifest version step), a ToolSpec to read and set it (an agent may only lower it, as with th…"
status: "done"
closed_at: "2026-12-24"
closure_type: "duplicate"
severity: "P1"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-engine build_budget_agent_cannot_raise_limit 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["crates/ai/src/billing.rs", "crates/ai/src/rebuild/**", "crates/engine/src/tools/project_tools.rs", "crates/engine/src/workspace.rs", "crates/engine/src/clean_room.rs", "docs/schemas/craft.schema.json", "crates/ui-egui/src/demo.rs", "tasks/backlog/JANOS-R5-3-A15756ED43AD.md"]
roadmap_group: "R5.3"
roadmap_line: 520
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:520` (R5.3)

> The spending limit: `build_budget_usd` on the project (a manifest version step), a ToolSpec to read and set it (an agent may only lower it, as with the asset budget), and a check before each turn against what API keys were billed. At the limit, a card asks to raise it or stop; under Auto mode the build stops and says why. With a limit set, a turn whose price can't be known, or a key-billed turn that reported no use, stops and asks: it never counts as money left

## Triaje

No se encontró build_budget_usd en crates. Cambios de presupuesto afectan dinero y permisos.

## Criterio de cierre

Manifest versionado y herramienta read/set solo reducir para agente; detener/solicitar al alcanzar límite o desconocer coste.

La prueba focal propuesta debe existir y fallar en la base antes de acreditar el candidato.

## Cierre

Cerrada como duplicada: upstream ya resolvió este punto del roadmap en `99da126f` (#2869, #399): `build_budget_usd`, la herramienta `project_build_budget` (un agente sólo puede leer o bajar el límite) y la comprobación antes de cada turno. La implementación del fork salió en el merge `42b33947`, por lo que el filtro de `close_check` ya no encuentra su prueba.
