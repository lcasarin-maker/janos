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

## Cobertura exacta del candidato rebasado

El 2026-12-21, la comprobación de traducciones terminó con rc0 sobre
`f76fb8726bf296774e8ea638baa9f492e30dbf33`, árbol
`0854ad91a5aef726e7acb56d3e4ab89baa45c998`, con base `11927d99` y
checkout limpio. La ventana empezó a las 01:07:55 UTC y terminó a las
01:11:35 UTC. El preflight registró literalmente `PRE FREE FREE FREE FREE`
y el postflight `POST FREE FREE BUSY FREE`. Se terminó la invocación propia;
el postflight no acredita disponibilidad de los cuatro candados para una
nueva ventana.

Comando reproducible desde `/tmp/janos-luna-cfa-main119-20261221`, con las
rutas personales expresadas mediante `$HOME`. El recibo conserva el comando
literal utilizado.

```sh
CARGO_BUILD_JOBS=1 CARGO_NET_OFFLINE=true \
CARGO_TARGET_DIR="$HOME/projects/janos/target" \
RAYON_NUM_THREADS=4 OMP_NUM_THREADS=4 OPENBLAS_NUM_THREADS=4 HEAVY_JOB_MAX_LINES=0 \
python3 "$HOME/projects/delfos/tools/heavy_job.py" \
  cargo +stable run --quiet --offline --locked --package xtask -- i18n-coverage
```

Los 14 catálogos emitieron cada uno 1195 claves consultadas, **0 faltantes**,
193 pendientes de traducción y 1539 entradas. Por ejemplo, la línea literal
para el catálogo español fue:

```text
es: 1195 lookup keys checked, 0 missing, 193 awaiting translation (1539 catalog entries)
```

Se cotejaron las 14 líneas de `zh-hans`, `zh-hant`, `ru`, `ko`, `cs`, `de`,
`ka`, `es`, `it`, `vi`, `pt-br`, `tr`, `th` y `et` en el registro completo.

| Registro local | SHA-256 |
|---|---|
| `/tmp/janos-cfa-main119-coverage-v2-20261221.receipts` | `a3e0ab2b374c8313f518cc7538d421897b236711eeb840e8884454c3546d9978` |
| `/tmp/janos-cfa-main119-coverage-v2-20261221.log` | `0ec1534a37416a71be12a9fc1e43726147bc080fcab1ef2c03340891d869ca90` |
| `/tmp/janos-cfa-main119-coverage-v2-20261221.py` | `9c9bd5d0b35f0b4bfb2aaafac2188e2953ee6235dd00ae783e75ac5589686ddc` |
| `/tmp/janos-cfa-main119-coverage-20261221.receipts` (intento previo COULD_NOT_RUN; preflight `BUSY BUSY FREE FREE`) | `28a39197f1a89f4f4146199c1021c475a55392e54dfcc64295c87b2903198529` |

## Reutilización y controles pendientes

Los seis nominales históricos de xtask se conservan por equivalencia. Se
compararon `xtask/src/i18n_coverage.rs` del verde `72a7a4676dbabb598d490a19ddf840913b6c481a`
(blob `b62cde87a3fb13d3a3d91cad9e371b25632c7506`) y de `f76fb872`
(blob `19aaa69c809278a7cc106c8cae46724d9dcb9b8f`). El diff del módulo
completo se limita al formato de dos expresiones. Coinciden también los
blobs de `xtask/src/main.rs`, `xtask/Cargo.toml`, `Cargo.toml` y `Cargo.lock`.
El registro histórico, SHA-256 `0736e78cd986700be664fcd5750185741edfe4c6b9c33a21bc8ab9f62bcc4be7`,
contiene los siguientes resultados `ok` del módulo `i18n_coverage::tests`:

| Prueba | Línea |
|---|---:|
| `combined_awaiting_keys_are_unique` | 9146 |
| `concurrent_awaiting_entries_are_preserved` | 9147 |
| `format_arguments_preserve_pending_translation_lookups` | 9148 |
| `invalid_awaiting_names_are_rejected` | 9149 |
| `settings_row_labels_follow_their_translation_contract` | 9150 |
| `unreadable_awaiting_fragments_are_rejected` | 9153 |

