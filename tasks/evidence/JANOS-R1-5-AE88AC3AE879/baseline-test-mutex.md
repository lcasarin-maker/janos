# Correctivo basal del Mutex en las pruebas de Ghidra

El 21 de diciembre de 2026 el correctivo sustituye las dos instancias de `std::sync::Mutex` de las pruebas de memoria por `craft_anything_platform::sync::Mutex`, tipo exigido por el linter del repositorio. Conserva los cuatro casos, fixtures y aserciones originales. La revisión independiente del parche exacto comunicada por Sol arrojó cero hallazgos P0–P3.

- Base `f39e10e3d4ec6c5af41d320c522b936cb7910b8b`.
- Candidato de código `ba2589f23d2916e4a40f4f90febee307cdee227d`, árbol `edd149931f864e6c21be1962247a99bb0c8e54b4`.
- Única ruta de código `crates/engine/tests/ghidra_memory.rs`. Blob original `31d0937312b3e7b8b26535922d98f6b5e66ff3ae`, corregido `4c678207b4e209c401e9e59b4355fdcdc91a569e`.
- Parche full-index `/tmp/janos-luna-ghidra-clippy-base-20261221.patch` SHA256 `645496f27662039d4d46d38f9a0ba0a33a79694ecc2c875100c3ca7fdce6137c`. Recibo de inspección del API y comparación de preimágenes `/tmp/janos-luna-ghidra-clippy-base-20261221.receipt` SHA256 `2991165737eef1ed8ff9a7443ce3ce69df8596d144c6e0d2e44cdf248c96656a`.

## Rojo y verde agrupados

Clippy falló sobre el candidato B190 `30fadf64be2bc6662810eb27d07e22b768f0863a`, que contenía el mismo blob original de la base, en las líneas 94 y 124 de `ghidra_memory.rs`. Resultado rc101, recibo `/tmp/janos-luna-b190-closed-20261221.clippy.log` SHA256 `689694e80d5f498fdd325936d82e64365d5836f87c5e4b29e409d7285ee5dab5`.

```text
error: use of a disallowed type `std::sync::Mutex`
94 |         let messages = std::sync::Mutex::new(Vec::new());
error: use of a disallowed type `std::sync::Mutex`
124 |     let messages = std::sync::Mutex::new(Vec::new());
```

El árbol agrupado revisado `2ea4266180cbd82f6860dd875aaf6341558d9045` contiene exactamente el blob corregido. Los otros nueve archivos del delta respecto de la base corresponden a B190 y su formateo y fragmento i18n. No afectan al módulo de Ghidra, al API Mutex, a las dependencias ni a los fixtures. La composición no altera los criterios de la ficha. Se reutilizan los siguientes resultados de ese árbol según el régimen de validación híbrida, sin nueva compilación del árbol basal.

```text
cargo +stable test --offline --locked -p craft-anything-engine --test ghidra_memory -- --test-threads=1
running 4 tests
test legacy_headless_reports_ignored_heap ... ok
test legacy_headless_wrapper_reports_ignored_heap ... ok
test the_memory_set_for_ghidra_is_the_heap_it_starts_with ... ok
test with_nothing_set_ghidra_gets_the_automatic_amount ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s
```

Salida rc0. Log `/tmp/janos-luna-b190-composed-20261221.ghidra.log` SHA256 `b1f918e93a52e9cd61d597cc8a41abd67c86991be0f76c7ae98e1ccf032fd593`. Incluye ambos nominales `legacy_headless` exigidos por el `close_check` actual, más otros dos del mismo módulo.

```text
cargo +stable clippy --offline --locked -p craft-anything-ai -p craft-anything-engine -p craft-anything-cli -p craft-anything-ui-egui --all-targets -- -D warnings
    Finished `dev` profile [optimized + debuginfo] target(s) in 52.98s
```

Salida rc0. Log `/tmp/janos-luna-b190-composed-20261221.clippy.log` SHA256 `30990232f1b3f9347e482de762217e899fe3707703677b121ef1accdab5f4385`. Guardas `cargo +stable xtask fmt --check`, `cargo +stable xtask secrets`, `cargo +stable xtask locks` y `cargo +stable xtask layers` rc0 sobre el mismo árbol agrupado. Recibo de la secuencia, alcance, comandos, candado canónico, resultados y postflight `/tmp/janos-luna-b190-composed-20261221.receipts` SHA256 `91dbac1bc2dd431e3cf4e21888d6136e713ef3711e1e04ed46f2d0ee195d42bf`.

## Inventario afectado del candidato basal

Comando ejecutado desde el candidato de código comprometido, con la ruta personal representada mediante `${HOME}`.

```text
python3 ${HOME}/projects/delfos/skills/debt/scan.py --afectado f39e10e3d4ec6c5af41d320c522b936cb7910b8b --sin-dinamico --paralelo 4 --json-summary /tmp/janos-luna-ghidra-clippy-base-20261221.scan.json
       0 programadas al nocturno (fichas abiertas)
       8 omitidas por no estar afectadas
       223 sin clasificar / diferidas al nocturno (cobertura parcial)
  close_check de fichas         COULD_NOT_RUN  (modo estático: close_check no ejecutados)
```

Rc2, cero controles dinámicos ejecutados. Log `/tmp/janos-luna-ghidra-clippy-base-20261221.scan.log` SHA256 `ae5c368adbcc744f50135a54d9d627787d6a2e0254563f40511fa0fe3e33ec9d`, resumen JSON SHA256 `ee090b1b0208d38383e7edbea7d91a918d0544ee91aedbd267cb022463d8deec`. El inventario de selección, calculado sobre el índice exacto con las funciones de lectura y dependencias del escáner, reconcilia 232 fichas, 1 seleccionada, 223 diferidas, 8 omitidas, 0 nocturnas y 0 sin `close_check`. Recibo `/tmp/janos-luna-ghidra-clippy-base-20261221.selection.log` SHA256 `5a32124b9b0ecf03f58f81f4cb14b19788f7ce7730eaaf311951a22069227f4f`.

La única seleccionada es `JANOS-R1-5-AE88AC3AE879`, cerrada, por `crates/engine/tests/ghidra_memory.rs`. Los cuatro resultados agrupados cubren sus dos nominales exigidos. El escáner estático permanece COULD_NOT_RUN como resultado literal. La ficha conserva su estado y su control dinámico vigente. Este recibo acredita la reutilización del resultado de comportamiento agrupado y la selección estática del delta basal. La revisión e integración final son independientes del permiso pendiente de B190.
