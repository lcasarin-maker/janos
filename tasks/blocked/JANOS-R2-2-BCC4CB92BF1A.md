---
id: "JANOS-R2-2-BCC4CB92BF1A"
kind: "debt"
title: "Removing the app through the system's own uninstaller or a launcher runs none of our clean-up, so recorded OpenCode sessions stay (#1115); only `craft…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/blocked/JANOS-R2-2-BCC4CB92BF1A.md"]
roadmap_group: "R2.2"
roadmap_line: 1526
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:1526` (R2.2)

> Removing the app through the system's own uninstaller or a launcher runs none of our clean-up, so recorded OpenCode sessions stay (#1115); only `craft-anything-cli uninstall` sweeps them. Say so in the uninstall docs, and sweep from each package's removal step where the package format has one

## Triaje

La documentación puede aclararse localmente, pero cierre requiere inventario de formatos de paquete y pruebas de desinstalación en cada plataforma, con operaciones destructivas aisladas y autorizadas.

## Criterio de cierre

La documentación puede aclararse localmente, pero cierre requiere inventario de formatos de paquete y pruebas de desinstalación en cada plataforma, con operaciones destructivas aisladas y autorizadas.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
