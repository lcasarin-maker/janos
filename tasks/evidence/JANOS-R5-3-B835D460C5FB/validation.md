# Evidencia de cierre: JANOS-R5-3-B835D460C5FB

Base de integración `a9ac111b20fcd83f86ebbdb1c4e7cf483f13240f`. Candidato de producto `e8b6232a133a4af3e463e86778e00eb160f53295`. Las ediciones de cierre son documentación y mantienen el producto sin cambios.

## Control negativo

Las pruebas se ejecutaron sobre la base con las pruebas discriminantes y sin los cambios de producto de la ficha.

SHA `5a20c6dc3575449e2c926619f0fd5e2fbce1bf25`, cwd `/tmp/janos-normal-validate-20261219/crates/engine`, rc 101.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 build_command_timeout_defaults_to_twenty_minutes
running 1 test
test tools::build_tools::tests::build_command_timeout_defaults_to_twenty_minutes ... FAILED

failures:

---- tools::build_tools::tests::build_command_timeout_defaults_to_twenty_minutes stdout ----

thread 'tools::build_tools::tests::build_command_timeout_defaults_to_twenty_minutes' (1947415) panicked at crates/engine/src/tools/build_tools.rs:883:9:
assertion `left == right` failed
  left: Null
 right: 1200
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tools::build_tools::tests::build_command_timeout_defaults_to_twenty_minutes

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.02s
```

SHA `5a20c6dc3575449e2c926619f0fd5e2fbce1bf25`, cwd `/tmp/janos-normal-validate-20261219/crates/ai`, rc 101.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_ai-120cdd9b7fd60e80 --test-threads=1 an_agent_over_ssh_gets_its_effort_on_the_other_computer
running 1 test
test cli_agents::tests::an_agent_over_ssh_gets_its_effort_on_the_other_computer ... FAILED

failures:

---- cli_agents::tests::an_agent_over_ssh_gets_its_effort_on_the_other_computer stdout ----

thread 'cli_agents::tests::an_agent_over_ssh_gets_its_effort_on_the_other_computer' (1947423) panicked at crates/ai/src/cli_agents/mod.rs:2449:9:
assertion failed: env.contains(&("BASH_MAX_TIMEOUT_MS", "7200000".into()))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    cli_agents::tests::an_agent_over_ssh_gets_its_effort_on_the_other_computer

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 965 filtered out; finished in 0.00s
```

## Verde y suites de componente

Los comandos son las invocaciones reales de libtest sobre los binarios identificados por JSON de Cargo. Se reproducen las líneas literales focales y los totales de la suite, sin duplicar ejecuciones. El entorno de las primeras suites conservó `CARGO_TARGET_DIR=${HOME}/projects/janos/target`, `CARGO_NET_OFFLINE=true`, `CARGO_BUILD_JOBS=1`. La suite UI quitó `CARGO_TARGET_DIR` al ejecutar pruebas.

SHA `f7acc444ae0b2c24f411b4b5428c9da6752f4647`, cwd `/tmp/janos-normal-validate-20261219/crates/engine`, rc 101.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1
test tools::build_tools::tests::build_command_timeout_defaults_to_twenty_minutes ... ok
test result: FAILED. 1033 passed; 11 failed; 13 ignored; 0 measured; 0 filtered out; finished in 67.62s
```

SHA `f7acc444ae0b2c24f411b4b5428c9da6752f4647`, cwd `/tmp/janos-normal-validate-20261219/crates/ai`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_ai-120cdd9b7fd60e80 --test-threads=1
test cli_agents::grants::tests::the_table_shows_every_adapter_and_the_plain_one ... ok
test cli_agents::tests::an_agent_over_ssh_gets_its_effort_on_the_other_computer ... ok
test result: ok. 964 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 84.59s
```

SHA `e8b6232a133a4af3e463e86778e00eb160f53295`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/ui-egui`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_ui_egui-cf59afba55f992ca --test-threads=1
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 230 filtered out; finished in 0.00s
test result: ok. 230 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.62s
```

El primer Engine tuvo 11 fallos. Nueve eran fixtures Cargo con `CARGO_TARGET_DIR` heredado; otro dependía de ejecutar fuera de `/tmp`; el esquema derivado quedó obsoleto por el nuevo campo de B835. La reconciliación no repitió la suite: se corrigió sólo el esquema en `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f` y se ejecutaron los 11 casos fallidos con el mismo binario, cwd fuera de `/tmp` y `CARGO_TARGET_DIR` ausente. Los 11 pasaron. Véase [conciliación Engine](../JANOS-R5-3-B835D460C5FB/engine-reconciliation.md).

Nota de representación de rutas. Se sustituyó únicamente el prefijo del directorio personal por `${HOME}`. El texto literal original se conserva en el commit local `6c26f08d10a7245bc03c481fbacea622db4faafb`, blob `bc30f168ffb197d91351993b3b2b647c8af65934`. Las referencias a los recibos históricos se mantienen.
