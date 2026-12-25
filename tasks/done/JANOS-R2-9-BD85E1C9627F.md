---
id: "JANOS-R2-9-BD85E1C9627F"
kind: "debt"
title: "A window wider than the GPU's own texture limit still can't be drawn (review of #1641): a size saved before a GPU change, or a very wide desktop on a…"
status: "done"
closed_at: "2026-12-24"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything window_pixels_respect_texture_limit -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok\\. [1-9][0-9]* passed\")", "expect": "exit_zero"}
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

Limitar las dimensiones físicas restauradas y redimensionadas al máximo de textura admitido por la GPU, considerando escala.

## Prueba focal propuesta

Con límite y escala sintéticos, restaurar y redimensionar por encima del máximo; verificar ambas dimensiones físicas dentro del límite.

Las pruebas indicadas en `close_check` aún deben implementarse. El comando falla si no se ejecuta al menos una prueba para cada filtro. Registra el rojo conductual en la base y el verde del candidato.

## Cierre

Integrada en `a669045a`. El `close_check` literal terminó con código 0 (1 prueba pasada) sobre `ee580349`.
