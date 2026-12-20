# Evidencia de cierre — JANOS-R5-4-23FD7A4F9562

## Identidad y criterio

- Base de integración `3b073f88e68954a71905d9e9887a3c4beae119fc`.
- Base con sólo las cinco pruebas (`rojo`) `1b10805773c17e1d247595d74d4f9e34f9a470d4`.
- Candidato de código probado (`verde`) `32deb34f0cfc903c68bc00d9a19404b312031a68`.
- La prueba es idéntica en rojo y verde. El cambio de producción se limita a `crates/ai/src/agent.rs` y `crates/ai/src/context.rs`. El candidato original `090dca3080b085f57411f2da8861ae045c596322` recibió una corrección de tipo en `agent.rs` (`unwrap_or(&self.history)` a `unwrap_or(self.history.as_slice())`) después de E0271; se conservó el control rojo válido y se ejecutó el verde corregido.

El fixture sintético reproduce el rechazo #1245 y controla el conocimiento de la ventana del mismo backend. En la petición proyectada sólo reduce un resultado de herramienta antiguo: una comparación del resto de los mensajes acredita instrucciones antiguas y actuales, herramienta, ID, imagen, reasoning, error, últimos mensajes, system, herramientas y effort. Comprueba historial en memoria y transcript persistido completos, contador de lecturas de ventana, etiqueta de retry, medida de tokens sin atribuirla al historial completo, y siguiente turno sobre historial íntegro. Los casos adicionales comprueban segundo rechazo sin tercer intento, nueva ventana numérica tras proyección, #962 ordinario, fallback con historial íntegro y conservación de errores por ventana desconocida, reducción inexistente, presupuesto insuficiente, respuesta parcial, cancelación, error ajeno y backend no local. Se usan modelos sintéticos, sin proveedor externo.

## Ejecución de control y candidato

La adquisición de la ventana pesada usó `heavy_job.py` de Delfos y los candados canónicos. El wrapper informó literalmente `heavy_job: systemd_bus_unavailable; running directly with nice -n 19 (threads<=4)`. Entorno común: `CARGO_BUILD_JOBS=1 CARGO_NET_OFFLINE=true RUST_TEST_THREADS=1 CARGO_TARGET_DIR=${HOME}/projects/janos/target`. Antes del rojo se actualizó el mtime de `agent.rs`; antes del verde, el de `agent.rs` y `context.rs`, para obligar Cargo a recompilar los cambios al reutilizar target. Los commits se comprobaron antes de iniciar cada ejecución.

Comando focal literal, en los árboles aislados `/tmp/janos-23fd-rebased-red-20261220` y `/tmp/janos-23fd-rebased-green-20261220`:

```bash
cargo +stable test --offline -p craft-anything-ai --lib dropped_local_request_refit -- --test-threads=1 --nocapture
```

Rojo, rc 101. Salida literal de `/tmp/janos-23fd-red-focal-20261220.log`:

```text
failures:
    agent::tests::dropped_local_request_refit_fallback_receives_full_history
    agent::tests::dropped_local_request_refit_retries_only_once
    agent::tests::dropped_local_request_refit_succeeds_without_mutating_history

test result: FAILED. 2 passed; 3 failed; 0 ignored; 0 measured; 973 filtered out; finished in 0.04s
```

Las tres aserciones fallidas compararon el número de solicitudes: `fallback` 2 frente a 3, `repeated` 1 frente a 2 y `success` 1 frente a 2. Los dos controles siguientes dieron `ok`:

```text
test agent::tests::dropped_local_request_refit_keeps_existing_failures ... ok
test agent::tests::dropped_local_request_refit_preserves_regular_numeric_refit ... ok
```

Verde, rc 0. Salida literal de `/tmp/janos-23fd-green-focal-20261220.log`:

```text
test agent::tests::dropped_local_request_refit_fallback_receives_full_history ... ok
test agent::tests::dropped_local_request_refit_keeps_existing_failures ... ok
test agent::tests::dropped_local_request_refit_preserves_regular_numeric_refit ... ok
test agent::tests::dropped_local_request_refit_retries_only_once ... ok
test agent::tests::dropped_local_request_refit_succeeds_without_mutating_history ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 973 filtered out; finished in 0.05s
```

