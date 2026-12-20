---
id: "JANOS-R2-9-B6CD97A3551F"
kind: "debt"
title: "The engine's messages about settings (why config.toml wasn't loaded, why a save was refused) are English in every UI language: give them typed parts t…"
status: "blocked"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/blocked/JANOS-R2-9-B6CD97A3551F.md"]
roadmap_group: "R2.9"
roadmap_line: 2617
triage: "claimed"
---

## Fuente

`docs/ROADMAP.md:2617` (R2.9)

> The engine's messages about settings (why config.toml wasn't loaded, why a save was refused) are English in every UI language: give them typed parts the UI can translate — claimed: hichang4u, branch bugfix/r2.9-settings-save-toast

## Triaje

Claim hichang4u bugfix/r2.9-settings-save-toast.

## Criterio de cierre

Integración por titular y test de mensajes tipados traducibles.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
