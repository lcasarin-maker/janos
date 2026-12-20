# Validación nominal de absorción upstream de archive y NIB

Fecha de ejecución: 2026-12-20. Base upstream verificada: `7a7c4017adddccf4f41d9dfefa854d81c30f9e0f` (U).

Candidato común de positivos: `da0db397c5ff23dd9dba445469c98d6dc1cf5725`, árbol `77852375d42b94cda3b5c79836789236a89348f5`, cuyo único delta respecto de U es la instrumentación de prueba de 7AAB en `crates/analysis/src/js_source.rs`. Cargo.toml y Cargo.lock conservan los blobs de U, `c12ef3c5bfa1d2796a839348997c9b7bbb906d14` y `c34049a9c9410b375ae8342a24cb18fc1f526788`.

Ventana agrupada 61862. Recibo literal `/tmp/janos-7aab-118d-6383-validation-20261221.receipts`, SHA-256 `fc1badeb220f1aecadd194d7bd628ba98cb616be9d81965bd21fd517049a32c9`. Terminó rc 0 con un negativo causal, nueve positivos y cero controles sin ejecutar en esa ventana:

```text
FINISH red=RED_EXPECTED green_cases=4/4 green_tests=9/9 clean=1
```

Los subárboles Formats (`b6ab59a0138b00452c6e99d8dae4a53d4ffab18a`) y Engine (`77d2d6fbb1c4af652d4616c25e2e2f7f9947b093`) son idénticos entre U y ese candidato.

## Fuente y criterio

