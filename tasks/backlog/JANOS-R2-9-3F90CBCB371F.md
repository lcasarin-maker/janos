---
id: "JANOS-R2-9-3F90CBCB371F"
kind: "debt"
title: "While \"commands\" are allowed (Auto mode's default), a builder can run any program. Commands that name `craft.json`, the inbox or the approvals tool co…"
status: "blocked"
severity: "P1"
efecto: "codigo"
tipo_tarea: "arquitectura_critica"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R2-9-3F90CBCB371F.md"]
roadmap_group: "R2.9"
roadmap_line: 2169
triage: "decision"
bloqueada_por: "operador"
---

## Fuente

`docs/ROADMAP.md:2169` (R2.9)

> While "commands" are allowed (Auto mode's default), a builder can run any program. Commands that name `craft.json`, the inbox or the approvals tool count as system changes, and our CLI started inside an agent calls tools as an agent, but a script that builds the path, or unsets `CRAFT_ANYTHING_AGENT`, isn't caught. Keep the person's choices where a builder's shell can't write them, or say plainly that "commands: allow" trusts the builder

## Triaje

Elegir almacenamiento fuera del alcance shell o documentación explícita de confianza; aclaración puede entrar en decisión de aprobaciones 1694.

## Criterio de cierre

Elegir almacenamiento fuera del alcance shell o documentación explícita de confianza; aclaración puede entrar en decisión de aprobaciones 1694.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
