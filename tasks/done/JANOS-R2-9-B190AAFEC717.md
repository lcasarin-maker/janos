---
id: "JANOS-R2-9-B190AAFEC717"
kind: "debt"
title: "When the builder decides a question, show the question and its choice as an answered card in the feed (the run sees only the tool call today; the buil…"
status: "done"
closed_at: "2026-12-21"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-ai builder_decided_question_is_persisted_as_answered_card 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["apps/craft-anything-cli/src/rebuild_cmd.rs", "crates/ai/src/rebuild/activity.rs", "crates/ai/src/rebuild/feed.rs", "crates/ai/src/rebuild/mod.rs", "crates/engine/src/feed.rs", "crates/engine/src/tools/interaction_tools.rs", "crates/ui-egui/src/project.rs", "crates/ui-egui/src/i18n/awaiting-6c5048d7ad5514720696b004e4df40d96c5de64797514e52891005813e8dc8a9.txt", "docs/file-formats.md", "docs/ROADMAP.md", "tasks/done/JANOS-R2-9-B190AAFEC717.md", "tasks/evidence/JANOS-R2-9-B190AAFEC717/validation.md"]
roadmap_group: "R2.9"
roadmap_line: 2243
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2243` (R2.9)

> When the builder decides a question, show the question and its choice as an answered card in the feed (the run sees only the tool call today; the builder's words say what it chose)

## Triaje

Candidato local con criterio discriminante; rutas preliminares a reconciliar al despachar. Evento sintético de pregunta decidida por builder produce tarjeta respondida con texto y elección, una sola vez al recargar feed. Comando propuesto para regresión nueva; requiere implementación y demostrar que efectivamente se ejecuta la prueba.

## Criterio de cierre

Evento sintético de pregunta decidida por builder produce tarjeta respondida con texto y elección, una sola vez al recargar feed.

La prueba focal propuesta debe existir y fallar en la base antes de acreditar el candidato.

## Resultado

El flujo Decide correlaciona la pregunta previamente delegada con la decisión autorreportada del builder. La tarjeta conserva pregunta y elección una sola vez al guardar, recargar o reintentar, y vuelve a comprobar la durabilidad tras un error de sincronización. Rechaza identificadores ajenos, preguntas alteradas, elecciones contradictorias y el modo Ask. La decisión del builder no concede permisos ni equivale a aprobación humana.

Evidencia técnica y estado de controles de integración en [validation.md](../evidence/JANOS-R2-9-B190AAFEC717/validation.md).
