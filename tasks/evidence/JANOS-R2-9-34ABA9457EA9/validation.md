# Evidencia de cierre — JANOS-R2-9-34ABA9457EA9

Base de integración `6bd8da9e1c51d82a16fd49b5419147e172538268`. Candidato rojo `940c3836a407dec726c551a367b9d76524d53192` con el control de regresión sobre la base. Candidato verde `5a5991d9ba484ef139642d603a55afbb4ff9acb0`. Validación híbrida por lote y revisión independiente Codex de Luna; la composición de este cambio en verde es `ea44b09e → 50ecae85 → 4b734127`.

OWNS de producto efectivamente modificado:

- `crates/engine/src/tools/evidence_groups.rs`
- `crates/ui-egui/src/state.rs`
- `crates/ui-egui/src/workbench.rs`

La ficha y esta evidencia están dentro del despacho. Los [comandos reales, códigos, resultados agrupados y hashes de los registros](../JANOS-R5-7-B44DD35CB357/batch-validation.md) corresponden a los SHA anteriores; se conservan los logs íntegros y las limitaciones de la primera ejecución verde y de Engine.

## Rojo discriminante

Salida literal relevante del log `/tmp/janos-wave-red-20261220.log` (líneas 162, 273), comando grupal rc 101:

```text
Attached: {"list":"functions","pick":"1"} in saved evidence ev_6cac6419f8faba8d77d1433d48fbb319b52589f3c156057c1f1761db625936ff (from native_functions_list). Read it with core_evidence_browse (source kind saved, this evidence_id) before running other tools on it.
assertion failed: attachment.for_ai().contains(&params.to_string())
```

## Verde

Salida literal del log `/tmp/janos-wave-green-reconciled-20261220.log` (líneas 1997, 3294, 3293, 3518):

```text
test tools::evidence_groups::tests::saved_evidence_rows_attach_and_browse_exact_rows ... ok
test workbench::tests::saved_evidence_rows_retain_selector_after_state_reload ... ok
test workbench::tests::saved_evidence_rows_can_be_selected_by_keyboard ... ok
test saved_findings_are_browsed_and_asked_about_by_keyboard ... ok
```

La prueba Engine exige el selector de una función o cadena y navegación por la fila; la de UI comprueba que el adjunto conserva sus parámetros al recargar estado y selección por teclado. UI 441 PASS y Engine focal PASS. El revisor dejó una observación P3 acerca de otra ruta distinta de Saved Findings, fuera del criterio probado de esta ficha.
