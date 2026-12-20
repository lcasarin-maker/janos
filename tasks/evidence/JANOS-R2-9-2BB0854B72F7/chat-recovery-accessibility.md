# Evidencia focal de accesibilidad del selector de recuperación de chat

Ficha 2BB0854B72F7, abierta. El selector conserva su rol ComboBox y valor visible traducido Choose another AI, y recibe un nombre accesible con esa misma etiqueta. La fixture sintetiza una entrada deshabilitada en memoria y renderiza pasivamente el selector. No despliega ni selecciona opciones, no altera ajustes y no llama a un proveedor.

## Identidad y entorno

Base `f4813ec1954e2bd3894f2905cd68e062cf574f61`.

| Candidato | Commit | Árbol |
|---|---|---|
| Rojo | `0452a8eecce1827d5f9070aa1c254e90e347ca19` | `e8bce66014ba0af5f87825784526457c7e0bffd3` |
| Verde | `300b3500b77e709e7374213c0d60bf0117e8a522` | `607408f901caaa4921764e905f8b7d01e9cdb57f` |

Una ventana canónica (83956), del 20 de diciembre de 2026, 13:09:17–13:17:07 (UTC−06). Cargo offline con lock, un job de compilación, un hilo de prueba, target compartido local. Fuentes fijadas por CI, pin `b076417b5880bd4154bd22f00695b1d28c6bea83`, manifiesto `551bb2af9cc2e4d1d7aeec7fcbec89a95f0db690`, 13/13 verificadas. `CRAFT_FONTS_REQUIRED=1` y `CRAFT_FONTS_DIR=/tmp/janos-terra-craft-fonts-b076417b-20261221`.

Comando literal en ambos candidatos:

```sh
cargo +stable test --offline --locked -p craft-anything-ui-egui --lib chat::tests::recovery_dropdown_has_an_accessible_name_and_keeps_its_prompt -- --exact --test-threads=1 --nocapture
```

Rojo rc101; el selector conserva el valor, pero falla la aserción de nombre:

```text
running 1 test
assertion `left == right` failed: the recovery selector has its own accessible name
  left: None
 right: Some("Choose another AI")
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 242 filtered out; finished in 0.03s
```

El recibo conserva `RED_CAUSAL_PENDING_REVIEW`. Verde rc0:

```text
running 1 test
test chat::tests::recovery_dropdown_has_an_accessible_name_and_keeps_its_prompt ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 242 filtered out; finished in 0.03s
```

## Escaneo afectado

Comando registrado, expresado con ruta portable:

```sh
python3 "$HOME/projects/delfos/skills/debt/scan.py" --afectado f4813ec1954e2bd3894f2905cd68e062cf574f61 --paralelo 4 --json-summary /tmp/janos-terra-chat-recovery-validation-20261220.affected.json
```

Se ejecutó en el verde exacto 300b3500. Seleccionó una ficha, JANOS-R2-9-8CB3CB6B875C, bloqueada y con centinela pasivo. Resultado rc1 por deuda abierta: una comprobación abierta con fallo esperado, cero cerradas fallidas, cero abiertas que pasan, cero COULD_NOT_RUN, 223 diferidas y dos omitidas. El recibo conserva `CHECK affected EXPECTED_OPEN_DEBT`, `FINISH wrapper rc=0` y `POST candidate_exact=True locks=4/4`. El escaneo acredita el alcance de aquel árbol y no ejecuta un escenario de recuperación de chat.

## Archivos de evidencia local

SHA256:

- `/tmp/janos-terra-chat-recovery-validation-20261220.py` — `2f025a197246e8cc7bde4f7a52ea05407c95c6dcfcc2ccb9603b9d31551b909b`.
- `/tmp/janos-terra-chat-recovery-validation-20261220.red.log` — `98cdacffee44f847a655a14ac0b3f536fc048f5d53df726e93b21ad583afff4d`.
- `/tmp/janos-terra-chat-recovery-validation-20261220.green.log` — `abc379a71389eb5e514a1f46f963cc4d2e905c13fb9c36f3a8abfa4e035bb00e`.
- `/tmp/janos-terra-chat-recovery-validation-20261220.affected.log` — `f486bcbe9b45b76d3ba493c4a215f1bd3d8cd158e6e777d4b9741bf62aac0064`.
- `/tmp/janos-terra-chat-recovery-validation-20261220.affected.json` — `985a32c2c11d9cc3927db6e6aa5ccc1e8ed9b2ae7315b24ba5171e22e1cce1e8`.
- `/tmp/janos-terra-chat-recovery-validation-20261220.log` — `5b82338062e43042adeffcc7d13cddedcdcd8e8c6eda1c6084cd6c610ce8b9f6`.
- `/tmp/janos-terra-chat-recovery-validation-20261220.receipts` — `e565d78b6faf41487b3caa99ed6d5de7cedee42dee8c0f62075b850f9ea51b0d`.

El resultado focal acredita nombre, rol y valor del selector en el verde exacto. La cobertura de teclado de este selector y la cobertura completa de los demás desplegables quedan pendientes. No se ejecutó una suite UI completa. La ficha 2BB permanece abierta con sus siete criterios y su centinela.
