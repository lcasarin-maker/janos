# Preparación CFA695B5CF40

Estado pendiente de revisión y ejecución. No se ejecutaron pruebas, Cargo, cobertura ni gates en la preparación.

- Base local `facbd865ce3ac3fd34d101080489c093ede23890`.
- Trasplante de Terra `7bf23830dbb9cf1adbeb71ae3680977bef025ab1` (prueba), `bdd847bcee5f739c1ff2f8161fbbc194a6b22b81` (unión), conservando autoría. Rojo inicial separado en `49cea27f7ad8e6b0586af2fb8751b1c19e59eff5` (sólo pruebas); candidato inicial de código y documentación `1205aca3299b090cfd582b535e39b9a7e63e7079`. Revisión P2 de namespace resuelta en rojo tests-only `d6da611a6cedcb933d5d95a320a4838a68944f4f` y verde `67788eec8929d422d04d67ac5c974857757308a6`.
- Alcance de edición: `xtask/src/i18n_coverage.rs`, `docs/localization.md`, ficha y esta evidencia. La lista anterior se sigue leyendo obligatoriamente. El lector de catálogos de UI consume carpetas por idioma y sus pruebas crean una lista histórica sintética para asegurar que el archivo contiguo no se embeba. No necesitan un cambio para este criterio.
- El digest SHA-256 del namespace canónico del repositorio de contribución, un byte NUL y los bytes exactos del ref completo aporta un nombre portable de longitud fija. Los casos distinguen refs del mismo repositorio y repositorios distintos con el mismo ref; la prueba conductual lee los tres fragmentos sin pérdida y el control verde verifica la deduplicación. El namespace reservado rechaza nombres inválidos, entradas que no sean archivos regulares y contenido ilegible. Los valores sintéticos de los fixtures se derivaron localmente con Python 3:

```text
github.com/contributor-one/craft-anything refs/heads/feature/a/b 020c3d473a39cbe91864477bbfdd22ca4f9cb30ab8bca40d6fd40a7aaa1cbdb7
github.com/contributor-one/craft-anything refs/heads/feature/a-b fc48dc1f9f2efc8f37d094dc7c2dec6932ca4b587fdaf644f6f65814d810dda1
github.com/contributor-two/craft-anything refs/heads/feature/a/b a99b7c45b4df5f5588e7b906d14ba804ec1fc8c12f0398a10bf1610f9264c897
```

Comando literal que obtuvo esos valores:

```sh
python3 - <<'PY'
import hashlib
for ns, ref in [('github.com/contributor-one/craft-anything','refs/heads/feature/a/b'), ('github.com/contributor-one/craft-anything','refs/heads/feature/a-b'),('github.com/contributor-two/craft-anything','refs/heads/feature/a/b')]:
 print(ns,ref,hashlib.sha256(ns.encode()+b'\0'+ref.encode()).hexdigest())
PY
```


## Validación por ejecutar

Desde el árbol rojo, ejecutar cada control por separado para observar un rojo conductual reproducible, sin que el primer caso impida comprobar los demás.

```sh
cargo +stable test --offline -p xtask concurrent_awaiting_entries_are_preserved -- --nocapture
cargo +stable test --offline -p xtask invalid_awaiting_names_are_rejected -- --nocapture
cargo +stable test --offline -p xtask unreadable_awaiting_fragments_are_rejected -- --nocapture
```

Resultados esperados, aún no medidos: el checker anterior sólo lee la lista histórica e ignora las tres aportaciones, los nombres incorrectos y los fragmentos ilegibles. Los tests se añaden sin introducir API nueva. El candidato verde añade el control `combined_awaiting_keys_are_unique` sobre el lector nuevo y preserva el resto de controles exactos del rojo.

Desde el candidato verde, agrupar la suite del instrumento y, si la salida acredita los cuatro casos, reutilizar esa evidencia focal.

```sh
cargo +stable test --offline -p xtask
cargo xtask i18n-coverage
cargo xtask fmt --check
cargo +stable clippy --offline -p xtask --all-targets -- -D warnings
```

Por tratarse de un instrumento de CI, requiere revisión independiente, suite completa y guardas pertinentes (capas, locks, secrets, escaneo afectado sobre el candidato de integración y controles canónicos de cierre). Sol coordina una única ventana pesada con los candados canónicos, sin duplicar controles ya vigentes.

## Conciliación con la cobertura real

