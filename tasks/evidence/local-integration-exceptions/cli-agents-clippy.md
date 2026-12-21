# Excepción de integración local del correctivo mecánico Clippy AI

El 21 de diciembre de 2026, Luis autorizó explícitamente integrar el correctivo `761eea0649cd901c47d73eca5f725ffa6cb6057c` con excepción específica de nueve guardas afectadas. El permiso corresponde al avance local de main desde `57e6248326cd2aa41fa3d06ec366131407d1a3e1` y queda sujeto al dictamen independiente sobre el recibo documental. Las fichas, sus criterios y las guardas conservan sus estados y vigencia.

## Correctivo y evidencia

Candidato `761eea0649cd901c47d73eca5f725ffa6cb6057c`, árbol `1c51e2ad2c98ebc08e6974a6ac11f09da2c95963`. Único cambio de producto (+2/-2) en `crates/ai/src/cli_agents/mod.rs`, preimagen `a9aaadb624fdb6a737a18ff2e02ff21ac1dd68b1`, postimagen `771e089f50eb1ffefded6c81c6216b4b2866cc94`. El parche binario full-index coincide con el correctivo `1558f5b6`, revisado independientemente con P0–P3=0 (SHA256 `f8fb1fa25c0be6a2c4687dc7ce176eacbf6aedeb5087262668063371719fc367`). Cargo.lock y Cargo.toml permanecen idénticos a la base; `git diff --check` PASS.

Comando literal ejecutado en el candidato exacto, bajo heavy_job canónico, offline, un build job y scope de 4 CPU/16 GiB:

```text
cargo +stable clippy --offline --locked -p craft-anything-ai --all-targets -- -D warnings
```

PASS, rc0. Inicio `2026-12-21T04:51:42.015252+00:00`, fin `2026-12-21T04:52:11.541355+00:00`. Salida literal final:

```text
    Finished `dev` profile [optimized + debuginfo] target(s) in 29.45s
```

- Log `/tmp/janos-terra-cli-lint-57e6-validation-20261221.clippy.log`, SHA256 `3985b998325fab6d334f3fc68912cfb4b2a061b7a8c166ec0cc6a208869140b0`.
- Recibo `/tmp/janos-terra-cli-lint-57e6-validation-20261221.receipts`, SHA256 `acc30c8df205c42ea131c708c879986e5a7c1135d397677a608568c60e118eec`.
- Receta `/tmp/janos-terra-cli-lint-57e6-validation-20261221.py`, SHA256 `ce8337d9417ac2d1f0a72a4ca28b25b29b46f3a955cf127b71577656737efe6f`.
- Conciliación `/tmp/janos-terra-cli-lint-57e6-reconciliation-20261221.md`, SHA256 `5973dffaf53362c527fd418bc5e78d0e07c5928fca7aa5fa834f545cd25edac0`.

Postflight literal `2026-12-21T04:52:11.814766+00:00 POSTFLIGHT holders={} Janos=RELEASED`. Cuatro candados libres, checkout limpio.

## Nueve guardas exceptuadas

Selector estático de 232 fichas: nueve seleccionadas, 221 diferidas, dos omitidas. Siete fichas de backlog (tres open, cuatro blocked) y dos done. Escáner dinámico COULD_NOT_RUN por alcance de las cuatro nominales; cinco centinelas continúan pendientes. Se ejecutaron 0/9 close_checks y se acreditaron cero cierres nuevos en esta pasada.

| Ficha | Estado conservado | Control nominal o condición | Resultado de esta pasada |
|---|---|---|---|
| JANOS-R2-2-D4F23D7B7541 | open | `settings_can_add_undetected_cli_program` | COULD_NOT_RUN: nominal ausente |
| JANOS-R2-9-9DACF3772A47 | open | `claude_tool_reports_activity_before_completion` | COULD_NOT_RUN: nominal ausente |
| JANOS-R2-2-11587FA1BD55 | done | `stderr_feed_is_bounded_and_late_signals_are_parsed` | COULD_NOT_RUN: control operativo fuera del alcance pasivo autorizado |
| JANOS-R5-3-B835D460C5FB | done | `build_command_timeout_defaults_to_twenty_minutes` | COULD_NOT_RUN: control operativo fuera del alcance pasivo autorizado |
| JANOS-R2-9-9A15734B6365 | open | Centinela de condición pendiente | Pendiente, no ejecutado |
| JANOS-R2-9-205DB6D49592 | blocked | Centinela de condición pendiente | Pendiente, no ejecutado |
| JANOS-R2-9-B79EE35FCD87 | blocked | Centinela de condición pendiente | Pendiente, no ejecutado |
| JANOS-R2-9-DD4146E5475A | blocked | Centinela de condición pendiente | Pendiente, no ejecutado |
| JANOS-R5-3-D1E8B4DD208C | blocked | Centinela de condición pendiente | Pendiente, no ejecutado |

Antecedente B835: `tasks/evidence/JANOS-R5-3-B835D460C5FB/validation.md:63` acredita el nominal PASS en `f7acc444ae0b2c24f411b4b5428c9da6752f4647` (suite Engine rc101, 1033 PASS, 11 FAIL, 13 ignorados). Su alcance es histórico; queda pendiente el control del candidato actual.

## Alcance de la excepción y reversión

El permiso específico permite el avance local sin repetir suites ni ejecutar las nueve guardas exceptuadas en esta integración. El correctivo conserva el diff revisado y el único resultado dinámico nuevo es Clippy AI PASS en el SHA de producto indicado. El escáner afectado y las nueve fichas quedan sujetos a validación en un entorno autorizado. Si la revisión posterior identifica una diferencia semántica, Clippy falla nuevamente por este cambio o se acredita una regresión atribuible al parche, corresponde preparar y revisar la reversión de `761eea06` con `git revert` previa autorización. La excepción se limita a este avance local y a las nueve guardas enumeradas.
