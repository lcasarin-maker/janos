---
id: "JANOS-R3-11-2CDC06EDD79B"
kind: "debt"
title: "Godot format 4 and IL2CPP metadata 35 and 38 are header-only; read their tables once a real file can be checked"
status: "blocked"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/formats/src/godot_pck.rs", "crates/formats/src/il2cpp.rs", "tasks/blocked/JANOS-R3-11-2CDC06EDD79B.md"]
roadmap_group: "R3.11"
roadmap_line: 3051
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:3051` (R3.11)

> Godot format 4 and IL2CPP metadata 35 and 38 are header-only; read their tables once a real file can be checked

## Triaje

Texto exige archivo real de Godot 4 e IL2CPP metadata 35/38.

## Criterio de cierre

Fixtures reales autorizados muestran tablas dentro de límites y metadatos esperados.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
