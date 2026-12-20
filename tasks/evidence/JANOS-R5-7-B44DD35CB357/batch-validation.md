# Validación agrupada del lote de seis fichas (20 de diciembre de 2026)

Base de integración `6bd8da9e1c51d82a16fd49b5419147e172538268`. Rojo con cambios de pruebas compatibles con esa base `940c3836a407dec726c551a367b9d76524d53192`, árbol `e29021cf59e577f17f4b72608b485be160823fee`. Verde de producto `5a5991d9ba484ef139642d603a55afbb4ff9acb0`, árbol `db281ed67810629e0dfd1aa797014889721beec5`. Los árboles aislados son `~/scratch/delfos/janos-wave-red-20261220` y `~/scratch/delfos/janos-wave-green-20261220`. Cada checkout tiene su `target` enlazado al mismo target local, sin `CARGO_TARGET_DIR`. Se adquirió un solo candado canónico mediante `heavy_job.py` por ejecución agrupada, con `CARGO_BUILD_JOBS=1`, `CARGO_NET_OFFLINE=true`, `RUST_TEST_THREADS=1`. La salida literal de la envoltura fue `heavy_job: systemd_bus_unavailable; running directly with nice -n 19 (threads<=4)`. No se intervino ATOM.

## Registros íntegros

- `/tmp/janos-wave-red-20261220.log` SHA-256 `03d316bf61fe55349cba7bb17c4eab3c9ecb0cf98fd5252c20efa70f45f31c3f`.
- `/tmp/janos-wave-green-reconciled-20261220.log` SHA-256 `61332458371684ce60e78569bb274646b3678b7c02b7d77f6be9a413520212ad`.
- `/tmp/janos-wave-green-20261220.log` SHA-256 `7caced7468b0e35eaa088f8ef33165ccfb96bb11b2be5964f9e36f479d44a872`.
- `/tmp/janos-wave-green-engine-selective-20261220.log` SHA-256 `d3ec241f301197731ae4940b9856ad3167b890baba5e1a9298c8de67ec058063`.

El comando literal completo del selectivo, incluida la envoltura de candado y cwd, consta en `/tmp/janos-wave-green-engine-selective-20261220.command.txt`, SHA-256 `9c5db442b40323efdaaa705c3ed44ec2feda71a1be95dd1191a2f45eb84d714c`.

## Control negativo agrupado

Comandos reales y códigos del registro rojo. Los nueve casos fallaron por los criterios indicados en las evidencias de cada ficha.

```text
COMMAND: cargo +stable test --offline -p craft-anything-analysis --test function_match_duplicate_symbols duplicate_symbols_pair_only_when_bytes_match -- --test-threads=1 --nocapture
COMMAND_EXIT=101
COMMAND: cargo +stable test --offline -p craft-anything-engine --lib -- --test-threads=1 --nocapture a_pinned_website_reuses_its_origin_after_restart saved_evidence_rows
COMMAND_EXIT=101
COMMAND: cargo +stable test --offline -p craft-anything-engine --lib captured_state_identity_survives_reordered_and_missing_controls -- --ignored --test-threads=1 --nocapture
COMMAND_EXIT=101
COMMAND: cargo +stable test --offline -p craft-anything-ai --lib -- --test-threads=1 --nocapture translated_control_states_pair_only_with_stable_identity token_pacing_honours_tokens_per_minute
COMMAND_EXIT=101
COMMAND: cargo +stable test --offline -p craft-anything-ui-egui --lib -- --test-threads=1 --nocapture saved_evidence_rows openrouter_environment_key_opens_model_picker
COMMAND_EXIT=101
```

## Recuperación de la primera ejecución verde

La construcción CLI fue positiva. La primera suite agrupada no acredita el candidato (`COULD_NOT_RUN`), porque Cargo reutilizó fingerprints de Platform del árbol rojo: ``error[E0425]: cannot find function `serve_dir_on_port` in module `craft_anything_platform::serve` ``. El siguiente live reutilizó el binario rojo `craft_anything_engine-2c1f3cf0bbeffb96` e informó el mismo fallo rojo. Se autorizó tocar sólo los mtimes de todas las rutas de código modificadas de verde, sin cambiar blobs ni limpiar el target: `git diff --name-only -z --diff-filter=AM 6bd8da9e1c51d82a16fd49b5419147e172538268..HEAD -- crates | xargs -0 -r touch --`. Se comprobó el checkout limpio y los mismos SHA de commit/árbol. La segunda ejecución recompiló Platform, Analysis, Engine, AI y UI desde el árbol verde. No se repitió la construcción CLI válida.

