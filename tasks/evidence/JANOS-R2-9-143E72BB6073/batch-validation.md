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

Nominal de absorción 1/1 en suite de componente UI aprobada. Sin ejecución histórica roja. La ficha sigue bloqueada y el close_check centinela se conserva. Pendientes revisión de evidencia, conciliación upstream, escaneo afectado e integración.
