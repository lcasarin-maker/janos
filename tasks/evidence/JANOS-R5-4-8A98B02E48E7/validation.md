# Evidencia de cierre: JANOS-R5-4-8A98B02E48E7

Base de integración `a9ac111b20fcd83f86ebbdb1c4e7cf483f13240f`. Candidato de producto `e8b6232a133a4af3e463e86778e00eb160f53295`. Las ediciones de cierre son documentación y mantienen el producto sin cambios.

## Control negativo

Las pruebas se ejecutaron sobre la base con las pruebas discriminantes y sin los cambios de producto de la ficha.

SHA `5a20c6dc3575449e2c926619f0fd5e2fbce1bf25`, cwd `/tmp/janos-normal-validate-20261219/crates/ai`, rc 101.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_ai-120cdd9b7fd60e80 --test-threads=1 local_prompt_over_context_is_refused_before_request
running 1 test
test agent::tests::local_prompt_over_context_is_refused_before_request ... FAILED

failures:

---- agent::tests::local_prompt_over_context_is_refused_before_request stdout ----

thread 'agent::tests::local_prompt_over_context_is_refused_before_request' (1947411) panicked at crates/ai/src/agent.rs:2051:9:
an oversized prompt must never be sent
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    agent::tests::local_prompt_over_context_is_refused_before_request

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 965 filtered out; finished in 0.01s
```

## Verde y suites de componente

Los comandos son las invocaciones reales de libtest sobre los binarios identificados por JSON de Cargo. Se reproducen las líneas literales focales y los totales de la suite, sin duplicar ejecuciones. El entorno de las primeras suites conservó `CARGO_TARGET_DIR=${HOME}/projects/janos/target`, `CARGO_NET_OFFLINE=true`, `CARGO_BUILD_JOBS=1`. La suite UI quitó `CARGO_TARGET_DIR` al ejecutar pruebas.

SHA `f7acc444ae0b2c24f411b4b5428c9da6752f4647`, cwd `/tmp/janos-normal-validate-20261219/crates/ai`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_ai-120cdd9b7fd60e80 --test-threads=1
test agent::tests::local_prompt_over_context_is_refused_before_request ... ok
test result: ok. 964 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 84.59s
```

Nota de representación de rutas. Se sustituyó únicamente el prefijo del directorio personal por `${HOME}`. El texto literal original se conserva en el commit local `6c26f08d10a7245bc03c481fbacea622db4faafb`, blob `d42c027039185927f01413fe1464ed0d5060ea5d`. Las referencias a los recibos históricos se mantienen.
