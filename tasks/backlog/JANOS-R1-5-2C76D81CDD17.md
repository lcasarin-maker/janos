---
id: "JANOS-R1-5-2C76D81CDD17"
kind: "debt"
title: "**decision** Let the Flatpak start browsers on the computer. It can't see system ones today; a per-user Flatpak browser in `~/.local/share/flatpak/exp…"
status: "blocked"
severity: "P1"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R1-5-2C76D81CDD17.md"]
roadmap_group: "R1.5"
roadmap_line: 1281
triage: "decision"
bloqueada_por: "operador"
---

## Fuente

`docs/ROADMAP.md:1281` (R1.5)

> **decision** Let the Flatpak start browsers on the computer. It can't see system ones today; a per-user Flatpak browser in `~/.local/share/flatpak/exports/bin` is found, but its start script needs `flatpak`, which the sandbox doesn't have. `flatpak-spawn --host` would need `--talk-name=org.freedesktop.Flatpak`, which lets the app run anything outside its sandbox (#841)

## Triaje

Decidir permiso D-Bus de Flatpak y frontera de confianza antes de permitir ejecución fuera del sandbox.

## Criterio de cierre

Decidir permiso D-Bus de Flatpak y frontera de confianza antes de permitir ejecución fuera del sandbox.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
