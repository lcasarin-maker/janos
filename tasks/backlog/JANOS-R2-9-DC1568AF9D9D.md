---
id: "JANOS-R2-9-DC1568AF9D9D"
kind: "debt"
title: "Offer the person's own running browser in the app and in `craft-anything-cli rebuild`: only `web_site_open` takes `cdp_endpoint`, so Make's study stil…"
status: "open"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["apps/craft-anything-cli/src/main.rs", "crates/ai/src/rebuild/study.rs", "crates/engine/src/tools/website_tools.rs", "crates/ui-egui/src/project.rs", "tasks/backlog/JANOS-R2-9-DC1568AF9D9D.md"]
roadmap_group: "R2.9"
roadmap_line: 2674
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2674` (R2.9)

> Offer the person's own running browser in the app and in `craft-anything-cli rebuild`: only `web_site_open` takes `cdp_endpoint`, so Make's study still uses a private browser

## Triaje

CDP de browser propio ya soportado en web_site_open; propagar por build app y CLI exige preservar consentimiento.

## Criterio de cierre

Fixture CDP loopback recibe estudio por app y CLI; endpoint no autorizado se rechaza.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
