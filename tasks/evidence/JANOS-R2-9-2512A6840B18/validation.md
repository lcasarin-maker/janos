# Evidencia de cierre: JANOS-R2-9-2512A6840B18

Base de integración `a9ac111b20fcd83f86ebbdb1c4e7cf483f13240f`. Candidato de producto `e8b6232a133a4af3e463e86778e00eb160f53295`. Las ediciones de cierre son documentación y mantienen el producto sin cambios.

## Naturaleza de la ficha

Higiene de fixtures: la API de `CargoEnv` explícito ya existe. Se migra la llamada directa y se acredita que dos entornos producen resultados diferenciados. No se reclama una regresión de producto en base.

Conciliación estática ejecutada sobre el candidato: `rg -n 'outputs::(?:built_program|launch)\(' crates/ai/src/rebuild/tests.rs crates/engine/src/toolchains.rs crates/engine/src/pins.rs crates/engine/src/outputs.rs` (sin coincidencias, rc 1).

## Verde y suites de componente

Los comandos son las invocaciones reales de libtest sobre los binarios identificados por JSON de Cargo. Se reproducen las líneas literales focales y los totales de la suite, sin duplicar ejecuciones. El entorno de las primeras suites conservó `CARGO_TARGET_DIR=${HOME}/projects/janos/target`, `CARGO_NET_OFFLINE=true`, `CARGO_BUILD_JOBS=1`. La suite UI quitó `CARGO_TARGET_DIR` al ejecutar pruebas.

SHA `f7acc444ae0b2c24f411b4b5428c9da6752f4647`, cwd `/tmp/janos-normal-validate-20261219/crates/ai`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_ai-120cdd9b7fd60e80 --test-threads=1
test rebuild::tests::output_lookup_uses_explicit_cargo_environment ... ok
test result: ok. 964 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 84.59s
```

SHA `f7acc444ae0b2c24f411b4b5428c9da6752f4647`, cwd `/tmp/janos-normal-validate-20261219/crates/engine`, rc 101.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1
test result: FAILED. 1033 passed; 11 failed; 13 ignored; 0 measured; 0 filtered out; finished in 67.62s
```

El primer Engine tuvo 11 fallos. Nueve eran fixtures Cargo con `CARGO_TARGET_DIR` heredado; otro dependía de ejecutar fuera de `/tmp`; el esquema derivado quedó obsoleto por el nuevo campo de B835. La reconciliación no repitió la suite: se corrigió sólo el esquema en `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f` y se ejecutaron los 11 casos fallidos con el mismo binario, cwd fuera de `/tmp` y `CARGO_TARGET_DIR` ausente. Los 11 pasaron. Véase [conciliación Engine](../JANOS-R5-3-B835D460C5FB/engine-reconciliation.md).

Nota de representación de rutas. Se sustituyó únicamente el prefijo del directorio personal por `${HOME}`. El texto literal original se conserva en el commit local `6c26f08d10a7245bc03c481fbacea622db4faafb`, blob `1018811d36568f7987c5fac526036c66ef798c18`. Las referencias a los recibos históricos se mantienen.
