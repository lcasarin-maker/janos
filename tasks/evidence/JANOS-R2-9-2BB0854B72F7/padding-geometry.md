# Intentos de comparación geométrica del padding

Ficha 2BB0854B72F7, abierta. El cambio de producto `882014138f7409aa4f3213a857585ca42c2a9ff4` centraliza los valores históricos respecto a su padre `81ee7a888fc6c36118866c95e7499d5405282b08`. Los candidatos de medición aislados instrumentan exclusivamente las pruebas, con escenas sintéticas pasivas. El criterio requiere seis registros únicos de rectángulos outer/content e insets antes y después, ambos nominales PASS, y comparación literal por ID.

## Identidades de los intentos (20 de diciembre de 2026)

| Tentativa | Fase | Commit | Árbol |
|---|---|---|---|
| Inicial | BEFORE | `56773fcd3641efcb0ef557b7ff4483238968e23d` | `5e483ce717aa768bbcb882763f25a08b5bb8bf43` |
| Inicial | AFTER | `846104807ffc85bb57abcbc26f9fc75979767839` | `49c99baabbbc85dc6daf0dfd66e8215eec87e874` |
| Gestión de texturas | BEFORE | `844e077b12841832c3c1cbcc3caaf4e3a38217c9` | `7c899ce9d61bc263d2853616340d1bb866154fc4` |
| Gestión de texturas | AFTER | `43cad8f5e535237167dfc5d6d7618922e137bfd4` | `93777a009871f00c850967c65762f3e374cbffd8` |
| Separador de panel | BEFORE | `7b3ede83879b62a9adb0dfe72da1fdf95c1bf492` | `2f57bed73858c93b949e2a1aa13d538d9f1df4d9` |
| Separador de panel | AFTER | `804c6fbd5a677101f94799ead4ea92d677c89fd1` | `e820de0ec491ffc42fd1b6b739b1cba053e09566` |
| Estilo global | BEFORE | `3588ebf9f47ea3cbeb90f5de9552f217eed53e1f` | `6284fb386d844be60b15f64ae6ae1b3920dcce9c` |
| Estilo global | AFTER | `50120f399572c1012cb2f23b0518aa13c270f6be` | `cfff4d1cb5670049699726e55098a3ad03a6ce1c` |

Durante las tres primeras tentativas main permaneció en `c00c48a4bab229d4db19cc310cf5044bcf2dc5e5`. Cada una empleó una ventana canónica, un job de compilación, un hilo de prueba, Cargo offline/locked y la provisión de fuentes CI verificada 13/13 en preflight. Los tres recibos terminan con `POST candidate_exact=True locks=4/4`. En las tres primeras se lanzó este comando literal únicamente en BEFORE:

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --lib theme::padding_geometry::six_real_frame_rectangles_match_historical_padding -- --exact --test-threads=1 --nocapture
```

## Resultados

1. 13:46:10–13:52:10 (UTC−06), sesión 61876. BEFORE rc101, 0 PASS, 1 FAIL, 0 mediciones. Falló el harness con `Dropped TexturesDelta with 3 unapplied deltas. Deltas need to be handled. If you want to drop this intentionally call \`clear\` before dropping.` El recibo marca `CHECK before FAIL_OR_COULD_NOT_RUN measurements=0`. AFTER quedó sin ejecutar. Comparación COULD_NOT_RUN.
2. 13:55:13–14:01:23, sesión 75271. BEFORE rc101, 0 PASS, 1 FAIL. El harness superó la gestión de texturas y emitió tres registros históricos (abajo), pero falló al cotejar el margen efectivo del rail: `workbench-rail insets [4.0, 9.0, 10.0, 8.0]`. La revisión identificó el efecto del margen exterior del separador de egui en esta comparación. El recibo marca `CHECK before FAIL_OR_COULD_NOT_RUN measurements=3`. AFTER quedó sin ejecutar. Comparación COULD_NOT_RUN.
3. 14:11:45–14:16:55, sesión 48374. BEFORE rc101, 0 pruebas ejecutadas y 0 mediciones por incompatibilidad de API en la fixture. El compilador informó `error[E0599]: no method named style found for reference &egui::Context in the current scope` en `theme.rs:1150:39`; la llamada `ctx.style()` no existe en egui 0.36.2. El recibo marca `CHECK before FAIL_OR_COULD_NOT_RUN measurements=0`. AFTER quedó sin ejecutar. Comparación COULD_NOT_RUN.

