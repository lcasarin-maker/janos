---
id: "JANOS-R5-2-F96F8C800FE8"
kind: "debt"
title: "Check the action runtime declarations reachable from `ci.yml`, `freebsd.yml` and `windows-arm64.yml`; these workflow entry points were outside the `re…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: [".github/workflows/ci.yml", ".github/workflows/freebsd.yml", ".github/workflows/windows-arm64.yml", "tasks/blocked/JANOS-R5-2-F96F8C800FE8.md"]
roadmap_group: "R5.2"
roadmap_line: 332
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:332` (R5.2)

> Check the action runtime declarations reachable from `ci.yml`, `freebsd.yml` and `windows-arm64.yml`; these workflow entry points were outside the `release.yml` audit.

## Triaje

Las tres entradas invocan workflows @main de storytold/craft-common-actions, sus runtime declarations no están en Janos.

## Criterio de cierre

Auditar cadena transitiva del repo común y resolver incompatibilidades.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
