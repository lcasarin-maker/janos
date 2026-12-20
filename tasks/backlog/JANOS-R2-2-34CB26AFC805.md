---
id: "JANOS-R2-2-34CB26AFC805"
kind: "debt"
title: "A turn stopped before OpenCode's first event leaves no session id to delete: OpenCode names its session only in that event, so the session it may alre…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R2-2-34CB26AFC805.md"]
roadmap_group: "R2.2"
roadmap_line: 1514
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:1514` (R2.2)

> A turn stopped before OpenCode's first event leaves no session id to delete: OpenCode names its session only in that event, so the session it may already have made stays (#1115, review on #1176). Needs a session id known before the run (one we create and pass in), if OpenCode allows it

## Triaje

Demostrar que API OpenCode acepta id de sesión previo al primer evento antes de elegir remedio que permita limpiar sesión detenida.

## Criterio de cierre

Demostrar que API OpenCode acepta id de sesión previo al primer evento antes de elegir remedio que permita limpiar sesión detenida.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
