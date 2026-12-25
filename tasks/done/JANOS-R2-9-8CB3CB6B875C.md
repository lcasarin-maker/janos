---
id: "JANOS-R2-9-8CB3CB6B875C"
kind: "debt"
title: "macOS: Edit → Paste picked with the mouse pastes text only; a copied picture still pastes into the prompt box with Cmd+V"
status: "done"
closed_at: "2026-12-24"
closure_type: "duplicate"
severity: "P3"
efecto: "real"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ui-egui/src/chat.rs", "tasks/backlog/JANOS-R2-9-8CB3CB6B875C.md"]
roadmap_group: "R2.9"
roadmap_line: 2489
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:2489` (R2.9)

> macOS: Edit → Paste picked with the mouse pastes text only; a copied picture still pastes into the prompt box with Cmd+V

## Triaje

Diferencia Edit/Paste vs Cmd+V debe reproducirse en macOS.

## Criterio de cierre

En Mac pegar imagen por menú y atajo produce misma imagen en prompt.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.

## Cierre

Cerrada como duplicada: upstream ya resolvió este punto del roadmap en `a19c1194` (#3169): pegar una imagen copiada vuelve a funcionar, también desde el menú Edit en macOS.
