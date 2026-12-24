# Auditoría `/ponytail` — `janos` (`craft-anything`)

Fecha: 2026-12-24
Rama base: `a37362f4` (`lcasarin-maker/debt-janos-hiper`)

## Sección A — Sobreingeniería

### `delete:` (código muerto, duplicados de corte y dependencias sin uso)

1. `delete:` 16 módulos `*_legacy*.rs` de paridad en `crates/formats/src/` y sus `mod legacy` / `mod parity_tests` (`dex_legacy.rs`, `dex_ops_legacy.rs`, `elf_legacy.rs`, `evm_legacy.rs`, `har_legacy.rs`, `java_class_legacy.rs`, `java_ops_legacy.rs`, `jsonc_legacy.rs`, `macho_legacy.rs`, `pcap_legacy.rs`, `pe_legacy.rs`, `sourcemap_legacy.rs`, `tarcpio_legacy_tests.rs`, `wasm_legacy.rs`, `zip_file_legacy_tests.rs`, `zip_legacy_tests.rs`). Reemplazo: nada en `janos`; las aserciones de borde únicas pasan a fixtures fijos o a `storytold/craft-libs` conforme a `AGENTS.md` §9. [crates/formats/src/]
2. `delete:` dependencias de workspace `rayon` y `proptest` en `[workspace.dependencies]` sin ningún consumidor en `crates/*/Cargo.toml`, `apps/*/Cargo.toml` ni `xtask/Cargo.toml`. Reemplazo: nada. [Cargo.toml]
3. `delete:` implementaciones locales duplicadas de `base64` manual en `crates/formats/src/verify.rs` (`pub fn base64`, línea 906) y `crates/testkit/src/crypto.rs` (`pub fn base64`, línea 135). Reemplazo: `craft_mime` (ya declarado en `[workspace.dependencies]`) o el crate `base64` ya usado en `crates/engines`. [crates/formats/src/verify.rs, crates/testkit/src/crypto.rs]
4. `delete:` copia duplicada de `percent_encode` en `crates/analysis/src/web_har.rs` (línea 92) y `crates/engine/src/tools/web_common.rs` (línea 584). Reemplazo: un único helper compartido o `encode_query` en `crates/analysis/src/web_har.rs`. [crates/analysis/src/web_har.rs, crates/engine/src/tools/web_common.rs]

### `stdlib:` / `native:` (helpers reimplementados a mano teniendo `hex` / `sha2` / `serde_json` en el workspace)

5. `native:` 6 implementaciones manuales de formateo hexadecimal `b.iter().map(|x| format!("{x:02x}")).collect()` (`hexs` / `hex`) en `crates/formats/src/verify.rs` (línea 223), `crates/formats/src/authenticode.rs` (línea 130), `crates/formats/src/pkcs7.rs` (línea 78), `crates/formats/src/apk_sign.rs` (línea 405), `crates/formats/src/codesign.rs` (línea 128) y `crates/formats/src/dotnet/cil.rs` (línea 486). Reemplazo: `hex::encode` del crate `hex = "0.4"` ya declarado en `[workspace.dependencies]`. [crates/formats/src/]
6. `native:` 4 wrappers repetidos de `sha256_hex` / `sha256` (`crates/evidence/src/canonical.rs:20`, `crates/js/src/util.rs:46`, `crates/formats/src/verify.rs:227`, `crates/formats/src/dotnet/cil.rs:482`). Reemplazo: helper único en `crates/evidence` o `hex::encode(sha2::Sha256::digest(...))`. [crates/evidence/src/canonical.rs, crates/js/src/util.rs, crates/formats/src/]
7. `native:` `base64_encode` / `base64_decode` envueltos en `crates/engines/src/cdp.rs` (línea 824) y `crates/engines/src/assets/fal.rs` (líneas 270–278). Reemplazo: llamada directa a `base64::engine::general_purpose::STANDARD` o helper común de `crates/engines`. [crates/engines/src/cdp.rs, crates/engines/src/assets/fal.rs]

### `yagni:` (interfaces con una sola implementación de producción y envoltorios que sólo delegan)

8. `yagni:` módulo `crates/ai/src/rebuild/output.rs` (4 líneas), envoltorio que sólo reexporta `craft_anything_engine::outputs::{built_program, is_program, launch, packaged_program, site_dir}` hacia `crates/ai/src/rebuild/mod.rs:73`. Reemplazo: reexportar directamente desde `craft_anything_engine::outputs` en `rebuild/mod.rs`. [crates/ai/src/rebuild/output.rs]
9. `yagni:` módulos `crates/formats/src/dex_ops.rs` (5 líneas) y `crates/formats/src/java_ops.rs` (5 líneas), que tras retirar `*_legacy.rs` quedan como reexportaciones de una línea (`pub use craft_dex::dex_ops::*;` y `pub use craft_java_class::java_ops::*;`). Reemplazo: reexportar en `crates/formats/src/lib.rs` o consumir `craft_dex` / `craft_java_class` directamente. [crates/formats/src/dex_ops.rs, crates/formats/src/java_ops.rs]
10. `yagni:` trait `ToolPathLookup` en `crates/engines/src/lib.rs` (línea 45), con una única implementación productiva (`ToolPaths` en `crates/engine/src/settings.rs:57`) y 4 stubs de prueba (`NoOverrides`, `SetPath`, `None_`). Reemplazo: tabla/mapa concreto de rutas opcionales (`BTreeMap` / struct) o función `&dyn Fn(...)`. [crates/engines/src/lib.rs, crates/engine/src/settings.rs]
11. `yagni:` trait `Fetch` en `crates/ai/src/window.rs` (línea 24), con una única implementación productiva (`HttpFetch`) y 1 stub de prueba (`Canned`). Reemplazo: función o cliente HTTP inyectable sin trait dedicado. [crates/ai/src/window.rs]

### Resumen Sección A

- `delete:` 4
- `native:` 3
- `yagni:` 4
- `stdlib:` 0
- `shrink:` 0

`cobertura: crates/, apps/, xtask/, Cargo.toml; excluidas: vendor/winit, vendor/wgpu-hal, vendor/egui-wgpu (parches documentados en CRAFT_ANYTHING.md con disparador de retiro explícito), crates/engine/src/tools/web_common.rs (_proc/_profile/_watch son guardas RAII), DeepDecompiler (costura de prueba sin Ghidra); ciegas: ninguna.`

---

## Sección B — Atajos declarados

Comando ejecutado:

```text
rg -n 'ponytail:' --glob '!*.md' --glob '!*.mdx' --glob '!*.txt' --glob '!**/node_modules/**' --glob '!**/.venv/**' --glob '!deprecated/**'
```

Código de salida: `0`.

`crates/platform/src/capture.rs:429`, `no Job Object (portable-pty gives no process handle, and this workspace forbids unsafe), so a program that leaves this console for one of its own survives.` techo: `one leaked process per such program.` disparador: `portable-pty exposes the child handle, or the workspace allows a safe Job Object wrapper.`

1 marcadores, 0 sin techo, 0 sin disparador.
