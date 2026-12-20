---
id: "JANOS-R3-11-0AD08AEDB632"
kind: "debt"
title: "List and show WebAssembly functions through the existing native function tools in Clean room, with honest coverage and no pseudo-C at first (#175, thi…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/tools/native_common.rs", "crates/engine/src/tools/native_function.rs", "crates/engine/src/tools/native_listing.rs", "tasks/blocked/JANOS-R3-11-0AD08AEDB632.md"]
roadmap_group: "R3.11"
roadmap_line: 3263
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:3263` (R3.11)

> List and show WebAssembly functions through the existing native function tools in Clean room, with honest coverage and no pseudo-C at first (#175, third PR); until then `image::mode_for` still maps WebAssembly to no mode.

## Triaje

Depende de CFG/call graph 3259 y exposición Clean room con cobertura honesta.

## Criterio de cierre

List/show nativo retorna funciones WASM y límites verificables sin pseudo-C.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
