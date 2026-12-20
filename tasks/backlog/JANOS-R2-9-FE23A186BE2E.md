---
id: "JANOS-R2-9-FE23A186BE2E"
kind: "debt"
title: "A long job that keeps its own copy of a target isn't tied to the project it started in: the session guard covers one call at a time, so after another…"
status: "open"
severity: "P1"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "crates/engine/src/session.rs", "tasks/backlog/JANOS-R2-9-FE23A186BE2E.md"]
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

Trabajo iniciado en A y continuado tras abrir B conserva evidencia en A o termina con error sin escritura en B.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
