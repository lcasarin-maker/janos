# Excepción de integración local — persistencia de ventana (#2897)

## Decisión y alcance

Sol comunicó la autorización expresa de Luis para integrar #2972 y #2897 con las excepciones documentadas. Este registro se circunscribe a #2897 y a su avance rápido local desde `67d5475811b6992debff31ec5543cf948fb45981`, previa revisión independiente del agregado final. El cambio conserva la configuración de ventana en el directorio de configuración seleccionado.

Candidato de producto `fc1278bfa2b72184b493f780db91db0e1b7bc13a`, árbol `4d6d4301d75ba7ea6e489dd92a1d1024471ded21`. Reaplica el candidato `b7eb0df0e149ad41805862f148a05fdadf7a22fd` (árbol `99b40c8dd2582c12924ca9bd2a32ea0acf9a45b4`, base `11927d9987835fd9cbbcb331fa755dc9eb65dae1`). Los parches binarios con índices completos de ambos candidatos tienen SHA-256 `66afc06168243278e8bd959687a6fe1d378a95ec877a4be25062e6b2c050fc3c`. Las dos rutas conservan sus preimágenes y postimágenes exactas:

| Ruta | Blob base | Blob candidato |
| --- | --- | --- |
| `apps/craft-anything/src/main.rs` | `d8770f0b07e52721061ea55dc38f50acde6ad123` | `7fcef3a7d17e8008fe8637976fcd7e6dc6f5aa92` |
| `crates/engine/src/settings.rs` | `8c822ce503ad672e39b289aca0f8d70f19abfc54` | `cfbcc0af7f5bdd94b2eaeb423e5be4779c6cbf91` |

El lock comparte el blob `01433e4475ac4563a4276c4a46c0e972d86fa613`; los manifiestos también conservaron identidad en el trasplante. El candidato formateado histórico `adadccdcc040b18ef1612c1dc12c90d27661ef58` conserva los cuerpos de las pruebas y el comportamiento del verde validado, con tres ajustes mecánicos de formato ya revisados y los mismos dos blobs de producto que el candidato actual.

## Validación histórica

Rojo exacto `0ae4da393e9d102ccda554caaa86af62d12b0ed2`, árbol `f0224b701a2b94c4d17bd27f8af0ea92ba2129a1`, base `0e55e397e9a0121f08cea690d6e714f1708b918c`.

```sh
cargo +stable test --offline --locked -p craft-anything --bin craft-anything graphics_tests::window_persistence_ -- --test-threads=1 --nocapture
```

Rc 101, rojo causal adjudicado por revisión independiente en `graphics_tests::window_persistence_follows_selected_config_dir`; el control positivo `graphics_tests::window_persistence_preserves_nightly_and_installed_paths` pasó.

```text
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 35 filtered out; finished in 0.00s
```

Verde exacto histórico `0d0e200a1fe5d32f4b73c829e828a2aaf077979b`, árbol `205c0ca21fd9679dd6fc80270e222e9016cf8e22`.

```sh
cargo +stable test --offline --locked -p craft-anything --no-fail-fast -- --test-threads=1
cargo +stable test --offline --locked -p craft-anything-engine --lib settings::tests:: -- --test-threads=1
```

Ambos rc 0, 63 PASS en total (37 App, 26 Engine settings), incluidos los dos nominales App y `settings::tests::only_the_selected_existing_config_directory_is_made_private`.

```text
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 1036 filtered out; finished in 0.08s
```

Artefactos históricos, SHA-256:

