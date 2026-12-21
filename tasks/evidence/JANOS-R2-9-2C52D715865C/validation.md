# Evidencia focal del correctivo basal 2C52

Candidato `2da078b0440e7bc5968953d4c970b3490eb2032c`, árbol `36dc042f9f58d5f79bd22381ef8b74c504ade8d8`, base `4b7ec7ca43cb8974c58272e839ac99847d5ca78a`. Las pruebas corregidas son las tres rutas revisadas del commit `2308a034a7060dc4201420f5c408bb0a876a70c1` (P0–P3=0). Este candidato de cierre cambia exclusivamente la ficha y su evidencia respecto del árbol validado. Gate afectado e integración pendientes.

## Cuatro rojos y cuatro verdes

Los cuatro rojos constan en las líneas y con las causas literales de [la ficha](../../done/JANOS-R2-9-2C52D715865C.md). Las tres preimágenes de pruebas y las dos rutas de producto identificadas coinciden entre la base y el árbol de la suite histórica. La suite histórica terminó rc101; se reutiliza ese control negativo, con el alcance de su árbol. No hubo ejecución independiente de aquellos cuatro rojos en la base.

El 21 de diciembre se ejecutó la receta de reanudación con el checkout y target aislados, bajo alcance canónico de 4 CPU y 16 GiB. Las invocaciones de Cargo de los cuatro verdes fueron:

```text
cargo +stable test --offline --locked -p craft-anything-engine --lib --message-format=json-render-diagnostics inbox::delivery_tests::v5_answers_remain_legacy_and_v6_preserves_submission_identity -- --exact --test-threads=1
cargo +stable test --offline --locked -p craft-anything-ui-egui --test i18n --message-format=json-render-diagnostics chinese_startup_language_menu_and_saved_selection -- --exact --test-threads=1
cargo +stable test --offline --locked -p craft-anything-ui-egui --test smoke --message-format=json-render-diagnostics a_claude_ais_effort_is_set_in_settings -- --exact --test-threads=1
cargo +stable test --offline --locked -p craft-anything-ui-egui --test smoke --message-format=json-render-diagnostics an_openai_compatible_ais_effort_is_set_in_settings -- --exact --test-threads=1
```

