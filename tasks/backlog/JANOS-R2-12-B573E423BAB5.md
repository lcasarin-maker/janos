---
id: "JANOS-R2-12-B573E423BAB5"
kind: "debt"
title: "Speech, sound-effect and music tools, each result saved with its receipt before the file is published, and never over a file that's already there"
status: "open"
severity: "P3"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/lib.rs", "crates/engines/src/assets/mod.rs", "tasks/backlog/JANOS-R2-12-B573E423BAB5.md"]
roadmap_group: "R2.12"
roadmap_line: 2908
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2908` (R2.12)

> Speech, sound-effect and music tools, each result saved with its receipt before the file is published, and never over a file that's already there

## Triaje

Es nuevo conjunto de herramientas con receipt y publicación segura; independiente del live con mock.

## Criterio de cierre

Fixture speech/sound/music conserva receipt antes de publicar e impide sobreescritura.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