SHA-256 del ejecutable `craft_anything_ai-1b78b4b04aca516a` observado en el target compartido antes de reutilizarlo: rojo `f7b31a931f9325ff995c34e6c5f448fe5de04b84d09824c36d678d86d8ece2ed`; verde `e60a8abd1158921dc64a0d45bc4f0e3b9e579c3b584155bf8ac0df3ad49b582f`. SHA-256 de los logs rojo `11c876845e24db7f707902bb7adb9a6492dbdf8c9f9e828cce83904c68cb49e6`, verde focal `3510ef0470f57782a13a31eb7c40f97e0b2993b070f40107326ef476c8988329` y verde interrumpido antes de ejecutar por E0271 (`/tmp/janos-23fd-green-focal-compile-error-20261220.log`) `cb249d1d39ef3cb0bdf0747b6dd6fdde6aadbbc0fe039aa30d3d0460b796df9a`.

## Suite del componente afectado

En el mismo árbol verde, con el mismo entorno y la misma adquisición que el focal verde:

```bash
cargo +stable build --offline -p craft-anything-cli
cargo +stable test --offline --no-fail-fast -p craft-anything-ai -- --test-threads=1
```

Construcción de CLI rc 0, 4m11s, log `/tmp/janos-23fd-green-cli-build-20261220.log`, SHA-256 `b87471a60979c904be92db5e953941dcff23ed910407737f56503b1f0d324330`; binario `craft-anything-cli` SHA-256 `aeabdb4a5962b05868840ed9c5a177ddb08c4d094f70f63e52a312bcc483dd42`.

Suite AI rc 0, 990 positivas, 4 ignoradas preexistentes. Salida literal de `/tmp/janos-23fd-green-ai-suite-20261220.log` (SHA-256 `3d38a3bd34efab2aea4a1959f61351a27c9bf24e09e2f2167cad6f904fccf849`):

```text
test result: ok. 974 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 84.50s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

El ejecutable de las pruebas unitarias conserva la misma huella SHA-256 del focal verde al terminar. El wrapper finaliza con `SUITE_RC=0` y libera su candado. Los logs completos respectivos de las dos ventanas son `/tmp/janos-23fd-validation-20261220.log` y `/tmp/janos-23fd-green-validation-20261220.log`.

## Formato focal

```bash
rustfmt +stable --edition 2024 --check crates/ai/src/agent.rs crates/ai/src/context.rs
```

Rc 1 en verde y en el control rojo; cinco hunks preexistentes en `agent.rs`, en `LOCAL_BUILDER_CORE`, `local_prompt_error` y el fixture de ventana previa. Los reportes normalizados por ruta y línea coinciden exactamente (`normalized fmt reports identical: True`, `red: 5 green: 5`). Logs `/tmp/janos-23fd-fmt-red-20261220.log` y `/tmp/janos-23fd-fmt-green-20261220.log`. Se conservó el formato preexistente; ninguno de los hunks corresponde al delta.

## Guardas de capas, locks y Clippy

```bash
cargo +stable clippy --offline -p craft-anything-ai --all-targets -- -D warnings
cargo +stable xtask locks
cargo +stable xtask layers
```

Clippy con dependencias rc 101: detención en una dependencia preexistente de AI, `crates/engines/src/ghidra/mod.rs:479`, `error: this if statement can be collapsed` (`clippy::collapsible_if`). El blob de ese archivo en la base y el verde es idéntico, `749b659153d2077f99fed1a2f40de72bd9ca257f`. Se continúa con Clippy limitado a AI según el precedente de la ola anterior.

Salida literal de las otras guardas:

```text
locks: ok (420 files)
COMMAND_EXIT=0
layers: ok
COMMAND_EXIT=0
```

Log `/tmp/janos-23fd-gates-20261220.log`.

```bash
cargo +stable clippy --offline --no-deps -p craft-anything-ai --all-targets -- -D warnings
cargo +stable xtask secrets
```

Clippy AI sin dependencias rc 101. Único diagnóstico, ya observado en la validación previa:

```text
error: the loop variable `index` is used to index `output`
    --> crates/ai/src/cli_agents/mod.rs:4541:22
