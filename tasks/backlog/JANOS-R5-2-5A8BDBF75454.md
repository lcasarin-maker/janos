---
id: "JANOS-R5-2-5A8BDBF75454"
kind: "debt"
title: "**decision** On the one Radeon measured (RX 6900 XT, driver 32.0.21045.16010, Windows 11 build 26300), AMD's idle driver thread costs a core on DX12 a…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R5-2-5A8BDBF75454.md"]
roadmap_group: "R5.2"
roadmap_line: 358
triage: "decision"
bloqueada_por: "operador"
---

## Fuente

`docs/ROADMAP.md:358` (R5.2)

> **decision** On the one Radeon measured (RX 6900 XT, driver 32.0.21045.16010, Windows 11 build 26300), AMD's idle driver thread costs a core on DX12 and Vulkan; other Radeons (integrated ones too), drivers and Windows builds haven't been checked. Say so in the troubleshooting docs (with `WGPU_BACKEND=gl` as the way out, which loads AMD's OpenGL driver), report it to AMD, or leave it

## Triaje

Solo una GPU Radeon medida; decidir documentación, notificar AMD o diferir.

## Criterio de cierre

Elegir acción y registrar límites de la medida.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
