---
id: "JANOS-R2-2-E54C4D4DABFF"
kind: "debt"
title: "Kimi Code CLI: run a live deep build with a signed-in `kimi` and check that our server's tools reach the session, which edits and commands send `sessi…"
status: "blocked"
severity: "P3"
efecto: "real"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R2-2-E54C4D4DABFF.md"]
roadmap_group: "R2.2"
roadmap_line: 1418
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:1418` (R2.2)

> Kimi Code CLI: run a live deep build with a signed-in `kimi` and check that our server's tools reach the session, which edits and commands send `session/request_permission`, the model list `session/new` returns, and a saved session continuing with `session/load`.

## Triaje

Sesión autenticada Kimi real; acreditar tool server, solicitudes de permiso, modelos y session/load.

## Criterio de cierre

Sesión autenticada Kimi real; acreditar tool server, solicitudes de permiso, modelos y session/load.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
