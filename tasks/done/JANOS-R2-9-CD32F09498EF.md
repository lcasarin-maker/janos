---
id: "JANOS-R2-9-CD32F09498EF"
kind: "debt"
title: "Check whether a private browser outlives an abrupt exit on Windows (its Job Object may not be killed when closed); add a watcher there if it does"
status: "done"
closed_at: "2026-12-24"
closure_type: "duplicate"
severity: "P2"
efecto: "real"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/tools/web_common.rs", "crates/platform/src/process.rs", "tasks/backlog/JANOS-R2-9-CD32F09498EF.md"]
roadmap_group: "R2.9"
roadmap_line: 2377
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:2377` (R2.9)

> Check whether a private browser outlives an abrupt exit on Windows (its Job Object may not be killed when closed); add a watcher there if it does

## Triaje

Necesita Windows para comprobar Job Object con salida abrupta.

## Criterio de cierre

Matar padre en fixture Windows y observar que proceso privado desaparece.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.

## Cierre

Cerrada como duplicada: upstream ya resolvió este punto del roadmap en `f8f7e277` (#3141): el vigilante del navegador privado corre también en Windows.