Estos seis PASS pertenecen a `72a7a467`; la suite histórica terminó rc101.
La recuperación exacta de cobertura sobre `f76fb872` aporta el resultado
actual frente a las fuentes y los catálogos del candidato. La suite completa,
Clippy y el escaneo afectado siguen pendientes de acreditación para integrar
el cambio delicado. La selección estática previa identificó también la ficha
cerrada `8A4267E2F6E9`, afectada por `awaiting.txt`; su comprobación integra
la guarda pendiente. Esta ventana no ejecutó el escaneo ni esa comprobación.
La ficha CFA permanece abierta y el permiso de excepción está pendiente de
resolución.

## Recuperación del detector de etiquetas de accesibilidad, 21 de diciembre

La cobertura en `80103219` terminó rc1 al identificar las claves `Resize the list`
y `Resize the side panel` como ajenas a los usos reconocidos. Ambas tienen
consumidores reales en las etiquetas de los separadores. El nuevo detector
reconoce el argumento de traducción de `widgets::name_resize_handle`, sin
incluir el identificador del panel como clave. Se conserva el catálogo y la
semántica del consumidor UI.

Base de integración `0b299ffe1b8e6f7b1dbc9dcee16517a5ef462582`.

| Candidato exacto | Commit | Árbol |
|---|---|---|
| Rojo | `b4f9edac6ee432587f1e621595fe9bdb8169d6df` | `c029849bd496d0b771005f95875b45b6a9dc8c2f` |
| Verde | `194130588f47853d37a61d78b404f28d519541ff` | `0170f312ec43a52e6068c75d5fd77600db293d70` |

El único delta rojo a verde es el brazo de reconocimiento
`("widgets", "name_resize_handle") => &[2]` del detector. Ambos candidatos
conservan la misma prueba, el manifiesto y el lock. Blobs del módulo xtask rojo
`e290507ba2ceebb3a63f1aee441e7e8e2820a8ee`, verde
`5b8e23537686590563afd5c2b950f79b21bf0407`, y `Cargo.lock`
`01433e4475ac4563a4276c4a46c0e972d86fa613`.

Comando exacto en ambos árboles:

```sh
cargo +stable test --offline --locked -p xtask i18n_coverage::tests::resize_handle_labels_are_translation_lookups_but_panel_ids_are_not -- --exact --nocapture --test-threads=1
```

Rojo rc101, aserción del conjunto de claves en `xtask/src/i18n_coverage.rs:291:9`:

```text
assertion `left == right` failed
  left: {}
 right: {"Resize the list", "Resize the side panel"}
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 46 filtered out
```

