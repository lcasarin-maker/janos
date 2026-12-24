# Plan de poda — `janos` (política global A1–A5)

Base medida: commit `a37362f4` (`lcasarin-maker/debt-janos-hiper`).
Nota de alcance (`OWNS`): este documento consolida las olas de poda propuestas sin crear archivos fuera de `tasks/evidence/JANOS-HIPERADELGAZAMIENTO-TOTAL-01/`.

## 1. Línea base de archivos fuente (medida con `git ls-files` + `wc -l`)

| Zona | Archivos | LOC | Notas |
|---|---:|---:|---|
| `crates/` (`.rs`) | — | 344,367 | Código propio (`engine` 86,146; `formats` 82,057; `ai` 55,587; `ui-egui` 38,405; `analysis` 16,701; `engines` 14,999; `platform` 12,808; `disasm` 11,017; `js` 10,024; `testkit` 8,836; `setup` 4,280; `mcp` 2,360; `evidence` 1,147) |
| `vendor/` (`.rs`) | — | 117,767 | Forks parcheados (`winit` 59,257; `wgpu-hal` 55,324; `egui-wgpu` 3,186) |
| `apps/` (`.rs`) | — | 5,875 | `craft-anything-cli` 3,692; `craft-anything` 1,576; `craft-anything-web` 607 |
| `xtask/` (`.rs`) | — | 2,876 | Herramienta interna de workspace |
| `examples/` (`.rs`) | — | 116 | Ejemplos |
| **Total Rust (`.rs`)** | **1,172** | **471,001** | |
| Shell (`.sh`) | 21 | 1,966 | `packaging/` (21 scripts de empaquetado/nightly) |
| Python (`.py`) | 9 | 1,890 | `packaging/` (4), `crates/formats/tests/fixtures/` (2), `tasks/evidence/` (2), `assets/app-icon/trace.py` (1) |
| JS (`.js`) | 2 | 11 | `vendor/winit/src/platform_impl/web/web_sys/worker*.js` |

## 2. Olas de poda por módulo

### Ola 1 — Retiro de paridad `*_legacy*.rs` y dependencias muertas (`crates/formats`, `Cargo.toml`)
- **Alcance**:
  - Eliminar los 16 archivos `*_legacy*.rs` en `crates/formats/src/` (**11,360 LOC** medida con `wc -l`: `pcap_legacy.rs` 2,136; `java_class_legacy.rs` 1,078; `sourcemap_legacy.rs` 959; `wasm_legacy.rs` 902; `tarcpio_legacy_tests.rs` 877; `evm_legacy.rs` 853; `zip_legacy_tests.rs` 838; `dex_legacy.rs` 807; `java_ops_legacy.rs` 711; `dex_ops_legacy.rs` 694; `jsonc_legacy.rs` 587; `zip_file_legacy_tests.rs` 261; `pe_legacy.rs` 197; `har_legacy.rs` 193; `macho_legacy.rs` 147; `elf_legacy.rs` 116).
  - Retirar los módulos `mod legacy` y `mod parity_tests` que comparan contra esas copias en `dex.rs`, `dex_ops.rs`, `elf.rs`, `evm.rs`, `har.rs`, `java_class.rs`, `java_ops.rs`, `jsonc.rs`, `macho.rs`, `pcap.rs`, `pe.rs`, `sourcemap.rs`, `tarcpio.rs`, `wasm.rs`, `zip.rs` y `zip_file.rs`, migrando cualquier caso de borde único a fixtures fijos o a `storytold/craft-libs`.
  - Eliminar `rayon` y `proptest` de `[workspace.dependencies]` en `Cargo.toml`.
- **Validación**: `cargo test -p craft-anything-formats`, `cargo clippy -p craft-anything-formats --all-targets -- -D warnings`.

### Ola 2 — Consolidación de utilidades duplicadas (`formats`, `engines`, `analysis`, `testkit`, `evidence`, `js`)
- **Alcance**:
  - Sustituir `hexs` / `hex` manual en `verify.rs`, `authenticode.rs`, `pkcs7.rs`, `apk_sign.rs`, `codesign.rs` y `dotnet/cil.rs` por `hex::encode`.
  - Eliminar las implementaciones manuales de `base64` en `crates/formats/src/verify.rs:906` y `crates/testkit/src/crypto.rs:135` usando `craft_mime` / `base64`.
  - Unificar `percent_encode` entre `crates/analysis/src/web_har.rs:92` y `crates/engine/src/tools/web_common.rs:584`.
  - Centralizar `sha256_hex` (`crates/evidence/src/canonical.rs:20`, `crates/js/src/util.rs:46`, `crates/formats/src/verify.rs:227`, `crates/formats/src/dotnet/cil.rs:482`).
- **Validación**: `cargo test -p craft-anything-formats -p craft-anything-analysis -p craft-anything-engine -p craft-anything-evidence -p craft-anything-js`.

