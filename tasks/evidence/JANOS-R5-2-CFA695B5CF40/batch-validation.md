# Validación agrupada — CFA695B5CF40

Producto congelado para validación verde: `72a7a4676dbabb598d490a19ddf840913b6c481a` (árbol
`903f823b406a1d09e062ca73f2752e7d7a8dffc9`). Candidato con mapa documental
`f1ed78ac6fd7b7d006d83e709a3094a15f379335` (árbol `2fc38a1d55577b85adde3fc804004fa61325071a`).

Estado de este recibo: **controles verdes, controles de integración y close_check
pendientes de acreditar**. El estado de la ficha permanece abierto. Se conserva
la preparación anterior cuando existe. El recibo corresponde a la evidencia
disponible antes del resultado terminal verde.

## Controles previos en la base

Recibo histórico de la ventana CFA: `/tmp/janos-cfa-validation-20261221.receipts` (SHA-256
`4c8f6d6d060239459910780f87226adaac651639d65e2419069670c36e9c52b8`). Base de pruebas `d6da611a6cedcb933d5d95a320a4838a68944f4f`.
Cada uno de los tres controles registró una prueba fallida, cero aprobadas,
y fallo causal.

| Prueba | rc | SHA-256 registro individual |
|---|---:|---|
| `concurrent_awaiting_entries_are_preserved` | 101 | `6ccf2dfcfaadfb1aafc85a4610a925a625c0667dab70f9ccc6c394fe63b38fd8` |
| `invalid_awaiting_names_are_rejected` | 101 | `cfc67a55a69fa178a089d101fea49ec3c9b7e9631980dc3181488dad2e84804b` |
| `unreadable_awaiting_fragments_are_rejected` | 101 | `7025b35bd4249ba8d55bedbfca61d63d861e946e98c5511651417e2ba2b85869` |

La suite xtask del candidato histórico `53889984` registró 44 pruebas
aprobadas, mientras la comprobación de cobertura de traducciones registró
faltantes y entradas obsoletas. El control clippy encontró el aviso
preexistente documentado en la conciliación. Estos resultados corresponden al
candidato histórico; el detector corregido, las nuevas entradas inglesas
y los controles integrales del candidato actual requieren validación verde.
Se preservan los pormenores y límites en `preparation.md`.

## Controles correctivos en la base del lote actual

La ejecución posterior de los correctivos de detección registró dos rojos
causales adicionales, separados de los tres históricos de la ventana anterior.
Recibo en curso: `/tmp/janos-composed-green-validation-v2-20261221.receipts`,
registros locales `red_1` y `red_2`. Cada ejecución terminó rc101 con una prueba
fallida y cero aprobadas.

| Prueba | Base y árbol | SHA-256 registro individual |
|---|---|---|
| `format_arguments_preserve_pending_translation_lookups` | `f21f50ec6c580e9b6ba79a9ec449c2448ed295f8` / `9a56f4e05192bbdfa0afd2efbe47248ef08d9d4c` | `76d70dee484be6730da8748f657142cc2e785bf0b7a08406266f023883f80fe8` |
| `settings_row_labels_follow_their_translation_contract` | `7dd63c952b62d8d9f5dc523145adf1f3248550f8` / `6d3a9c3cbba1ad5d54f5452d1ec99a3a2133f429` | `2004476cc77579fa68f74a96722b829d9d50f534f9d6c117b5e330e306330ec8` |

Diagnósticos literales de las aserciones discriminantes:

- `pending lookup keys inside format arguments must remain valid`
- `settings row keys must count and unrelated arguments must not`

Estos dos resultados acreditan los controles negativos. Los resultados
verdes, el escaneo y el cierre continúan pendientes.

## Revisión independiente

El correctivo `64e28086` recibió aprobación estática independiente.
La composición posterior incorporó el control del detector de filas
traducibles y el ajuste documental de alcance de las comprobaciones.
La revisión y comprobaciones finales del candidato agrupado quedan pendientes.

## Separación del candidato CFA

La ejecución verde agrupada del 2026-12-20 sobre `72a7a4676dbabb598d490a19ddf840913b6c481a` registró los seis controles nominales del `close_check` como `ok` en las líneas 9146–9153 de `/tmp/janos-composed-green-validation-v2-20261221.workspace.log` (SHA-256 `0736e78cd986700be664fcd5750185741edfe4c6b9c33a21bc8ab9f62bcc4be7`), con rc101 general de la suite. El mismo recibo registró `cargo +stable xtask i18n-coverage` rc0 en ese candidato y 14 informes con 0 claves faltantes, 1208 consultadas y 211 pendientes de traducción por catálogo (log `coverage.log` SHA-256 `29c5a4c50a0a62ea61d67ddd6631f5a6d5aa078c4930d7764cd80e7fea193c8a`). La evidencia sigue atribuida al candidato agrupado.

La separación desde `6c26f08d10a7245bc03c481fbacea622db4faafb` conserva el instrumento formateado, la documentación, la lista histórica saneada y el fragmento de siete claves históricas de `16eedd49fc860cd918db2c1be2f73e60d0431893`, además de esta ficha abierta y sus evidencias. Excluye los fragmentos ingleses de las otras fichas y sus cambios de producto. La composición altera el conjunto de fuentes y catálogos analizados respecto a la corrida verde agrupada. La cobertura de traducción exacta, los controles integrales por riesgo delicado y el escaneo de esta composición siguen pendientes; la aceptación de los resultados históricos no acredita todavía su cierre.