El candidato 53889984fcd6e18f295aebbdf0cd28498f04805f obtuvo en la ventana de Terra tres controles rojos causales y 44 pruebas `xtask` aprobadas (`green_suite` rc 0, SHA-256 `1c7c832831f6edfbf2ed0fdc8ce8d4f40a3ccf9e02675b60b47b980f65a17347`). `cargo +stable xtask i18n-coverage` devolvió rc 1 (SHA-256 `71588f0bc1cfd96719356da2c758e32712326240ba75620a313b28a1348d9377`): tres claves ausentes en cada uno de los 14 catálogos y tres entradas informadas como obsoletas. Clippy devolvió rc 101 (SHA-256 `205e7a810f4ecf08c83c2733c31037b872ddadcb1e8981fa50ed365691204102`), por un aviso previo en Ghidra que se corrige en otro candidato.

- Los títulos `Check a project against its quality marks` y `Tighten a project's quality marks` proceden del registro de Engine (`quality_tools.rs`); `Saved rows`, de `workbench.rs`. Se declaran como pendientes reales, sin modificar catálogos ni fingir traducciones. El fragmento `awaiting-fffa67884f1d637ab51dc0c54e5b8c05361e07a1b47312e081c035874d53f6e0.txt` sigue el digest documentado del namespace canónico del repositorio local de contribución y ref completo `refs/heads/codex/janos-cfa-coverage`.
- En la lista histórica se retira exclusivamente el marcador residual de conflicto, sin retirar entradas de traducción. Las claves de los mensajes de error de recarga y cambio de builder siguen vivas (`lib.rs`, llamadas de traducción dentro de `format!`); el detector anterior no entraba en argumentos de macros. El ajuste visita expresiones `syn` de los argumentos de `format!`, también anidados y nombrados, y conserva la exclusión de literales ordinarios que no forman parte de una llamada de traducción.

Nuevo control causal tests-only `f21f50ec6c580e9b6ba79a9ec449c2448ed295f8` sobre 53889984; nuevo verde de código `3a20df716067af91c93ab35a45c772241cbfdb2c`. Pendiente de ejecutar en rojo y verde:

```sh
cargo +stable test --offline --locked -p xtask --bin xtask i18n_coverage::tests::format_arguments_preserve_pending_translation_lookups -- --exact --test-threads=1 --nocapture
```

La fixture sintética comprueba la cadena completa: reconocimiento en formato posicional y nombrado, llamadas anidadas, legado y fragmento válidos, rechazo cuando falta una declaración, rechazo de literal ordinario. No se ejecutó Cargo en esta corrección. Validar cobertura integral sobre nuevo candidato porque el ajuste puede descubrir otras claves reales; cualquier nuevo hallazgo se registra y concilia sin alterar los catálogos ni relajar las guardas.

## Conciliación de las filas traducidas de Settings

El agregado `190c6daf7bcabebe34953b9ca0d7a22e1b322159` incorpora el fixture
`20daf10e7b5b87a4a3e108249ae6c963bf3ee5d5` y el reconocimiento AST de los argumentos
traducidos de `row` (título y subtítulo), `row_with_subtitle` (sólo título) en
`settings_ui.rs`, incluso en argumentos de `format!`. El detector no promete
reconocer wrappers arbitrarios. Los casos positivos y negativos distinguen módulos y
posiciones de argumento.

En el fragmento canónico CFA se registran cuatro claves históricas vivas ausentes de
los catálogos, que el detector anterior no encontraba:

- `Accessibility floor`
- `Adds a Raw tab to the Advanced console: everything each AI is sent and sends back, as it happens, with secrets hidden. It's kept in memory on this computer and never sent anywhere.`
- `Raw agent stream`
- `Websites: every page must give its controls a name, its pictures an alt attribute and say its language, even where the original doesn't. A floor, not an accessibility audit.`

Las 18 nuevas claves de B9C y 60D2 se declaran en sus respectivos fragmentos.
No se alteran los catálogos ni se declaran traducciones. Rojo tests-only
`7dd63c952b62d8d9f5dc523145adf1f3248550f8`, verde independiente
`bd0c238c84ede58edb70e5bd354c6a7f554a303b`. Control focal pendiente en esta preparación:

```sh
cargo +stable test --offline -p xtask settings_row_labels_follow_their_translation_contract -- --nocapture
```

El close_check exige la salida positiva de éste y del control de argumentos de
`format!`, además de los cuatro casos de lectura de listas. La prueba y el estado
de cobertura del candidato agregado quedan pendientes de verificación dinámica.
