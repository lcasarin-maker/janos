# Evidencia de cierre: JANOS-R2-9-189DBD1C0B51

Base de integración `a9ac111b20fcd83f86ebbdb1c4e7cf483f13240f`. Candidato de producto `e8b6232a133a4af3e463e86778e00eb160f53295`. Las ediciones de cierre son documentación y mantienen el producto sin cambios.

## Naturaleza de la ficha

La ficha reclama cobertura extremo a extremo del flujo ya implementado. Se acredita con fixture local, transcripción del otro modo, captura, mensaje y vuelta a Study; no había defecto de producto que exigiera rojo conductual.

## Verde y suites de componente

Los comandos son las invocaciones reales de libtest sobre los binarios identificados por JSON de Cargo. Se reproducen las líneas literales focales y los totales de la suite, sin duplicar ejecuciones. El entorno de las primeras suites conservó `CARGO_TARGET_DIR=${HOME}/projects/janos/target`, `CARGO_NET_OFFLINE=true`, `CARGO_BUILD_JOBS=1`. La suite UI quitó `CARGO_TARGET_DIR` al ejecutar pruebas.

SHA `f7acc444ae0b2c24f411b4b5428c9da6752f4647`, cwd `/tmp/janos-normal-validate-20261219/crates/ai`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_ai-120cdd9b7fd60e80 --test-threads=1
test rebuild::tests::api_followup_after_mode_switch_studies_capture ... ok
test result: ok. 964 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 84.59s
```

Nota de representación de rutas. Se sustituyó únicamente el prefijo del directorio personal por `${HOME}`. El texto literal original se conserva en el commit local `6c26f08d10a7245bc03c481fbacea622db4faafb`, blob `6cede176852bf2ad2895aa05ff67785aee8c4914`. Las referencias a los recibos históricos se mantienen.
