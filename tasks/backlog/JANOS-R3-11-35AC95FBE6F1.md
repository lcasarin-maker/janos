---
id: "JANOS-R3-11-35AC95FBE6F1"
kind: "debt"
title: "Stand-in backend: a write steps to the next recorded write of its kind whatever it sends (another id or text gets the recorded answer), one past them…"
status: "open"
severity: "P2"
efecto: "codigo"
tipo_tarea: "arquitectura_critica"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: Falta definir reglas separadas para seis semánticas del stand-in; no hay criterio único positivo.; exit 2", "expect": "exit_zero"}
owns: ["crates/analysis/src/standin.rs", "crates/platform/src/standin_server.rs", "tasks/backlog/JANOS-R3-11-35AC95FBE6F1.md"]
roadmap_group: "R3.11"
roadmap_line: 3029
triage: "unclear"
---

## Fuente

`docs/ROADMAP.md:3029` (R3.11)

> Stand-in backend: a write steps to the next recorded write of its kind whatever it sends (another id or text gets the recorded answer), one past them or with no recorded match is refused and changes nothing; reads follow only the recorded timeline, every write is kept and counts toward a route's answers, a write reaches only reads of related paths (a sign-in changing `/me` isn't seen), a running stand-in keeps one place for all clients, and a route keeps its first 16 answers, so the later states of a long recording are left out; a GraphQL operation named past the first 64 its document defines counts as a write (the reader keeps no more), and one whose recorded name was hidden is refused

## Triaje

Falta definir reglas separadas para seis semánticas del stand-in; no hay criterio único positivo.

## Criterio de cierre

Split and specify independent matching, timeline, related-path propagation, multi-client isolation, response retention limit, and GraphQL operation semantics. Add positive fixtures for each chosen rule before integration.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
