---
id: "JANOS-R2-9-28CE8242B8FC"
kind: "debt"
title: "Refresh a saved sign-in from a capture session when the site renews it, so it lasts longer than the first sign-in's cookies"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/tools/site_sign_in.rs", "crates/engine/src/tools/website_tools.rs", "tasks/backlog/JANOS-R2-9-28CE8242B8FC.md"]
roadmap_group: "R2.9"
roadmap_line: 2680
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2680` (R2.9)

> Refresh a saved sign-in from a capture session when the site renews it, so it lasts longer than the first sign-in's cookies

## Triaje

Persistencia de sesión decide lifecycle de cookies privadas; requiere validar flujo 2678 y revisión de privacidad.

## Criterio de cierre

Renovar cookies de origen exacto con fixture y confirmar exclusión de otros datos.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
