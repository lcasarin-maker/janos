# Evidencia de cierre: JANOS-R2-9-E4B8D5FAF504

Base de integración `a9ac111b20fcd83f86ebbdb1c4e7cf483f13240f`. Candidato de producto `e8b6232a133a4af3e463e86778e00eb160f53295`. Las ediciones de cierre son documentación y mantienen el producto sin cambios.

## Control negativo

Las pruebas se ejecutaron sobre la base con las pruebas discriminantes y sin los cambios de producto de la ficha.

SHA `5a20c6dc3575449e2c926619f0fd5e2fbce1bf25`, cwd `/tmp/janos-normal-validate-20261219/crates/engine`, rc 101.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 own_browser_websocket_without_json_list
running 1 test
test tools::website_tools::own_browser_tests::own_browser_websocket_without_json_list ... FAILED

failures:

---- tools::website_tools::own_browser_tests::own_browser_websocket_without_json_list stdout ----

thread 'tools::website_tools::own_browser_tests::own_browser_websocket_without_json_list' (1947444) panicked at crates/engine/src/tools/website_tools/own_browser_tests.rs:263:144:
called `Result::unwrap()` on an `Err` value: ToolError { code: EngineMissing, category: Engine, message: "the browser answered HTTP 404 for /json/version", retryable: false, remediation: Some("Check this is a Chromium DevTools endpoint (it serves /json/version)."), details: None }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tools::website_tools::own_browser_tests::own_browser_websocket_without_json_list

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.01s
```

## Verde y suites de componente

Los comandos son las invocaciones reales de libtest sobre los binarios identificados por JSON de Cargo. Se reproducen las líneas literales focales y los totales de la suite, sin duplicar ejecuciones. El entorno de las primeras suites conservó `CARGO_TARGET_DIR=${HOME}/projects/janos/target`, `CARGO_NET_OFFLINE=true`, `CARGO_BUILD_JOBS=1`. La suite UI quitó `CARGO_TARGET_DIR` al ejecutar pruebas.

SHA `f7acc444ae0b2c24f411b4b5428c9da6752f4647`, cwd `/tmp/janos-normal-validate-20261219/crates/engine`, rc 101.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1
test tools::website_tools::own_browser_tests::own_browser_websocket_without_json_list ... ok
test result: FAILED. 1033 passed; 11 failed; 13 ignored; 0 measured; 0 filtered out; finished in 67.62s
```

SHA `f7acc444ae0b2c24f411b4b5428c9da6752f4647`, cwd `/tmp/janos-normal-validate-20261219/crates/engines`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engines-db4d3af99e4b808d --test-threads=1
test result: ok. 249 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 17.66s
```

El primer Engine tuvo 11 fallos. Nueve eran fixtures Cargo con `CARGO_TARGET_DIR` heredado; otro dependía de ejecutar fuera de `/tmp`; el esquema derivado quedó obsoleto por el nuevo campo de B835. La reconciliación no repitió la suite: se corrigió sólo el esquema en `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f` y se ejecutaron los 11 casos fallidos con el mismo binario, cwd fuera de `/tmp` y `CARGO_TARGET_DIR` ausente. Los 11 pasaron. Véase [conciliación Engine](../JANOS-R5-3-B835D460C5FB/engine-reconciliation.md).

El fixture local simulado acredita la ruta de navegador con WebSocket sin listado HTTP; no se contactó un navegador externo.

Nota de representación de rutas. Se sustituyó únicamente el prefijo del directorio personal por `${HOME}`. El texto literal original se conserva en el commit local `6c26f08d10a7245bc03c481fbacea622db4faafb`, blob `40b359da3d03052a1b142ba348af75e0169132af`. Las referencias a los recibos históricos se mantienen.
