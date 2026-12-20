# Evidencia de cierre — JANOS-R5-4-0BEF54C8D7B2

Base de integración `6bd8da9e1c51d82a16fd49b5419147e172538268`. Candidato rojo `940c3836a407dec726c551a367b9d76524d53192` con el control de regresión sobre la base. Candidato verde `5a5991d9ba484ef139642d603a55afbb4ff9acb0`. Validación híbrida por lote y revisión independiente Codex de Terra; la composición de este cambio en verde es `598d3d5f → 8001e82b → b163500c → 1659f3a2 → 1749983c → d42966dc → 7f1e1c6c → b8ff5678 → 5a5991d9`.

OWNS de producto efectivamente modificado:

- `crates/ai/src/config.rs`
- `crates/ai/src/lib.rs`
- `crates/ai/src/pace.rs`
- `crates/ai/src/tests/requests.rs`

La ficha y esta evidencia están dentro del despacho. Los [comandos reales, códigos, resultados agrupados y hashes de los registros](../JANOS-R5-7-B44DD35CB357/batch-validation.md) corresponden a los SHA anteriores; se conservan los logs íntegros y las limitaciones de la primera ejecución verde y de Engine.

## Rojo discriminante

Salida literal relevante del log `/tmp/janos-wave-red-20261220.log` (líneas 242), comando grupal rc 101:

```text
the next conversation must wait for the shared token budget
```

## Verde

Salida literal del log `/tmp/janos-wave-green-reconciled-20261220.log` (líneas 981, 474, 475):

```text
test tests::requests::token_pacing_honours_tokens_per_minute ... ok
test pace::tests::token_pacing_honours_tokens_per_minute_after_expiring_usage ... ok
test pace::tests::token_pacing_honours_tokens_per_minute_after_unwinding ... ok
```

El control discrimina presupuesto compartido en construcción normal del modelo. Los casos privados positivos ejercitan expiración de uso y liberación de reserva al abandonar; no estaban en la base. Verifica techo normal 64k, uso medido excedente y efecto sobre solicitudes posteriores sin cambiar techo de salida del proveedor. AI 985 PASS.
