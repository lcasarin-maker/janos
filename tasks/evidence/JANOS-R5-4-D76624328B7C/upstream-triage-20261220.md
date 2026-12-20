# Triaje upstream del selector de modelos

Fecha de comprobación: 2026-12-20. Base local `6c26f08d10a7245bc03c481fbacea622db4faafb`; referencia pública U `7a7c4017adddccf4f41d9dfefa854d81c30f9e0f`.

La ficha `tasks/backlog/JANOS-R5-4-D76624328B7C.md` exige reproducir el selector Bionic/LM Studio, identificar la condición y cubrirla. Permanece bloqueada. ROADMAP local, línea 813; [ROADMAP U, líneas 919–921](https://github.com/storytold/craft-anything/blob/7a7c4017adddccf4f41d9dfefa854d81c30f9e0f/docs/ROADMAP.md#L919).

## Evidencia upstream

- [#140](https://github.com/storytold/craft-anything/issues/140) está cerrado como completado. El [comentario de diagnóstico](https://github.com/storytold/craft-anything/issues/140#issuecomment-7799222880) identifica LM Studio instalado con el servidor apagado.
- [#3043](https://github.com/storytold/craft-anything/pull/3043) se fusionó en `0323270b3703e182e7acb8cbb8e81fae3f5a3d63`. `git merge-base --is-ancestor 0323270b3703e182e7acb8cbb8e81fae3f5a3d63 7a7c4017` dio rc0; el mismo control frente a la base local dio rc1. U explica en Settings AI y CLI Detect que el descubrimiento necesita el servidor activo.
- Rutas upstream de producto relacionadas: AI `detect.rs`, CLI `ai_cmd.rs`, UI `builders.rs`, `lib.rs`, `settings_ui.rs`, `i18n/awaiting.txt`, pruebas `smoke.rs` y documentación. La absorción del cambio upstream en el código local está pendiente.

## Controles observados reutilizables

| Candidato y alcance | Resultado literal | Artefacto y SHA-256 |
|---|---|---|
| `7b93b033467ccda1746da3b59b44e47c8c97c51a`, componente AI lib: 1041 PASS, 0 FAIL, 4 ignored. `detect.rs` idéntico a U; existen cambios en proveedor y dependencias fuera del fixture. | `test detect::tests::lm_studio_with_its_server_off_is_explained ... ok` | `/tmp/janos-83a-upstream-validation-20261221.ai.log:356`, `1305d4a22f18e2e42598e420b8fe82f709ba20c1a9255b531f118f629fc3fb97` |
| `3a13c987cd0b39f52d975b716ff8de8115879332`, suite UI rc0. Fuentes de diagnóstico, consumidor y lock coinciden con U; el delta de smoke del candidato no altera este caso. | `test settings_say_why_no_model_server_is_listed ... ok` | `/tmp/janos-ui-a-62d-standard-font-suite-20261221.log:533`, `ec817518101d9259ca664dd6dd05f207783f2cdc6433d652bc89ca74df5fb117` |

Los controles sintéticos acreditan la causa del servidor apagado y el diagnóstico visible. El primer artefacto procede de una validación más amplia cuyo resultado global fue rc101; se reutiliza sólo el control AI nominal. La suite UI dio 482 PASS únicos, cero fallos y un ignored. Los controles no acreditan la reproducción del entorno original ni la condición concreta de Bionic. Falta incorporar el cambio upstream al producto local, comprobar ese residual y acreditar el criterio completo. No se ejecutaron pruebas nuevas en este triaje y el cierre permanece pendiente.
