---
id: "JANOS-R2-9-DC1568AF9D9D"
kind: "debt"
title: "Offer the person's own running browser in the app and in `craft-anything-cli rebuild`: only `web_site_open` takes `cdp_endpoint`, so Make's study stil…"
status: "done"
closed_at: "2026-12-24"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-ai study_receives_selected_browser_endpoint -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok\\. [1-9][0-9]* passed\") && (out=$(cargo +stable test --offline -p craft-anything-cli cli_rebuild_uses_selected_browser_endpoint -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok\\. [1-9][0-9]* passed\") && (out=$(cargo +stable test --offline -p craft-anything-ui-egui ui_rebuild_uses_selected_browser_endpoint -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok\\. [1-9][0-9]* passed\")", "expect": "exit_zero"}
owns: ["apps/craft-anything-cli/src/rebuild_cmd.rs", "crates/ai/src/rebuild/study.rs", "crates/ai/src/rebuild/mod.rs", "crates/engine/src/tools/website_tools.rs", "crates/ui-egui/src/lib.rs", "crates/ui-egui/src/state.rs", "crates/ui-egui/src/make.rs", "crates/ui-egui/src/project.rs", "tasks/backlog/JANOS-R2-9-DC1568AF9D9D.md"]
roadmap_group: "R2.9"
roadmap_line: 2674
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2674` (R2.9)

> Offer the person's own running browser in the app and in `craft-anything-cli rebuild`: only `web_site_open` takes `cdp_endpoint`, so Make's study still uses a private browser

## Triaje

CDP de browser propio ya soportado en web_site_open; propagar por build app y CLI exige preservar consentimiento.

## Criterio de cierre

Ofrecer estudiar con navegador propio en aplicación y CLI y propagar cdp_endpoint hasta Study, conservando las guardas existentes.

## Prueba focal propuesta

En una prueba sin navegador real seleccionar un endpoint en la entrada y verificar que llega a la apertura de Study; cubrir entradas CLI y UI en sus módulos. Añadir casos separados para CLI y UI; cada uno debe ejecutar al menos una prueba.

Las pruebas indicadas en `close_check` aún deben implementarse. El comando falla si no se ejecuta al menos una prueba para cada filtro. Registra el rojo conductual en la base y el verde del candidato.

## Cierre

Integrada en `9eea0092`. El `close_check` literal terminó con código 0 (3 pruebas pasadas) sobre `ee580349`.
