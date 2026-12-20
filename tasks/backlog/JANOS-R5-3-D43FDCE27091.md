---
id: "JANOS-R5-3-D43FDCE27091"
kind: "debt"
title: "Check live that the stop fires on a real API-backend build and the message reads well. It fired on a local Ollama build (the same built-in loop) after…"
status: "blocked"
severity: "P1"
efecto: "real"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R5-3-D43FDCE27091.md"]
roadmap_group: "R5.3"
roadmap_line: 532
triage: "real"
atencion: "supervisada"
---

## Fuente

`docs/ROADMAP.md:532` (R5.3)

> Check live that the stop fires on a real API-backend build and the message reads well. It fired on a local Ollama build (the same built-in loop) after two turns that changed nothing in `app/` ("The build stopped after two builder turns changed no files in app/…"); an API-key build is still owed

## Triaje

Prueba viva de stop API requiere clave y gasto.

## Criterio de cierre

Acreditar stop real de API y mensaje, sin sobrepasar límite.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
