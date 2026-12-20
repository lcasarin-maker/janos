# Validación nominal de absorción upstream de fixture builder

Fecha de ejecución: 2026-12-20. U = `7a7c4017adddccf4f41d9dfefa854d81c30f9e0f`. Candidato validado UI `3a13c987cd0b39f52d975b716ff8de8115879332`, árbol `18af0ea9a04483781647972a58e33be766f52e1d`. Su diff respecto de U contiene sólo `schema_form.rs` (control de nombres accesibles) y un test nuevo e independiente al final de un bloque de `tests/smoke.rs` (Text). Las rutas productivas de las pruebas de esta ficha y sus cuerpos originales se conservan.

Comando literal del recibo:

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --no-fail-fast -- --test-threads=1
```

Pin CI de fuentes `b076417b5880bd4154bd22f00695b1d28c6bea83`, 13/13 recursos verificados, `CRAFT_FONTS_REQUIRED=1`. rc 0. Log `/tmp/janos-ui-a-62d-standard-font-suite-20261221.log`, SHA-256 `ec817518101d9259ca664dd6dd05f207783f2cdc6433d652bc89ca74df5fb117`; recibo `/tmp/janos-ui-a-62d-standard-font-suite-20261221.receipts`, SHA-256 `121b5ce3894bd2e40e3ff2044f3ca44eb031f2fe4453adb0083ec10b1b6fe264`. 482 PASS únicos, 0 fallos, 1 ignored en 17 secciones superiores; 484 PASS al incluir las dos ejecuciones hijas exitosas ya contadas en la biblioteca.

```text
FINISH result=PASS rc=0 bins=19 nominal_pass=10/10 clean=1
```

## Fuente y criterio

Ficha `JANOS-R2-9-143E72BB6073`, ROADMAP R2.9, línea 2470. Criterio vigente: «Titular ejecuta y acredita humo sin discovery real». [PR #773](https://github.com/storytold/craft-anything/pull/773) fusionada; commit `686f3429e1b50a6969a85c6e2a2828a1f38540cd`, ancestro de U.

## Resultado relevante

Nominal en `crates/ui-egui/tests/smoke.rs`, línea 573 del log de la suite:

```text
test with_nothing_to_build_with_start_offers_what_was_found_instead_of_a_dead_end ... ok
test result: ok. 185 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.43s
```

El harness establece backends vacíos y resultado vacío de discovery. Marca discovery en curso antes de pulsar Start desde la ruta habitual; comprueba el modal y luego inyecta un resultado simulado para comprobar la selección y disponibilidad. No requiere instalar ni detectar un agente real. El único hunk de smoke de 3a13c987 introduce otra prueba; el cuerpo original del nominal es el de U. Blob smoke U `ad4a89acf8536cdc5a56b7b10d8abdf868988084`, candidato `656299ff67af9698e28356da1bd112dcdfe5bd29`.

## Estado

Nominal de absorción 1/1 en suite de componente UI aprobada. Sin ejecución histórica roja. En esa fase la ficha estaba bloqueada con centinela; la conciliación local posterior consta abajo.

## Conciliación de absorción local

El commit fusionado #773 `686f3429e1b50a6969a85c6e2a2828a1f38540cd` es ancestro de `6c26f08d10a7245bc03c481fbacea622db4faafb`. Cuerpo completo de `with_nothing_to_build_with_start_offers_what_was_found_instead_of_a_dead_end` idéntico a U. El nominal aparece también en el log del candidato local B9C, línea 2930. B9C modifica rutas UI comunes, por lo que el resultado no se atribuye automáticamente a main; el antecedente local acreditado abajo permite atribución adicional. No hay modificación de producto para esta ficha. Close_check preparado, no ejecutado.

Log previo `/tmp/janos-priority-b9c-validation-20261221.components.log`, SHA256 `25fe87d4b145022a941466669b39c0d8b8e2ad64014097cf1eac9aa8a9be791e`. Se conserva su resultado global y no se declara PASS de suite en main por el nominal.

Candidato de producto local `a4b0ba840248ddb1aca8df81b33b889519e3447c`. Validación del grupo local y escaneo de integración pendientes.

Revisión independiente: el candidato local histórico `5a5991d9ba484ef139642d603a55afbb4ff9acb0` ya ejecutó el nominal (línea 3564, `test with_nothing_to_build_with_start_offers_what_was_found_instead_of_a_dead_end ... ok`). Smoke, rutas de la prueba y Cargo.lock permanecen idénticos a la base local. Log `/tmp/janos-wave-green-reconciled-20261220.log`, SHA256 `61332458371684ce60e78569bb274646b3678b7c02b7d77f6be9a413520212ad` (la línea 4 registra `cargo +stable test --offline --no-fail-fast -p craft-anything-analysis -p craft-anything-ai -p craft-anything-engine -p craft-anything-platform -p craft-anything-ui-egui -- --test-threads=1`). Evidencia nominal reutilizable según revisión, cierre documental preparado, condicionado al escaneo de integración.

## Admisión documental del cierre

El commit upstream `686f3429e1b50a6969a85c6e2a2828a1f38540cd` (#773) es ancestro de main local. El resultado nominal en `5a5991d9ba484ef139642d603a55afbb4ff9acb0`, línea 3564 del log del lote, acredita el comportamiento con las rutas y Cargo.lock iguales a la base local. Revisión independiente favorable. El candidato documental queda en done condicionado al escaneo de integración, que aún no se ha ejecutado.

## Apéndice: validación de componente sobre el candidato local

Ejecutado 2026-12-20. Composición local `21b52f27e91e04ec31bd529663e2f4d7042344ea`, árbol `7344271b1d17a1fdc4f7b01c38a40c6f2b3c889e`, base `6c26f08d10a7245bc03c481fbacea622db4faafb`, con egui 0.36. Pin de fuentes `b076417b5880bd4154bd22f00695b1d28c6bea83`.

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --no-fail-fast -- --test-threads=1
```

rc0, árbol limpio. 16 líneas de resumen suman 444 PASS, 0 fallos, 1 ignored; una línea pertenece a un hijo cuyo éxito se cuenta también en las 234 pruebas de biblioteca. Las 15 secciones superiores suman 443 PASS únicos, 0 fallos, 1 ignored. Resultados literales relevantes:

```text
test result: ok. 234 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 25.62s
test result: ok. 181 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.80s
```

- Log `/tmp/janos-local-ui-composition-green-20261220.log`, SHA-256 `e907ca8dc112dfe598a2ce53c1f28263a52d9d9fd2f0cf0a47f5a2c268f8a973`.
- Recibo `/tmp/janos-local-ui-composition-green-20261220.receipts`, SHA-256 `bf69869bdd019621c5ab270fc0dd52b6511f2c6871bd0886318192695c67d42a`.

Nominal de humo de builder en la sección smoke, línea 523:

```text
test with_nothing_to_build_with_start_offers_what_was_found_instead_of_a_dead_end ... ok
```

La suite local confirma el resultado histórico de esta fixture sin discovery real, desde la aplicación habitual. El escaneo afectado sobre `21b52f27e91e04ec31bd529663e2f4d7042344ea` terminó rc1 por deuda pendiente: 9/9 fichas cerradas verificadas, 2 abiertas positivas y una abierta con fallo esperado, cero CNR. Véanse [comando y recibos](../JANOS-R3-11-62D1930F4E17/batch-validation.md#escaneo-afectado-de-integración-completado). Esta ficha estaba entre las nueve cerradas verificadas. Integración pendiente.