```text
COMMAND: cargo +stable build --offline -p craft-anything-cli
COMMAND_EXIT=0
COMMAND: cargo +stable test --offline --no-fail-fast -p craft-anything-analysis -p craft-anything-ai -p craft-anything-engine -p craft-anything-platform -p craft-anything-ui-egui -- --test-threads=1
COMMAND_EXIT=101
COMMAND: cargo +stable test --offline -p craft-anything-engine --lib captured_state_identity_survives_reordered_and_missing_controls -- --ignored --test-threads=1 --nocapture
COMMAND_EXIT=101
```

## Verde agrupado reconciliado

```text
COMMAND: cargo +stable test --offline --no-fail-fast -p craft-anything-analysis -p craft-anything-ai -p craft-anything-engine -p craft-anything-platform -p craft-anything-ui-egui -- --test-threads=1
COMMAND_EXIT=101
COMMAND: cargo +stable test --offline -p craft-anything-engine --lib captured_state_identity_survives_reordered_and_missing_controls -- --ignored --test-threads=1 --nocapture
COMMAND_EXIT=0
```

Totales por componente, conciliando binarios de unidad e integración y doctests. El resultado de un subprocess de UI incluido en el total de la unidad no se volvió a contar.

| Componente | PASS | FAIL | Ignoradas |
| --- | ---: | ---: | ---: |
| Analysis | 298 | 0 | 0 |
| AI | 985 | 0 | 4 |
| Engine | 1142 | 1 | 14 |
| Platform | 203 | 0 | 7 |
| UI | 441 | 0 | 1 |

Engine unit, salida literal (la suite agrupada conserva rc 101):

```text
test result: FAILED. 1046 passed; 1 failed; 14 ignored; 0 measured; 0 filtered out; finished in 71.28s
called `Result::unwrap()` on an `Err` value: ToolError { code: ProgramFailed, category: Failed, message: "the finished project closed straight away (exit code 1). It printed:\nbwrap: Can't get type of source /tmp/ca-r-2553119-9/s: No such file or directory", retryable: false, remediation: Some("Its whole output is in /tmp/.tmptmdhFe/work/probe/pinned/play.log."), details: None }
```

La revisión independiente comprobó que la guarda de `project_play` y su ruta de relevo quedan intactas. El antecedente `f7acc444ae0b2c24f411b4b5428c9da6752f4647` pasó el mismo caso (`/tmp/janos-normal-validation-logs-20261219/green-craft-anything-engine.txt:748`) y no hubo diff en Engine/Platform entre ese candidato y la base. El fallo actual menciona un temporal de `bwrap` inexistente. Tras liberar el slot se autorizó ejecutar sólo el caso exacto en proceso nuevo, cwd `~/scratch/delfos/janos-wave-green-20261220/crates/engine`, con el mismo binario unit del grupo, SHA-256 `bae6f4a1403626127ee8fb1244c27ab07db5f1448db11428772aa8e36e80f98f`, nuevamente dentro de `heavy_job.py`. Argumentos del binario y salida:

```text
craft_anything_engine-fa70f8f96c4aac20 --exact tools::pin_tools::tests::builder_sandbox_launch_blocks_config_writes_in_project_play --test-threads=1 --nocapture
test tools::pin_tools::tests::builder_sandbox_launch_blocks_config_writes_in_project_play ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1060 filtered out; finished in 0.53s
```

Código de salida 0. Engine acumula 1143 PASS nombrados tras la conciliación selectiva y 14 ignoradas. El caso falló en la secuencia de suite y pasó aislado sin cambio de código o guarda. Se conserva el único fallo de suite como incidente temporal reconciliado por ese control, no se atribuye un rc 0 a la suite completa.

El live Chromium de 8C4 se compiló en el verde final, pasó 1/1, en 7.26s, con localhost y fixture propia. Se conserva código 0 del último comando.

