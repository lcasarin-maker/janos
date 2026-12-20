# 2BB0854B72F7 — nombres accesibles en Ajustes

Evidencia focal del 20 de diciembre de 2026. La ficha permanece abierta. Este incremento cubre seis estados de los selectores de Ajustes y requiere conciliación e integración posterior. La validación acredita nombres accesibles en el render habitual, incluido el estado deshabilitado de carga; no acredita el resto del criterio global de 2BB ni el escáner de integración.

## Candidatos y ejecución

- Base candidata con la corrección de idioma previamente acreditada: `ce7dc1687923b4cf3d65bcab73a469651bd2b370`.
- Base anterior de integración: `f4813ec1954e2bd3894f2905cd68e062cf574f61`.
- Rojo: `9747d8cf4f173f26447fffaf95982d4030d58a60`, árbol `3edec0c0fb807f90dc440a5e947b6cbb9c0f2647`.
- Verde: `38727045915a8f2a58e33e9f8f0f479bf55bf7b4`, árbol `bcfbccd961187be37ef419b159a7a4cb9a63279b`.
- Font pin de CI `b076417b5880bd4154bd22f00695b1d28c6bea83` (manifest blob `551bb2af9cc2e4d1d7aeec7fcbec89a95f0db690`), comprobación previa 13/13 en verde. Los fixtures renderizan controles sin abrir menús, aceptar opciones, guardar preferencias ni efectuar operaciones externas.

