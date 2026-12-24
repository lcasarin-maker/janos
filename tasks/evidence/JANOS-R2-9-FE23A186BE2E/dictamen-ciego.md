# Dictamen ciego R2 — JANOS-R2-9-FE23A186BE2E

- **Veredicto:** `APROBADA`
- **Revisor independiente:** `87423776` (solo lectura)
- **Commit auditado:** `4300cd05a02bd4f10b48f3c2b316080b2654b606`
- **Rama:** `lcasarin-maker/debt-janos-fe23`

## Verificaciones confirmadas
- Chequeo atómico `CallOptions::expected_project` en `Engine::call_inner` bajo lock `self.session` (elimina ventana TOCTOU y evita escritura en proyecto nuevo).
- `PinnedProjectHost` en `AiHub::start_builder_pinned` y `AiHub::start_extractor_pinned` (cierra bypass de `ApiConversation` vía `EngineHost`).
- `cargo +stable test --offline -p craft-anything-ai running_job_does_not_write_evidence_to_new_project -- --nocapture`: `2 passed; 0 failed`.
- `cargo +stable test --offline -p craft-anything-ai pinned_project_host_rejects_calls_after_project_switch -- --nocapture`: `1 passed; 0 failed`.
- `cargo +stable test --offline -p craft-anything-engine session::tests -- --nocapture`: `7 passed; 0 failed`.
- `cargo +stable test --offline -p craft-anything-engine sign_in_records_in_the_project_it_started_in -- --nocapture`: `1 passed; 0 failed`.
