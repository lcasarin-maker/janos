# Triaje de conciliación de contribuciones upstream

Fecha de comprobación: 2026-12-20. Base local `6c26f08d10a7245bc03c481fbacea622db4faafb`; referencia pública U `7a7c4017adddccf4f41d9dfefa854d81c30f9e0f`.

La ficha `tasks/backlog/JANOS-R5-2-885D92274AF5.md` exige conciliar #193 con #486 y confirmar duplicación #468/#500. ROADMAP local, línea 254; [ROADMAP U, línea 257](https://github.com/storytold/craft-anything/blob/7a7c4017adddccf4f41d9dfefa854d81c30f9e0f/docs/ROADMAP.md#L257). Continúa bloqueada por dependencias externas.

## Estado de las dos conciliaciones

| Contribuciones | Evidencia pública y estado | Residual |
|---|---|---|
| [#193](https://github.com/storytold/craft-anything/pull/193) y [#486](https://github.com/storytold/craft-anything/pull/486) | #193 abierta, sin fusionar, con conflictos (mergeable=false, dirty). El [mantenedor pidió rebase](https://github.com/storytold/craft-anything/pull/193#issuecomment-6566286130) preservando ambas aportaciones. #486 fusionada en `09849084dfb22b4d1ae5d4abbc7411d18942f77b`, ancestro de main y U; abarca i18n.rs, ru.tsv, localization.md y xtask coverage. | Conciliación por quien mantiene #193 pendiente. |
| [#468](https://github.com/storytold/craft-anything/pull/468) y [#500](https://github.com/storytold/craft-anything/pull/500) | #468 abierta, con conflictos. El [mantenedor distingue los comportamientos](https://github.com/storytold/craft-anything/pull/468#issuecomment-6585998321) y [espera respuesta hasta el 29 de diciembre](https://github.com/storytold/craft-anything/pull/468#issuecomment-7760747127). #500 fusionada en `2e4afc535cebb6ee556c5ea3f6b4e454487853f9`, ancestro de main y U; abarca verificación y clasificación de sitios y documentación. | #500 cubre un sitio realmente estático que no necesita compilación. #468 propone tratar una carpeta existente como sitio compilado, lo que no demuestra si sus salidas están al día. Hay solapamiento parcial y falta confirmación de duplicación por upstream. |

## Evidencia funcional de #500

- `5a5991d9ba484ef139642d603a55afbb4ff9acb0`, `/tmp/janos-wave-green-reconciled-20261220.log:517`, SHA-256 `61332458371684ce60e78569bb274646b3678b7c02b7d77f6be9a413520212ad`: `test rebuild::check::tests::a_static_site_has_nothing_to_build ... ok`. Archivo de prueba idéntico en la base local.
- `7b93b033467ccda1746da3b59b44e47c8c97c51a`, `/tmp/janos-83a-upstream-validation-20261221.ai.log:498`, SHA-256 `1305d4a22f18e2e42598e420b8fe82f709ba20c1a9255b531f118f629fc3fb97`: `test rebuild::check::tests::a_static_site_has_nothing_to_build ... ok`. El artefacto pertenece a un grupo cuyo resultado global fue rc101; se acredita sólo el nominal.

No se ejecutaron pruebas nuevas ni se contactó a los titulares. El caso estático está acreditado mediante evidencia nominal; las dos condiciones externas del criterio completo permanecen pendientes. Conservar la ficha abierta y evitar duplicar contribuciones públicas mientras se resuelven.
