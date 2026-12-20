---
id: "JANOS-R2-9-34ABA9457EA9"
kind: "debt"
title: "Ask about one row inside a saved record (one function of a saved functions list, one string), not only the whole record (#57)"
status: "done"
closed_at: "2026-12-20"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-engine saved_evidence_rows -- --nocapture 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok[.] [1-9][0-9]* passed\")", "expect": "exit_zero"}
owns: ["crates/engine/src/tools/native_formats.rs", "crates/engine/src/tools/evidence_groups.rs", "crates/ui-egui/src/state.rs", "crates/ui-egui/src/workbench.rs", "tasks/done/JANOS-R2-9-34ABA9457EA9.md"]
roadmap_group: "R2.9"
roadmap_line: 2816
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2816` (R2.9)

> Ask about one row inside a saved record (one function of a saved functions list, one string), not only the whole record (#57)

## Triaje

Seleccionar fila de registro es comportamiento local; necesita comprobar esquema de registros existente.

## Criterio de cierre

Al adjuntar una fila de una lista guardada, la conversación identifica el evidence_id, operación y selector persistente de fila; core_evidence_browse devuelve solo esa función/string (con paginación y cobertura coherentes), no todo el registro. Las filas seleccionadas mantienen selección cuando se recarga la interfaz.

## Prueba focal propuesta

El comando de `close_check` exige salida satisfactoria y al menos una prueba pasada; si el filtro aún no existe, el cierre falla en la línea base hasta implementar la prueba focal descrita por el criterio.


## Evidencia de cierre

La prueba Engine exige el selector de una función o cadena y navegación por la fila; la de UI comprueba que el adjunto conserva sus parámetros al recargar estado y selección por teclado. UI 441 PASS y Engine focal PASS. El revisor dejó una observación P3 acerca de otra ruta distinta de Saved Findings, fuera del criterio probado de esta ficha.

Véase [validación](../evidence/JANOS-R2-9-34ABA9457EA9/validation.md).