## Revisión y composición

Revisión independiente Codex de los tres cambios de Luna en `4b734127492f068ac86ce24ec771b8a32618fead` y de los tres cambios de Terra en `d5423a3022a96060d120691618794b9845cb1488`, sin bloqueantes para el criterio de las seis fichas. Se recompusieron mediante cherry-picks en verde; los commits que corresponden a cada ficha constan en la evidencia individual. B2EB5297AE4C se reconcilió como cambio ya absorbido, mediante evidencia anterior y la misma ejecución AI del verde final. Su cierre documental se incorporó en `764c74e346afba4c5ee389984c8f2119fbc85ac9` sin cambiar fuentes de producto. El escaneo afectado y las restantes guardas de integración se registrarán al cierre del lote.

## Guardas de repositorio y corrección de formato

Primera ventana sobre candidato documental `9c6428ba5d416b1bbcd77f852c5aef325f392b1a`. Log íntegro `/tmp/janos-wave-repo-gates-20261220.log`, SHA-256 `59dd7aa5fe0c494d1a6a6e993822fa052c483b0e70c45aa16ce030192ec4cf98`. Una sola envoltura canónica de trabajo pesado. El registro entremezcla algunas líneas stdout/stderr; se conciliaron códigos REPL y resultados nombrados de los comandos subyacentes.

```text
COMMAND: cargo +stable xtask fmt --check
COMMAND_EXIT=1
COMMAND: cargo +stable clippy --offline -p craft-anything-analysis -p craft-anything-ai -p craft-anything-engine -p craft-anything-platform -p craft-anything-ui-egui --all-targets -- -D warnings
COMMAND_EXIT=101
COMMAND: cargo +stable xtask layers
COMMAND_EXIT=0
layers: ok
COMMAND: cargo +stable xtask locks
locks: ok (420 files)
COMMAND_EXIT=0
COMMAND: cargo +stable xtask secrets
COMMAND_EXIT=1
COMMAND: cargo +stable xtask wasm
COMMAND_EXIT=0
```

- Formato: 59 bloques reportados. El cotejo con las líneas del diff de producto y los blobs de la base determina 21 bloques propios y 38 preexistentes (incluido uno de contexto en un archivo completamente idéntico a base). No se reformatearon las rutas o bloques ajenos. Luna corrigió sus 10 bloques en `b760fd94c4e596678377b3a05c77728cc9b61230`, incorporado en verde como `7d66901b811deb7e7b76074bdb5f736d09e6719c`. Terra corrigió sus 11 en `5e5914133ac5d58531f55ff138c7ff2d6104a977`, incorporado en verde como `9cdddf24fa98b6fb8e8502f62c91e8ed665262af`. Se cotejaron los 21 reemplazos literales en el árbol compuesto; no quedó pendiente ningún bloque propio del diagnóstico. Los tres bloques ajenos en `pins.rs` conservan íntegro el texto de base.
- Clippy global: se detuvo en `craft-anything-engines`, dependencia no incluida en los cinco paquetes seleccionados, al reportar ``error: this `if` statement can be collapsed``, `crates/engines/src/ghidra/mod.rs:479:9`, `clippy::collapsible_if`. El archivo es idéntico en la base y el candidato. No se alcanzaron todos los crates propios. Se acordó la comprobación de los cinco paquetes propios con `--no-deps`, que preserva `-D warnings` en los paquetes solicitados.
- Capas, locks y wasm: positivos. Entre la versión anterior y los commits de formato sólo cambian presentaciones de código y pruebas (revisión independiente aprobada); no cambian capas, reglas de locks ni comportamiento funcional. No se repiten los controles vigentes ni las suites funcionales.
- Secrets: 52 avisos sobre rutas HOME en evidencia documental. Se identificaron 51 incidencias en 11 archivos cuyos blobs coinciden con la base. El único hallazgo nuevo, en `tasks/evidence/JANOS-R5-4-B2EB5297AE4C/validation.md:18`, fue saneado por Terra en `5d4b39611b4ba380d5754ad5c8773e37b06943c5`, incorporado como `59e71b288ce13b516ef202a2ec4af30e5ff8ab0d`. El comando previo literal permanece en su JSON externo y la evidencia usa `${HOME}`. Se cotejaron todas las líneas añadidas de base a este candidato: `new_home_literals 0`.

