# Validación nominal de absorción upstream del matcher glob

Fecha de ejecución: 2026-12-20. Base upstream verificada: `7a7c4017adddccf4f41d9dfefa854d81c30f9e0f` (U).

Candidato común de positivos: `da0db397c5ff23dd9dba445469c98d6dc1cf5725`, árbol `77852375d42b94cda3b5c79836789236a89348f5`, cuyo único delta respecto de U es la instrumentación de prueba de 7AAB en `crates/analysis/src/js_source.rs`. Cargo.toml y Cargo.lock conservan los blobs de U, `c12ef3c5bfa1d2796a839348997c9b7bbb906d14` y `c34049a9c9410b375ae8342a24cb18fc1f526788`.

Ventana agrupada 61862. Recibo literal `/tmp/janos-7aab-118d-6383-validation-20261221.receipts`, SHA-256 `fc1badeb220f1aecadd194d7bd628ba98cb616be9d81965bd21fd517049a32c9`. Terminó rc 0 con un negativo causal, nueve positivos y cero controles sin ejecutar en esa ventana:

```text
FINISH red=RED_EXPECTED green_cases=4/4 green_tests=9/9 clean=1
```

## Fuente y criterio

Ficha `JANOS-R3-12-7AABF741BFEE`; ROADMAP R3.12, línea 3279. Criterio vigente: «Titular acredita reducción de scans e invariantes glob». [Issue #2364](https://github.com/storytold/craft-anything/issues/2364) completed; [PR #2368](https://github.com/storytold/craft-anything/pull/2368) y [#2395](https://github.com/storytold/craft-anything/pull/2395) fusionadas. Cambio de producto `8db1ade7475d6ae272ecb11efe914982222b98fe` y merge `11f3ae95291cb7641ec2f1bc1c907fb92ef9f5c2`, ancestros de U.

## Control discriminante agrupado

Mismo comando en mutante causal y positivo instrumentado:

```sh
cargo +stable test --offline --locked -p craft-anything-analysis --lib js_source::tests::globstar_slash_checks_each_path_position_at_most_once -- --exact --nocapture --test-threads=1
```

Mutante `3ccd6520038a3dcbf48df7ff6bd7b4c68cf6c0df`, árbol `5824555257560ba9454c46c935e775c411e3e3d6`, deriva del candidato instrumentado (su padre Git es `da0db397c5ff23dd9dba445469c98d6dc1cf5725`). Reintroduce exclusivamente el brazo histórico del matcher, anterior a #2368, sobre U y mantiene contador, prueba y dependencias. Es una mutación causal acotada sobre U, no una ejecución de una revisión histórica completa.

rc 101, RED_EXPECTED. Log `/tmp/janos-7aab-118d-6383-validation-20261221.7aab_mutant.log`, SHA-256 `81d5e3ce0151c3c3786e7bc50360fbbd58d999c9e5ae67736fa3b5827ff4ea4f`. Extractos literales:

```text
running 1 test
docs/drafts/readme.md: checked 231 separators for 22 positions
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 165 filtered out; finished in 0.00s
```

Positivo instrumentado rc 0, PASS. Log `/tmp/janos-7aab-118d-6383-validation-20261221.7aab_control.log`, SHA-256 `3b02bfb6b6e22d5cc09edf2096aa55b1ae4c6cfa9599c610a9dff0c8f2c620ae`.

```text
running 1 test
test js_source::tests::globstar_slash_checks_each_path_position_at_most_once ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 165 filtered out; finished in 0.00s
```

La prueba usa tres rutas sintéticas, resultados de match positivos y negativos y un token globstar seguido de slash; exige comparar cada posición a lo sumo una vez y que el contador sea positivo. Acredita reducción de visitas en esa rama y conserva la semántica observada. No mide tiempos ni complejidad de todas las combinaciones de patrones.

## Regresión semántica y suite de componente reutilizadas

Candidato histórico 83A `7b93b033467ccda1746da3b59b44e47c8c97c51a` (árbol `9c9fabe146f86fa825e159ce82229e30dd6f7cbb`), cuyo subárbol Analysis es idéntico a U: `d6d711e65900a2dbf5fbebd4e0e7ad4c41b5835b`. Diff de U a positivo instrumentado limitado a `js_source.rs`; subárbol Analysis del positivo `7defd1b533b5c2cf9c54c786f866a875b50ad8fc`. La prueba de integración `crates/analysis/tests/gitignore_pattern_rules.rs` conserva blob `ed90884394eeec8d99c81e7bd4dd0138d3a1bd9f` en los tres.

Comando histórico `cargo +stable test --offline --locked --workspace -- --test-threads=1`, rc global 101. El componente Analysis terminó 30 binarios, 295 PASS, cero fallos. Seis nominales incluidos, líneas 1816–1825 del log `/tmp/janos-83a-upstream-validation-20261221.workspace_retry.log` SHA-256 `2ff901e048869b046aeccb6cc6ecfa899bbe42d3b74bc20faee160dea750d43a`; recibo `/tmp/janos-83a-upstream-validation-20261221.receipts` SHA-256 `53fb42eb44354b7db31a18ca5373ef3d7428a08b40cdb6517b00143270570c4a`.

```text
running 6 tests
test double_star_crosses_slashes_only_as_a_full_path_segment ... ok
test ignored_parent_directories_propagate_to_descendants_and_block_child_reinclude ... ok
test leading_backslash_escapes_wildcards_comments_and_negation ... ok
test nested_gitignore_and_ordinary_rules_control ... ok
test separated_globstars_keep_their_directory_boundaries ... ok
test trailing_spaces_strip_when_unquoted_and_keep_escaped_space_or_tab ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Estado

Validación nominal y control causal acreditados para el producto upstream, con suite Analysis reutilizada por identidad. La ficha sigue bloqueada en el backlog actual; su close_check centinela no se ha sustituido ni ejecutado. Pendientes revisión de la evidencia, conciliación de incorporación upstream, escaneo afectado e integración.
