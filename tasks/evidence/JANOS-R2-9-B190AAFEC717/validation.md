# Validación B190 — tarjeta de decisión del builder

Candidato de cierre preparado el 21 de diciembre de 2026. El gate afectado ordinario y la revisión de cierre están pendientes. La ficha propuesta sólo adquiere estado cerrado en la integración autorizada.

- Base de integración `f3f7482bceefce721d702108f0b0fd977808457d`.
- Árbol de producto transferido `ab775165ab9b7938c5dc9a565209327897f66891`.
- Árbol agrupado previamente validado `2ea4266180cbd82f6860dd875aaf6341558d9045`.
- Parche de producto `janos-luna-b190-rebased-20261221.patch` SHA256 `99b58edec87c401a4347b9d5d4e44289dd605bd4d29e097164950690f994670b`.
- El recibo de transferencia `janos-luna-b190-rebased-20261221.transfer.receipt` SHA256 `1967fc46537e02c97c6ebc9f598016d2242d9da74405de9a1a5cbad529bc54c9` acredita 1841 entradas idénticas respecto al árbol agrupado anterior y una entrada documental adicional de Ghidra ya integrada. Los nueve blobs del producto coinciden. Los nuevos cambios respecto a ese árbol son exclusivamente documentación de cierre.

El coordinador comunicó la aprobación independiente del producto y sus correcciones. El formateo, el fragmento i18n y el correctivo basal Ghidra recibieron revisión independiente. Se conserva el criterio y el comando focal de la ficha.

## Resultados históricos y transferencia

Recibo `janos-luna-b190-validation-20261221.receipts` SHA256 `59d25d58601f3e45cb9106b27fc714463774edb895eeebe7a6f3171b4a7e3621`.

- `red` rc101; log `janos-luna-b190-validation-20261221.red.log` SHA256 `07ea0541ad23f922f7aef4992837bb3bdfd701138b8477e94b7db537f4233c9a`.

  ```text
  cargo +stable test --offline --locked -p craft-anything-ai --lib rebuild::feed::tests::builder_decided_question_is_persisted_as_answered_card -- --exact --test-threads=1 --nocapture
  test rebuild::feed::tests::builder_decided_question_is_persisted_as_answered_card ...
  delegated question must return a decision id
  test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 978 filtered out; finished in 0.02s
  ```

- `green_ai` rc0; log `janos-luna-b190-validation-20261221.green_ai.log` SHA256 `086c0760d408323e5582de77e915b10578ab3ace2ffc666d637bd0803ed68dce`.

  ```text
  cargo +stable test --offline --locked -p craft-anything-ai --lib rebuild::feed::tests -- --test-threads=1
  test rebuild::feed::tests::builder_decided_question_is_persisted_as_answered_card ... ok
  test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 968 filtered out; finished in 1.73s
  ```

- `green_engine_feed` rc0; log `janos-luna-b190-validation-20261221.green_engine_feed.log` SHA256 `19c68fb6da9f5db2ba4978c6dfb97d60c7f9558e0cda3f150de8a9415252dc69`.

  ```text
  cargo +stable test --offline --locked -p craft-anything-engine --lib feed::tests -- --test-threads=1
  test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 0.28s
  ```

- `green_engine_interaction` rc0; log `janos-luna-b190-validation-20261221.green_engine_interaction.log` SHA256 `1f0e6b327ed4df702032a103ec29454747bf04ec70b6bcadb1b07a8842b3a879`.

  ```text
  cargo +stable test --offline --locked -p craft-anything-engine --lib tools::interaction_tools::tests::a_projects_choice_decides_whether_questions_reach_the_person -- --exact --test-threads=1
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1062 filtered out; finished in 0.24s
  ```

- `consumers` rc0; log `janos-luna-b190-validation-20261221.consumers.log` SHA256 `b09539bdf62ef76d998d77198e3ec9def60f038a2e1b9f9bf24fae12e3e17419`.

  ```text
  cargo +stable check --offline --locked -p craft-anything-cli -p craft-anything-ui-egui
      Finished `dev` profile [optimized + debuginfo] target(s) in 44.08s
  ```

Recibo `janos-luna-b190-closed-20261221.receipts` SHA256 `8d83b1546769fc4f8fac9e6132464860506075f58a09af32f348230685878fe5`.

