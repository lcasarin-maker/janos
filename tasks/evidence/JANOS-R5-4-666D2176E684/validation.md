# Evidencia de cierre — JANOS-R5-4-666D2176E684

Base de integración `6bd8da9e1c51d82a16fd49b5419147e172538268`. Candidato rojo `940c3836a407dec726c551a367b9d76524d53192` con el control de regresión sobre la base. Candidato verde `5a5991d9ba484ef139642d603a55afbb4ff9acb0`. Validación híbrida por lote y revisión independiente Codex de Terra; la composición de este cambio en verde es `4b8c2651 → 16fc5c15 → dc2fff34`.

OWNS de producto efectivamente modificado:

- `crates/ui-egui/src/detect_tabs.rs`
- `crates/ui-egui/src/first_run.rs`
- `crates/ui-egui/src/settings_ui.rs`

La ficha y esta evidencia están dentro del despacho. Los [comandos reales, códigos, resultados agrupados y hashes de los registros](../JANOS-R5-7-B44DD35CB357/batch-validation.md) corresponden a los SHA anteriores; se conservan los logs íntegros y las limitaciones de la primera ejecución verde y de Engine.

## Rojo discriminante

Salida literal relevante del log `/tmp/janos-wave-red-20261220.log` (líneas 269), comando grupal rc 101:

```text
a detected environment key still needs a model picker
```

## Verde

Salida literal del log `/tmp/janos-wave-green-reconciled-20261220.log` (líneas 3214):

```text
test settings_ui::model_options_tests::openrouter_environment_key_opens_model_picker ... ok
```

Fixture sin clave real: exige lista y selección de modelo antes del alta, guarda el elegido sin almacenar la clave de entorno. UI 441 PASS.
