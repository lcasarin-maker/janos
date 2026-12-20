---
id: "JANOS-R3-11-6B37FC0E12E9"
kind: "debt"
title: "Stand-in backend: a coding agent's builder starts its stand-ins through its own MCP server, so a build's check can't take them back to the start, and…"
status: "open"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/stand_in.rs", "crates/engine/src/tools/standin_tools.rs", "crates/platform/src/standin_server.rs", "tasks/backlog/JANOS-R3-11-6B37FC0E12E9.md"]
roadmap_group: "R3.11"
roadmap_line: 3036
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:3036` (R3.11)

> Stand-in backend: a coding agent's builder starts its stand-ins through its own MCP server, so a build's check can't take them back to the start, and the builder's trial requests during its turn still move what the check then reads

## Triaje

Reinicio de replay entre build y check puede reproducirse con servidores locales controlados.

## Criterio de cierre

Solicitudes del builder avanzan timeline y check inicia estado baseline sin alterar otro stand-in.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