Salida literal de los únicos tres registros históricos completos (tentativa 2):

```text
PADDING_GEOMETRY prompt-box content=[17.0, 15.0, 1429.0, 133.0] outer=[0.0, 0.0, 1440.0, 144.0] insets=[17.0, 11.0, 15.0, 11.0]
PADDING_GEOMETRY attachment-fallback content=[26.0, 18.0, 147.75, 42.0] outer=[17.0, 15.0, 150.75, 45.0] insets=[9.0, 3.0, 3.0, 3.0]
PADDING_GEOMETRY sidebar-empty content=[20.0, 144.0, 203.46875, 178.0] outer=[8.0, 142.0, 211.46875, 180.0] insets=[12.0, 8.0, 2.0, 2.0]
```

## Recibos y logs locales

Cada prefijo en `/tmp/` identifica el script, su recibo íntegro, el log de BEFORE y el log exterior del wrapper. En la cuarta tentativa también identifica el log de AFTER y la comparación JSON. SHA256 literal:

| Prefijo | Extensión | SHA256 |
|---|---|---|
| `janos-terra-padding-geometry-validation-20261220` | `.py` | `a11903eb057a6e1431d8f965f89be2b8462e2b92eb80c0ebc37a336984b647e9` |
| | `.receipts` | `805566beaa3122873bc66e36fe20fb47a05fdc4a817bd0e7ad90b06928d04061` |
| | `.before.log` | `2f2158bd49cfd1eedd581f944f6083d73ec78f74db4d6c2a620f048a4c73a0b2` |
| | `.log` | `38369a67d7137be19770f827e4283da69f6b6a0125aee0b25b0dbd86e682c2f1` |
| `janos-terra-padding-geometry-textures-fix-validation-20261220` | `.py` | `3fbe0267ed11d0bcb0f2d1a0f62d3152a9f88d0f45c7600a77c3ae833fdf57d5` |
| | `.receipts` | `b73765cc0878c514853368ee3c798d16c0d481e3d95610b8a94f7359f57fd7e0` |
| | `.before.log` | `e458bc4b698ecaefc8d55e06719d62f147b567bc37ad647660f085b1e7a02f6b` |
| | `.log` | `c3de633447ceed9022bd39a4b9164cf363dba2c8566665f30edde1aeaad5a9d3` |
| `janos-terra-padding-geometry-separator-fix-validation-20261220` | `.py` | `36c8db5f219460db0116de8ca6a3ab3e6bf7b4c6386287b148716df567b6f038` |
| | `.receipts` | `9eb99556f5a1827ed1a057c261219b2ac7a433152a4c993a825ab5acff779f26` |
| | `.before.log` | `4c4e24505f4dc518db0aab64279c44e9e891e4e5258a5fc3faef247a90070334` |
| | `.log` | `f657b4f627e03e87302dc5580e002fd629381510c82cc5a714cd53e736eb5304` |
| `janos-terra-padding-geometry-global-style-fix-validation-20261220` | `.py` | `e5d4eb340d9729637a68cf3cbcaac8fa7704a000c4c32699553f3641a8e5fa86` |
| | `.receipts` | `b8696d610d604d3d1bf8f3d2877e73c0a0b77bcef6377ff10b0f5c5afb112591` |
| | `.before.log` | `ea91c4d199d1d41ff4e4bedec7bd7310b476c452a76914e7f9e77bbfaf3c5fd9` |
| | `.after.log` | `0fbc50e2e53868a0a71ee3d2040808c4dbc4588af4a20997f12a11a9ed7ae953` |
| | `.comparison.json` | `76e595f4bf4419113fe10ef81fd28abbfc63be98c38e4291bf50d08107d2f70c` |
| | `.log` | `e0eff3b4014551774936612eaf8a4f89e854c6c7c099f612fec5f9062491b4dd` |

