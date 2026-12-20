# Evidencia de cierre: JANOS-R2-9-8A4267E2F6E9

Base de integración `a9ac111b20fcd83f86ebbdb1c4e7cf483f13240f`. Candidato de producto `e8b6232a133a4af3e463e86778e00eb160f53295`. Las ediciones de cierre son documentación y mantienen el producto sin cambios.

## Control negativo

Las pruebas se ejecutaron sobre la base con las pruebas discriminantes y sin los cambios de producto de la ficha.

SHA `55ee7cc6d0b4fe62430259416937c45b5741a72f`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/ui-egui`, rc 101.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_ui_egui-cf59afba55f992ca --test-threads=1 project_page_changes_builder_through_tool
running 1 test
test project::tests::project_page_changes_builder_through_tool ... FAILED

failures:

---- project::tests::project_page_changes_builder_through_tool stdout ----

thread 'project::tests::project_page_changes_builder_through_tool' (2060667) panicked at crates/ui-egui/src/project.rs:2809:15:
No nodes found matching the query:
By {
    label: "Project builder",
    role: ComboBox,
}

On node:
Node {
    id: NodeId(
[... árbol de accesibilidad omitido ...]
failures:
    project::tests::project_page_changes_builder_through_tool

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 230 filtered out; finished in 0.03s
```

## Verde y suites de componente

Los comandos son las invocaciones reales de libtest sobre los binarios identificados por JSON de Cargo. Se reproducen las líneas literales focales y los totales de la suite, sin duplicar ejecuciones. El entorno de las primeras suites conservó `CARGO_TARGET_DIR=${HOME}/projects/janos/target`, `CARGO_NET_OFFLINE=true`, `CARGO_BUILD_JOBS=1`. La suite UI quitó `CARGO_TARGET_DIR` al ejecutar pruebas.

SHA `e8b6232a133a4af3e463e86778e00eb160f53295`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/ui-egui`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_ui_egui-cf59afba55f992ca --test-threads=1
test project::tests::project_page_changes_builder_through_tool ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 230 filtered out; finished in 0.00s
test result: ok. 230 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.62s
```

El fixture conserva el backend de otro proyecto, verifica cambio mediante la herramienta, persistencia y recarga, vuelta al default y rechazo de una elección inválida. No se ejercitó un servicio externo.

Nota de representación de rutas. Se sustituyó únicamente el prefijo del directorio personal por `${HOME}`. El texto literal original se conserva en el commit local `6c26f08d10a7245bc03c481fbacea622db4faafb`, blob `d6730d8808deae043ef01483c17e7204e1b45861`. Las referencias a los recibos históricos se mantienen.
