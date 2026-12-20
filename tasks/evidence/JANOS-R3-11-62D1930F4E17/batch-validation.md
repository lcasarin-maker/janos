# Evidencia provisional de presentación de objetivos de texto

Ficha 62D1930F4E17, bloqueada P3 (idea). Fecha de ejecución 2026-12-20. Criterio de ficha: identificar objetivos Text en la vía habitual del Engine y mostrarlos en la aplicación. Upstream [#1490](https://github.com/storytold/craft-anything/pull/1490) fusionada y [#1494](https://github.com/storytold/craft-anything/pull/1494) cerrada sin merge son referencias de absorción. La evidencia nominal corresponde a U y a un candidato separado de main local.

## Candidatos y dependencias

- U: `7a7c4017adddccf4f41d9dfefa854d81c30f9e0f`.
- Verde A+62D: `3a13c987cd0b39f52d975b716ff8de8115879332`, árbol `18af0ea9a04483781647972a58e33be766f52e1d`. Delta de 62D exclusivamente fixture en `crates/ui-egui/tests/smoke.rs`, blob `656299ff67af9698e28356da1bd112dcdfe5bd29`. La otra ruta delta de U pertenece a A, formulario dinámico.
- Dependencias U y verde idénticas: craft-libs `763a806e44bc8f215d7fdd1e079a8f637abfb678`, egui `399fc6e0ea65059e37de680f11ebbd177bf7d4ff`, Cargo.lock `c34049a9c9410b375ae8342a24cb18fc1f526788`, Cargo.toml `c12ef3c5bfa1d2796a839348997c9b7bbb906d14`.

## Presentación UI

Comando focal en verde exacto, ventana 32997:

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --test smoke opening_a_text_file_shows_its_kind_in_the_workbench -- --exact --nocapture --test-threads=1
```

Resultado rc0:

```text
running 1 test
test opening_a_text_file_shows_its_kind_in_the_workbench ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.07s
```

La fixture sintética abre primero un archivo binario con extensión .md y observa «A file we don't recognise yet», después abre texto con la misma extensión y observa «A text file (notes, source code or settings)» en Workbench; comprueba también que la descripción anterior deja de mostrarse. Usa la vía habitual. El escenario distingue clasificación y presentación; U ya incorpora el producto, por lo que este positivo de absorción carece de un rojo histórico ejecutado.

- `/tmp/janos-ui-a-62d-font-green-validation-reconciled-20261221.62d.log` — SHA256 `c86aaaaf2e39dfcc13c273b2d0421bf410488436234f867494993596681d7ff9`.
- `/tmp/janos-ui-a-62d-font-green-validation-reconciled-20261221.receipts` — SHA256 `f62231d0b8506b80d0191fe9910f8425f89369ae9ad52bce6bfda7a27602d28f`.

Recibo terminal literal: `FINISH focal_pass=2/2 ui_suite=PENDING_NOT_AUTHORIZED clean=1`.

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

La suite registra de nuevo el nominal de 62D:

```text
test opening_a_text_file_shows_its_kind_in_the_workbench ... ok
```

El inventario nominal completo (10/10) y las referencias de regresión #2972, 143E72BB6073 y 00FB84567936 constan en [el recibo de 2BB](../JANOS-R2-9-2BB0854B72F7/batch-validation.md#suite-de-componente-completada). Su alcance se limita a esos nominales.

## Engine. Reutilización del resultado nominal

Candidato previo 83A `7b93b033467ccda1746da3b59b44e47c8c97c51a`, árbol `9c9fabe146f86fa825e159ce82229e30dd6f7cbb`. U, este candidato y el verde A+62D comparten exactamente el árbol de Engine `77d2d6fbb1c4af652d4616c25e2e2f7f9947b093`. Blob del test y ruta ordinaria `crates/engine/src/tools/session_tools.rs` en U y verde `9617b3e71c2e5ef5cceb234a34f62a3555661c6f`. Frente a U, 83A modificaba AI y añadía la dependencia directa AI craft-image-codecs al lockfile. La revisión independiente autorizó reutilizar el resultado nominal de Engine con esta identidad de código y del pin U.

Comando original de la ventana 83A:

```sh
cargo +stable test --offline --locked --workspace -- --test-threads=1
```

Resultado global rc101. El resultado nominal literal del Engine, en línea 3364 del log, es:

```text
test tools::session_tools::tests::text_targets_are_named_in_open_list_and_triage ... ok
```

Subsección Engine literal:

```text
test result: FAILED. 1011 passed; 1 failed; 13 ignored; 0 measured; 0 filtered out; finished in 74.57s
```

La comprobación nominal usa apertura, listado y clasificación habituales con texto y binario sintéticos. La identidad del test y código acredita su reutilización conforme a revisión. El resultado global conserva rc101.

- `/tmp/janos-83a-upstream-validation-20261221.workspace_retry.log` — SHA256 `2ff901e048869b046aeccb6cc6ecfa899bbe42d3b74bc20faee160dea750d43a`.
- `/tmp/janos-83a-upstream-validation-20261221.receipts` (líneas 24–25) — SHA256 `53fb42eb44354b7db31a18ca5373ef3d7428a08b40cdb6517b00143270570c4a`.

La suite UI está completada. Pendientes la integración autorizada en la rama local y comprobación final de cierre. Los estados de ficha y backlog permanecen intactos.

## Preparación de absorción local (pendiente de ejecutar)

El commit fusionado #1490 `11d0042272d7b141b965e0257df2b7fb5374a222` es ancestro de `6c26f08d10a7245bc03c481fbacea622db4faafb`. Los blobs `target.rs` (`570ee8f08f82b4f962fdbbc9bfb65c388379e62a`) y `tools/session_tools.rs` (`9617b3e71c2e5ef5cceb234a34f62a3555661c6f`) coinciden con U. El mismo nominal Engine consta en el log local B9C línea 1872, con diferencias en Engine limitadas a questions.rs y sin cambio de dependencias. Su traslado de evidencia requiere dictamen. El nuevo control UI local `6f758fe8677b8abe81db6592e9dd7d6fe4a400b7` aplica el hunk de `00a1891cdc398a2de725feb3042e727b03986d1a` sin cambios, usando el harness habitual de egui 0.36. Es absorción, sin rojo histórico acreditado. Close_check de dos nominales preparado, no ejecutado.

Log previo `/tmp/janos-priority-b9c-validation-20261221.components.log`, SHA256 `25fe87d4b145022a941466669b39c0d8b8e2ad64014097cf1eac9aa8a9be791e`. Se conserva su resultado global y no se declara PASS de suite en main por el nominal.

Candidato de producto local `a4b0ba840248ddb1aca8df81b33b889519e3447c`. Validación del candidato UI local y escaneo de integración pendientes.

El candidato local histórico `5a5991d9ba484ef139642d603a55afbb4ff9acb0` también ejecutó el nominal Engine (línea 2349, `test tools::session_tools::tests::text_targets_are_named_in_open_list_and_triage ... ok`). Los blobs de target.rs, session_tools.rs y Cargo.lock no cambiaron entre ese candidato y la base local. Log `/tmp/janos-wave-green-reconciled-20261220.log`, SHA256 `61332458371684ce60e78569bb274646b3678b7c02b7d77f6be9a413520212ad`, mismo comando agrupado documentado en el recibo 143E. El cierre sigue pendiente del nominal UI local y el escaneo.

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

Nominal de la vía de presentación Text en la sección smoke, línea 471:

```text
test opening_a_text_file_shows_its_kind_in_the_workbench ... ok
```

La fixture local abre texto sintético y binario con la misma extensión y verifica el cambio de clasificación mostrado en Workbench. `crates/ui-egui/tests/smoke.rs` en el verde tiene blob `e4b80c5d7a734406bc7ab149232b4b0345c326e2`. La suite confirma la presentación en la versión local; se reutiliza el control Engine ya conciliado para la clasificación. Escaneo afectado completado en el apartado siguiente. Integración pendiente.

## Escaneo afectado de integración completado

Candidato exacto medido `21b52f27e91e04ec31bd529663e2f4d7042344ea`, árbol `7344271b1d17a1fdc4f7b01c38a40c6f2b3c889e`. Base `6c26f08d10a7245bc03c481fbacea622db4faafb`, pin de fuentes `b076417b5880bd4154bd22f00695b1d28c6bea83`. Ejecución 2026-12-20 06:47:44–07:03:31 (UTC−06:00), rc1 por deuda pendiente, árbol limpio.

```sh
python3 ~/projects/delfos/skills/debt/scan.py --afectado 6c26f08d10a7245bc03c481fbacea622db4faafb --paralelo 4 --timeout-close-check 900 --json-summary /tmp/janos-local-absorption-affected-summary-20261220.json
```

Extracto literal del resumen, líneas 230–238:

```text
  close_check de fichas             0 por cierres que ya no pasan  (12 fichas con close_check, 0 sin close_check)
       2 PASA CON LA FICHA ABIERTA (no suman: la ficha ya cuenta; o está hecha y hay que cerrarla verificando, o el close_check no mide su sujeto)
           JANOS-R3-11-62D1930F4E17  (tasks/backlog/JANOS-R3-11-62D1930F4E17.md)
           JANOS-R3-12-7AABF741BFEE  (tasks/backlog/JANOS-R3-12-7AABF741BFEE.md)
       0 CERRADA QUE YA NO PASA (suman, una por ficha)
       1 abiertas con close_check que falla como se espera (solo se cuentan); 0 sin poder medirse (van a COULD_NOT_RUN)
  temis backlog_verifier        ES la fuente «close_check de fichas»: 9 done (9 verificadas, 0 fallidas, 0 sin medir)
  auditoría nativa de cierres   ES la fuente «close_check de fichas»: 9 done (9 verificadas, 0 fallidas, 0 sin medir)
```

Recibos SHA-256:

- `/tmp/janos-local-absorption-affected-20261220.log` — `41b562cbd734a9f498f9e1a0ff0d51eac9c54812d26d9dd9dfe44a1524d60d9c`.
- `/tmp/janos-local-absorption-affected-20261220.receipts` — `c11d9d6ee66edb091031e42d87a3dc12aae4db6cb84a14d23b2469c2c2119c8e`.
- `/tmp/janos-local-absorption-affected-summary-20261220.json` — `fed17e9b25e8ab7bf9fc079b9a108251667a6c3e0c213769a1c9edde669b1f45`.

El JSON identifica 62D y 7AAB como las dos fichas abiertas que pasan, sin cierres fallidos ni controles sin medir. La única ficha abierta que falla según la selección es 2BB, cuyo centinela refleja criterio agregado incompleto. Las 213 diferidas al nocturno y una omitida delimitan la cobertura. Total pendiente 203 en el instante medido, antes de formalizar 62D y 7AAB y agregar el cierre documental F96 (evaluado por separado). El escaneo publica resúmenes por ficha; no se le atribuye stdout individual de los nominales.

62D acredita la comprobación compuesta del Engine y presentación UI local. Cierre formal preparado en un descendiente documental, sin modificación de producto o de los comandos. Integración pendiente.
