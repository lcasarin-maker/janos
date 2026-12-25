---
id: "JANOS-R5-3-ECB41E094C98"
kind: "debt"
title: "**Choosing the limits** (both limits, a default each changes for people already using the app): the first-run screens get a Limits step after \"Who bui…"
status: "done"
closed_at: "2026-12-24"
closure_type: "duplicate"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/settings.rs", "crates/ui-egui/src/first_run.rs", "crates/ui-egui/src/project.rs", "crates/ui-egui/src/settings_ui.rs", "tasks/backlog/JANOS-R5-3-ECB41E094C98.md"]
roadmap_group: "R5.3"
roadmap_line: 610
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:610` (R5.3)

> **Choosing the limits** (both limits, a default each changes for people already using the app): the first-run screens get a Limits step after "Who builds" (the spending limit only for an API-key builder), which sets the Settings defaults. A new project shows a card before its first build with the limits it will use, **Start** and **Change**, on every new project until "Use these for every new project" is ticked; Settings › Builds has the same choice ("Show the limits before a new project's first build"), so ticking it can be undone. Under Auto mode a feed line names them instead. An existing project gets a one-time card on its first build after the update: whatever pays for the builder, it says the command ceiling is now 2 hours and where to raise it; for an API-key builder it also offers the spending limit (**$10**, **Another amount**, **No limit**). Both limits show on the project page. English strings only

## Triaje

Depende de implementación de ambos límites 520 y 604 y coherencia de 526.

## Criterio de cierre

First run, tarjetas inicial/existente, Auto modo, preferencias y ambos límites visibles con migración.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.

## Cierre

Cerrada como duplicada: upstream ya resolvió este punto del roadmap en `80f7dadb` (#2883): paso Limits en las pantallas de primer arranque. Las tarjetas de proyectos nuevos y existentes llegaron antes, en `57d75849` (#2879).
