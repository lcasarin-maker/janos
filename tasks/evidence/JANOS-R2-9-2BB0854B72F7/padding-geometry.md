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

Main permaneció en `c00c48a4bab229d4db19cc310cf5044bcf2dc5e5`. Cada tentativa empleó una ventana canónica, un job de compilación, un hilo de prueba, Cargo offline/locked y la provisión de fuentes CI verificada 13/13 en preflight. Los tres recibos terminan con `POST candidate_exact=True locks=4/4`. En todos se lanzó este comando literal únicamente en BEFORE:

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

Cada prefijo en `/tmp/` identifica el script, su recibo íntegro, el log de BEFORE y el log exterior del wrapper. SHA256 literal:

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

La cobertura máxima observada es 3/6 registros históricos completos y 0/6 registros posteriores. La equivalencia geométrica no quedó acreditada. La ficha conserva su criterio original, su estado abierto y su centinela. La evidencia vigente de los 11 nominales del grupo acredita el alcance anteriormente registrado en [batch-validation.md](batch-validation.md). La instrumentación de comparación queda fuera del producto integrado. No se ejecutaron más pruebas.