En las tres primeras tentativas la cobertura máxima observada fue 3/6 registros históricos completos y 0/6 registros posteriores. La equivalencia geométrica quedó pendiente en esas tentativas. La ficha conserva su criterio original, su estado abierto y su centinela. La evidencia vigente de los 11 nominales del grupo acredita el alcance anteriormente registrado en [batch-validation.md](batch-validation.md). La instrumentación de comparación queda fuera del producto integrado.

## Cuarta tentativa. Recuperación comparativa acreditada

La corrección de fixture aprobada en revisión independiente reemplaza `ctx.style()` por `ctx.global_style()` (API de egui 0.36.2) en los dos descendientes aislados. El patch-id de ambos cambios es `b3f1e94b8026e8560e8f78153d309183b7422289`. Los valores históricos, la instrumentación y los criterios de comparación se preservaron.

El 20 de diciembre de 2026 (UTC−06), sesión 81716, se ejecutó el comando literal anterior en BEFORE y AFTER, bajo una sola ventana canónica. Preflight de las 15:12:00 confirmó main `3c2abae3f193a51504ab3391e6937958db3d963a`, 13/13 fuentes CI y 4/4 candados libres. Ambas fases usaron el mismo entorno offline/locked, un job de compilación, un hilo de prueba y fuentes CI del pin `b076417b5880bd4154bd22f00695b1d28c6bea83`. Las escenas pasivas renderizaron cuatro cuadros sin eventos, con el tema Studio, viewport 1440 × 1000 puntos y PPP 1.0.

| Fase | Fin (UTC−06) | rc | PASS | FAIL | Ignored | Registros únicos |
|---|---|---:|---:|---:|---:|---:|
| BEFORE | 15:18:06 | 0 | 1 | 0 | 0 | 6 |
| AFTER | 15:19:55 | 0 | 1 | 0 | 0 | 6 |

En cada log se obtuvo `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 242 filtered out; finished in 0.03s`. El comparador externo cotejó por ID los 12 registros y produjo `COMPARISON matches=6/6` con `exact=True`. Las seis líneas siguientes son literales e idénticas en ambos logs. `content` y `outer` usan el orden izquierda, arriba, derecha, abajo y `insets` el orden izquierda, derecha, arriba, abajo. Los márgenes efectivos de los paneles incluyen el separador de egui correspondiente a su borde redimensionable.

```text
PADDING_GEOMETRY prompt-box content=[17.0, 15.0, 1429.0, 133.0] outer=[0.0, 0.0, 1440.0, 144.0] insets=[17.0, 11.0, 15.0, 11.0]
PADDING_GEOMETRY attachment-fallback content=[26.0, 18.0, 147.75, 42.0] outer=[17.0, 15.0, 150.75, 45.0] insets=[9.0, 3.0, 3.0, 3.0]
PADDING_GEOMETRY sidebar-empty content=[20.0, 144.0, 203.46875, 178.0] outer=[8.0, 142.0, 211.46875, 180.0] insets=[12.0, 8.0, 2.0, 2.0]
PADDING_GEOMETRY workbench-rail content=[51.5, 10.0, 328.5, 992.0] outer=[47.5, 0.0, 337.5, 1000.0] insets=[4.0, 9.0, 10.0, 8.0]
PADDING_GEOMETRY workbench-inspector content=[1119.0, 10.0, 1430.0, 992.0] outer=[1110.0, 0.0, 1440.0, 1000.0] insets=[9.0, 10.0, 10.0, 8.0]
PADDING_GEOMETRY workbench-console content=[345.5, 885.0, 1100.0, 992.0] outer=[337.5, 880.0, 1110.0, 1000.0] insets=[8.0, 10.0, 5.0, 8.0]
```

El wrapper terminó rc0 a las 15:20:00 y registró `POST candidate_exact=True locks=4/4`. Queda acreditada la conservación de los cuatro márgenes efectivos y de la geometría anterior y posterior en las seis escenas medidas. Esta comprobación cubre la geometría en el entorno sintético indicado; no incluye comparación visual de píxeles ni otros temas, escalas o plataformas. Los probes de prueba permanecen en sus árboles aislados. La ficha agregada 2BB continúa abierta con su criterio y centinela originales para los otros requisitos.
