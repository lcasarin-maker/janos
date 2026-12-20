# Validación nominal de absorción upstream del lector Python 3.15

Fecha de ejecución: 2026-12-20. Base upstream verificada: `7a7c4017adddccf4f41d9dfefa854d81c30f9e0f` (U).

Candidato común de positivos: `da0db397c5ff23dd9dba445469c98d6dc1cf5725`, árbol `77852375d42b94cda3b5c79836789236a89348f5`, cuyo único delta respecto de U es la instrumentación de prueba de 7AAB en `crates/analysis/src/js_source.rs`. Cargo.toml y Cargo.lock conservan los blobs de U, `c12ef3c5bfa1d2796a839348997c9b7bbb906d14` y `c34049a9c9410b375ae8342a24cb18fc1f526788`.

Ventana agrupada 61862. Recibo literal `/tmp/janos-7aab-118d-6383-validation-20261221.receipts`, SHA-256 `fc1badeb220f1aecadd194d7bd628ba98cb616be9d81965bd21fd517049a32c9`. Terminó rc 0 con un negativo causal, nueve positivos y cero controles sin ejecutar en esa ventana:

```text
FINISH red=RED_EXPECTED green_cases=4/4 green_tests=9/9 clean=1
```

Los subárboles Formats (`b6ab59a0138b00452c6e99d8dae4a53d4ffab18a`) y Engine (`77d2d6fbb1c4af652d4616c25e2e2f7f9947b093`) son idénticos entre U y ese candidato.

## Fuente y criterio

Ficha `JANOS-R3-12-63832BBFC56C`; ROADMAP R3.12, línea 3274. Criterio vigente: «Titular acredita versión liberada, marshal y límites». [Issue #2365](https://github.com/storytold/craft-anything/issues/2365) completed; [PR #2370](https://github.com/storytold/craft-anything/pull/2370) fusionada. Cambio de producto `65f210696197cddc09fc4bfb717685c114125116` y merge `b4792db174da159cc485ec5187833bc3bda72a57`, ancestros de U.

## Control nominal

```sh
cargo +stable test --offline --locked -p craft-anything-formats --lib pyc::tests::python315_ -- --test-threads=1
```

rc 0, PASS. Log `/tmp/janos-7aab-118d-6383-validation-20261221.6383_formats.log`, SHA-256 `7c4a74fdb1fa84643915ae8f21aab76d673fae8f5b92af729601a03d04b4010f`.

```text
running 3 tests
test pyc::tests::python315_compiler_metadata_and_frozen_constants_read ... ok
test pyc::tests::python315_frozen_dictionary_aliases_keep_reference_and_read_bounds ... ok
test pyc::tests::python315_prereleases_and_unknown_successor_remain_header_only ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 683 filtered out; finished in 0.01s
```

Los fixtures de compilación y marshal existentes acreditan lectura de cabeceras y metadatos, constantes frozen-dictionary y sus referencias compartidas, truncaciones y límites del inventario. La prueba de frontera comprueba que prereleases y sucesor desconocido permanecen en modo de cabecera. Se acredita el clasificador sobre fixtures y no una ejecución externa de bytecode ni una comprobación actual de distribución de Python.

## Suite del componente Formats

Ejecución del 2026-12-20, ventana 26812. Candidato `da0db397c5ff23dd9dba445469c98d6dc1cf5725`, árbol `77852375d42b94cda3b5c79836789236a89348f5`, sobre U `7a7c4017adddccf4f41d9dfefa854d81c30f9e0f`. El subárbol Formats `b6ab59a0138b00452c6e99d8dae4a53d4ffab18a` y el blob Cargo.lock `c34049a9c9410b375ae8342a24cb18fc1f526788` identifican la versión comprobada.

```sh
cargo +stable test --offline --locked -p craft-anything-formats --no-fail-fast -- --test-threads=1
```

Recibo `/tmp/janos-u-formats-suite-20261221.receipts`, SHA-256 `4965e653d814a1f395ba638e5b563d8d944d85b6d7bb03e5a198410e4dc2ba53`. Log `/tmp/janos-u-formats-suite-20261221.log`, SHA-256 `a106ccced8c48a8902343b3add977e23fa2eeafe9e77b5902d438ece557683fd`.

Nominales de esta ficha (líneas 445–447 del log) y final literal del recibo.

```text
2026-12-20T06:13:58.097140-06:00 NOMINAL pyc::tests::python315_compiler_metadata_and_frozen_constants_read result=PASS
2026-12-20T06:13:58.097314-06:00 NOMINAL pyc::tests::python315_frozen_dictionary_aliases_keep_reference_and_read_bounds result=PASS
2026-12-20T06:13:58.097484-06:00 NOMINAL pyc::tests::python315_prereleases_and_unknown_successor_remain_header_only result=PASS
2026-12-20T06:13:58.111089-06:00 FINISH rc=0 result=PASS binary_summaries=300 passed=2112 failed=0 ignored=10 nominal=5/5 clean=1 log_sha256=a106ccced8c48a8902343b3add977e23fa2eeafe9e77b5902d438ece557683fd
```

Conciliación del recibo: 300 entradas BIN y 300 etiquetas distintas; las sumas de los resúmenes son 2112 PASS, 0 FAIL y 10 ignored. Los cinco nominales del grupo forman parte de esta suite. Las dos fichas comparten la misma ejecución y los totales no se acumulan entre fichas ni con las pruebas focales previas.

## Estado

3/3 positivos nominales de absorción acreditados. Sin rojo histórico de esta ficha. El historial 83A no llegó al componente Formats. La suite componente Formats queda acreditada mediante la ejecución descrita. La ficha sigue bloqueada; su close_check centinela permanece intacto. Pendientes revisión de evidencia, conciliación upstream, escaneo afectado e integración.