| Archivo | SHA-256 |
| --- | --- |
| `/tmp/janos-2897-focus-typefix-red-validation-20261220.focal.log` | `58a00149cf263765d27c755927b558faa50b8ef5ea501bd53a34b64735b4b897` |
| `/tmp/janos-2897-focus-typefix-red-validation-20261220.receipts` | `b936f33df94166a5fecbc47db0443c3567b1ded4a1ed1770f42a5099167a800c` |
| `/tmp/janos-2897-focus-typefix-green-validation-20261220.app.log` | `724cc691680010db5791cc1706632bfa2d7809c6da6542b11a1476cee8021834` |
| `/tmp/janos-2897-focus-typefix-green-validation-20261220.engine_settings.log` | `9bb4538d054389902deb13c106cf03b21df1a87efe349944406462212d5c5454` |
| `/tmp/janos-2897-focus-typefix-green-validation-20261220.receipts` | `23f25c9ba176dac45e8dfc4c414bc039869c16bb361d549c368a599385188b73` |
| `/tmp/janos-2897-focus-typefix-green-validation-20261220.fmt.log` | `20d5e1c7decbbec8beacddf2d4317a35a99d3518b8c1fbc81abde8d7fe58d233` |
| `/tmp/janos-2897-focus-typefix-green-validation-20261220.layers.log` | `69f26bf467b8974c92de69a037c013a171353381329269b61dc14371bd248b58` |
| `/tmp/janos-2897-focus-typefix-green-validation-20261220.locks.log` | `32c376ac8c23d29cb69154a4f71ac436315170bdbc80868ca369f82d45785abd` |
| `/tmp/janos-2897-focus-typefix-green-validation-20261220.secrets.log` | `e29d1ad2450b0f43f2093d729cdf37d334f9642cd196f0819c195def44827331` |

Formato histórico rc 1 (38 diferencias basales y tres propias corregidas posteriormente en `adadccdc`); layers, locks y secrets históricos rc 0. La ejecución verde y sus resultados pertenecen a los árboles históricos. La evidencia se traslada por identidad de producto, pruebas y dependencias pertinentes. El agregado actual carece de nueva ejecución de esas suites y guardas; permanece pendiente el escaneo afectado dinámico.

## Controles afectados

Selección estática con `leer_close_checks` y `_affected_dependencies` del escáner canónico respecto a `67d54758`: 226 fichas con close_check, seis seleccionadas, 218 diferidas, dos omitidas. La selección de una ficha acredita únicamente que su OWN o dependencia coincide con el delta.

| Ficha | Estado | Evidencia y alcance |
| --- | --- | --- |
| JANOS-R5-3-B835D460C5FB | done | PASS histórico acreditado; se mantiene el cierre. Escaneo nuevo pendiente. |
| JANOS-R2-9-A05A8D9EEF16 | blocked | Control pendiente, criterio independiente. |
| JANOS-R2-9-BD85E1C9627F | open | Control pendiente, criterio independiente. |
| JANOS-R5-2-55266389F450 | blocked | Control pendiente, criterio independiente. |
| JANOS-R5-3-ECB41E094C98 | blocked | Control pendiente, criterio independiente. |
| JANOS-R5-5-1F96F8330DEF | open | Control pendiente, criterio independiente. |

B835 conserva su evidencia propia histórica registrada en `tasks/evidence/JANOS-R5-3-B835D460C5FB/validation.md` (SHA-256 `c3b74ca6f3bfbacee50902e5e2d124db369b8e817794eb6d4dc2410944e224f8`) y `engine-reconciliation.md` de la misma ficha (SHA-256 `559f5e05b9a4100082cb31f2005f7fa27fe6bf35b443ff90386e471bb4461ad4`). Esos registros atribuyen sus resultados a los candidatos históricos `f7acc444ae0b2c24f411b4b5428c9da6752f4647`, `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f` y `e8b6232a133a4af3e463e86778e00eb160f53295`.

La autorización específica permite integrar este candidato local con los seis controles afectados explícitos y sin repetir las suites históricas ni ejecutar las comprobaciones pendientes de otras fichas. Se mantienen sus seis estados, criterios y close_checks; no se atribuye PASS al escaneo omitido, a Clippy de la composición ni a las cinco fichas pendientes. La autorización sólo abarca integración local.
