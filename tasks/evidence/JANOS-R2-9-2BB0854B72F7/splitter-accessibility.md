# Evidencia y admisión excepcional de los separadores de workbench (#2972)

El 21 de diciembre de 2026, Luis autorizó expresamente la integración local excepcional de #2972 con los límites documentados por Sol. La revisión independiente declaró apto el alcance de presentación. La ficha 2BB0854B72F7 permanece abierta.

- Base: `67d5475811b6992debff31ec5543cf948fb45981`.
- Rojo: `462edfb1f8ab3654723ae1374eb407a550addccc`, árbol `11cb13e264736dc9c1a668866a5f95f519b722ed`.
- Verde: `c5da27928a9436fc5d116269f36092c076edb665`, árbol `44b28d12bb808c3dd4945856e854d36f61ded624`.

El cambio nombra los dos separadores reales de workbench en el árbol accesible, conserva sus identificadores y el comportamiento de redimensionamiento. La prueba comprueba la presencia de los nombres y roles esperados. La consola y los demás criterios de diseño quedan fuera de este resultado. Sigue pendiente la comprobación física con tecnología de asistencia.

## Validación observada

Comando focal:

    cargo +stable test --offline --locked -p craft-anything-ui-egui --lib workbench::tests::workbench_resize_handles_have_names -- --exact --test-threads=1 --nocapture

- Rojo, 02:51:17 UTC: Cargo rc101, `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 252 filtered out; finished in 0.03s`. La revisión independiente adjudicó el fallo causal por ausencia del rol Splitter. Se conserva el rc4 y la clasificación original del wrapper `RED_INCONCLUSIVE_OR_COULD_NOT_RUN`.
- Verde, 02:56:20 UTC: rc0, `test workbench::tests::workbench_resize_handles_have_names ... ok`, `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 252 filtered out; finished in 0.03s`.

Grupo pasivo de regresión:

    cargo +stable test --offline --locked -p craft-anything-ui-egui --lib -- --exact --test-threads=1 --nocapture workbench::tests::an_icon_only_tab_shows_its_title_while_it_has_focus workbench::tests::a_strip_narrower_than_its_icons_still_reaches_the_last_tab workbench::tests::saved_evidence_rows_retain_selector_after_state_reload workbench::tests::saved_evidence_rows_can_be_selected_by_keyboard workbench::tests::recorded_findings_render_even_without_evidence_rows workbench::tests::rows_are_found_in_common_shapes workbench::tests::highlighting_never_panics_on_odd_lines

02:59:24 UTC, rc0, siete nominales exactos: `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 246 filtered out; finished in 0.02s`.

Artefactos locales y SHA-256:

| Artefacto en /tmp | SHA-256 |
|---|---|
| janos-terra-2972-validation-20261221.receipts | 947d22d6d07f10f3677bddf227973db9576a9a3b37763d3395a76067560fad72 |
| janos-terra-2972-validation-20261221.red.log | 31004c1f069ed2f3b667e8a833d08d50e27e24ac4a21f454c7cfa567a312f5ee |
| janos-terra-2972-green-validation-20261221.receipts | 2beccb4949f3888b92cfd1771a5cb00ef069ce7fc84b15782016c9f7f2aeee36 |
| janos-terra-2972-green-validation-20261221.green.log | 29dd4fad5c86e38d655f54b7a38f5e778d55ba2257277f530eabaca34960c929 |
| janos-terra-2972-passive-validation-20261221.receipts | fb70c848566ef117aa3ed3a2886302a7ed3a87793becc458025c35408773c85e |
| janos-terra-2972-passive-validation-20261221.passive.log | 50e6e426c3eead5c9f031b1fb1cd5b50da6e619aea89b601bd60874019227ccc |

## Límites de admisión

La excepción cubre las comprobaciones de integración afectadas que permanecen sin acreditar para este candidato:

- JANOS-R2-9-2BB0854B72F7: centinela de ficha abierta.
- JANOS-R5-2-CFA695B5CF40: nominal ausente en esta comprobación.
- JANOS-R2-9-34ABA9457EA9: comprobación Engine separada.
- JANOS-R2-9-8A4267E2F6E9: criterio diferente de los controles focales de separadores.

No se efectuó un nuevo escaneo afectado ni una suite integral para este candidato. La autorización permite su integración local excepcional sin declarar satisfechos esos controles. Se conservan los metadatos, centinelas, criterios y evidencias de las fichas. Publicación fuera del ámbito de esta decisión.
