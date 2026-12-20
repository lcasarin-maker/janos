---
id: "JANOS-R2-4-70E00E98A4AE"
kind: "debt"
title: "Window capture tried live on macOS and on a Linux X11 desktop and XWayland, and a game behind a launcher. An opt-in macOS probe (`a_started_programs_w…"
status: "blocked"
severity: "P3"
efecto: "real"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R2-4-70E00E98A4AE.md"]
roadmap_group: "R2.4"
roadmap_line: 1890
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:1890` (R2.4)

> Window capture tried live on macOS and on a Linux X11 desktop and XWayland, and a game behind a launcher. An opt-in macOS probe (`a_started_programs_window_is_pictured`) exists; run with the screen locked, it found no window: say the screen is locked, as for Screen Recording

## Triaje

Pruebas macOS desbloqueado/bloqueado, Linux X11/XWayland y juego tras launcher; verificar captura y mensaje en cada caso.

## Criterio de cierre

Pruebas macOS desbloqueado/bloqueado, Linux X11/XWayland y juego tras launcher; verificar captura y mensaje en cada caso.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
