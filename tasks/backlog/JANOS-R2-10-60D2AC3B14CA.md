---
id: "JANOS-R2-10-60D2AC3B14CA"
kind: "debt"
title: "Frozen pins sharing their media where copying doesn't clone (ext4, NTFS), without a write through one pin reaching another; and a pin's size counting…"
status: "open"
severity: "P3"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/pins.rs", "tasks/backlog/JANOS-R2-10-60D2AC3B14CA.md"]
roadmap_group: "R2.10"
roadmap_line: 2836
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2836` (R2.10)

> Frozen pins sharing their media where copying doesn't clone (ext4, NTFS), without a write through one pin reaching another; and a pin's size counting what it shares that way

## Triaje

Aislamiento de medias compartidas y contabilización es local con fixtures sin reflink; NTFS queda como validación posterior.

## Criterio de cierre

Dos pins comparten respaldo sin permitir escrituras cruzadas; tamaño representa archivos compartidos.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
