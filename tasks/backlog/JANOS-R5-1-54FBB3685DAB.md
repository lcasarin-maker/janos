---
id: "JANOS-R5-1-54FBB3685DAB"
kind: "debt"
title: "After it ships, close what it fixes: #166, #346, #420, #478. #74, #104 and #222 give no detail, so they may have another cause: keep them open until t…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R5-1-54FBB3685DAB.md"]
roadmap_group: "R5.1"
roadmap_line: 117
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:117` (R5.1)

> After it ships, close what it fixes: #166, #346, #420, #478. #74, #104 and #222 give no detail, so they may have another cause: keep them open until their fixes are validated against the published release, following `docs/releasing.md`. Ask #201 whether `3861132` (#379) ended its early compression (a guess at the link)

## Triaje

Depende de la publicación de línea 110 y confirmación de reporteros.

## Criterio de cierre

Cerrar únicamente tickets acreditados en la release y consultar #201.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
