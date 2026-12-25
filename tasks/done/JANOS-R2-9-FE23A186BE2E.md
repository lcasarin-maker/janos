---
id: "JANOS-R2-9-FE23A186BE2E"
kind: "debt"
title: "A long job that keeps its own copy of a target isn't tied to the project it started in: the session guard covers one call at a time, so after another…"
status: "done"
closed_at: "2026-12-24"
severity: "P1"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-ai running_job_does_not_write_evidence_to_new_project -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok\\. [1-9][0-9]* passed\")", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "crates/ai/src/lib.rs", "crates/engine/src/session.rs", "crates/engine/src/lib.rs", "crates/ai/src/rebuild/tests.rs", "tasks/backlog/JANOS-R2-9-FE23A186BE2E.md"]
roadmap_group: "R2.9"
roadmap_line: 2299
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2299` (R2.9)

> A long job that keeps its own copy of a target isn't tied to the project it started in: the session guard covers one call at a time, so after another project opens its later calls record evidence in the new project. Bind the job's calls to its starting project, or stop it when the project changes

## Triaje

La apertura cambia ledger y targets; fijar una identidad de proyecto por trabajo es verificable localmente.

## Criterio de cierre

Una tarea iniciada en A nunca escribe su evidencia en B después de cambiar de proyecto: vincularla a A o detenerla al cambiar.

## Prueba focal propuesta

Pausar trabajo de A, cambiar a B y reanudar; verificar ausencia de escritura en B y resultado coherente con la alternativa elegida.

Las pruebas indicadas en `close_check` aún deben implementarse. El comando falla si no se ejecuta al menos una prueba para cada filtro. Registra el rojo conductual en la base y el verde del candidato.

## Cierre

Integrada en `258cee1c`. El `close_check` literal terminó con código 0 (2 pruebas pasadas) sobre `ee580349`.
