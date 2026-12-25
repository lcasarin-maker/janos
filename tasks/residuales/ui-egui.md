# Residuales: ui-egui

Líneas comprobadas en `1da97c81`.

- P3: `openrouter_environment_key_opens_model_picker` siembra `want` sin pulsar el control (`crates/ui-egui/src/settings_ui.rs:3450`, `:3472`).
- P3: `key_controls` trata una entrada de sólo espacios como vacía y conserva `wanted` y el botón "Add"/"Use this" con la clave del entorno; no envía solicitudes por sí sola (`crates/ui-egui/src/settings_ui.rs:1475-1495`).
