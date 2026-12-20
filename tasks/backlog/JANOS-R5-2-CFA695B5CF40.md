---
id: "JANOS-R5-2-CFA695B5CF40"
kind: "debt"
title: "`i18n/awaiting.txt` is still one shared list that PRs append to, so two UI changes that each list strings awaiting translation still conflict there (#…"
status: "open"
severity: "P2"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-ui-egui concurrent_awaiting_entries_are_preserved -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok\\. [1-9][0-9]* passed\")", "expect": "exit_zero"}
owns: ["crates/ui-egui/src/i18n/awaiting.txt", "crates/ui-egui/src/i18n", "crates/ui-egui/tests/catalog_join.rs", "docs/localization.md", "tasks/backlog/JANOS-R5-2-CFA695B5CF40.md"]
roadmap_group: "R5.2"
roadmap_line: 434
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:434` (R5.2)

> `i18n/awaiting.txt` is still one shared list that PRs append to, so two UI changes that each list strings awaiting translation still conflict there (#1465)

## Triaje

awaiting.txt sigue como lista compartida, docs/localization.md enseña a añadir nuevas cadenas allí.

## Criterio de cierre

Evitar conflictos de edición simultánea de la lista de cadenas pendientes y documentar la vía de unión sin perder cadenas.

## Prueba focal propuesta

Dos aportaciones independientes con entradas distintas sobreviven a la unión; entradas repetidas no se pierden ni se multiplican.

Las pruebas indicadas en `close_check` aún deben implementarse. El comando falla si no se ejecuta al menos una prueba para cada filtro. Registra el rojo conductual en la base y el verde del candidato.
