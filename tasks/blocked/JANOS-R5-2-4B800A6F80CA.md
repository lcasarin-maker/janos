---
id: "JANOS-R5-2-4B800A6F80CA"
kind: "debt"
title: "Report WARP's sampling cost upstream (egui-wgpu: leave the sampler out of the pipeline when it filters by hand; wgpu: why WARP samples slowly, the sam…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["vendor/egui-wgpu/CRAFT_ANYTHING.md", "tasks/blocked/JANOS-R5-2-4B800A6F80CA.md"]
roadmap_group: "R5.2"
roadmap_line: 373
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:373` (R5.2)

> Report WARP's sampling cost upstream (egui-wgpu: leave the sampler out of the pipeline when it filters by hand; wgpu: why WARP samples slowly, the sampler heap being the suspect). Drop `vendor/egui-wgpu` only once an upstream fix ships and the before/after WARP measurement in `vendor/egui-wgpu/CRAFT_ANYTHING.md` shows no regression

## Triaje

Necesita cambio upstream egui-wgpu/wgpu publicado y prueba WARP sin regresión.

## Criterio de cierre

Reportar con autorización; retirar vendor únicamente tras release y benchmark.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