Resultados literales, en el mismo orden, rc0 por comando:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1062 filtered out; finished in 0.02s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.64s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.30s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.15s
```

| Nominal | `fresh` | SHA256 del artefacto ejecutado |
|---|---|---|
| Migración v5/v6/v7 | false | `3925d872eaa21035c3f0c764fe727cb8504b4e2203bff17869f7c1c9970a2d38` |
| Idioma | false | `5c4eca5ab349eee7012b6c64fe3cf72da12e2a84e81ee9149290ff394b0ecc8a` |
| Claude | false | `369df58a75f3384c572513b4741a905718889e4f79db31b8bf858f7b335e38b4` |
| OpenAI compatible | true | `369df58a75f3384c572513b4741a905718889e4f79db31b8bf858f7b335e38b4` |

El recibo registra evento único Cargo, identidad y SHA256 contemporáneos de los ejecutables y comprobaciones de estabilidad. Engine base `d1c81d2006651d0e18ce7447153ed00c0b5d1364227a407b166ffd5b3caba687` difiere del Engine candidato. El CLI reutilizado desde la compilación anterior registró `fresh:true` y SHA256 común `8e09c7762554a08d110693039ed8f6cf04fc812b002c1400a49157ff87002b8a` para sus dos rutas.

## Recibos de ejecución

Comando contenedor de la receta local: `python3 runner.py --manifest manifest.json --manifest-sha256 8daf99c4cdce7c4f4da6a9cac69ef3c0ba3fc49333e075d2f59dd34c1720b5a6` con rutas absolutas de la receta aislada tal como constan en `focal.receipt`. El handle 27068 terminó rc0. Identidades de receta revisada y archivos conservados en el área de ejecución local:

| Archivo | SHA256 |
|---|---|
| `runner.py` | `c2b2f1661648109bfd5504d698dc702625cf7620d0c650f1cdb9bc1030b1b3ac` |
| `manifest.json` | `8daf99c4cdce7c4f4da6a9cac69ef3c0ba3fc49333e075d2f59dd34c1720b5a6` |
| `PLAN.md` | `55447c81c17878ab8736f86b1af70b097755f6d2de807623cae0392e50241291` |
| `execution/base-cli-reuse.log` | `553e2b068d06a390ea1b8b325854da2aa6eff1013181436ce65bc5a9c2d374b8` |
| `execution/base-engine-build.log` | `f5f2db84436a6cdb5252e566f9234db7bb123088c8bd836d787360a82015969f` |
| `execution/base-shield.log` | `1be4e0b3af5ae34eb32fd1a8c6bfc15dfc9eede9864f90d87686744063e21064` |
| `execution/engine-delivery.log` | `1e44c085618cabfb6ed55afe4a938b18e0969b1bcab0b3615c86c0ee133acc59` |
| `execution/focal.receipt` | `811732ed133c7a55f787897d7e58a276aabf4bca9394276e000298bb57800de1` |
| `execution/inner-terminal.json` | `b1725529ea80b2351bb64ae2b78876e8739059bb8b5ee5d39deb3464ba671194` |
| `execution/monitor-ready.json` | `6eb54fa30c29f1bd4e9e9bc37bc83aaf7a3d5cb6afb629a1bab7f1ed6f3e167d` |
| `execution/monitor.jsonl` | `b4d789654740a81553816eb8d828819014b66ab0add718fc022d152f655a649c` |
| `execution/scope.json` | `783cefb1db711e762113a87ef33f4979baf710edccce840602c0a59d538e981d` |
| `execution/ui-claude-effort.log` | `f78006f9d06396b3925e995167e6db35e5c716ccf165138d569b9fcfe4b156cb` |
| `execution/ui-language.log` | `06bd90557add9206bf42e245cc83712b602c15de3f1d88139cecba7cd70d168b` |
| `execution/ui-openai-effort.log` | `d0de7578a95dcb9205b9c6a702aa47292ec229b3acfa633dd1223a58dd83570b` |

Terminal literal del recibo:

```text
2026-12-21T13:41:25.706161+00:00 FOCAL_VALIDATION PASS; four exact nominals; base shield=PASS_DIFFERENTIAL_REMAINS; integration affected gate remains separate
2026-12-21T13:41:26.684318+00:00 MONITOR WRAPPER_TERMINAL {"failure": null, "rc": 0, "stop_confirmed": false, "stop_requested": false}
2026-12-21T13:41:26.684769+00:00 HEAVY_END rc=0
2026-12-21T13:41:26.696194+00:00 POSTFLIGHT holders={}
2026-12-21T13:41:26.697238+00:00 RESOURCES free_bytes=56413204480 thermal_millidegrees=43500
2026-12-21T13:41:26.739720+00:00 IDENTITY base=4b7ec7ca43cb8974c58272e839ac99847d5ca78a pinned_candidate=2da078b0440e7bc5968953d4c970b3490eb2032c HEAD=2da078b0440e7bc5968953d4c970b3490eb2032c tree=36dc042f9f58d5f79bd22381ef8b74c504ade8d8 clean=true
```

El monitor confirmó alcance `run-u37097.scope` terminal y cuatro candados libres; WD conservó 5823812247552 bytes libres. El nominal separado de shield bajo la base aprobó una prueba y queda adjudicado `PASS_DIFFERENTIAL_REMAINS`. No acredita la causa del fallo histórico del candidato 699/6B37 ni altera su estado. La integración de 2C52 requiere todavía el escaneo afectado ordinario, incluyendo los controles de otras fichas que resulten seleccionadas.
