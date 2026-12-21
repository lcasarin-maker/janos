# Excepción de integración local — avisos de carga de anotaciones

## Decisión

Luis respondió a la boleta `d3ff37376634459193b713cc4f931249`: «Sí, integra ambos con la excepción documentada». La excepción de este registro autoriza únicamente la integración local por avance rápido desde `46a2cb6107d0da88c9d61e524484cf17f44f9f12` del candidato de avisos de carga de anotaciones y este recibo documental, previa revisión independiente del agregado final. El alcance se limita a avisar de anotaciones existentes que no se pueden leer y conservar el comportamiento ante archivos ausentes. El otro candidato de la boleta (lint) ya se integró por la guarda ordinaria completa en esa base. No requiere excepción.

Candidato de producto `cdd837479ed650278831c05553ae9178b4b0afe4`, árbol `1780d3a1136cac19d3e977bb54be41ea9ed1447f`. El parche binario con índices completos respecto a la base tiene SHA-256 `d6f36ea84066766ff8baa19cb365ca2699a0688c752ac4cb291f9f0a1f85cbf0`, idéntico al candidato histórico verde respecto a su base. Comprende exclusivamente `crates/engine/src/session.rs` y `crates/engine/tests/annotation_load_warnings.rs`.

## Evidencia focal vigente por equivalencia

El control negativo histórico se ejecutó sobre `034e446387cfbd053fec32ca8783556d19b066ec` (árbol `f20f012e8d42b8849d85fba64c8bb4bedb197308`) y las comprobaciones positivas sobre `fd779ced5b26b89e48df692bfd57d6e1e87d89ab` (árbol `2161cdc86b914a89eb12fa23327fdd404471ce54`), ambos de la base histórica `3bc8e0b404326bc60bbfa2ba20fa01161d42353d`. El candidato actual conserva el parche y los blobs pertinentes:

| Ruta | Blob verde histórico y actual |
| --- | --- |
| `crates/engine/src/session.rs` | `962da9b0853af029dc79d559cfe771e30d1bfa54` |
| `crates/engine/tests/annotation_load_warnings.rs` | `64e6dc63e57ac5765dd729100506f1ff37ea965d` |
| `Cargo.toml` | `8de3eb684f40c186b237d69c27397b21571784a8` |
| `Cargo.lock` | `01433e4475ac4563a4276c4a46c0e972d86fa613` |

Los deltas de producto intermedios corresponden a presentación UI y al correctivo mecánico de lint de Engines, validado e integrado separadamente. La revisión independiente aceptó el control negativo causal y el alcance del grupo regresivo. Los resultados siguientes se atribuyen a los árboles históricos exactos y se reutilizan por identidad del cambio y su prueba. No constituyen una nueva ejecución sobre la composición actual.

Comando literal común para el control rojo y verde:

```sh
cargo +stable test --offline --locked -p craft-anything-engine --test annotation_load_warnings adding_a_target_warns_about_unreadable_annotations_but_not_missing_ones -- --exact --nocapture
```

Rojo rc 101. Resultado literal:

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

El fallo causal acredita la ausencia del aviso esperado (0 frente a 1). La revisión independiente lo adjudicó tras el recibo automático `RED_CAUSAL_PENDING_REVIEW`.

Verde rc 0. Resultado literal:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

Comando literal del grupo regresivo defensivo:

```sh
cargo +stable test --offline --locked -p craft-anything-engine --lib session::tests::opening_ -- --test-threads=1
```

Resultado literal, rc 0:

```text
test session::tests::opening_another_project_closes_its_targets_and_keeps_annotations_apart ... ok
test session::tests::opening_another_project_starts_from_its_own_evidence ... ok
test session::tests::opening_the_first_project_loads_stored_annotations_for_open_targets ... ok
test session::tests::opening_the_first_project_merges_unsaved_annotations_and_tolerates_corrupt_files ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1057 filtered out; finished in 0.06s
```

Formato focal histórico rc 0, salida vacía:

```sh
rustfmt +stable --edition 2024 --check --config skip_children=true crates/engine/src/session.rs crates/engine/tests/annotation_load_warnings.rs
```

Artefactos de las dos ventanas, SHA-256:

| Archivo | SHA-256 |
| --- | --- |
| `/tmp/janos-annotation-validation-20261220.receipts` | `ac3fd239877c8758ddbd54dc769e5de248dc0f25d3c62b34b7a2403c277615aa` |
| `/tmp/janos-annotation-validation-20261220.red.log` | `edf6682dbbaef40e436b1e1fa608de885b1e9313b81a0af139818c569f584069` |
| `/tmp/janos-annotation-validation-20261220.green.log` | `c4b34f3f74248733120097b60f1718c060d019b5880190ac5fcf5f46717ee170` |
| `/tmp/janos-annotation-validation-20261220.fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `/tmp/janos-annotation-regression-20261220.receipts` | `02c5cc66e5f7193aabf9d1967f050ec0bc70515ad2e0938421a099af3896e16a` |
| `/tmp/janos-annotation-regression-20261220.regression.log` | `f4332c022768d7b023e1c2c2992c0b13567c56359071f62a78691cc5f6a286ce` |

Balance focal vigente: 1 rojo causal, 5 PASS y formato focal satisfactorio, todos históricos. La suite completa exigida por el riesgo delicado y el escaneo afectado obligatorio de integración no se ejecutaron.

## Controles pendientes y alcance de la excepción

Selección estática mediante `leer_close_checks` y `_affected_dependencies` del escáner canónico, respecto a la base `46a2cb61`: 226 fichas declaradas, 6 seleccionadas por el delta de sesión, 219 diferidas y 1 omitida. Las siguientes seis fichas conservan sus controles afectados sin acreditar para el candidato:

| Ficha | Estado |
| --- | --- |
| JANOS-R2-2-699173142228 | open |
| JANOS-R2-9-7FE5FB5F78D7 | open |
| JANOS-R2-9-C84102904394 | open |
| JANOS-R2-9-FE23A186BE2E | open |
| JANOS-R3-3-5CC0421D43C9 | open |
| JANOS-R5-2-55266389F450 | blocked |

La excepción autoriza el avance rápido local de este cambio con las comprobaciones focales acreditadas y las guardas pendientes explícitas. Conserva los seis estados, criterios, controles de cierre, reglas y permisos. Quedan pendientes la suite completa y el escaneo afectado; la decisión no les atribuye PASS. La autorización carece de alcance de publicación remota.
