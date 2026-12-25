---
id: "JANOS-R2-10-1C2EFACB5ABE"
kind: "debt"
title: "A pin started before the app restarted shows as running (keep its process id and start time in the pin, and check both), and can be stopped"
status: "done"
closed_at: "2026-12-24"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-engine a_pin_recovers_process_only_when_pid_and_start_time_match -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok[.] [1-9][0-9]* passed\")", "expect": "exit_zero"}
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

Al iniciar un pin de programa se guarda PID y hora de inicio del proceso; al reabrir la app solo lo marca running si coinciden ambos. project_pin_stop detiene ese proceso verificado y nunca un proceso ajeno con PID reutilizado; registros antiguos sin identidad se reportan como estado desconocido/no running.

## Prueba focal propuesta

El comando de `close_check` exige salida satisfactoria y al menos una prueba pasada; si el filtro aún no existe, el cierre falla en la línea base hasta implementar la prueba focal descrita por el criterio.

No se ejecutó Cargo en esta pasada.

## Cierre

Integrada en `58b02f21`. El `close_check` literal terminó con código 0 (1 prueba pasada) sobre `ee580349`.
