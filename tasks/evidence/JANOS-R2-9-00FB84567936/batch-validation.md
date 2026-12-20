# Validación nominal de absorción upstream de replies y refresh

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

Ficha `JANOS-R2-9-00FB84567936`, ROADMAP R2.9, línea 2097. Criterio vigente: no duplicar y verificar replies tras integración; la fuente pide mantener las respuestas guardadas consistentes durante reintentos cambiados, fallos de espera y refresh de conversación. [PR #2516](https://github.com/storytold/craft-anything/pull/2516) y seguimiento [#2520](https://github.com/storytold/craft-anything/pull/2520) fusionadas, commits de merge `6135cd20f1bc757afeb589b00ce728e1f5357d30` y `c85aceaf6cc1029e1f0158a45fbc17aab131ba5e`, ancestros de U.

## UI

Cinco nominales de la suite anterior, líneas 111, 123, 132, 133, 135:

```text
test project::tests::a_failed_conversation_worker_retries_once_and_retains_known_history ... ok
test project::tests::a_replacement_read_keeps_unsaved_rows_until_the_run_adopts_them ... ok
test project::tests::an_answer_refresh_preserves_a_queued_message_until_a_run_adopts_it ... ok
test project::tests::an_answer_save_failure_keeps_the_draft_and_can_be_retried ... ok
test project::tests::attaching_refreshes_replies_saved_after_the_creation_snapshot ... ok
```

Identidad de `crates/ui-egui/src/project.rs` entre U y candidato UI: `aacbdd39a294a2d2bb2df934908804c8a03a4cab`. Acredita conservación de historial conocido y borrador durante fallo/refresh/reintento, y adopción por la conversación habitual.

## Engine y AI

Candidato histórico 83A `7b93b033467ccda1746da3b59b44e47c8c97c51a`, árbol `9c9fabe146f86fa825e159ce82229e30dd6f7cbb`. El subárbol Engine es idéntico a U (`77d2d6fbb1c4af652d4616c25e2e2f7f9947b093`). Comando literal:

```sh
cargo +stable test --offline --locked --workspace -- --test-threads=1
```

rc global 101. Log `/tmp/janos-83a-upstream-validation-20261221.workspace_retry.log`, SHA-256 `2ff901e048869b046aeccb6cc6ecfa899bbe42d3b74bc20faee160dea750d43a`. Nominales de consistencia de replies en biblioteca Engine (líneas 2586–2630). Los once controles agregados en #2520 están presentes y pasan (línea 2586 y bloque 2605–2628); extractos seleccionados de éstos y sus regresiones relacionadas:

```text
test feed::tests::a_failed_new_retry_does_not_block_a_stale_runs_later_events ... ok
test inbox::delivery_tests::a_failed_confirmation_sync_keeps_publication_evidence_for_retry ... ok
test inbox::delivery_tests::a_failed_request_withdrawal_returns_no_answer_and_keeps_publication_for_retry ... ok
test inbox::delivery_tests::a_new_receipt_does_not_confirm_an_older_reply_with_the_same_shown_text ... ok
test inbox::delivery_tests::a_request_tombstoned_before_withdrawal_error_still_hands_out_its_answer_once ... ok
test inbox::delivery_tests::a_transient_confirmation_sync_error_recovers_in_the_same_wait ... ok
test inbox::delivery_tests::a_transient_wait_read_error_recovers_before_delivering_once ... ok
test inbox::delivery_tests::failed_publication_keeps_words_pending_and_a_retry_delivers_them ... ok
test inbox::delivery_tests::finalization_retries_recheck_the_published_answer ... ok
test inbox::delivery_tests::persistent_confirmation_errors_stop_without_handing_out_an_answer ... ok
test inbox::delivery_tests::publication_pairs_a_changed_retry_with_its_current_submission ... ok
test inbox::delivery_tests::separate_requests_keep_both_replies_when_their_writers_loaded_the_same_feed ... ok
```

Biblioteca Engine terminó con salida literal:

```text
test result: FAILED. 1011 passed; 1 failed; 13 ignored; 0 measured; 0 filtered out; finished in 74.57s
```

Las integraciones Engine no llegaron a ejecutarse en ese barrido; estos nominales aprobados no acreditan toda su suite.

Comando AI en el mismo candidato:

```sh
cargo +stable test --offline --locked -p craft-anything-ai -- --test-threads=1
```

rc 0, log `/tmp/janos-83a-upstream-validation-20261221.ai.log`, SHA-256 `1305d4a22f18e2e42598e420b8fe82f709ba20c1a9255b531f118f629fc3fb97`. Recibo común de ambos comandos `/tmp/janos-83a-upstream-validation-20261221.receipts`, SHA-256 `53fb42eb44354b7db31a18ca5373ef3d7428a08b40cdb6517b00143270570c4a`. Línea 507:

```text
test rebuild::feed::tests::a_reply_replaced_before_a_sync_error_stays_visible_but_unconfirmed ... ok
```

Rebuild comparte subárbol Git `9636b74e7b728a29aecea1e388b507491f7829ae` entre U y 83A; blob feed `c7fa86a2cce30c43ffbf5210fecd97000550222c`. Los cambios 83A están en transporte/configuración de los modelos y dependencias de esas rutas; la fixture de sincronización de feed no atraviesa esas rutas. El nominal se reutiliza sin extrapolar la suite AI completa de 83A a U.

## Estado

Los nominales UI, Engine y AI acreditan la consistencia observada durante intentos cambiados, espera fallida y refresh. No se corrió una revisión histórica roja. En esa fase la ficha estaba bloqueada con centinela; la conciliación local posterior consta abajo.

## Conciliación de absorción local

Fecha de ejecución del antecedente: 2026-12-20. Los commits de integración #2516 y #2520, `6135cd20f1bc757afeb589b00ce728e1f5357d30` y `c85aceaf6cc1029e1f0158a45fbc17aab131ba5e`, son ancestros de la base local `6c26f08d10a7245bc03c481fbacea622db4faafb`. Revisión independiente aprobó la reutilización nominal del candidato `5a5991d9ba484ef139642d603a55afbb4ff9acb0`: los archivos UI project.rs, Engine inbox/delivery_tests.rs y feed.rs, AI rebuild/feed.rs, y Cargo.lock son idénticos a la base local. El mecanismo de pruebas es local y sintético.

Comando literal de la línea 4 del log `/tmp/janos-wave-green-reconciled-20261220.log` (SHA256 `61332458371684ce60e78569bb274646b3678b7c02b7d77f6be9a413520212ad`):

```sh
cargo +stable test --offline --no-fail-fast -p craft-anything-analysis -p craft-anything-ai -p craft-anything-engine -p craft-anything-platform -p craft-anything-ui-egui -- --test-threads=1
```

Los 17 nominales listados por el close_check preparado aparecen como PASS en la salida (UI líneas 3153/3162/3168/3169/3171, Engine 1519/1533–1559, AI 528):

```text
test project::tests::a_failed_conversation_worker_retries_once_and_retains_known_history ... ok
test project::tests::a_replacement_read_keeps_unsaved_rows_until_the_run_adopts_them ... ok
test project::tests::an_answer_refresh_preserves_a_queued_message_until_a_run_adopts_it ... ok
test project::tests::an_answer_save_failure_keeps_the_draft_and_can_be_retried ... ok
test project::tests::attaching_refreshes_replies_saved_after_the_creation_snapshot ... ok
test inbox::delivery_tests::publication_pairs_a_changed_retry_with_its_current_submission ... ok
test inbox::delivery_tests::a_transient_confirmation_sync_error_recovers_in_the_same_wait ... ok
test inbox::delivery_tests::persistent_confirmation_errors_stop_without_handing_out_an_answer ... ok
test inbox::delivery_tests::finalization_retries_recheck_the_published_answer ... ok
test inbox::delivery_tests::a_failed_request_withdrawal_returns_no_answer_and_keeps_publication_for_retry ... ok
test inbox::delivery_tests::a_request_tombstoned_before_withdrawal_error_still_hands_out_its_answer_once ... ok
test inbox::delivery_tests::a_transient_wait_read_error_recovers_before_delivering_once ... ok
test inbox::delivery_tests::persistent_access_errors_stop_before_the_question_timeout ... ok
test inbox::delivery_tests::an_unreadable_wait_retires_its_question_without_changing_evidence ... ok
test inbox::delivery_tests::invalid_receipts_fail_without_polling_a_real_wait ... ok
test feed::tests::a_failed_new_retry_does_not_block_a_stale_runs_later_events ... ok
test rebuild::feed::tests::a_reply_replaced_before_a_sync_error_stays_visible_but_unconfirmed ... ok
```

El close_check cuenta los resultados por nombre, exige rc cero de cuatro grupos y excluye resultados de cero pruebas. No se ha ejecutado desde la preparación del cierre. Se reutilizan los nominales locales acreditados por revisión sin afirmar que se ejecutó otra suite. El cierre documental queda condicionado al escaneo de integración y al fast-forward local.

## Admisión documental del cierre

Los commits upstream #2516 y #2520 son ancestros de main local. Los 17 nominales acreditados en `5a5991d9ba484ef139642d603a55afbb4ff9acb0` cubren el criterio y las rutas principales y Cargo.lock son iguales a la base local. Revisión independiente favorable. El candidato documental queda en done condicionado al escaneo de integración, aún pendiente.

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

Nominales de conversación UI (líneas 110, 119, 125, 126 y 128):

```text
test project::tests::a_failed_conversation_worker_retries_once_and_retains_known_history ... ok
test project::tests::a_replacement_read_keeps_unsaved_rows_until_the_run_adopts_them ... ok
test project::tests::an_answer_refresh_preserves_a_queued_message_until_a_run_adopts_it ... ok
test project::tests::an_answer_save_failure_keeps_the_draft_and_can_be_retried ... ok
test project::tests::attaching_refreshes_replies_saved_after_the_creation_snapshot ... ok
```

El código ordinario UI `crates/ui-egui/src/project.rs` permanece idéntico a la base local (blob `48348a505b3c6205129373cad110a8a59f8cf212`); la validación nueva confirma cinco nominales UI. Se reutilizan los nominales Engine y AI ya conciliados sobre la base local, sin extrapolar la suite UI a esos componentes. El escaneo afectado sobre `21b52f27e91e04ec31bd529663e2f4d7042344ea` terminó rc1 por deuda pendiente: 9/9 fichas cerradas verificadas, 2 abiertas positivas y una abierta con fallo esperado, cero CNR. Véanse [comando y recibos](../JANOS-R3-11-62D1930F4E17/batch-validation.md#escaneo-afectado-de-integración-completado). Esta ficha estaba entre las nueve cerradas verificadas. Integración pendiente.
