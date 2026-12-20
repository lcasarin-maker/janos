---
id: "JANOS-R2-9-2CF1FE94367C"
kind: "debt"
title: "Linux GPU choice on a desktop with monitors on two GPUs, and on an Intel + NVIDIA laptop: covered by unit tests on fake `/sys/class/drm` folders, not…"
status: "blocked"
severity: "P3"
efecto: "real"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["apps/craft-anything/src/linux_gpu.rs", "tasks/blocked/JANOS-R2-9-2CF1FE94367C.md"]
roadmap_group: "R2.9"
roadmap_line: 2401
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:2401` (R2.9)

> Linux GPU choice on a desktop with monitors on two GPUs, and on an Intel + NVIDIA laptop: covered by unit tests on fake `/sys/class/drm` folders, not run on such a machine yet (#571)

## Triaje

Pruebas unitarias ya descritas; faltan dos topologías GPU reales.

## Criterio de cierre

Validar elección en escritorio dual GPU y portátil Intel/NVIDIA.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
