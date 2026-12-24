# Dictamen ciego — JANOS-R5-4-F91944F7009B

- **Veredicto:** `APROBADA`
- **Revisor independiente:** `6ad10745` (solo lectura)
- **Commit auditado:** `40de50cc38e8d2d1fc79c0d15ba2963cfb54b2ee`
- **Rama:** `lcasarin-maker/debt-janos-f919`

## Verificaciones confirmadas
- Cumplimiento estricto de `OWNS` (`Cargo.lock`, `crates/ai/Cargo.toml`, `crates/ai/src/model.rs`) y ausencia de rutas privadas o nombres de repos privados de flota.
- Decodificación y reescalado acotados (`MAX_IMAGE_FILE_BYTES = 32 MiB`, `MAX_DECODE_DIMENSION = 16_384`, `MAX_DECODE_PIXELS_BYTES = 256 MiB`, verificación previa `into_dimensions()`, reescalado iterativo a `<= MAX_IMAGE_BYTES`), rechazando bombas de descompresión y formatos inválidos sin consumo descontrolado de memoria.
- `cargo +stable test --offline --locked -p craft-anything-ai oversized_picture_is_resized_with_bounded_decode`: `1 passed; 0 failed`.
- `cargo +stable test --offline --locked -p craft-anything-ai --lib model::tests`: `7 passed; 0 failed`.
