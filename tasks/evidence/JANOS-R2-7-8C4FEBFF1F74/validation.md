# Evidencia de cierre — JANOS-R2-7-8C4FEBFF1F74

Base de integración `6bd8da9e1c51d82a16fd49b5419147e172538268`. Candidato rojo `940c3836a407dec726c551a367b9d76524d53192` con el control de regresión sobre la base. Candidato verde `5a5991d9ba484ef139642d603a55afbb4ff9acb0`. Validación híbrida por lote y revisión independiente Codex de Terra; la composición de este cambio en verde es `b9a252ee → 4967bcdf → d9df289d → 5691c33e → 2d1f61a5 → 1465c5d7 → cbe4fa0f`.

OWNS de producto efectivamente modificado:

- `crates/ai/src/rebuild/kinds/website.rs`
- `crates/ai/src/rebuild/tests.rs`
- `crates/engine/src/tools/website_tools.rs`

La ficha y esta evidencia están dentro del despacho. Los [comandos reales, códigos, resultados agrupados y hashes de los registros](../JANOS-R5-7-B44DD35CB357/batch-validation.md) corresponden a los SHA anteriores; se conservan los logs íntegros y las limitaciones de la primera ejecución verde y de Engine.

## Rojo discriminante

Salida literal relevante del log `/tmp/janos-wave-red-20261220.log` (líneas 216, 233, 234, 235, 239), comando grupal rc 101:

```text
skipped original control remains in the inventory
assertion `left == right` failed
  left: [None, None, None, None, Some("d.png")]
 right: [Some("b.png"), None, None, None, Some("d.png")]
assertion failed: pair_states(&pictured, &ambiguous)[0].1.is_none()
```

## Verde

Salida literal del log `/tmp/janos-wave-green-reconciled-20261220.log` (líneas 844, 845, 2493, 3631):

```text
test rebuild::tests::translated_control_states_pair_only_with_stable_identity ... ok
test rebuild::tests::translated_control_states_pair_only_with_stable_identity_unpictured_homonyms ... ok
test tools::website_tools::tests::remapped_state_identity_uses_only_a_unique_compatible_control ... ok
test tools::website_tools::tests::captured_state_identity_survives_reordered_and_missing_controls ... ok
```

AI comprueba identidad estable y homónimos sin foto. Engine comprueba correspondencia única compatible y, en Chromium local, estados reordenados y controles ausentes. El helper nuevo de Engine se verificó sólo en verde porque no existe en base. Live verde rc 0 (1 PASS, 7.26s). AI 985 PASS.