- `closed_189dbd` rc0; log `janos-luna-b190-closed-20261221.closed_189dbd.log` SHA256 `5a95b388ecdac6c27ab4b0909bcfb63553ec6aeb2e474ec70ea39be9beb45039`.

  ```text
  cargo +stable test --offline --locked -p craft-anything-ai --lib rebuild::tests::api_followup_after_mode_switch_studies_capture -- --exact --test-threads=1 --nocapture
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 978 filtered out; finished in 0.33s
  ```

- `closed_b835d4` rc0; log `janos-luna-b190-closed-20261221.closed_b835d4.log` SHA256 `68ff384087f32d6e33abeae51fe42065c38189f81472f103d37324db099307ab`.

  ```text
  cargo +stable test --offline --locked -p craft-anything-engine --lib tools::build_tools::tests::build_command_timeout_defaults_to_twenty_minutes -- --exact --test-threads=1
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1062 filtered out; finished in 1.06s
  ```

- `closed_8a4267` rc0; log `janos-luna-b190-closed-20261221.closed_8a4267.log` SHA256 `f6e8bdb36bd6a4d820d1e7cd17cad814a2015db54bacc12edc2e7d29c9fe47d6`.

  ```text
  cargo +stable test --offline --locked -p craft-anything-ui-egui --lib project::tests::project_page_changes_builder_through_tool -- --exact --test-threads=1
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 252 filtered out; finished in 0.07s
  ```

Recibo `janos-luna-b190-composed-20261221.receipts` SHA256 `91dbac1bc2dd431e3cf4e21888d6136e713ef3711e1e04ed46f2d0ee195d42bf`.

- `fmt` rc0; log `janos-luna-b190-composed-20261221.fmt.log` SHA256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.

  ```text
  cargo +stable xtask fmt --check
  ```

- `i18n` rc0; log `janos-luna-b190-composed-20261221.i18n.log` SHA256 `982eb02353371803a7185738b73f74a3e4b7fbb8c81c670238c6f53af1685c0d`.

  ```text
  cargo +stable xtask i18n-coverage
  es: 1198 lookup keys checked, 0 missing, 196 awaiting translation (1539 catalog entries)
  ```

- `secrets` rc0; log `janos-luna-b190-composed-20261221.secrets.log` SHA256 `e29d1ad2450b0f43f2093d729cdf37d334f9642cd196f0819c195def44827331`.

  ```text
  cargo +stable xtask secrets
  secrets: ok
  ```

- `locks` rc0; log `janos-luna-b190-composed-20261221.locks.log` SHA256 `32c376ac8c23d29cb69154a4f71ac436315170bdbc80868ca369f82d45785abd`.

  ```text
  cargo +stable xtask locks
  locks: ok (420 files)
  ```

- `layers` rc0; log `janos-luna-b190-composed-20261221.layers.log` SHA256 `69f26bf467b8974c92de69a037c013a171353381329269b61dc14371bd248b58`.

  ```text
  cargo +stable xtask layers
  layers: ok
  ```

- `ghidra` rc0; log `janos-luna-b190-composed-20261221.ghidra.log` SHA256 `b1f918e93a52e9cd61d597cc8a41abd67c86991be0f76c7ae98e1ccf032fd593`.

  ```text
  cargo +stable test --offline --locked -p craft-anything-engine --test ghidra_memory -- --test-threads=1
  test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s
  ```

- `clippy` rc0; log `janos-luna-b190-composed-20261221.clippy.log` SHA256 `30990232f1b3f9347e482de762217e899fe3707703677b121ef1accdab5f4385`.

  ```text
  cargo +stable clippy --offline --locked -p craft-anything-ai -p craft-anything-engine -p craft-anything-cli -p craft-anything-ui-egui --all-targets -- -D warnings
      Finished `dev` profile [optimized + debuginfo] target(s) in 52.98s
  ```

El rojo causal ejecutó un nominal y falló por la ausencia del identificador de decisión. Las pruebas AI (11), Engine feed (16), interacción (1) y las tres fichas cerradas afectadas (3) suman 31 nominales verdes. Los cuatro nominales Ghidra pertenecen a la base integrada. Los consumidores CLI/UI y las guardas ejecutadas sobre producto están verdes. Se conservan las pruebas anteriores por identidad de blobs y equivalencia mecánica revisada. La versión propuesta añade sólo el estado de la ficha, este recibo y el checkbox del criterio.

## Control de integración pendiente

La ejecución dinámica de `skills/debt/scan.py --afectado` sobre la revisión de cierre y su salida aún deben acreditarse. El inventario estático previo incluyó B190, tres fichas cerradas y 25 abiertas ajenas. Los estados y controles de estas últimas quedan intactos.