Verde rc0:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 46 filtered out
```

Comprobación de cobertura real sobre el verde exacto:

```sh
cargo +stable run --quiet --offline --locked --package xtask -- i18n-coverage
```

Rc0 en los 14 catálogos (`zh-hans`, `zh-hant`, `ru`, `ko`, `cs`, `de`, `ka`,
`es`, `it`, `vi`, `pt-br`, `tr`, `th`, `et`), con idénticos conteos por catálogo:

```text
es: 1197 lookup keys checked, 0 missing, 195 awaiting translation (1539 catalog entries)
```

| Registro local | SHA-256 |
|---|---|
| `/tmp/janos-terra-cfa-lint-validation-20261221.py` | `f8001a6c617877265fc382554c4c09c146079e34f506f43ec82f321188e12256` |
| `/tmp/janos-terra-cfa-lint-validation-20261221.receipts` | `04467e10addd456dac77efb09f6020616d5b5700001efa301f5b5ac936f5ae79` |
| `/tmp/janos-terra-cfa-lint-validation-20261221.red.log` | `eac219eaecdea0dbf02b5d9cc219bed3d2481b3d34639fc282b6f1c254bb9a49` |
| `/tmp/janos-terra-cfa-lint-validation-20261221.green.log` | `e8364460ef9f31ca273cb0050dbe604f63a8488df76bfc66ea190231fddd2d54` |
| `/tmp/janos-terra-cfa-lint-validation-20261221.coverage.log` | `a213ca51e8a8668c7586cbae4a2fa9bab9b9cb78e0c6384a992632b4d4403c53` |

Dos observaciones iniciales separadas por 15 segundos acreditaron los cuatro
candados libres. Una sola carga Janos adquirió slot1 (PID 130205, scope
`run-u34164.scope`, `cpu.max=400000 100000`, `memory.max=17179869184`). El
titular concurrente atribuido posteriormente a Delfos era slot2 PID 134348,
scope `run-u34173.scope`. El recibo terminal de Janos acredita
`POSTFLIGHT holders={} Janos=RELEASED`, cuatro candados libres a las
05:27:00.593102 UTC y `HEAVY_END rc=0`.

Las seis pruebas nominales históricas citadas arriba y la suite xtask histórica
(44 PASS) conservan su alcance anterior. El delta del detector incluye su nuevo
control discriminante, pero no se volvió a ejecutar la suite xtask ni se
ejecutaron la suite completa, Clippy o el escaneo afectado. El `close_check`
de la ficha cerrada `8A4267E2F6E9` sigue pendiente en este candidato. Luis
aprobó una integración parcial condicionada al rojo causal, verde, cobertura
actual y revisión independiente, según la comunicación del coordinador. El
registro específico de excepción conserva el alcance de esa decisión y las
comprobaciones pendientes. CFA permanece abierta y delicada.

## Validación residual de xtask (2026-12-21)

Candidato probado: `6b0787fc7c5cfc80f92b1a293957f88404864936`, árbol
`623344ca4341877f3aade2be1caf8ca9a4dc8503`, checkout aislado limpio
`/tmp/janos-terra-cfa-residual-xtask-20261221`. La rama principal avanzó
posteriormente a `b3fdf2477dd573746415749e13435bd5acf2534e` exclusivamente
por cuatro archivos documentales ajenos a xtask. Esta comprobación acredita
el candidato aislado citado y queda pendiente de conciliación al integrar
el presente registro documental.

Comandos y resultados literales:

```text
cargo +stable test --offline --locked -p xtask --bin xtask i18n_coverage::tests -- --test-threads=1
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.14s
cargo +stable clippy --offline --locked -p xtask --all-targets -- -D warnings
    Finished `dev` profile [optimized + debuginfo] target(s) in 20.25s
```

Ambos comandos devolvieron rc0. El grupo nominal incluye las once pruebas
`i18n_coverage::tests`, incluida `resize_handle_labels_are_translation_lookups_but_panel_ids_are_not`.

| Recibo o registro | SHA256 |
| --- | --- |
| `/tmp/janos-terra-cfa-residual-xtask-20261221.receipts` | `06b964d5fcc8331aceb444867564062460b20aa6178384167c4263461ac856f0` |
| `/tmp/janos-terra-cfa-residual-xtask-20261221.nominals.log` | `37329e4783f828e243a9bceb92741dc8fd1a24e8eafce2e6a822af28e1e34bce` |
| `/tmp/janos-terra-cfa-residual-xtask-20261221.clippy.log` | `cfd3c11d7eb73fb2f0e4e2c035178e125306152878d62277555789321aa5e7d6` |
| `/tmp/janos-terra-cfa-residual-xtask-20261221.py` | `8910dce83e95e406744b656de9072f1e84ae6a647c48c74a32cbb02efbbf5b81` |

Las observaciones del preflight a las 06:09:28 y 06:09:43 UTC acreditaron
cuatro candados libres y bus de usuario disponible. Se utilizó un único
slot de Janos, slot1 PID 297801, scope `run-u34358.scope`,
`cpu.max=400000 100000`, `memory.max=17179869184`, un trabajo de Cargo y
el target compartido `$HOME/projects/janos/target`. Espacio disponible al
inicio: 42634780672 bytes. Recibo terminal a las 06:13:33 UTC:
`HEAVY_END rc=0` y `POSTFLIGHT holders={} Janos=RELEASED`.

La cobertura, los rojos y los verdes ya registrados conservan su evidencia.
Esta ejecución adicional acredita Clippy de xtask y los once nominales del
módulo; quedaron 36 pruebas de xtask filtradas. Sigue pendiente la suite
completa en el candidato actual y el escaneo afectado, incluido el control
`8A4267E2F6E9`, bajo la excepción documentada previa. CFA conserva estado
abierto y clasificación delicada.