Ficha `JANOS-R3-12-118D472CA81A`; ROADMAP R3.12, línea 3282. Criterio vigente: «Titular acredita cero copia de payload y compatibilidad archive/NIB». [Issue #2366](https://github.com/storytold/craft-anything/issues/2366) completed; [PR #2369](https://github.com/storytold/craft-anything/pull/2369) y [#2396](https://github.com/storytold/craft-anything/pull/2396) fusionadas. Cambio de producto `d16968fe720315bb64ae0e70bc7fa2b45131432e` y merge `d1efad8986f0a14b44aab344f4f318b9b6e9e0ec`, ancestros de U.

## Controles nominales

```sh
cargo +stable test --offline --locked -p craft-anything-formats --test keyed_archive_pages owned_conversion_ -- --test-threads=1
```

rc 0, PASS. Log `/tmp/janos-7aab-118d-6383-validation-20261221.118d_formats.log`, SHA-256 `e770c62b16cae1a5f280c2811e90fd1ecbdcc82417d9d1f56491fba22bb72703`.

```text
running 2 tests
test owned_conversion_moves_the_table_and_keeps_borrowed_results ... ok
test owned_conversion_preserves_first_fields_and_validation_order ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
```

Las comparaciones de identidad de puntero en la fixture binaria/XML acreditan el traslado de tabla, strings y data de la representación poseída sin duplicar el payload observado. Comparan resultados de lectura prestada, conservan campos repetidos y el orden de validación. La prueba acredita movimiento de payload en la vía ejercitada, sin medición de todas las allocaciones del programa.

```sh
cargo +stable test --offline --locked -p craft-anything-engine --test keyed_archive_pagination -- --test-threads=1
```

rc 0, PASS. Log `/tmp/janos-7aab-118d-6383-validation-20261221.118d_engine.log`, SHA-256 `3bd9bf24ded4baed630958f5daa3b5ea62be71c9f455b374456990687d9bc25f`.

```text
running 3 tests
test a_small_tool_page_keeps_shared_classes_counted_globally ... ok
test archive_and_nib_routes_keep_the_borrowed_binary_and_xml_results ... ok
test archive_tool_pages_keep_global_counts_and_root_projection ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
```

Se ejercitan los lectores archive/NIB por la vía Engine habitual con archivos sintéticos binarios y XML, equivalencia con referencias prestadas, proyección de raíz, paginación y recuentos globales.

## Suite del componente Formats

Ejecución del 2026-12-20, ventana 26812. Candidato `da0db397c5ff23dd9dba445469c98d6dc1cf5725`, árbol `77852375d42b94cda3b5c79836789236a89348f5`, sobre U `7a7c4017adddccf4f41d9dfefa854d81c30f9e0f`. El subárbol Formats `b6ab59a0138b00452c6e99d8dae4a53d4ffab18a` y el blob Cargo.lock `c34049a9c9410b375ae8342a24cb18fc1f526788` identifican la versión comprobada.

```sh
cargo +stable test --offline --locked -p craft-anything-formats --no-fail-fast -- --test-threads=1
```

Recibo `/tmp/janos-u-formats-suite-20261221.receipts`, SHA-256 `4965e653d814a1f395ba638e5b563d8d944d85b6d7bb03e5a198410e4dc2ba53`. Log `/tmp/janos-u-formats-suite-20261221.log`, SHA-256 `a106ccced8c48a8902343b3add977e23fa2eeafe9e77b5902d438ece557683fd`.

Nominales de esta ficha (líneas 1800–1801 del log) y final literal del recibo.

```text
2026-12-20T06:13:58.096501-06:00 NOMINAL owned_conversion_moves_the_table_and_keeps_borrowed_results result=PASS
2026-12-20T06:13:58.096970-06:00 NOMINAL owned_conversion_preserves_first_fields_and_validation_order result=PASS
2026-12-20T06:13:58.111089-06:00 FINISH rc=0 result=PASS binary_summaries=300 passed=2112 failed=0 ignored=10 nominal=5/5 clean=1 log_sha256=a106ccced8c48a8902343b3add977e23fa2eeafe9e77b5902d438ece557683fd
```

Conciliación del recibo: 300 entradas BIN y 300 etiquetas distintas; las sumas de los resúmenes son 2112 PASS, 0 FAIL y 10 ignored. Los cinco nominales del grupo forman parte de esta suite. Las dos fichas comparten la misma ejecución y los totales no se acumulan entre fichas ni con las pruebas focales previas.

## Estado

5/5 positivos nominales de absorción acreditados. Sin rojo histórico de esta ficha. El historial 83A, log `/tmp/janos-83a-upstream-validation-20261221.workspace_retry.log` SHA-256 `2ff901e048869b046aeccb6cc6ecfa899bbe42d3b74bc20faee160dea750d43a`, alcanzó únicamente la biblioteca Engine (1011 PASS, 1 FAIL, 13 ignored, rc 101), sin llegar a integraciones Engine ni a Formats. La suite componente Formats queda acreditada mediante la ejecución descrita; Engine conserva cobertura histórica parcial y tres controles nominales positivos nuevos, con validación adicional por conciliar. La ficha sigue bloqueada y su close_check centinela permanece intacto. Pendientes revisión de evidencia, conciliación upstream, escaneo afectado e integración.

## Conciliación estática sobre main local

Base `6c26f08d10a7245bc03c481fbacea622db4faafb`.

El commit de producto `d16968fe720315bb64ae0e70bc7fa2b45131432e` y su merge `d1efad8986f0a14b44aab344f4f318b9b6e9e0ec` son ancestros de la base local. Coinciden con U los blobs de `keyed_archive.rs` (`cb19c5c9abff54943e48edc300d79820cc238879`), `nib.rs` (`a2aefd89e001711a7c640368ba2ff51af46e31fd`), `keyed_archive_pages.rs` (`9b5d0d59e4bc7b3fa52d2c500de15eeda41c2d16`), `apple_tools.rs` (`627a19e43a52d997b7e8f0c21f8a6534cde2350f`) y `keyed_archive_pagination.rs` (`9b466d2c0a012f2ba66836c8762dfa486c284479`). `from_owned_plist` extrae la tabla con `std::mem::take` antes de reutilizar la validación prestada sobre la tabla vacía.

Las dos pruebas Formats y las tres Engine nombradas arriba ya existen en la base y acreditaron U. Los subárboles locales Formats `b09332bcc707ffcb88d247df6d868ea16e14e596` y Engine `59dfb333b3a2dab9b8fb26b8c478cafcdec9f5bd` no coinciden íntegramente con U. La evidencia local siguiente acredita los cinco nominales y el componente Formats exacto. Engine conserva la suite histórica parcial con los tres nominales locales positivos.

El candidato conserva los blobs de Cargo.toml (`8de3eb684f40c186b237d69c27397b21571784a8`) y Cargo.lock (`01433e4475ac4563a4276c4a46c0e972d86fa613`) de la base local, que fijan craft-libs a `32764922248316a8888aa68721cda80c368d505b`. U fija `763a806e44bc8f215d7fdd1e079a8f637abfb678`. Los resultados históricos no verifican la compilación local con este grafo de dependencias.

El close_check de la ficha conserva el criterio original y el comando propuesto exige las cantidades exactas, salida de pruebas positiva y código cero. La ficha sigue bloqueada y no se ha ejecutado la comprobación local.


## Reutilización de evidencia local

Recibo local `/tmp/janos-composed-green-validation-v2-20261221.receipts`, SHA-256 `02950bc1c524d02fbf9f78df2e3f54032098f5895a4e97a17b6fb53a8ff83713`, líneas 16–17. Candidato `72a7a4676dbabb598d490a19ddf840913b6c481a`, árbol `903f823b406a1d09e062ca73f2752e7d7a8dffc9`. Log `/tmp/janos-composed-green-validation-v2-20261221.workspace.log`, SHA-256 `0736e78cd986700be664fcd5750185741edfe4c6b9c33a21bc8ab9f62bcc4be7`.

```text
cargo +stable test --offline --locked --workspace --no-fail-fast -- --test-threads=1
END workspace rc=101
```

La revisión independiente concilió exclusivamente la sección Formats (líneas 3691–7597): 299 binarios, 2104 PASS, 0 FAIL, 10 ignored. La suite global tuvo rc 101. Formats `b09332bcc707ffcb88d247df6d868ea16e14e596`, Evidence `1291397a195524272912feb983dd0e9f96925570`, testkit `22d8c415158b7ac2cb0d18464b1dfb70a01c0dca`, Cargo.toml y Cargo.lock coinciden con la base local. Las cifras de esta misma suite se comparten entre fichas, sin duplicar sumas.

Nominales Formats, líneas 5482–5483 del log:

```text
test owned_conversion_moves_the_table_and_keeps_borrowed_results ... ok
test owned_conversion_preserves_first_fields_and_validation_order ... ok
```

El binario completo keyed_archive_pages registró cinco positivos.

Recibo local anterior del candidato `5a5991d9ba484ef139642d603a55afbb4ff9acb0`, árbol `db281ed67810629e0dfd1aa797014889721beec5`. Log `/tmp/janos-wave-green-reconciled-20261220.log`, SHA-256 `61332458371684ce60e78569bb274646b3678b7c02b7d77f6be9a413520212ad`. La evidencia de B44DD35CB357, `batch-validation.md` líneas 35–63, registra el comando y rc global:

```text
COMMAND: cargo +stable test --offline --no-fail-fast -p craft-anything-analysis -p craft-anything-ai -p craft-anything-engine -p craft-anything-platform -p craft-anything-ui-egui -- --test-threads=1
COMMAND_EXIT=101
```

Los manifiestos raíz y el lock coinciden con la base local. Los blobs `apple_tools.rs` (`627a19e43a52d997b7e8f0c21f8a6534cde2350f`) y `keyed_archive_pagination.rs` (`9b466d2c0a012f2ba66836c8762dfa486c284479`) y el árbol Formats coinciden con la base. Log, líneas 2763–2765:

```text
test a_small_tool_page_keeps_shared_classes_counted_globally ... ok
test archive_and_nib_routes_keep_the_borrowed_binary_and_xml_results ... ok
test archive_tool_pages_keep_global_counts_and_root_projection ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
```

La suite Engine agrupada anterior registró 1142 PASS, 1 FAIL, 14 ignored. Su resultado global permanece fallido. La revisión independiente concilia esos tres positivos locales y el componente Formats exacto, y el escaneo afectado comprobará los cinco nominales del cierre.
