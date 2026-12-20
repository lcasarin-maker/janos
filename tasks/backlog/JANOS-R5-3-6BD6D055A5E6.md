---
id: "JANOS-R5-3-6BD6D055A5E6"
kind: "debt"
title: "Find what repeated #64's attempts and stop it: it logged 41, about 38 s apart, on 0.2.0, but `turn` allows 3 retries 30, 60 and 90 s apart, there too,…"
status: "open"
severity: "P1"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "crates/ai/src/rebuild/stall_tests.rs", "tasks/backlog/JANOS-R5-3-6BD6D055A5E6.md"]
roadmap_group: "R5.3"
roadmap_line: 454
triage: "unclear"
---

## Fuente

`docs/ROADMAP.md:454` (R5.3)

> Find what repeated #64's attempts and stop it: it logged 41, about 38 s apart, on 0.2.0, but `turn` allows 3 retries 30, 60 and 90 s apart, there too, so something else starts them

## Triaje

Hay pruebas de límites persistentes/reintentos en crates/ai/src/rebuild/stall_tests.rs; no identifican por sí solas los 41 intentos de 0.2.0.

## Criterio de cierre

Reconciliar log histórico y demostrar que camino que produjo 41 no puede repetir hoy.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
