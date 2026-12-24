---
id: "JANOS-R2-9-7856BD9A2BCD"
kind: "debt"
title: "A move is recorded only when the turn that made it finishes: a turn cut off (a stop, a crash) and then retried with no message keeps the old stack, so…"
status: "done"
severity: "P2"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-ai retry_after_stopped_turn_keeps_requested_stack -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok\\. [1-9][0-9]* passed\")", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "crates/ai/src/rebuild/stacks.rs", "crates/ai/src/rebuild/tests.rs", "tasks/backlog/JANOS-R2-9-7856BD9A2BCD.md"]
roadmap_group: "R2.9"
roadmap_line: 2711
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2711` (R2.9)

> A move is recorded only when the turn that made it finishes: a turn cut off (a stop, a crash) and then retried with no message keeps the old stack, so the check can still use the old language's manifest (review of #2099). Keep the requested stack until a turn ends, or read it from the files the build left

## Triaje

Reintento sin mensaje tras cambio de stack y turno interrumpido es simulable.

## Criterio de cierre

Tras detenerse o fallar un turno, reintentar sin mensaje conserva el stack solicitado, o lo infiere de los archivos existentes.

## Prueba focal propuesta

Solicitar stack diferente, interrumpir o fallar el turno y reintentar sin mensaje; verificar stack y comandos del nuevo intento.

Las pruebas indicadas en `close_check` aún deben implementarse. El comando falla si no se ejecuta al menos una prueba para cada filtro. Registra el rojo conductual en la base y el verde del candidato.
