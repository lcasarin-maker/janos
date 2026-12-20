# Evidencia provisional de nombres accesibles en formularios dinámicos

Ficha 2BB0854B72F7. Permanece abierta (P4, idea). Fecha 2026-12-21. La comprobación A cubre el formulario dinámico de esquemas, residual de nombres accesibles tras upstream [#2972](https://github.com/storytold/craft-anything/pull/2972) (d03b11f1a7361717001bfb235e186ab22a7fb4e8; issue [#2813](https://github.com/storytold/craft-anything/issues/2813)). Los siete criterios de la ficha conservan su alcance.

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

Recibo terminal literal: `FINISH focal_pass=2/2 ui_suite=PENDING_NOT_AUTHORIZED clean=1`. Suite UI pendiente, candidato separado de main local.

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

## Criterio global pendiente

Quedan B (altura compacta) y cinco criterios sin acreditar: tamaños de enlaces, dimensiones de la barra de título, padding asimétrico, fuentes en DMG de macOS y contraste de controles ([#3129](https://github.com/storytold/craft-anything/issues/3129), abierta). A acredita sólo el residual de nombres en formularios dinámicos. Quedan la suite de componente y la integración autorizada; el close_check global y el estado de ficha continúan pendientes.