Comando literal común al rojo y al verde:

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --lib settings_ui::tests::settings_dropdown_ -- --test-threads=1 --nocapture
```

Ambos se ejecutaron en la ventana canónica, con `CARGO_BUILD_JOBS=1` y sin acceso de red. Cada ejecución terminó con `POST candidate_exact=True locks=4/4`.

### Control negativo

Wrapper literal `python3 ${HOME}/projects/delfos/tools/heavy_job.py python3 /tmp/janos-luna-2bb-settings-names-validation-20261220.py` (ruta del home normalizada para portabilidad). El Cargo interno devolvió rc101. Su resumen literal fue:

```text
test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 243 filtered out; finished in 0.02s
```

Los seis nombres nominales del verde se ejecutaron y fallaron en el rojo porque el nombre accesible era `None` frente al nombre esperado. Las expectativas fueron `Context window` (normal y cargando), `Effort:`, `When a folder you pick has files`, `Model` y `Picture model`. El parser del wrapper no reconoció las líneas nominales interrumpidas por los mensajes de pánico con `--nocapture`; por ello el recibo mantiene `CHECK red INCONCLUSIVE nominal=0` y rc3 del wrapper. La revisión independiente de la salida sin procesar adjudicó los seis fallos como causales de nomenclatura y Sol autorizó recuperar sólo el verde. El rc3 histórico permanece vigente como resultado del wrapper; no se repitió el rojo.

Artefactos de `/tmp/janos-luna-2bb-settings-names-validation-20261220` (SHA-256):

| Sufijo | SHA-256 |
| --- | --- |
| `.receipts` | `3b63958649ddbf61c50c754dff7c207f6989cae867fb945e2bbc5b5ee8f12bfa` |
| `.log` | `319d7774cbe552302d785be47b2b7d1ae8ae5111de3efd191b3c4a9aeb4fbcce` |
| `.red.log` | `22e710ac0a14836699d18bf8c0be49e618131af8246b4bd2a66476b2b82300d4` |
| `.py` | `9082096ca892512b18bd245e3e9538936da9a8dcc64645df9442a0f2478d7ab9` |

### Control positivo

Wrapper literal `python3 ${HOME}/projects/delfos/tools/heavy_job.py python3 /tmp/janos-luna-2bb-settings-names-green-recovery-20261220.py` (ruta del home normalizada). Cargo y wrapper rc0. Nombres y salida literales:

```text
running 6 tests
test settings_ui::tests::settings_dropdown_context_has_an_accessible_name ... ok
test settings_ui::tests::settings_dropdown_effort_has_an_accessible_name ... ok
test settings_ui::tests::settings_dropdown_existing_files_has_an_accessible_name ... ok
test settings_ui::tests::settings_dropdown_loading_context_is_named_and_disabled ... ok
test settings_ui::tests::settings_dropdown_model_has_an_accessible_name ... ok
test settings_ui::tests::settings_dropdown_picture_model_has_an_accessible_name ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 243 filtered out; finished in 0.03s
```

Artefactos de `/tmp/janos-luna-2bb-settings-names-green-recovery-20261220` (SHA-256):

| Sufijo | SHA-256 |
| --- | --- |
| `.receipts` | `64dcd4d798f387b486ad261eaf7531ab09197574875d1336bb6022d4aafe9fc9` |
| `.log` | `501f4f477a23adaa28e5b9e9442ff566b64f190c7a62c88e009cb9e3700c644a` |
| `.green.log` | `512a1f5468e718e00954331b4d3d5c843f45b810450e6f3c0cb870c5de3acac2` |
| `.py` | `4463b5252eeb41ad801a266623fc8bfb177554c3da710c42dba1e90a71b04eac` |

## Pendientes de integración

La selección estática con `leer_close_checks` y `_affected_dependencies` sobre ambos diffs (`ce7dc168` y `f4813ec1`) devuelve idénticas seis fichas: 60D2AC3B14CA, D4F23D7B7541, 851F1D94C48B, ECB41E094C98, 69B8776618A1 (abiertas) y 666D2176E684 (cerrada). Total 226 declaradas, 218 diferidas, 2 omitidas. La ficha 2BB no entra en esa selección por este delta. No se ejecutaron los controles reservados de Ajustes ni se acredita resultado de escáner. Mantener integración, alcance residual de 2BB y otros controles aplicables pendientes.

## Validación agrupada de presentación — 2026-12-20

Candidato de presentación original `a1ddfdb237d7102b129c800f731d2dafbfaf8dc3`. El descendiente de prueba exclusivamente `b885d685a2cac0f6ec5ff2e06a787087155c44c5` (árbol `038761610d926d6860d5c3da75a11634ee3319d4`) añade nueve líneas en `crates/ui-egui/tests/responsive_settings.rs`: una entrada geométrica que reutiliza el harness y las aserciones de ancho existentes sin invocar Apply ni los callbacks de selección. El producto es idéntico. El candidato de integración preparado sobre `3c2abae3f193a51504ab3391e6937958db3d963a` conserva la versión de presentación anterior a esa prueba adicional; el cambio entre bases concierne únicamente a la ficha 2BB y su evidencia de padding, que se mantienen intactas.

Preflight fuentes 13/13, candados 4/4 libres. Wrapper canónico `nice -n 19 python3 ${HOME}/projects/delfos/tools/heavy_job.py python3 /tmp/janos-luna-ui-presentation-validation-20261220.py --inner`, entorno offline, `CARGO_BUILD_JOBS=1`. Comandos y resúmenes literales:

```text
cargo +stable test --offline --locked -p craft-anything-ui-egui --lib -- --exact updates::tests::esc_closes_the_update_window_after_settings_over_it_but_not_while_installing settings_ui::tests::a_wrapped_row_title_gets_the_height_of_its_lines settings_ui::tests::general_language_combobox_names_its_setting_and_keeps_its_value settings_ui::tests::settings_dropdown_existing_files_has_an_accessible_name settings_ui::tests::settings_dropdown_model_has_an_accessible_name settings_ui::tests::settings_dropdown_effort_has_an_accessible_name settings_ui::tests::settings_dropdown_context_has_an_accessible_name settings_ui::tests::settings_dropdown_picture_model_has_an_accessible_name settings_ui::tests::settings_dropdown_loading_context_is_named_and_disabled --test-threads=1
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 243 filtered out; finished in 0.07s
cargo +stable test --offline --locked -p craft-anything-ui-egui --test responsive_settings -- --exact settings_columns_keep_their_width_in_every_language --test-threads=1
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.64s
```

Lib `rc=0 nominal=9/9 exact=True`; geometría `rc=0 nominal=1/1 exact=True`; wrapper `rc=0`, candados finales 4/4 libres. Artefactos `/tmp/janos-luna-ui-presentation-validation-20261220` (SHA-256):

| Sufijo | SHA-256 |
| --- | --- |
| `.receipts` | `fe1c11ab039677f11a4bb5ddc6db02088b83615d05ed0fbb35a9c60301bb91e9` |
| `.log` | `27af48552fdb817ad818e03498676d649dbd1c03c895ddbb75a5c270a019a2cb` |
| `.lib.log` | `b079226205986d47704fb01d9b7b55116d92c14e2bd5c07b1927ba001375812e` |
| `.geometry.log` | `44e03634af1b7ed4031b1c6512daa3296c5cba96f8899c68f583f2866d3d2413` |

El grupo acredita 10/10 nominales de presentación: cierre de ventana en los estados ejercitados, altura de etiqueta envuelta, nombre accesible y conservación de valores, y geometría de columnas en el harness de idiomas. Es evidencia parcial de UI. No se ejecutaron la suite completa, el escaneo de integración del agregado, ni los controles reservados afectados. La ficha 2BB sigue abierta con todos sus criterios y su evidencia de padding vigentes; la integración queda pendiente de las guardas aplicables.
