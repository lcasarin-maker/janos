---
id: "JANOS-R2-9-DF62843EDAEE"
kind: "debt"
title: "A saved Claude `--resume`/`--continue` in the backend's extra arguments is refused in a Clean room build or question when it would reuse the project's…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/blocked/JANOS-R2-9-DF62843EDAEE.md"]
roadmap_group: "R2.9"
roadmap_line: 2322
triage: "claimed"
---

## Fuente

`docs/ROADMAP.md:2322` (R2.9)

> A saved Claude `--resume`/`--continue` in the backend's extra arguments is refused in a Clean room build or question when it would reuse the project's Deep session, leaving unrelated arguments alone; unit and scripted CLI tests cover the build and question paths (Clean room refuses, Deep allows), but no live signed-in Claude run is done, so this stays open — claimed: AlexJoaquimPereira, branch bugfix/r2.9-saved-resume

## Triaje

Claim explícito AlexJoaquimPereira, branch bugfix/r2.9-saved-resume; falta Claude real.

## Criterio de cierre

Verificar integración por titular y prueba real Clean room/Deep.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
