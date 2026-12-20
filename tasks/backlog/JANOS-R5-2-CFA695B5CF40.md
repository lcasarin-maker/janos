---
id: "JANOS-R5-2-CFA695B5CF40"
kind: "debt"
title: "`i18n/awaiting.txt` is still one shared list that PRs append to, so two UI changes that each list strings awaiting translation still conflict there (#…"
status: "open"
severity: "P2"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ui-egui/src/i18n/**", "crates/ui-egui/src/i18n/awaiting.txt", "docs/localization.md", "tasks/backlog/JANOS-R5-2-CFA695B5CF40.md"]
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

Entradas independientes que eviten conflicto entre dos PRs; lector y guía coherentes.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
