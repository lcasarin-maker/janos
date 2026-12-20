# Evidencia de cierre — JANOS-R5-7-B44DD35CB357

Base de integración `6bd8da9e1c51d82a16fd49b5419147e172538268`. Candidato rojo `940c3836a407dec726c551a367b9d76524d53192` con el control de regresión sobre la base. Candidato verde `5a5991d9ba484ef139642d603a55afbb4ff9acb0`. Validación híbrida por lote y revisión independiente Codex de Luna; la composición de este cambio en verde es `d0e74e4f → d63a78f0`.

OWNS de producto efectivamente modificado:

- `crates/analysis/src/function_match.rs`
- `crates/analysis/tests/function_match_duplicate_symbols.rs`

La ficha y esta evidencia están dentro del despacho. Los [comandos reales, códigos, resultados agrupados y hashes de los registros](../JANOS-R5-7-B44DD35CB357/batch-validation.md) corresponden a los SHA anteriores; se conservan los logs íntegros y las limitaciones de la primera ejecución verde y de Engine.

## Rojo discriminante

Salida literal relevante del log `/tmp/janos-wave-red-20261220.log` (líneas 144, 145, 146), comando grupal rc 101:

```text
assertion `left == right` failed: identical copies must be distinguished from name-only ambiguity
  left: ExactName
 right: IdenticalBytes
```

## Verde

Salida literal del log `/tmp/janos-wave-green-reconciled-20261220.log` (líneas 1236):

```text
test duplicate_symbols_pair_only_when_bytes_match ... ok
```

Identifica copias con bytes iguales sin borrar la ambigüedad de las incompatibles. La prueba discriminó la etiqueta ExactName frente a IdenticalBytes. Analysis 298 PASS.