Candidato de correcciones `59e71b288ce13b516ef202a2ec4af30e5ff8ab0d`, árbol `fbae94848e51a4d196f917b978e7907d84a3ca0a`. Revisión independiente Codex aprobó composición y cambios de formato sin nueva necesidad de suite funcional. Sigue pendiente la comprobación focal de formato/Clippy y el escaneo antes de integrar.

## Guardas focales y conciliación final

Primera ventana focal en `bbce66856ad407b465c728a303d4192a8f43d577`, log íntegro `/tmp/janos-wave-focal-gates-20261220.log`, SHA-256 `2c944949aa34668de22396375678ee143010f4f1f419a2cef39fcd790674e0c8`. Rustfmt sobre las 18 rutas Rust del diff de producto (la lista literal está en la línea 7 del log) con `rustfmt +stable --check --edition 2024 --config skip_children=true` terminó rc 1. Los 14 bloques restantes (11 de AI rebuild/tests y 3 de Engine pins) coinciden íntegramente con los bloques del diagnóstico previo y sus líneas originales están en la base: `remaining_hunks=14 previously_observed_exact_base_hunks=14 new_hunks=0`. Secrets focal comparó las líneas añadidas con la base, rc 0, `added_lines=1260 new_home_literals=0`. Clippy focal:

```text
$ cargo +stable clippy --offline --no-deps -p craft-anything-analysis -p craft-anything-ai -p craft-anything-engine -p craft-anything-platform -p craft-anything-ui-egui --all-targets -- -D warnings
error: field assignment outside of initializer for an instance created with Default::default()
    --> crates/ui-egui/src/workbench.rs:1354:9
GATE_RESULT focal-clippy 101
```

Se corrigió el inicializador de los dos campos de estado de la prueba de 34ABA en el árbol de Luna, commit `cb0abd60f94733c8448e25d7f10bc1f34de0215c`, incorporado a verde como `618b59d75df85f4c33887162a5362585f02b26d7`, árbol `3b58fefafafa0167c9415fd245e68f07f03745b5`. La revisión independiente aprobó el delta: conserva los valores, valores por defecto y la aserción previamente acreditada. No modifica el código de producción.

Segunda ventana focal sobre `618b59d7`, log `/tmp/janos-wave-focal-gates-reconciled-20261220.log`, SHA-256 `cb2b6a7094e90661dae843ccd30d9abb80900410d8028174bd7f326eefe872fc`.

```text
$ rustfmt +stable --check --edition 2024 --config skip_children=true crates/ui-egui/src/workbench.rs
GATE_RESULT fmt-workbench 0
$ cargo +stable clippy --offline --no-deps -p craft-anything-analysis -p craft-anything-ai -p craft-anything-engine -p craft-anything-platform -p craft-anything-ui-egui --all-targets -- -D warnings
error: the loop variable `index` is used to index `output`
    --> crates/ai/src/cli_agents/mod.rs:4541:22
GATE_RESULT focal-clippy 101
```

La huella Cargo `test-lib-craft_anything_ui_egui.json` se generó en esta ejecución; el diagnóstico del test propio no reapareció. El aborto de los dos primeros Clippy dejó otros targets sin terminar. La pasada discriminante con `--keep-going` conservó los objetivos ya acreditados y permitió alcanzar los restantes. Log `/tmp/janos-wave-focal-clippy-complete-20261220.log`, SHA-256 `9c51a28e63f8cca12cdacff5a9b458153c47e1d46a1c3e8570ac8dad17dd2029`.

```text
+ cargo +stable clippy --offline --keep-going --no-deps -p craft-anything-analysis -p craft-anything-ai -p craft-anything-engine -p craft-anything-platform -p craft-anything-ui-egui --all-targets -- -D warnings
error: the loop variable `index` is used to index `output`
    --> crates/ai/src/cli_agents/mod.rs:4541:22
error: use of a disallowed type `std::sync::Mutex`
  --> crates/engine/tests/ghidra_memory.rs:86:24
error: use of a disallowed type `std::sync::Mutex`
   --> crates/engine/tests/ghidra_memory.rs:114:20
```

