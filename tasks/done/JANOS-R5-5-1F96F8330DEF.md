---
id: "JANOS-R5-5-1F96F8330DEF"
kind: "debt"
title: "A setting a builder changes with `settings_set` (Deep mode only) stays in its own engine and file: the app's copy doesn't hear of it, and the app's ne…"
status: "done"
severity: "P1"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-engine settings_save_preserves_concurrent_external_change 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["crates/engine/src/settings.rs", "crates/engine/src/tools/**", "crates/ui-egui/src/lib.rs", "tasks/backlog/JANOS-R5-5-1F96F8330DEF.md"]
roadmap_group: "R5.5"
roadmap_line: 974
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:974` (R5.5)

> A setting a builder changes with `settings_set` (Deep mode only) stays in its own engine and file: the app's copy doesn't hear of it, and the app's next save can overwrite it

## Triaje

Settings::save_to y UI flush_settings son escritores distintos; riesgo de estado desactualizado.

## Criterio de cierre

Cambio de setting realizado en otro engine se conserva al guardar desde UI con lock/merge; regresión dos escritores.

La prueba focal propuesta debe existir y fallar en la base antes de acreditar el candidato.

## Cierre

- Commit `bfe83873`, revisión ciega `126247d1` (`APROBADA`).
