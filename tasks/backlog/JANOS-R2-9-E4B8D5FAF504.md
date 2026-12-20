---
id: "JANOS-R2-9-E4B8D5FAF504"
kind: "debt"
title: "A browser that serves only a `ws://` browser address and no `/json` list can't be used for a study yet: the tab is found through `/json/list`"
status: "open"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-engine own_browser_websocket_without_json_list -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok\\. [1-9][0-9]* passed\")", "expect": "exit_zero"}
owns: ["crates/engines/src/cdp.rs", "crates/engine/src/tools/web_common.rs", "crates/engine/src/tools/website_tools.rs", "crates/engine/src/tools/website_tools/own_browser_tests.rs", "tasks/backlog/JANOS-R2-9-E4B8D5FAF504.md"]
roadmap_group: "R2.9"
roadmap_line: 2676
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2676` (R2.9)

> A browser that serves only a `ws://` browser address and no `/json` list can't be used for a study yet: the tab is found through `/json/list`

## Triaje

web_common confirma selección /json/list; fallback CDP puede cubrirse por mock local.

## Criterio de cierre

Admitir endpoint de navegador que sólo expone WebSocket y no /json/list, obteniendo la pestaña mediante CDP y manteniendo restricciones loopback.

## Prueba focal propuesta

Servidor CDP local simulado sólo WebSocket responde creación de pestaña; comprobar apertura y rechazo de endpoint fuera de loopback.

Las pruebas indicadas en `close_check` aún deben implementarse. El comando falla si no se ejecuta al menos una prueba para cada filtro. Registra el rojo conductual en la base y el verde del candidato.
