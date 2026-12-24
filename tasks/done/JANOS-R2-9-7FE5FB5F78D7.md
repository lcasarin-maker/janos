---
id: "JANOS-R2-9-7FE5FB5F78D7"
kind: "debt"
title: "Ask each project why the person is examining the software, starting from their first-run answer, and keep it unknown when they skip the question. Proj…"
status: "done"
severity: "P2"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-engine skipped_and_legacy_project_purpose_is_unknown 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "crates/engine/src/project.rs", "crates/engine/src/session.rs", "crates/ui-egui/src/approvals.rs", "crates/ui-egui/src/first_run.rs", "crates/ui-egui/src/project.rs", "crates/ui-egui/src/state.rs", "tasks/backlog/JANOS-R2-9-7FE5FB5F78D7.md"]
roadmap_group: "R2.9"
roadmap_line: 2161
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2161` (R2.9)

> Ask each project why the person is examining the software, starting from their first-run answer, and keep it unknown when they skip the question. Projects made before this read as unknown too: every production `Project::create` passes `Purpose::default()` ("It's mine, or I'm allowed to look"), and the first-run answer stays a UI preference (`Prefs`) that skipped setup leaves at that default. Show it on the approval card for publishing. It is the person's word, not proof

## Triaje

Candidato local con criterio discriminante; rutas preliminares a reconciliar al despachar. Proyecto nuevo toma respuesta inicial o Unknown; migración antigua mantiene Unknown sin asumir propiedad; tarjeta publish muestra propósito sin alterar autorización. Verificado uso Purpose::default en rutas de producción session.rs y rebuild/mod.rs. Comando propuesto para regresión nueva; requiere implementación y demostrar que efectivamente se ejecuta la prueba.

## Criterio de cierre

Proyecto nuevo toma respuesta inicial o Unknown; migración antigua mantiene Unknown sin asumir propiedad; tarjeta publish muestra propósito sin alterar autorización. Verificado uso Purpose::default en rutas de producción session.rs y rebuild/mod.rs.

La prueba focal propuesta debe existir y fallar en la base antes de acreditar el candidato.
