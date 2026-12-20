---
id: "JANOS-R2-10-1C2EFACB5ABE"
kind: "debt"
title: "A pin started before the app restarted shows as running (keep its process id and start time in the pin, and check both), and can be stopped"
status: "open"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/pins.rs", "crates/engine/src/tools/pin_tools.rs", "tasks/backlog/JANOS-R2-10-1C2EFACB5ABE.md"]
roadmap_group: "R2.10"
roadmap_line: 2845
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2845` (R2.10)

> A pin started before the app restarted shows as running (keep its process id and start time in the pin, and check both), and can be stopped

## Triaje

Recuperación PID y tiempo de inicio es local con proceso controlado.

## Criterio de cierre

Pin reaparece tras reinicio, PID reutilizado no se confunde y stop solo mata proceso verificado.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