Código de salida 101. Se alcanzaron Analysis y Platform y el conjunto de cinco paquetes, sin nuevos diagnósticos. Los tres diagnósticos corresponden a blobs íntegros idénticos entre base y candidato:

| Ruta | Blob base y candidato |
| --- | --- |
| crates/ai/src/cli_agents/mod.rs | 6e9abf740e70447f5ed919eb89ae020aecac1ddf |
| crates/engine/tests/ghidra_memory.rs | b871468e0eabb416348ac0ab780c8fd93ae00c63 |

Se conserva rc 101 de Clippy y rc 1 de fmt/secrets globales por deuda ajena preexistente. Queda acreditado el delta propio, con las correcciones focales revisadas y comprobadas, sin nuevos diagnósticos ni nuevos avisos HOME y sin modificar reglas de lint. Layers, locks y wasm conservan las salidas positivas descritas. Sigue pendiente el escaneo de integración afectado.

## Escaneo afectado conciliado de integración

Candidato evaluado `12b91dffe606f9bb537e5e332504207eacee1752`, árbol `87acab0b5e994cb2206b6d04c93e5f6d62d1e2ea`. Se amplió la base al antecedente del lote de seis ya integrado, `a9ac111b20fcd83f86ebbdb1c4e7cf483f13240f`, para conciliar su escaneo interrumpido por SIGTERM (rc 143) con una única ventana de integración de este lote, sin duplicar aquella ejecución ni las suites de componente vigentes. Comando bajo `heavy_job.py`, un único candado canónico; en la evidencia se representa HOME como variable, y el log íntegro conserva el comando literal:

```text
+ python3 ${HOME}/projects/delfos/skills/debt/scan.py --afectado a9ac111b20fcd83f86ebbdb1c4e7cf483f13240f --paralelo 4 --timeout-close-check 900 --json-summary /tmp/janos-wave-affected-20261220.json
       1 omitidas por no estar afectadas
       158 sin clasificar / diferidas al nocturno (cobertura parcial)
  close_check de fichas             0 por cierres que ya no pasan  (67 fichas con close_check, 0 sin close_check)
       2 PASA CON LA FICHA ABIERTA (no suman: la ficha ya cuenta; o está hecha y hay que cerrarla verificando, o el close_check no mide su sujeto)
           JANOS-R2-10-60D2AC3B14CA  (tasks/backlog/JANOS-R2-10-60D2AC3B14CA.md)
           JANOS-R2-9-5D2A295A0D69  (tasks/backlog/JANOS-R2-9-5D2A295A0D69.md)
       0 CERRADA QUE YA NO PASA (suman, una por ficha)
       50 abiertas con close_check que falla como se espera (solo se cuentan); 0 sin poder medirse (van a COULD_NOT_RUN)
  temis backlog_verifier        ES la fuente «close_check de fichas»: 15 done (15 verificadas, 0 fallidas, 0 sin medir)
  auditoría nativa de cierres   ES la fuente «close_check de fichas»: 15 done (15 verificadas, 0 fallidas, 0 sin medir)
  cierre sin efecto                 0   (tasks/done sin efecto real ejercitado ni ficha -ACTIVAR- enlazada)
  COULD_NOT_RUN                    0   (fuentes o archivos sin medir)
  TOTAL PENDIENTE (sin duplicar)  209
```

Salida 1 atribuida a 209 fichas pendientes, con 15 cierres medidos positivos y cero cierres fallidos. Los dos abiertos que pasan requieren triaje de sus criterios independientes y permanecen abiertos. Cobertura afectada parcial: 158 diferidos y una omitida conforme al algoritmo de selección. Log íntegro `/tmp/janos-wave-affected-20261220.log`, SHA-256 `6ef8bff0f97c12b14f89b4fcd77f1a28b3c3c66b388a74241e36db6878877a41`; resumen JSON `/tmp/janos-wave-affected-20261220.json`, SHA-256 `f867f9b27c93b524c66371eee2f7138fe1ad95889d5a35378a48447755cc52eb`, con `closed_failing=[]` y `could_not_run=[]`. Se verificó el árbol limpio tras finalizar y se liberó el candado. Este último registro sólo añade documentación de los resultados.
