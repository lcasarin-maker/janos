---
id: "JANOS-R1-5-A9C78FDDDFD3"
kind: "debt"
title: "Live-check an https MCP plugin against a real server that redirects (to another path and to another host), and that the system proxy still carries htt…"
status: "blocked"
severity: "P2"
efecto: "real"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/blocked/JANOS-R1-5-A9C78FDDDFD3.md"]
roadmap_group: "R1.5"
roadmap_line: 1320
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:1320` (R1.5)

> Live-check an https MCP plugin against a real server that redirects (to another path and to another host), and that the system proxy still carries https plugin requests

## Triaje

Verificar servidor HTTPS real con redirecciones interhost y proxy real manteniendo la política de seguridad.

## Criterio de cierre

Verificar servidor HTTPS real con redirecciones interhost y proxy real manteniendo la política de seguridad.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
