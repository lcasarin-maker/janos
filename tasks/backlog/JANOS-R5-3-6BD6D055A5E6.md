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
close_check: {"cmd": "echo COULD_NOT_RUN: Falta el log histórico que identifica la ruta que produjo 41 intentos; las pruebas existentes no demuestran ese nexo.; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "crates/ai/src/rebuild/stall_tests.rs", "tasks/backlog/JANOS-R5-3-6BD6D055A5E6.md"]
roadmap_group: "R5.3"
roadmap_line: 454
triage: "unclear"
---

## Fuente

`docs/ROADMAP.md:454` (R5.3)

> Find what repeated #64's attempts and stop it: it logged 41, about 38 s apart, on 0.2.0, but `turn` allows 3 retries 30, 60 and 90 s apart, there too, so something else starts them

## Triaje

Falta el log histórico que identifica la ruta que produjo 41 intentos; las pruebas existentes no demuestran ese nexo.

## Criterio de cierre

No safe positive test command yet: present retry tests cover current policies but do not tie the 41 attempts at ~38 s to a current path. First recover/reconcile the historical trace and identify the repeating caller; then add a discriminating regression asserting the caller cannot produce attempt 4+ (and preserve positive behavior for the allowed retries).

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
