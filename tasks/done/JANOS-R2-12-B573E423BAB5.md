---
id: "JANOS-R2-12-B573E423BAB5"
kind: "debt"
title: "Speech, sound-effect and music tools, each result saved with its receipt before the file is published, and never over a file that's already there"
status: "done"
closed_at: "2026-12-24"
severity: "P3"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-engine generated_audio_receipt_precedes_non_overwriting_publication -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok[.] [1-9][0-9]* passed\")", "expect": "exit_zero"}
owns: ["crates/engine/src/lib.rs", "crates/engine/src/tools/assets.rs", "crates/engine/src/tools/mod.rs", "crates/engines/src/assets/mod.rs", "tasks/backlog/JANOS-R2-12-B573E423BAB5.md"]
roadmap_group: "R2.12"
roadmap_line: 2908
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2908` (R2.12)

> Speech, sound-effect and music tools, each result saved with its receipt before the file is published, and never over a file that's already there

## Triaje

Es nuevo conjunto de herramientas con receipt y publicación segura; independiente del live con mock.

## Criterio de cierre

Herramientas de speech, sound effect y music entregan archivo nuevo sin sobreescribir destino existente; cada resultado persiste y valida su receipt antes de publicar el archivo. Fallos en generación, receipt o publicación dejan intacto el destino previo y no exponen un resultado sin receipt.

## Rutas OWNS nuevas

`crates/engine/src/tools/assets.rs` se declaran como módulos nuevos dentro del alcance de esta ficha.

## Prueba focal propuesta

El comando de `close_check` exige salida satisfactoria y al menos una prueba pasada; si el filtro aún no existe, el cierre falla en la línea base hasta implementar la prueba focal descrita por el criterio.

No se ejecutó Cargo en esta pasada.

## Cierre

Integrada en `15e6f40d`. El `close_check` literal terminó con código 0 (1 prueba pasada) sobre `ee580349`.
