# Evidencia de cierre — JANOS-R2-10-F788751AA175

Base de integración `6bd8da9e1c51d82a16fd49b5419147e172538268`. Candidato rojo `940c3836a407dec726c551a367b9d76524d53192` con el control de regresión sobre la base. Candidato verde `5a5991d9ba484ef139642d603a55afbb4ff9acb0`. Validación híbrida por lote y revisión independiente Codex de Luna; la composición de este cambio en verde es `5c48f1ce → 7dc2fc93`.

OWNS de producto efectivamente modificado:

- `crates/engine/src/pins.rs`
- `crates/engine/src/tools/pin_tools.rs`
- `crates/platform/src/serve.rs`

La ficha y esta evidencia están dentro del despacho. Los [comandos reales, códigos, resultados agrupados y hashes de los registros](../JANOS-R5-7-B44DD35CB357/batch-validation.md) corresponden a los SHA anteriores; se conservan los logs íntegros y las limitaciones de la primera ejecución verde y de Engine.

## Rojo discriminante

Salida literal relevante del log `/tmp/janos-wave-red-20261220.log` (líneas 166), comando grupal rc 101:

```text
called `Result::unwrap_err()` on an `Ok` value: Value(Object {"already_running": Bool(false), "pin": Number(1), "url": String("http://127.0.0.1:44251/")})
```

## Verde

Salida literal del log `/tmp/janos-wave-green-reconciled-20261220.log` (líneas 2253):

```text
test tools::pin_tools::tests::a_pinned_website_reuses_its_origin_after_restart ... ok
```

El fixture local ocupa el puerto persistido de forma intencionada y exige el error; al abrir una nueva sesión conserva el origen. Platform 203 PASS; Engine con su única incidencia temporal reconciliada en el registro común.
