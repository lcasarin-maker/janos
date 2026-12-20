---
id: "JANOS-R2-9-189DBD1C0B51"
kind: "debt"
title: "Exercise a mode-switched API follow-up end to end: an other-mode transcript, a capture and a message must study again, not only the decision helper"
status: "open"
severity: "P2"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-ai api_followup_after_mode_switch_studies_capture -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok\\. [1-9][0-9]* passed\")", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/question.rs", "crates/ai/src/rebuild/mod.rs", "crates/ai/src/rebuild/tests.rs", "tasks/backlog/JANOS-R2-9-189DBD1C0B51.md"]
roadmap_group: "R2.9"
roadmap_line: 2316
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2316` (R2.9)

> Exercise a mode-switched API follow-up end to end: an other-mode transcript, a capture and a message must study again, not only the decision helper

## Triaje

Prueba funcional de regresión en API con fixture local.

## Criterio de cierre

En seguimiento API tras cambiar de modo, una transcripción del otro modo no impide estudiar la captura pese a existir mensaje.

## Prueba focal propuesta

Construir transcripción del otro modo, captura y mensaje; registrar extremo a extremo que Study vuelve a ejecutarse.

Las pruebas indicadas en `close_check` aún deben implementarse. El comando falla si no se ejecuta al menos una prueba para cada filtro. Registra el rojo conductual en la base y el verde del candidato.
