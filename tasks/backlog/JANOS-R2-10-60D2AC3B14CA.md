---
id: "JANOS-R2-10-60D2AC3B14CA"
kind: "debt"
title: "Frozen pins sharing their media where copying doesn't clone (ext4, NTFS), without a write through one pin reaching another; and a pin's size counting…"
status: "blocked"
severity: "P3"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable de compartición sin COW pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/engine/src/pins.rs", "crates/engine/src/tools/pin_tools.rs", "crates/platform/src/fs.rs", "crates/ui-egui/src/pins.rs", "crates/ui-egui/src/settings_ui.rs", "tasks/backlog/JANOS-R2-10-60D2AC3B14CA.md"]
roadmap_group: "R2.10"
roadmap_line: 2836
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2836` (R2.10)

> Frozen pins sharing their media where copying doesn't clone (ext4, NTFS), without a write through one pin reaching another; and a pin's size counting what it shares that way

## Triaje

El aislamiento por copia ordinaria y la contabilidad de las operaciones de creación tienen una solución en un candidato histórico aislado, sin integrar en main (`9f5be1c3406a58262159756860ccc6c7a3a4c6d1`). Falta diseñar una vía que comparta almacenamiento de medios idénticos en volúmenes sin clone-on-write y mantenga independientes las escrituras directas en cada pin. El candidato usaba copias ordinarias en esos volúmenes. En el entorno observado ext4 no quedó acreditada capacidad real de compartición con escrituras independientes; la comprobación física en NTFS continúa pendiente. La ficha queda bloqueada hasta acordar el mecanismo y su comprobación ejecutable; el diseño requiere revisar el riesgo de persistencia y la arquitectura antes de despachar otro cambio.

## Criterio de cierre

En un volumen sin clone-on-write, como ext4 o NTFS sin esa capacidad, dos frozen pins con medios idénticos comparten realmente su almacenamiento. Una escritura directa en cualquiera de los pins preserva íntegramente los datos del otro y la eliminación de cualquiera conserva el contenido restante. La contabilidad del pin distingue el almacenamiento compartido atribuible de las copias ordinarias. Acreditar compartición requiere una medición determinista del mecanismo real; la identidad de contenido y el éxito de la copia son insuficientes. El comportamiento existente en volúmenes con clone-on-write, el fallback aislado y la compatibilidad de metadatos históricos deben conservarse.

## Prueba de cierre pendiente

Falta el control del comportamiento completo. El `close_check` declara `COULD_NOT_RUN` y devuelve código 2 conforme al mecanismo de fichas bloqueadas en estado idea. Si el escáner ejecuta el comando, contabiliza ese código como fallo esperado de una ficha abierta; el texto describe el control aún inexistente y no implica un fallo del instrumento ni una prueba de producto ejecutada. El control anterior de aislamiento por copia podría pasar sin compartir almacenamiento, por lo que se conserva como comprobación parcial y no como prueba de cierre.

## Controles históricos parciales

- Engine (`craft-anything-engine`): `a_pins_equal_media_are_copied_from_an_earlier_frozen_pin`, `frozen_pins_of_one_project_keep_their_own_files`, `frozen_pin_counts_the_outcome_of_each_file_at_creation`, `a_pinned_file_changed_since_it_was_read_is_copied_from_the_project`, `an_old_pin_without_copied_shared_bytes_still_loads` y `pin_list_sums_known_creation_operations_and_keeps_legacy_unknown`.
- UI (`craft-anything-ui-egui`): `pinned_sizes_show_planned_and_creation_operations_separately` y `focused_pin_exposes_creation_sizes_and_running_status`.

La comprobación parcial anterior se mantiene con su requisito de salida satisfactoria y al menos una prueba pasada:

```bash
set -o pipefail; (out=$(cargo +stable test --offline -p craft-anything-engine frozen_pins_of_one_project_keep_their_own_files -- --nocapture 2>&1); rc=$?; printf "%s\n" "$out"; [ "$rc" -eq 0 ] && printf "%s\n" "$out" | grep -Eq "test result: ok[.] [1-9][0-9]* passed")
```

Los ocho controles están acreditados nominalmente como `ok` en el candidato histórico aislado `72a7a4676dbabb598d490a19ddf840913b6c481a` (árbol `903f823b406a1d09e062ca73f2752e7d7a8dffc9`). El 20 de diciembre de 2026 la ejecución `cargo +stable test --offline --locked --workspace --no-fail-fast -- --test-threads=1` terminó con rc 101. En el log local `/tmp/janos-composed-green-validation-v2-20261221.workspace.log` (SHA-256 `0736e78cd986700be664fcd5750185741edfe4c6b9c33a21bc8ab9f62bcc4be7`), los nominales figuran en las líneas 2099–2100, 2112, 2115–2116, 2785, 8652 y 8756. Recibo `/tmp/janos-composed-green-validation-v2-20261221.receipts`, SHA-256 `02950bc1c524d02fbf9f78df2e3f54032098f5895a4e97a17b6fb53a8ff83713`. El resultado acredita únicamente controles parciales del candidato histórico. El diff con main incluye las cinco rutas de código declaradas en OWN; el candidato no está integrado y no se traslada su evidencia de comportamiento a main. No se ejecutó Cargo para esta normalización documental.

## Alcance del candidato histórico no integrado

`Pin.bytes` y `copied_bytes` del listado conservan su significado histórico de tamaño lógico planificado según las longitudes inventariadas, con clones y enlaces simbólicos y descontando los enlaces duros. Los nuevos campos de creación separan copias ordinarias y clones confirmados por archivo, excluyendo los enlaces simbólicos y duros creados correctamente. Las longitudes pueden variar durante la copia y no se garantiza una partición del tamaño planificado. El agregado queda desconocido si faltan registros históricos. La contabilidad refleja operaciones al crear el pin; la ocupación física puede variar con las escrituras y los borrados.

Controles preparados: aislamiento bidireccional y borrado, resultados mixtos de clonación y copia con sonda positiva simulada, rechazo de un resultado con digest distinto y retorno a la copia del proyecto, compatibilidad JSON histórica y agregación positiva diferenciada con datos conocidos e históricos. La presentación preparada en Settings distingue tamaño planificado y operaciones de creación observadas; los detalles del pin están disponibles por puntero, foco de teclado y descripción accesible. Los ocho nominales acreditan este alcance parcial en el candidato histórico; su integración y la comprobación del criterio completo continúan pendientes. En volúmenes sin reflink el candidato conserva el aislamiento mediante copias ordinarias. Sigue pendiente acreditar compartición de almacenamiento con escrituras independientes en esos volúmenes; las métricas registradas no representan ocupación física.
