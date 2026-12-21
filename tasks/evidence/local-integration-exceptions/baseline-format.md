# Excepción local de integración del formateo basal

## Consentimiento y alcance

El 21 de diciembre de 2026 Luis autorizó explícitamente integrar este correctivo mecánico en main local con una excepción documentada para los 52 controles dinámicos que selecciona el diff (39 fichas pendientes y 13 cerradas), según comunicó Sol al ejecutor. La autorización se refiere exclusivamente a este lote y preserva las fichas, sus criterios, sus estados y las guardas. Conserva la obligación de validar cambios posteriores según su riesgo. El despacho no autoriza publicación remota.

- Base de integración: `9947238d221ecfe34308e288abba034f6b1a0797`.
- Candidato de producto: `fef119bb8a80fd853d6bf27cd8df18f6d3c2f280`, árbol `81e86305843336f6e670f1af2813d14ffd078b1c`.
- Original mecánico: `c7f32cdc498c12171f224ca2ee338b987e8cef9d`, árbol `b6b6d3356332723a6e2743c010383505b0ab07bd`, base `67d5475811b6992debff31ec5543cf948fb45981`.
- Replay intermedio: `9b64be4ff5935440b60d58c8d1da8edd129e8383`, árbol `7bcadb34c07fba80bdf6cddd441d33ef730d8918`, base `89214e3f942adfd933be3d0d9b715a121923b800`.
- SHA256 del parche binario full-index del producto: `34923c55fb1ca895ea4a53530913ce3a69a301f8bbb82add49764c230456a66c`. Los 13 pares de blobs pre/post coinciden con el original. `git diff --check` rc0, sin cambios de manifiestos ni Cargo.lock.
- Revisión independiente del original: aprobación de 42/42 hunks mecánicos, sin cambio de lógica. La integración final queda condicionada al dictamen independiente del replay y este recibo documental.

Las 13 rutas de producto afectadas son:

- `crates/ai/src/agent.rs`
- `crates/ai/src/cli_agents/grants.rs`
- `crates/ai/src/cli_agents/mod.rs`
- `crates/ai/src/rebuild/mod.rs`
- `crates/ai/src/rebuild/tests.rs`
- `crates/engine/src/pins.rs`
- `crates/engine/src/tools/website_tools/own_browser_tests.rs`
- `crates/engine/tests/ghidra_memory.rs`
- `crates/engines/src/cdp.rs`
- `crates/engines/src/ghidra/mod.rs`
- `crates/ui-egui/src/chat.rs`
- `crates/ui-egui/src/project.rs`
- `crates/ui-egui/src/settings_ui.rs`

## Evidencia del formato basal

