---
id: "JANOS-R3-11-6B37FC0E12E9"
kind: "debt"
title: "Stand-in backend: a coding agent's builder starts its stand-ins through its own MCP server, so a build's check can't take them back to the start, and…"
status: "done"
closed_at: "2026-12-24"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-engine standin_check_restarts_only_app_standins -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok[.] [1-9][0-9]* passed\")", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/stand_in.rs", "crates/engine/src/tools/standin_tools.rs", "crates/platform/src/standin_server.rs", "tasks/backlog/JANOS-R3-11-6B37FC0E12E9.md"]
roadmap_group: "R3.11"
roadmap_line: 3036
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:3036` (R3.11)

> Stand-in backend: a coding agent's builder starts its stand-ins through its own MCP server, so a build's check can't take them back to the start, and the builder's trial requests during its turn still move what the check then reads

## Triaje

Reinicio de replay entre build y check puede reproducirse con servidores locales controlados.

## Criterio de cierre

Los requests de prueba del builder avanzan solo el timeline del stand-in arrancado por su MCP; al iniciar el check, cada stand-in iniciado por la app se reinicia al comienzo de la captura. Estado de otro stand-in/sesión permanece intacto; segundo request devuelve la respuesta inicial de nuevo.

## Prueba focal propuesta

El comando de `close_check` exige salida satisfactoria y al menos una prueba pasada; si el filtro aún no existe, el cierre falla en la línea base hasta implementar la prueba focal descrita por el criterio.

No se ejecutó Cargo en esta pasada.

## Cierre

Integrada en `6c77e091`. El `close_check` literal terminó con código 0 (1 prueba pasada) sobre `ee580349`.
