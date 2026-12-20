---
id: "JANOS-R3-9-A23AD586AC62"
kind: "debt"
title: "Unity: crunched textures decode through `texture2ddecoder`, whose crunch reader panics on damaged streams. As a stopgap `unity_texture` catches that w…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/formats/src/unity_texture.rs", "tasks/backlog/JANOS-R3-9-A23AD586AC62.md"]
roadmap_group: "R3.9"
roadmap_line: 2943
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2943` (R3.9)

> Unity: crunched textures decode through `texture2ddecoder`, whose crunch reader panics on damaged streams. As a stopgap `unity_texture` catches that where panics unwind; where they abort (the web viewer's `web-release` build) crunched textures are reported as not supported. A crunch reader that checks its input (in craft-libs) would remove the catch and that limitation

## Triaje

Solución requiere crunch reader seguro en repositorio externo craft-libs; fallback actual deliberado.

## Criterio de cierre

Streams dañados dejan error tipado sin panic en unwind y panic=abort, textura válida decodifica.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
