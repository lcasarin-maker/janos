---
id: "JANOS-R5-7-B3625C6ADBAC"
kind: "debt"
title: "`engines_install` builds Ghidra's native programs on macOS, so a Mac install works unaided"
status: "blocked"
severity: "P2"
efecto: "real"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/tools/**", "crates/engines/src/install.rs", "crates/engines/src/table.rs", "tasks/blocked/JANOS-R5-7-B3625C6ADBAC.md"]
roadmap_group: "R5.7"
roadmap_line: 1192
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:1192` (R5.7)

> `engines_install` builds Ghidra's native programs on macOS, so a Mac install works unaided

## Triaje

Implementación local posible, pero evidencia funcional exige Mac con native build y no depender de herramientas manuales.

## Criterio de cierre

engines_install construye programas nativos Ghidra en Mac limpio y verifica instalación.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
