---
id: "JANOS-R2-9-B190AAFEC717"
kind: "debt"
title: "When the builder decides a question, show the question and its choice as an answered card in the feed (the run sees only the tool call today; the buil…"
status: "open"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-ai builder_decided_question_is_persisted_as_answered_card 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/feed.rs", "crates/ai/src/rebuild/tools.rs", "crates/engine/src/feed.rs", "crates/ui-egui/src/builders.rs", "tasks/backlog/JANOS-R2-9-B190AAFEC717.md"]
roadmap_group: "R2.9"
roadmap_line: 2242
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2242` (R2.9)

> When the builder decides a question, show the question and its choice as an answered card in the feed (the run sees only the tool call today; the builder's words say what it chose)

## Triaje

Candidato local con criterio discriminante; rutas preliminares a reconciliar al despachar. Evento sintético de pregunta decidida por builder produce tarjeta respondida con texto y elección, una sola vez al recargar feed. Comando propuesto para regresión nueva; requiere implementación y demostrar que efectivamente se ejecuta la prueba.

## Criterio de cierre

Evento sintético de pregunta decidida por builder produce tarjeta respondida con texto y elección, una sola vez al recargar feed.

La prueba focal propuesta debe existir y fallar en la base antes de acreditar el candidato.
