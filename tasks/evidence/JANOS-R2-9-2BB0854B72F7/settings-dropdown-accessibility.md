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


## Evidencia adicional de presentación — 2026-12-20

Smoke About ejecutado sobre `b885d685a2cac0f6ec5ff2e06a787087155c44c5` (árbol `038761610d926d6860d5c3da75a11634ee3319d4`), con producto idéntico al candidato `4bfd692338e250a0585bc7dc06470d88312f3928` (árbol `bbce3d0b429fa641122ade91531c947b1a894d7d`). Se conservó fuera del candidato de integración la prueba geométrica adicional.

Comando literal:
```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --test smoke -- --exact settings_about_shows_the_apps_version --test-threads=1
```

Resultado literal (rc 0):
```text
test settings_about_shows_the_apps_version ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.06s
```

Preflight de fuentes 13/13, cuatro candados canónicos libres al inicio y al término. Recibo terminal rc 0. Artefactos locales (SHA-256):

- `/tmp/janos-luna-ui-about-smoke-20261220.log`: `3c265945921bc8647369e6f9cab83eb934825ec39ebddce5e8d1f70ac9986c6f`.
- `/tmp/janos-luna-ui-about-smoke-20261220.smoke.log`: `a34d424e694ca926656cbb8f56f104ce5f1cf89592974d068e6d3e6f75ebad85`.
- `/tmp/janos-luna-ui-about-smoke-20261220.receipts`: `86fbffd48e11ff551d1c083b29e186b2e9a4f91da0a70faad5b5b73d1c8a8341`.

Updates, según dictamen independiente, reutiliza exclusivamente este nominal observado en `17186027e18f11cf7781d366a37d9d1d760ff19f` (árbol `29a6248db6da2b7b2c8bac9867adb1d1e0d749d5`):
```text
test updates::tests::available_release_is_shown_but_never_installed_without_confirmation ... ok
```

Comando original de la ejecución histórica: `cargo +stable test --offline --locked -p craft-anything-ui-egui --no-fail-fast -- --test-threads=1`. Recibo de esa ejecución rc 0. El log `/tmp/janos-main3bc-ui-validation-green-20261220.suite.log:235` tiene SHA-256 `91b5046816e313417dd985c8707e1851f595852a4d010a9a3d2fb47bc775fb50`; su recibo `/tmp/janos-main3bc-ui-validation-green-20261220.receipts`, SHA-256 `266adc7668f7424ed0d512231f56ac366d80707220943aa99fcc5497fb6c51ac`.

Identidad de blobs entre el candidato histórico, el candidato con prueba geométrica y el candidato de integración:

| Ruta | Blob Git |
| --- | --- |
| `crates/ui-egui/src/updates.rs` | `d201434523665b6268a057bb979d3d7ef85c885e` |
| `crates/ui-egui/tests/smoke.rs` | `e4b80c5d7a734406bc7ab149232b4b0345c326e2` |
| `Cargo.lock` | `01433e4475ac4563a4276c4a46c0e972d86fa613` |

Balance del candidato: 11 focales actuales PASS (10 de la sección anterior y el smoke About) y un nominal histórico Updates reutilizado. Las guardas reservadas y el escaneo de integración siguen pendientes. El candidato no tiene una suite completa acreditada y 2BB permanece abierta.

## Decisión de integración local excepcional

El operador autorizó expresamente el desbloqueo de la integración local excepcional
del candidato de presentación `7d6c663ed5b61dd2ec98786d68a4f7085264761a`,
árbol `aeeb3dd527a1d09761b2edab8c31b7ec8237025b`, con base
`cd32f43a01695f93c25a097e9ab98c31b8c924fd`. La autorización queda limitada
a ese lote local; la integración y el dictamen del delta documental siguen pendientes.

La selección estática comprende 226 fichas declaradas, con 13 seleccionadas,
211 diferidas y 2 omitidas. Las siguientes 13 fichas tienen controles de
integración sin acreditar para el candidato. Se conserva su estado registrado.

| Ficha | Estado |
| --- | --- |
| JANOS-R2-2-D4F23D7B7541 | open |
| JANOS-R2-9-2BB0854B72F7 | open |
| JANOS-R2-9-851F1D94C48B | open |
| JANOS-R2-9-BD85E1C9627F | open |
| JANOS-R2-9-C84102904394 | open |
| JANOS-R2-9-DC1568AF9D9D | open |
| JANOS-R5-4-69B8776618A1 | open |
| JANOS-R5-5-1F96F8330DEF | open |
| JANOS-R2-10-60D2AC3B14CA | blocked |
| JANOS-R5-1-0C19B3190A2E | blocked |
| JANOS-R5-3-ECB41E094C98 | blocked |
| JANOS-R2-9-8A4267E2F6E9 | done |
| JANOS-R5-4-666D2176E684 | done |

Los 11 focales actuales PASS y el nominal histórico Updates reutilizado
constituyen la evidencia de comportamiento disponible, con los alcances
descritos en secciones anteriores. La comprobación de componentes completa
y el escaneo afectado de integración permanecen pendientes de acreditar.
La excepción local no acredita un resultado adicional, no cambia los estados,
los controles de cierre ni los centinelas y mantiene 2BB abierta.
La autorización no comprende publicación remota.
