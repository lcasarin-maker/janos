---
id: "JANOS-R5-3-CEE6E205F3A8"
kind: "debt"
title: "Live-check #736 on Windows with gemini-cli: an empty app/ and a builder that claims `npm run build` stops after two turns (or 10 checks) with the \"no…"
status: "blocked"
severity: "P2"
efecto: "real"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/blocked/JANOS-R5-3-CEE6E205F3A8.md"]
roadmap_group: "R5.3"
roadmap_line: 549
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:549` (R5.3)

> Live-check #736 on Windows with gemini-cli: an empty app/ and a builder that claims `npm run build` stops after two turns (or 10 checks) with the "no files yet" note, and Try again doesn't restart it

## Triaje

Necesita Windows con Gemini CLI y construcción vacía.

## Criterio de cierre

Stop por dos turnos o diez checks y Try again no reinicia.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
