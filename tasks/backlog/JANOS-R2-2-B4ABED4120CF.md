---
id: "JANOS-R2-2-B4ABED4120CF"
kind: "debt"
title: "An OpenCode builder isn't kept out of folders outside the project: OpenCode allows `external_directory` by default, and `--auto` approves what it woul…"
status: "blocked"
severity: "P1"
efecto: "codigo"
tipo_tarea: "arquitectura_critica"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R2-2-B4ABED4120CF.md"]
roadmap_group: "R2.2"
roadmap_line: 1729
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:1729` (R2.2)

> An OpenCode builder isn't kept out of folders outside the project: OpenCode allows `external_directory` by default, and `--auto` approves what it would ask. Seen on Linux with 2.2.6: a builder kept scratch work in `/tmp/opencode`, ran Windows tools there under Wine, and a Ghidra run given that folder as its script path followed Wine's `z:` drive (the whole file system) into another disk, while the run's processes reached 60 GB of memory and the system's out-of-memory killer ended other programs. OpenCode can deny `external_directory` (`*`) with exceptions after it (the last matching rule wins), such as the original's folder in Deep mode; its shell's directories are found only best effort. Part of the approval decision above

## Triaje

Depende de decisión 1694 y validación contra OpenCode real. Caso previo provocó OOM; no reproducir en máquina de respaldo.

## Criterio de cierre

Depende de decisión 1694 y validación contra OpenCode real. Caso previo provocó OOM; no reproducir en máquina de respaldo.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
