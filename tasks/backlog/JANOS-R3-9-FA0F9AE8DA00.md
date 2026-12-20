---
id: "JANOS-R3-9-FA0F9AE8DA00"
kind: "debt"
title: "Game files: save pictures from IoStore containers (needs the Unreal 5 support above)"
status: "blocked"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/tools/game_archive_tools.rs", "crates/formats/src/unreal_iostore.rs", "tasks/backlog/JANOS-R3-9-FA0F9AE8DA00.md"]
roadmap_group: "R3.9"
roadmap_line: 2956
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2956` (R3.9)

> Game files: save pictures from IoStore containers (needs the Unreal 5 support above)

## Triaje

Dependencia explícita del soporte Unreal 5 de 2955.

## Criterio de cierre

Imagen IoStore conocida exportada con formato/píxeles esperados.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
