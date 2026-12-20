# Evidencia provisional de nombres accesibles en formularios dinámicos

Ficha 2BB0854B72F7. Permanece abierta (P4, idea). Fecha de ejecución 2026-12-20. La comprobación A cubre el formulario dinámico de esquemas, residual de nombres accesibles tras upstream [#2972](https://github.com/storytold/craft-anything/pull/2972) (d03b11f1a7361717001bfb235e186ab22a7fb4e8; issue [#2813](https://github.com/storytold/craft-anything/issues/2813)). Los siete criterios de la ficha conservan su alcance.

## Candidatos y dependencias

- U: `7a7c4017adddccf4f41d9dfefa854d81c30f9e0f`.
- Rojo original A+B: `63280d14c2db637c0d14f3db472c087c1e3f066b`, árbol `a10a4b5471ffe181810f69ad955c1035fdd76db7`.
- Rojo corregido A+B (sólo fixture de fuente síncrona): `31ca9b54cccbfb9fa2f91e673609eb59cc3bca23`, árbol `8aad351568945abc0fd3c4f19784703857260488`.
- Verde A+62D: `3a13c987cd0b39f52d975b716ff8de8115879332`, árbol `18af0ea9a04483781647972a58e33be766f52e1d`. Frente a U sólo cambia `crates/ui-egui/src/schema_form.rs` (blob `3060dd582cd5755831744c79d01235a21645d258`) y la prueba 62D `crates/ui-egui/tests/smoke.rs` (blob `656299ff67af9698e28356da1bd112dcdfe5bd29`). Ambos blobs coinciden con el candidato agrupado anterior. `widgets.rs` conserva el blob U `6623b108618eba33d6537ba433268d72393dec98`.
- Dependencias U y verde idénticas: craft-libs `763a806e44bc8f215d7fdd1e079a8f637abfb678`, egui `399fc6e0ea65059e37de680f11ebbd177bf7d4ff`, Cargo.lock `c34049a9c9410b375ae8342a24cb18fc1f526788`, Cargo.toml `c12ef3c5bfa1d2796a839348997c9b7bbb906d14`.

## A. Control discriminante

Comando focal en los árboles rojo corregido y verde:

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --lib schema_form::tests::enum_controls_are_named_by_their_schema_fields -- --exact --nocapture --test-threads=1
```

La primera ejecución roja A+B llegó a un pánico de fuente U+26A0 antes de comprobar nombres (rc101, INCONCLUSIVE). Se incorporó el proveedor de fuentes síncrono existente sólo al harness, conservando los controles estrictos. Recibos y logs originales (SHA256):

- `/tmp/janos-ui-ab-red-validation-20261221.receipts` — `a12d0727628d7a5032cf64111856588ffa7d2a900e3f30bb8fb168e399c5d46d`.
- `/tmp/janos-ui-ab-red-validation-20261221.a.log` — `fbfcb0d579f8f2d3620e45a864ddc23b4599e78d2ea19b340df232fc5c00c32f`.
- `/tmp/janos-ui-ab-red-validation-20261221.b.log` — `5e1e39637d6a018f28124038f3243e8b1afb039ef0f86e48dde495c47f4cf4f3`.

El rojo corregido registró rc101, 1 prueba ejecutada, y clasificación automática INCONCLUSIVE por el pánico de accesibilidad. Extracto literal:

```text
ComboBox at Some(Rect { x0: 65.0, y0: 8.0, x1: 165.0, y1: 28.0 })
ComboBox at Some(Rect { x0: 65.0, y0: 36.0, x1: 165.0, y1: 56.0 })
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 268 filtered out; finished in 0.05s
```

El diagnóstico literal comienza con «2 widget(s) lack accessible name.» y enumera exactamente esos dos ComboBox. La adjudicación independiente A=RED_EXPECTED identifica el defecto buscado en la vía habitual tras resolver la fuente. Conserva clasificación automática original y adjudicación separadas.

- `/tmp/janos-ui-ab-font-red-validation-20261221.receipts` — `55caee866615de1bbd04f6d321acf22a037ac7c42086c12242360574b9ad0955`.
- `/tmp/janos-ui-ab-font-red-validation-20261221.a.log` — `b5985c346241cd54d56d15a9f4a72cb89b89a2ec14eed855a3313879803d93ce`.
- `/tmp/janos-ui-a-font-red-adjudication-20261221.txt` — `d226b4210db0f55ea4734c1a4d5eee90ee608895c8f1f2245965eef0dc5e5f0d`.

En el verde A+62D, ventana 32997, el mismo comando produjo rc0:

```text
running 1 test
test schema_form::tests::enum_controls_are_named_by_their_schema_fields ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 267 filtered out; finished in 0.04s
```

La fixture ejercita dos selectores de esquema con valores iguales o vacíos, nombres por campo, valores y transición de foco con teclado. El resultado acredita ese caso del formulario en U más el delta A.

- `/tmp/janos-ui-a-62d-font-green-validation-reconciled-20261221.a.log` — `9b75fb9ea38855f5c3cfccc28d5db83bbd753ac669dbfa6affd0aa0094a85a17`.
- `/tmp/janos-ui-a-62d-font-green-validation-reconciled-20261221.receipts` — `f62231d0b8506b80d0191fe9910f8425f89369ae9ad52bce6bfda7a27602d28f`.

Recibo terminal literal: `FINISH focal_pass=2/2 ui_suite=PENDING_NOT_AUTHORIZED clean=1`. La suite UI posterior se registra abajo; candidato separado de main local.

## B. Altura compacta

Comando en el rojo corregido:

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --lib widgets::tests::compact_fields_buttons_and_selectors_share_the_control_height -- --exact --nocapture --test-threads=1
```

Resultado rc0, RED_UNEXPECTED_PASS:

```text
test widgets::tests::compact_fields_buttons_and_selectors_share_the_control_height ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 268 filtered out; finished in 0.03s
```

- `/tmp/janos-ui-b-font-red-validation-20261221.receipts` — `a1441df2196673da9ada31666331ad9872203036a4271c7f3b7fbaf5334536be`.
- `/tmp/janos-ui-b-font-red-validation-20261221.b.log` — `d27034fc6c00d4531ce56a4b69c998c3db6f9677fcd2591933f3a432f453f703`.

La revisión confirma que la fixture ASCII, tema Studio, fuente Figtree, Draft/Small y zoom 1/2 cumple ya la relación geométrica comprobada en U. El defecto queda sin acreditar y el producto B se excluyó del verde A+62D. Se suspendió su desarrollo a la espera de un caso relevante que discrimine el criterio.

## Suite de componente completada

Se ejecutó sobre el mismo candidato `3a13c987cd0b39f52d975b716ff8de8115879332`, árbol `18af0ea9a04483781647972a58e33be766f52e1d`, con el pin de fuentes de CI `b076417b5880bd4154bd22f00695b1d28c6bea83`, blob del manifiesto `551bb2af9cc2e4d1d7aeec7fcbec89a95f0db690`, verificación 13/13 y `CRAFT_FONTS_REQUIRED=1`.

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --no-fail-fast -- --test-threads=1
```

Resultado rc0. Las 19 líneas de resultados del recibo suman 484 PASS, 0 FAIL y 1 ignorada. Dos corresponden a ejecuciones hijas exitosas ya contadas en las 267 pruebas de la suite unitaria. Las 17 secciones superiores suman 482 PASS únicos, 0 FAIL y 1 ignorada. Extractos literales:

```text
test result: ok. 267 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.82s
test result: ok. 185 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.43s
FINISH result=PASS rc=0 bins=19 nominal_pass=10/10 clean=1
```

Recibos SHA256:

- `/tmp/janos-ui-a-62d-standard-font-suite-20261221.log` — `ec817518101d9259ca664dd6dd05f207783f2cdc6433d652bc89ca74df5fb117`.
- `/tmp/janos-ui-a-62d-standard-font-suite-20261221.receipts` — `121b5ce3894bd2e40e3ff2044f3ca44eb031f2fe4453adb0083ec10b1b6fe264`.

Los 10 nominales constan literalmente como `ok`:

```text
test schema_form::tests::enum_controls_are_named_by_their_schema_fields ... ok
test opening_a_text_file_shows_its_kind_in_the_workbench ... ok
test every_focusable_control_on_the_main_screens_has_a_name ... ok
test settings_fits_and_remains_usable_in_each_viewport_and_language ... ok
test with_nothing_to_build_with_start_offers_what_was_found_instead_of_a_dead_end ... ok
test project::tests::a_failed_conversation_worker_retries_once_and_retains_known_history ... ok
test project::tests::a_replacement_read_keeps_unsaved_rows_until_the_run_adopts_them ... ok
test project::tests::an_answer_refresh_preserves_a_queued_message_until_a_run_adopts_it ... ok
test project::tests::attaching_refreshes_replies_saved_after_the_creation_snapshot ... ok
test project::tests::an_answer_save_failure_keeps_the_draft_and_can_be_retried ... ok
```

El nominal de nombres de pantallas principales aporta evidencia de regresión de upstream #2972. El nominal de disponibilidad del constructor aporta evidencia de 143E72BB6073. Los cinco nominales de conversación aportan evidencia de 00FB84567936. Las referencias acreditan exclusivamente esos nominales de esta suite; sus fichas conservan estado y cierre independientes.

## Criterio global pendiente

Quedan B (altura compacta) y cinco criterios sin acreditar: tamaños de enlaces, dimensiones de la barra de título, padding asimétrico, fuentes en DMG de macOS y contraste de controles ([#3129](https://github.com/storytold/craft-anything/issues/3129), abierta). A acredita sólo el residual de nombres en formularios dinámicos. La suite de componente está completada. La integración autorizada, el close_check global y el estado de ficha continúan pendientes.

## Preparación de absorción local (pendiente de ejecutar)

Base local `6c26f08d10a7245bc03c481fbacea622db4faafb` y U comparten blob `6f35bbe62881a10cf26ff8120bb2cb6bb2bd5bc8` de schema_form.rs. Rojo local `a9277d5bedd2cb0a263a398515ac729672f22faf` aplica la prueba 70e5959c; verde `a4b0ba840248ddb1aca8df81b33b889519e3447c` aplica el fix original 9829dd34 con el mismo test. No hay nuevas dependencias. La instalación de fuentes local usa FontDefinitions síncrona propia de theme::install_fonts y el harness existente; no hay proveedor craft-ui asíncrono ni modificación de su política. Debe usarse la provisión de fuentes normal del repositorio. El rojo local necesita fallar por nombres ausentes o equivalencia causal, no por fuentes/compilación. Alcance exclusivo A; ficha agregada permanece abierta.

Candidato de producto local `a4b0ba840248ddb1aca8df81b33b889519e3447c`. Validación local y escaneo de integración pendientes.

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

### A. Control discriminante local

Rojo test-only `a9277d5bedd2cb0a263a398515ac729672f22faf`, árbol `2eb0f0225605a8d1dddf5da1770fd7492f3a1513`, pin de fuentes igual al verde. Comando:

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --lib schema_form::tests::enum_controls_are_named_by_their_schema_fields -- --exact --test-threads=1 --nocapture
```

rc101; log, líneas 26–35 y 354:

```text
running 1 test
test schema_form::tests::enum_controls_are_named_by_their_schema_fields ...
No nodes found matching the query:
By {
    label: "first",
    role: ComboBox,
}
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 234 filtered out; finished in 0.02s
```

El árbol de accesibilidad del rojo muestra dos ComboBox con valor `fast` y sin nombre (líneas 208 y 321). El fallo discrimina precisamente el nombre por campo. Log `/tmp/janos-local-ui-a-red-20261220.log`, SHA-256 `ab9b435a7500523f8fd33059da52d6e01890323fe057e27a53341cc40344b468`; recibo `/tmp/janos-local-ui-a-red-20261220.receipts`, SHA-256 `0c5c7d1383b70ff80f9be823f6c7f75c4c058da8857c8ddc1c03a02035edf3df`.

Positivo en la suite verde, línea 161:

```text
test schema_form::tests::enum_controls_are_named_by_their_schema_fields ... ok
```

El delta local acredita A, limitado a nombres accesibles del formulario dinámico. B permanece suspendido por el control negativo inesperadamente verde anterior; los otros criterios de la ficha siguen pendientes. El escaneo afectado sobre `21b52f27e91e04ec31bd529663e2f4d7042344ea` terminó rc1 por deuda pendiente: 9/9 fichas cerradas verificadas, 2 abiertas positivas y una abierta con fallo esperado, cero CNR. Véanse [comando y recibos](../JANOS-R3-11-62D1930F4E17/batch-validation.md#escaneo-afectado-de-integración-completado). La única ficha abierta con fallo esperado es 2BB; el centinela agregado continúa reflejando criterios restantes. Integración pendiente del delta A; la ficha permanece abierta.

## Apéndice: D. Márgenes asimétricos (candidato local)

Ejecutado 2026-12-20. Verde `17186027e18f11cf7781d366a37d9d1d760ff19f`, árbol `29a6248db6da2b7b2c8bac9867adb1d1e0d749d5`; rojo test-only `d6e47340bcac57069ae8029373abd2f94df68d67`, árbol `689cdb44c8b1ed1c5259ff1bbc01e90d6152448a`. Pin de fuentes `b076417b5880bd4154bd22f00695b1d28c6bea83`, lock `01433e4475ac4563a4276c4a46c0e972d86fa613` en ambos. Este grupo incluye también la corrección independiente de enlaces accesibles.

### D. Control discriminante sobre el candidato rojo

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --lib -- --exact widgets::tests::a_text_link_exposes_its_name_and_supports_keyboard_and_pointer_activation theme::tests::screens_take_sizes_and_colours_from_the_scale --test-threads=1 --nocapture
```

Cargo rc101, dos pruebas fallidas. Salida literal del nominal D (extracto de líneas 27–35) y del resumen:

```text
test theme::tests::screens_take_sizes_and_colours_from_the_scale ...
use the theme's scale (`space`, `pad`, the text sizes, `Tokens`):
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 242 filtered out; finished in 0.02s
```

La aserción identifica seis márgenes asimétricos literales en `workbench.rs`, `sidebar.rs` y `prompt_box.rs`. El instrumento inicial consignó rc4 por su adjudicación nominal; la revisión independiente confirmó que ambos rojos fueron causales. El recibo verde registra `RED_ADJUDICATION value=INDEPENDENT_REVIEW_BOTH_RED_CAUSAL` y `original_wrapper_rc=4 original_cargo_rc=101`.

- Log `/tmp/janos-main3bc-ui-validation-20261220.red.log`, SHA-256 `3830d2a7e897b08b077559bf76bcdf624250e7b0be41631848940411176ef312`.
- Recibo `/tmp/janos-main3bc-ui-validation-20261220.receipts`, SHA-256 `f70aea295d93706ab3c769d4abe50a4665f5f6f5001596dfdc56b10e279a267f`.

### D. Positivo y suite de componente

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --no-fail-fast -- --test-threads=1
```

rc0. Las 16 líneas de resumen suman 453 PASS, 0 fallos y 1 ignored; una ejecución hija aparece también en la sección de biblioteca. Las 15 secciones superiores suman 452 PASS únicos, 0 fallos y 1 ignored. Los 11 nominales del grupo pasan. Resultado literal del nominal D, línea 216:

```text
test theme::tests::screens_take_sizes_and_colours_from_the_scale ... ok
```

- Log `/tmp/janos-main3bc-ui-validation-green-20261220.suite.log`, SHA-256 `91b5046816e313417dd985c8707e1851f595852a4d010a9a3d2fb47bc775fb50`.
- Recibo `/tmp/janos-main3bc-ui-validation-green-20261220.receipts`, SHA-256 `266adc7668f7424ed0d512231f56ac366d80707220943aa99fcc5497fb6c51ac`.

El mismo recibo registra `FINISH suite=0 nominals=0 fmt=1 layers=0 locks=0 secrets=0 clean=0` y `FMT baseline=38 current=38 matched=38 novel=0`. La comparación de formato atribuye los 38 avisos a la base; su comprobación global mantiene rc1.

### Alcance acreditado de D

En `theme.rs` se amplía el control existente para detectar márgenes literales en las pantallas inspeccionadas y se concentran las seis agrupaciones de valores en tokens usados por `theme::pad`. El diff preserva exactamente las entradas de los cuatro márgenes (izquierda, derecha, superior, inferior):

| Escena | Antes y después |
|---|---|
| Prompt | 16, 10, 14, 10 |
| Adjunto del prompt | 8, 2, 2, 2 |
| Sidebar vacío | 12, 8, 2, 2 |
| Rail del workbench | 4, 8, 10, 8 |
| Inspector del workbench | 8, 10, 10, 8 |
| Consola del workbench | 8, 10, 4, 8 |

El rojo y el verde acreditan la eliminación de esos márgenes dispersos y la regresión del uso de tokens en las pantallas inspeccionadas. La equivalencia de entradas y de aplicación a cada frame está comprobada por lectura del diff. Queda pendiente una medición comparativa de geometría o validación visual de esas escenas. La integración del candidato sigue pendiente. El criterio global de 2BB y su centinela permanecen abiertos; este apéndice sólo documenta el avance de D y conserva el estado de los otros criterios.
