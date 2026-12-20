# Evidencia focal de accesibilidad del selector de idioma

Ficha 2BB0854B72F7, abierta. Ejecución del 20 de diciembre de 2026. El alcance comprende el selector General de idioma, en `crates/ui-egui/src/settings_ui.rs`, con la etiqueta traducida Language asociada al control existente. La fixture comprueba los casos System e English, el nombre separado del valor traducido, el rol ComboBox, el acceso mediante Tab desde el control anterior y la conservación del valor. No selecciona otro idioma, no guarda ajustes y no usa servicios externos.

## Identidad y entorno

Base `f4813ec1954e2bd3894f2905cd68e062cf574f61`. Los candidatos iniciales y corregidos son:

| Candidato | Commit | Árbol |
|---|---|---|
| Rojo inicial | `f5d07ac23840a2ea1eb491f6576031e02d1f8bc0` | `f389158d2b6b6930dffc289518919cac86998c99` |
| Verde inicial | `0aadebf1df8dc9338b7b0aef98491fbb6cb46194` | `3062461ac028be65f66e2429a846bb6ef6642504` |
| Rojo corregido | `7cab3ffb566533c1391c9d63c2eed3c48725575f` | `be9e8d899f89a7bd80c9831569b3d6ce2bddeafc` |
| Verde probado | `75fc7b92065083ea576754b2226424e941610232` | `fdb8af401fac1b1f4442fa263569bb908ce6bfc5` |

La recuperación añade exclusivamente el import de NodeT al módulo de prueba, patch-id `a3051e57c4ce8cae1a03e3c5e72e0f0bf36da8ff` en ambos árboles. El cuerpo de la prueba coincide byte a byte, SHA256 `a25a09c6a5e41899faf78d49be53037c75efbe152c72147c5f7687715f62f296`. El cambio de producto usa `widgets::named(combo.response, "Language")` y conserva el selector y sus opciones.

Comando literal para cada fase:

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --lib settings_ui::tests::general_language_combobox_names_its_setting_and_keeps_its_value -- --exact --test-threads=1 --nocapture
```

Entorno offline, un job Cargo, un hilo de prueba y una adquisición del candado pesado canónico por ventana. Target compartido local `$HOME/projects/janos/target`. `CRAFT_FONTS_REQUIRED=1` con `CRAFT_FONTS_DIR=/tmp/janos-terra-craft-fonts-b076417b-20261221`, pin de CI `b076417b5880bd4154bd22f00695b1d28c6bea83`, blob del manifiesto `551bb2af9cc2e4d1d7aeec7fcbec89a95f0db690`, 13/13 fuentes verificadas.

## Primer intento inconcluso

Ventana 40809, 12:48:31–12:53:41 (UTC−06). Cargo rojo rc101 por compilación E0599, «no method named `accesskit_node` found», en settings_ui.rs:1876. Faltaba el import de NodeT. La prueba verde quedó sin ejecutar. Clasificación COULD_NOT_RUN, wrapper rc3. Recibo terminal `POST candidate_exact=True locks=4/4`.

Archivos SHA256:

- `/tmp/janos-terra-language-2bb-validation-20261220.py` — `2be2b5b487a5391e28f4b21413e7ec5da2d245041840b579a6c59242044fdafb`.
- `/tmp/janos-terra-language-2bb-validation-20261220.red.log` — `7c2c1baebaac700d91b764efddd58a8d4023e8ffda004268227900143f88adc9`.
- `/tmp/janos-terra-language-2bb-validation-20261220.receipts` — `c39a3e62440338c98c7e694cd16b1b29d8dee7c420938a78d2bfd3ad214565ef`.
- `/tmp/janos-terra-language-2bb-validation-20261220.log` — `f97db5fca7ab0c283a7d9a0174ff5056d6b6e83ea1d9e3464118a4454c3db437`.

## Recuperación y adjudicación

Ventana 8828, 12:55:15–12:58:05 (UTC−06). Rojo corregido rc101 con una prueba ejecutada. Extracto literal:

```text
running 1 test
assertion `left == right` failed: the language selector has its own accessible name
  left: None
 right: Some("Language")
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 242 filtered out; finished in 0.03s
```

El recibo conserva `RED_CAUSAL_PENDING_REVIEW`. El dictamen focal independiente posterior aprobado por Sol adjudica el fallo como causal por ausencia del nombre esperado. Verde corregido rc0:

```text
running 1 test
test settings_ui::tests::general_language_combobox_names_its_setting_and_keeps_its_value ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 242 filtered out; finished in 0.03s
```

Wrapper rc0 y recibo terminal `POST candidate_exact=True locks=4/4`.

Archivos SHA256:

- `/tmp/janos-terra-language-2bb-validation-typefix-20261220.py` — `bc859db1e34a3e6263f42b644066e1a55e7872ebbf2f4a0828ef2c58335f54eb`.
- `/tmp/janos-terra-language-2bb-validation-typefix-20261220.red.log` — `29a30fc302238d98c9a183eda46b867e3c30513ede790b59a67f4ba45873c86b`.
- `/tmp/janos-terra-language-2bb-validation-typefix-20261220.green.log` — `c35b90479537b61c28c287ab47bfb1adbf6d0f22fbabc5adc95e87532ace674e`.
- `/tmp/janos-terra-language-2bb-validation-typefix-20261220.receipts` — `b8e420224060e9b91834b4342cde4c437ebb8720f1ac7a0a8e45c634df9a6107`.
- `/tmp/janos-terra-language-2bb-validation-typefix-20261220.log` — `4fdd2efb3ac7ecbbeb0080055df0d33b347bdd7afa353082fb64e69a9fffd956`.

## Alcance y pendientes

El resultado acredita el selector de idioma General en el verde exacto. La ficha completa conserva sus otros criterios y su estado abierto. No se ejecutó una suite UI ni una corrida dinámica de afectados. El selector estático contra la base proyecta seis fichas (cinco abiertas y 666D2176E684 cerrada), 218 diferidas y dos omitidas. Quedan pendientes su conciliación y las guardas de integración.

El residual de #2971 en `7edddd902560e97707c4327c3c6c995788c68a24` cambia la misma expresión del selector a `widgets::combo`, por lo que una futura composición precisa adaptar la captura de la respuesta, conservando la etiqueta y el comportamiento. El candidato focal y el residual permanecen separados. La unión estática de rutas selecciona las mismas 16 fichas del residual (13 abiertas y tres cerradas), 208 diferidas y dos omitidas. Esa proyección no acredita los controles ni la compatibilidad dinámica de la composición.