1. Rojo histórico en la base `11927d9987835fd9cbbcb331fa755dc9eb65dae1` el 21-12-2026: `CARGO_NET_OFFLINE=true nice -n 19 cargo +stable fmt --all -- --check`, rc1, recibo `/tmp/janos-upstream-formats-gates-shared-20261221.fmt-baseline.receipt` SHA256 `751aed113617943d93f85b416238ba4eec9091645f27b79c72f9911f45c6f09d`, log `/tmp/janos-upstream-formats-gates-shared-20261221.fmt-baseline.log` SHA256 `014356879096dfd6650a79b8bfa6a6beb97bf65ead4d0ad30cbb6b9a751400bd`.
2. Rojo de la integración Formats en `67d54758`, `cargo +stable run --quiet --offline --locked --package xtask -- fmt --check`, rc1. Recibo `/tmp/janos-upstream-formats-gates-shared-20261221.receipts`, líneas 106–107, SHA256 `ea5a58a7357181907d5a2541c0a2fb4f1e2890c67ca756a2d176dc67692a23e5`; log `/tmp/janos-upstream-formats-gates-shared-20261221.fmt.log` SHA256 `636f7471a1895198677c940867bae6b8996e923095c3ae0fafa3ee7faf29ff1e`.
3. Formateo oficial Rust en el aislado original: log previo `/tmp/janos-terra-fmt-main67d-20261221.before.log` SHA256 `4ed685dc3f42fe9a29acfc1fa50b96caf6caeb6650028fc02c1382cdcfe4fab4`, 42 hunks de 13 rutas; los logs de aplicación y comprobación posterior `/tmp/janos-terra-fmt-main67d-20261221.apply.log`, `/tmp/janos-terra-fmt-main67d-20261221.after.log` y `/tmp/janos-terra-fmt-main67d-20261221.roots.log` quedaron vacíos (cada SHA256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`). Lista de rutas `/tmp/janos-terra-fmt-main67d-20261221.paths`, SHA256 `e34ce2a640fdbe73b99e921b46fafb5f12934a06ec4e6b4d080c92f06a22caaf`. La comprobación posterior pertenece al árbol mecánico original; el replay conserva exactamente sus pre/post blobs, con base distinta.
4. Las guardas históricas layers, locks y secrets de Formats registraron rc0 en el recibo anterior (líneas 154–155, 178–179 y 202–203). Son evidencia del candidato previo, no una nueva ejecución sobre este replay. No se acredita una suite nueva por el formateo.

## Controles afectados incluidos en la excepción

Inventario estático del selector canónico para el delta de `9947238d` a `fef119bb`: 226 fichas, 52 seleccionadas, 172 diferidas y 2 omitidas. Entre las 39 fichas pendientes hay 22 centinelas y 17 controles Cargo. Las otras 13 están cerradas y tienen controles Cargo. La excepción cubre precisamente la ejecución dinámica omitida para estos identificadores, sin cambiar su estado ni sus criterios.

### Abiertas (20, `status: open`)

- `JANOS-R2-10-1C2EFACB5ABE`
- `JANOS-R2-2-D4F23D7B7541`
- `JANOS-R2-8-BEAAC4D4BB74`
- `JANOS-R2-9-4CAF46357740`
- `JANOS-R2-9-5D2A295A0D69`
- `JANOS-R2-9-7856BD9A2BCD`
- `JANOS-R2-9-7FE5FB5F78D7`
- `JANOS-R2-9-851F1D94C48B`
- `JANOS-R2-9-9A15734B6365`
- `JANOS-R2-9-9DACF3772A47`
- `JANOS-R2-9-B9C2116449E2`
- `JANOS-R2-9-C84102904394`
- `JANOS-R2-9-DC1568AF9D9D`
- `JANOS-R2-9-FE23A186BE2E`
- `JANOS-R5-3-6BD6D055A5E6`
- `JANOS-R5-3-A15756ED43AD`
- `JANOS-R5-3-ECBE888C6B09`
- `JANOS-R5-4-69B8776618A1`
- `JANOS-R5-4-83A9CDA476F1`
- `JANOS-R5-5-1F96F8330DEF`

### Bloqueadas (19, `status: blocked`)

- `JANOS-R2-10-2FE392974124`
- `JANOS-R2-10-60D2AC3B14CA`
- `JANOS-R2-10-7FD998BD30B8`
- `JANOS-R2-11-20967385E446`
- `JANOS-R2-11-5083B0D0902F`
- `JANOS-R2-11-8E52FAE4BAF9`
- `JANOS-R2-11-C435E6171EBC`
- `JANOS-R2-11-CEC472B90DEA`
- `JANOS-R2-9-205DB6D49592`
- `JANOS-R2-9-8CB3CB6B875C`
- `JANOS-R2-9-B30C3C114E16`
- `JANOS-R2-9-B79EE35FCD87`
- `JANOS-R2-9-DD4146E5475A`
- `JANOS-R2-9-EB9C904AA804`
- `JANOS-R3-11-947987AEC8AC`
- `JANOS-R5-2-55266389F450`
- `JANOS-R5-3-D1E8B4DD208C`
- `JANOS-R5-3-ECB41E094C98`
- `JANOS-R5-7-B3625C6ADBAC`

### Cerradas (13, `status: done`)

- `JANOS-R1-5-AE88AC3AE879`
- `JANOS-R2-10-F788751AA175`
- `JANOS-R2-2-11587FA1BD55`
- `JANOS-R2-7-8C4FEBFF1F74`
- `JANOS-R2-9-189DBD1C0B51`
- `JANOS-R2-9-2512A6840B18`
- `JANOS-R2-9-48C567228B14`
- `JANOS-R2-9-8A4267E2F6E9`
- `JANOS-R2-9-E4B8D5FAF504`
- `JANOS-R5-3-B835D460C5FB`
- `JANOS-R5-4-23FD7A4F9562`
- `JANOS-R5-4-666D2176E684`
- `JANOS-R5-4-8A98B02E48E7`

## Resultado y límites

El inventario es estático. No se ejecutó el escáner afectado de integración ni sus 52 comprobaciones dinámicas sobre este candidato. La alternativa `--sin-dinamico` registraría las 52 como COULD_NOT_RUN sin aportar evidencia funcional; tampoco se ejecutó. No hay resultado PASS, FAIL ni COULD_NOT_RUN observado del escáner para este lote. Se aplica únicamente el consentimiento documentado para la integración local del formato. Los resultados de comportamiento anteriores conservan sus candidatos, condiciones y límites originales. Las fichas permanecen intactas y los controles obligatorios siguen vigentes fuera de esta excepción.
