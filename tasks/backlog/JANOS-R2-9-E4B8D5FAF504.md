---
id: "JANOS-R2-9-E4B8D5FAF504"
kind: "debt"
title: "A browser that serves only a `ws://` browser address and no `/json` list can't be used for a study yet: the tab is found through `/json/list`"
status: "open"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/tools/web_common.rs", "crates/engine/src/tools/website_tools/own_browser_tests.rs", "tasks/backlog/JANOS-R2-9-E4B8D5FAF504.md"]
roadmap_group: "R2.9"
roadmap_line: 2676
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2676` (R2.9)

> A browser that serves only a `ws://` browser address and no `/json` list can't be used for a study yet: the tab is found through `/json/list`

## Triaje

web_common confirma selección /json/list; fallback CDP puede cubrirse por mock local.

## Criterio de cierre

Fixture browser websocket sin HTTP lista detecta pestaña por CDP, conserva restricciones loopback.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
