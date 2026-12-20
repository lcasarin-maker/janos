---
id: "JANOS-R2-7-8C4FEBFF1F74"
kind: "debt"
title: "Pair translated opened menu and pop-up states without assuming their labels are unchanged: `pair_states` currently requires the original label even wh…"
status: "done"
closed_at: "2026-12-20"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-ai translated_control_states_pair_only_with_stable_identity 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/kinds/website.rs", "crates/ai/src/rebuild/kinds/website_language.rs", "crates/ai/src/rebuild/tests.rs", "crates/engine/src/tools/website_tools.rs", "tasks/done/JANOS-R2-7-8C4FEBFF1F74.md"]
roadmap_group: "R2.7"
roadmap_line: 2006
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2006` (R2.7)

> Pair translated opened menu and pop-up states without assuming their labels are unchanged: `pair_states` currently requires the original label even when the page language was explicitly changed. Preserve evidence of which control opened; do not pair by guesswork.

## Triaje

Candidato local con criterio discriminante; rutas preliminares a reconciliar al despachar. Prueba de control traducido con identidad estable de origen, controles ambiguos quedan sin par; preservar emparejado existente. pair_states:741 usa kind+label normalizada. Comando propuesto para regresión nueva; requiere implementación y demostrar que efectivamente se ejecuta la prueba.

## Criterio de cierre

Prueba de control traducido con identidad estable de origen, controles ambiguos quedan sin par; preservar emparejado existente. pair_states:741 usa kind+label normalizada.

La prueba focal propuesta debe existir y fallar en la base antes de acreditar el candidato.

## Evidencia de cierre

AI comprueba identidad estable y homónimos sin foto. Engine comprueba correspondencia única compatible y, en Chromium local, estados reordenados y controles ausentes. El helper nuevo de Engine se verificó sólo en verde porque no existe en base. Live verde rc 0 (1 PASS, 7.26s). AI 985 PASS.

Véase [validación](../evidence/JANOS-R2-7-8C4FEBFF1F74/validation.md).