### Ola 3 — Adelgazamiento de traits de un solo uso y reexportaciones (`ai`, `engines`, `formats`)
- **Alcance**:
  - Eliminar `crates/ai/src/rebuild/output.rs` reexportando directamente desde `craft_anything_engine::outputs` en `crates/ai/src/rebuild/mod.rs`.
  - Eliminar `crates/formats/src/dex_ops.rs` y `crates/formats/src/java_ops.rs` una vez retirados sus `*_legacy.rs`.
  - Evaluar el reemplazo de `ToolPathLookup` (`crates/engines/src/lib.rs:45`) y `Fetch` (`crates/ai/src/window.rs:24`) por tipos concretos o closures simples.
- **Validación**: `cargo xtask layers`, `cargo test -p craft-anything-ai -p craft-anything-engines -p craft-anything-formats`.

### Ola 4 — Retiro/consolidación de pegamento Python y Shell bajo política A5 (**3,856 LOC**)
- **Alcance**:
  - **Empaquetado (`packaging/`, 3,166 LOC en 25 archivos `.sh`/`.py`)**: migrar la lógica de verificación y armado (`nightly-release-tests.py` 845 LOC, `nightly-archive.py` 126 LOC, `nightly_paths.py` 139 LOC, `nightly_plist.py` 68 LOC, `dmg/generate.py` 136 LOC, y wrappers `.sh` redundantes) a subcomandos de `xtask` en Rust, dejando en `.sh` únicamente los puntos de entrada mínimos exigidos por `AppRun`/CI/empaquetadores nativos.
  - **Generadores de fixtures (`crates/formats/tests/fixtures/gguf_current/generate.py` 126 LOC, `python315/generate.py` 109 LOC) y `assets/app-icon/trace.py` (60 LOC)**: convertir a generadores en Rust (`xtask` o test helper) o congelar fixtures binarios si ya no se regeneran.
  - **Scripts de evidencia (`tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py` 193 LOC, `tasks/evidence/JANOS-R5-2-F96F8C800FE8/check_runtime_snapshot.py` 88 LOC)**: conservar sólo como registro histórico cerrado o sustituir por `xtask` si siguen activos en `close_check`.

### Ola 5 — Salida de `vendor/` (**117,767 LOC**, 25.0% del Rust del repo)
- **Alcance**: mantener `vendor/winit` (59,257 LOC), `vendor/wgpu-hal` (55,324 LOC) y `vendor/egui-wgpu` (3,186 LOC) hasta que se cumplan los disparadores documentados en cada `CRAFT_ANYTHING.md`:
  - `vendor/winit`: actualizar cuando `eframe` adopte `winit` con rust-windowing/winit#4341 (`0.31` o backport `0.30`).
  - `vendor/wgpu-hal`: actualizar cuando `wgpu` incorpore selección compatible de versión Metal (gfx-rs/wgpu#10687 / #10592).
  - `vendor/egui-wgpu`: actualizar cuando `egui-wgpu` soporte filtrado manual en WARP o `wgpu` elimine la penalización de sampler heap.

## 3. Saneamiento de la cola en `tasks/backlog/`

Inventario medido en `tasks/backlog/` (198 fichas actuales incluyendo esta ficha):
- **Por estado**: `blocked`: **163**, `open`: **35**.
- **Por madurez**: `idea`: **174**, `lista`: **24**.
- **Por severidad**: `P1`: **25**, `P2`: **94**, `P3`: **74**, `P4`: **5**.
- **Por tipo**: `desarrollo_normal`: **65**, `rutinario`: **64**, `delicado`: **55**, `arquitectura_critica`: **11**, `mecanico`: **2**, `desarrollo_delicado`: **1**.
- **Por prefijo de hito**: `JANOS-R2`: **102**, `JANOS-R5`: **74**, `JANOS-R3`: **15**, `JANOS-R1`: **5**, `JANOS-R4`: **1**, `JANOS-HIPERADELGAZAMIENTO`: **1**.

### Acciones de saneamiento recomendadas (requieren confirmación de `OWNS` sobre `tasks/backlog/`)
1. **Completar metadatos de bloqueo**: las 163 fichas con `status: "blocked"` carecen de campo `blocked_reason:` explícito; normalizar el motivo de bloqueo (toolchain `rustc 1.97` pendiente, dependencia de `craft-libs`, o decisión humana).
2. **Triaje de fichas `idea` vs `lista`**: 174 de las 198 fichas están en `madurez: "idea"`. Promover a `lista` únicamente las ejecutables tras desbloqueo de toolchain (`rustc 1.97`) y cerrar/fusionar duplicados en `JANOS-R2` (102 fichas) y `JANOS-R5` (74 fichas).
3. **Priorizar ejecución tras auditoría**: despachar primero la Ola 1 (`*_legacy*.rs` y `Cargo.toml`) por tener riesgo acotado a `crates/formats` y mayor reducción inmediata de código duplicado.
