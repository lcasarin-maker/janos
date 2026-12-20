---
id: "JANOS-R2-9-6438DFD4EF0E"
kind: "debt"
title: "Sign in once with `web_site_sign_in` on a real site behind a login (and with the Ubuntu Snap Chromium, whose launcher couldn't start in the test shell…"
status: "blocked"
severity: "P2"
efecto: "real"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/tools/website_tools.rs", "tasks/backlog/JANOS-R2-9-6438DFD4EF0E.md"]
roadmap_group: "R2.9"
roadmap_line: 2678
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:2678` (R2.9)

> Sign in once with `web_site_sign_in` on a real site behind a login (and with the Ubuntu Snap Chromium, whose launcher couldn't start in the test shell) and rebuild it signed in

## Triaje

Login real y Ubuntu Snap Chromium requieren entorno, permiso y cuenta.

## Criterio de cierre

Login real consentido y rebuild autenticado con browser Snap.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
