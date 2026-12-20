---
id: "JANOS-R2-9-BD85E1C9627F"
kind: "debt"
title: "A window wider than the GPU's own texture limit still can't be drawn (review of #1641): a size saved before a GPU change, or a very wide desktop on a…"
status: "open"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["apps/craft-anything/src/main.rs", "crates/ui-egui/src/lib.rs", "tasks/backlog/JANOS-R2-9-BD85E1C9627F.md"]
roadmap_group: "R2.9"
roadmap_line: 2408
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2408` (R2.9)

> A window wider than the GPU's own texture limit still can't be drawn (review of #1641): a size saved before a GPU change, or a very wide desktop on a GPU that stops at 8192 px. Keep the window's size in pixels, a restored one and a resized one too, within the limit of the GPU it is drawn with

## Triaje

main.rs eleva límite wgpu pero falta comprobar tamaños restaurados/redimensionados respecto al adaptador.

## Criterio de cierre

Fixture límite de textura, restauración y resize sobredimensionados quedan limitados a píxeles admitidos.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