```

El blob base y verde de `crates/ai/src/cli_agents/mod.rs` es idéntico (`6e9abf740e70447f5ed919eb89ae020aecac1ddf`); sin diagnósticos nuevos en `agent.rs` o `context.rs`. Log `/tmp/janos-23fd-clippy-no-deps-ai-20261220.log`.

Secrets rc 1: 51 avisos preexistentes de rutas HOME; se cotejaron con la base todos los archivos de avisos. Salida literal de la conciliación por rutas y bytes:

```text
secrets warnings: 51 in changed paths: 0
warned files byte-identical with integration base: 11
```

Log `/tmp/janos-23fd-secrets-20261220.log`. Se conservaron las fuentes de avisos fuera del alcance de esta ficha.


## Confirmación final de secrets

Sobre el índice con el cierre documental preparado, se ejecutó el binario ya construido, sin otra compilación. Comando expresado con ruta portable:

```bash
"${HOME}/projects/janos/target/debug/xtask" secrets
```

Salida literal final:

```text
secrets: 51 problem(s). Remove them (and rotate any real key); fixtures use obvious fakes like "sk-test".
COMMAND_EXIT=1
```

La comparación con el primer log, excluida la línea del comando, devolvió rc 0 (`cmp`). Los 51 avisos coinciden, sin aviso nuevo en las rutas de esta ficha. Logs `/tmp/janos-23fd-secrets-final-doc-20261220.log`, SHA-256 `1eca06fbff8eb4b837fd94745fe4478061c4fcaba84931a6bad8740462f0a5d7`, y `/tmp/janos-23fd-secrets-20261220.log`, SHA-256 `3962d4a08b94cca1c29d9b1b06c68e0902c95ff4ee3d146522da8b86d3346116`.

## Escaneo afectado de integración

Candidato escaneado `6962465032c97861f6ca893c31d1d60ed5d26a86`, árbol `39d5320d28f7aee8c1d3102b13fc94688bba1f1b`, limpio. Base `3b073f88e68954a71905d9e9887a3c4beae119fc`. Una sola ventana bajo `heavy_job.py`, `CARGO_BUILD_JOBS=1`, `CARGO_NET_OFFLINE=true`, `RUST_TEST_THREADS=1`; reutilización del target común de Janos. Comando literal visible en el log con `${HOME}` en lugar de la ruta personal:

```bash
python3 "${HOME}/projects/delfos/skills/debt/scan.py" --afectado 3b073f88e68954a71905d9e9887a3c4beae119fc --paralelo 4 --timeout-close-check 900 --json-summary /tmp/janos-23fd-affected-20261220.json
```

Rc 1 por deuda pendiente (el escáner devuelve `1 if found else 0`), sin regresión de close_check cerrado. Fragmentos literales:

```text
       0 programadas al nocturno (fichas abiertas)
       1 omitidas por no estar afectadas
       219 sin clasificar / diferidas al nocturno (cobertura parcial)
  close_check de fichas             0 por cierres que ya no pasan  (6 fichas con close_check, 0 sin close_check)
       0 CERRADA QUE YA NO PASA (suman, una por ficha)
       3 abiertas con close_check que falla como se espera (solo se cuentan); 0 sin poder medirse (van a COULD_NOT_RUN)
  temis backlog_verifier        ES la fuente «close_check de fichas»: 3 done (3 verificadas, 0 fallidas, 0 sin medir)
  COULD_NOT_RUN                    0   (fuentes o archivos sin medir)
  TOTAL PENDIENTE (sin duplicar)  208
```

Cierres afectados identificados por el inventario de fichas, las rutas `owns` y las fichas diferidas de la salida: `JANOS-R2-9-48C567228B14`, `JANOS-R5-4-8A98B02E48E7`, `JANOS-R5-4-23FD7A4F9562`. Los tres verificados, cero cerrados fallidos, cero abiertos que pasan; el resumen JSON tiene las listas `closed_failing`, `open_passing` y `could_not_run` vacías. Recuento Git de `tasks/done`: 17 en base, 18 en candidato; abiertas: 209 en base, 208 en candidato.

- `/tmp/janos-23fd-affected-20261220.log`, SHA-256 `68f31caacffe8c2c6430d9fe4f1c697349e8b6b6154a92cb0536f34b5c456194`.
- `/tmp/janos-23fd-affected-20261220.json`, SHA-256 `7e04f4446473548b224b92e0a3eda093501bb9c0c2b34b4ab3fe72588e112c1c`.

Terminó el wrapper y no aparecieron candados canónicos en la comprobación posterior con `lslocks`. El lote dejó de usar el target. Desde el candidato escaneado se añade únicamente este registro de evidencia.
