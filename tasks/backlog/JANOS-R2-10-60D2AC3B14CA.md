---
id: "JANOS-R2-10-60D2AC3B14CA"
kind: "debt"
title: "Frozen pins sharing their media where copying doesn't clone (ext4, NTFS), without a write through one pin reaching another; and a pin's size counting…"
status: "open"
severity: "P3"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-engine frozen_pins_of_one_project_keep_their_own_files -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok[.] [1-9][0-9]* passed\")", "expect": "exit_zero"}
owns: ["crates/engine/src/pins.rs", "tasks/backlog/JANOS-R2-10-60D2AC3B14CA.md"]
roadmap_group: "R2.10"
roadmap_line: 2836
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2836` (R2.10)

> Frozen pins sharing their media where copying doesn't clone (ext4, NTFS), without a write through one pin reaching another; and a pin's size counting what it shares that way

## Triaje

Aislamiento de medias compartidas y contabilización es local con fixtures sin reflink; NTFS queda como validación posterior.

## Criterio de cierre

Cuando frozen pins contienen media idéntica, la creación usa clone-on-write donde la plataforma lo ofrece y contabiliza los bytes efectivamente compartidos; en plataforma sin clonación copia y cuenta como copia. Una escritura en sitio en cualquiera de dos pins deja intacto el otro y borrar uno conserva los datos del otro.

## Prueba focal propuesta

El comando de `close_check` exige salida satisfactoria y al menos una prueba pasada; si el filtro aún no existe, el cierre falla en la línea base hasta implementar la prueba focal descrita por el criterio.

No se ejecutó Cargo en esta pasada.
