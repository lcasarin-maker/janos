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

## Conciliación estática sobre main local

Base `6c26f08d10a7245bc03c481fbacea622db4faafb`.

El commit de producto `65f210696197cddc09fc4bfb717685c114125116` y su merge `b4792db174da159cc485ec5187833bc3bda72a57` son ancestros de la base local. Coinciden con U los blobs de `pyc.rs` (`a457f518a3e31dfe26a218d78551ec14075256c3`), `python_tools.rs` (`a1cfc22aed40ed8af2bb65d136c983144a043f32`), `fixtures.json` (`708e9471ba5f511578b1dce224c27f57364a1824`) y `generate.py` (`a0a5bca51ef9f2cac8708a9a2df00ea72df2d862`). El comando usa fixtures existentes; no ejecuta el generador ni intérprete de Python.

Los tres nombres nominales constan en el control anterior. El árbol Formats local `b09332bcc707ffcb88d247df6d868ea16e14e596` difiere del árbol U citado arriba en otros lectores y sus pruebas. La evidencia local siguiente acredita los tres nominales y el componente Formats exacto, compartido con 118D.

El candidato conserva los blobs de Cargo.toml (`8de3eb684f40c186b237d69c27397b21571784a8`) y Cargo.lock (`01433e4475ac4563a4276c4a46c0e972d86fa613`) de la base local, que fijan craft-libs a `32764922248316a8888aa68721cda80c368d505b`. U fija `763a806e44bc8f215d7fdd1e079a8f637abfb678`. Los resultados históricos no verifican la compilación local con este grafo de dependencias.

El close_check de la ficha conserva el criterio original y el comando propuesto exige las cantidades exactas, salida de pruebas positiva y código cero. La ficha sigue bloqueada y no se ha ejecutado la comprobación local.


## Reutilización de evidencia local

Recibo local `/tmp/janos-composed-green-validation-v2-20261221.receipts`, SHA-256 `02950bc1c524d02fbf9f78df2e3f54032098f5895a4e97a17b6fb53a8ff83713`, líneas 16–17. Candidato `72a7a4676dbabb598d490a19ddf840913b6c481a`, árbol `903f823b406a1d09e062ca73f2752e7d7a8dffc9`. Log `/tmp/janos-composed-green-validation-v2-20261221.workspace.log`, SHA-256 `0736e78cd986700be664fcd5750185741edfe4c6b9c33a21bc8ab9f62bcc4be7`.

```text
cargo +stable test --offline --locked --workspace --no-fail-fast -- --test-threads=1
END workspace rc=101
```

La revisión independiente concilió exclusivamente la sección Formats (líneas 3691–7597): 299 binarios, 2104 PASS, 0 FAIL, 10 ignored. La suite global tuvo rc 101. Formats `b09332bcc707ffcb88d247df6d868ea16e14e596`, Evidence `1291397a195524272912feb983dd0e9f96925570`, testkit `22d8c415158b7ac2cb0d18464b1dfb70a01c0dca`, Cargo.toml y Cargo.lock coinciden con la base local. Las cifras de esta misma suite se comparten entre fichas, sin duplicar sumas.

Nominales de la ficha, líneas 4127–4129:

```text
test pyc::tests::python315_compiler_metadata_and_frozen_constants_read ... ok
test pyc::tests::python315_frozen_dictionary_aliases_keep_reference_and_read_bounds ... ok
test pyc::tests::python315_prereleases_and_unknown_successor_remain_header_only ... ok
```

La revisión independiente acredita los tres positivos locales y la suite del componente por identidad. Pendiente escaneo afectado del candidato final e integración.
