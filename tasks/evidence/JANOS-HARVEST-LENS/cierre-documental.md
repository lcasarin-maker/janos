# Cierre documental de los seis mecanismos de Harvest Lens

## Primera composición, procedencia y alcance

- Base del candidato: `dde803532b260eb24ff37c1dc1d63aef009b9d09`.
- Fuente común: los siete registros fijados de Delfos en `9eb9ac41d8907267b3b04331a4196c3e581204d3`, expediente ATENEA-COORDINACION-ESTADO-DEL-ARTE-01.
- Fecha: 2026-12-21 UTC. El coordinador trasladó en el relevo la revisión independiente previa de los tres informes, con P0=P1=P2=P3=0 en cada uno. Esa revisión cotejó las siete fuentes con los informes, 7/7 donantes, los metadatos declarativos, D/I/U, las cinco dimensiones y los límites. La revisión acredita el contenido semántico; el comprobador local garantiza la integridad y completitud del snapshot revisado.
- El informe conserva los límites y las declaraciones de estado histórico de su versión auditada, anteriores al dictamen. El estado vigente figura en la ficha y la matriz.
- Sin consultas externas, divulgación, ejecución de asistentes, Cargo ni mediciones operativas. Calidad, privacidad efectiva, latencia, atribución durable y compatibilidad operativa permanecen desconocidas donde así lo declara el informe.

## Manifiesto del snapshot

| Informe | SHA-256 auditado |
|---|---|
| compatibilidad-licencias-mantenimiento.md | b945ebd7dc44e20ad450d5f3e36d93bb074f9a06ae940e4d58d8b91b4953a121 |
| procedencia-identidad.md | 1e6adf5dc7c59285c861fa87a9e7e4392d3d36026460cbe08c929e6b91ae79ef |
| calidad-privacidad.md | 5817782fdd031fb91b8ccc200ce0072062b6dbba2ac6d6230558b3f24bceac16 |

El tercer hash coincide con el blob del informe en `5ad3c70fe5a93084f4c20fe10e44bd59ce986ed1`. Los tres informes permanecen intactos. La matriz es compartida: el comprobador sella las celdas de la columna propia (donante y contenido de cada fila, separadas por `|` y unidas con salto de línea), valida las siete fuentes completas y el índice, y conserva el sello común de dimensiones. Así, otros mecanismos pueden avanzar sin cambiar las celdas revisadas de estos tres casos.

| Proyección | SHA-256 |
|---|---|
| Columna 1 | 82335f2bab8d05351ab33e687ae3724560c269131c6ec5393763062fa6f896e9 |
| Columna 5 | ae9cbb7c6da00017054a4feba7f354ba286b21886769ae8ee42b2a6b3ad379e1 |
| Columna 6 | 812fcf0b59759d5fc5cde943cacf1b4281835b7ef9089abe90df05a0ff50be7b |
| Sección de dimensiones, sin espacios extremos | 33e6f5dbdcda76092641a1ed4f80e08b542a17ee8f50df6eb4c1052bc901bbef |

## Control anterior

Los tres cierres usaban el mismo centinela. Ejecutado una vez en la base:

```text
$ bash -c 'echo COULD_NOT_RUN: conciliación documental independiente pendiente; exit 2'
COULD_NOT_RUN: conciliación documental independiente pendiente
```

rc=2, COULD_NOT_RUN. Es evidencia de comprobación ausente; los controles sintéticos siguientes discriminan el defecto de integridad.

## Focal documental

Comando agrupado que ejercita las tres invocaciones de cierre, una por informe, desde la raíz del candidato:

```bash
for report in compatibilidad-licencias-mantenimiento procedencia-identidad calidad-privacidad; do python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py tasks/evidence/JANOS-HARVEST-LENS/matriz.md "tasks/evidence/JANOS-HARVEST-LENS/$report.md"; done
```

Salida literal, rc=0:

```text
PASS 56BB59AD292C: 7/7 unique donors, pins, dates, sections, D/I/U, five dimensions, reviewed snapshot intact
Scope: offline integrity and completeness; semantic conclusions rely on independent documentary review.
PASS F63E85C39D5F: 7/7 unique donors, pins, dates, sections, D/I/U, five dimensions, reviewed snapshot intact
Scope: offline integrity and completeness; semantic conclusions rely on independent documentary review.
PASS C84879F70C55: 7/7 unique donors, pins, dates, sections, D/I/U, five dimensions, reviewed snapshot intact
Scope: offline integrity and completeness; semantic conclusions rely on independent documentary review.
```

## Controles negativos sintéticos

Cinco alteraciones separadas: retirar una fila fuente de Codex, duplicarla, sustituir su pin por 40 ceros, sustituir el contenido documental seleccionado de su columna 1 y añadir una línea al informe revisado. Las copias temporales se retiraron automáticamente al acabar, sin alterar la evidencia. Para cada alteración se ejercitó la misma invocación del comprobador. Salida literal:

```text
[missing] $ python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py /tmp/janos-luna-harvest-close-20261221/tasks/evidence/JANOS-HARVEST-LENS/.synthetic-7q7rgzyn/matriz.md tasks/evidence/JANOS-HARVEST-LENS/procedencia-identidad.md
FAIL F63E85C39D5F: Missing or unexpected donor: matrix sources
rc=1
[duplicate] $ python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py /tmp/janos-luna-harvest-close-20261221/tasks/evidence/JANOS-HARVEST-LENS/.synthetic-7q7rgzyn/matriz.md tasks/evidence/JANOS-HARVEST-LENS/procedencia-identidad.md
FAIL F63E85C39D5F: Duplicate donor: matrix sources
rc=1
[metadata] $ python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py /tmp/janos-luna-harvest-close-20261221/tasks/evidence/JANOS-HARVEST-LENS/.synthetic-7q7rgzyn/matriz.md tasks/evidence/JANOS-HARVEST-LENS/procedencia-identidad.md
FAIL F63E85C39D5F: Incorrect matrix source metadata: Codex
rc=1
[projection] $ python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py /tmp/janos-luna-harvest-close-20261221/tasks/evidence/JANOS-HARVEST-LENS/.synthetic-7q7rgzyn/matriz.md tasks/evidence/JANOS-HARVEST-LENS/procedencia-identidad.md
FAIL F63E85C39D5F: Reviewed matrix column changed: 1
rc=1
[report] $ python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py tasks/evidence/JANOS-HARVEST-LENS/matriz.md /tmp/janos-luna-harvest-close-20261221/tasks/evidence/JANOS-HARVEST-LENS/.synthetic-7q7rgzyn/procedencia-identidad.md
FAIL F63E85C39D5F: Reviewed report changed: procedencia-identidad.md
rc=1
```

3/3 focales PASS; 5/5 controles negativos rechazados, sin red ni efectos externos. Candidato documental pendiente de integración.


## Composición final de los seis mecanismos

La primera composición queda acreditada en `5ae7fa830b2cce61f91a351a767252c63cf75fc9`. Se compuso sobre la base `4e60256b12a95a425215cfca1f97897b0089bff5`, que ya incluía los otros tres informes. El coordinador acreditó también su revisión independiente P0=P1=P2=P3=0, cotejo de 7/7 donantes y cumplimiento de sus criterios documentales. Los recibos estructurales precedentes registran:

- 4056EA9B76FD, `/tmp/janos-harvest-4056-validation-20261221.log`, 7/7 blobs de fuente y dos filas por donante, metadatos y cinco dimensiones.
- 6BA7B71D29B2, `/tmp/janos-harvest-6ba7-check-20261221.receipt`, 7/7 pins y dimensiones, control negativo por U ausente rechazado.
- 8C74367EB619, `/tmp/janos-8c743-doc-receipt.log`, rojo previo rc=1, verde rc=0 con siete fuentes y dos filas por donante, negativos de omisión y pin incorrecto rc=1 ambos. El recibo acredita el candidato de informe `4e60256b12a95a425215cfca1f97897b0089bff5` y el árbol `5c5ba3bb589ccdd47abebf575251fb6be24267f0`.

Se conservan los seis informes auditados byte a byte, incluidas sus declaraciones históricas. Las tres columnas restantes amplían el manifiesto precedente.

| Informe | SHA-256 auditado |
|---|---|
| consentimiento-alcance-aislamiento.md | db7adc1e8ba3aad075bdaa0925f3b3ce213f9a371d5e08e4c9aef165f791c0b5 |
| estado-recibos.md | 74781f85c57c2671079e4c3d2a6e02d778500a1680baa9dce879f09fc6423b3b |
| interrupcion-recuperacion.md | 9b3d1eadca41820cbcdb61e8b6e77c8df8e67bcf8cb3081cac178784e0d4fdbe |

| Proyección | SHA-256 |
|---|---|
| Columna 2 | 48e5debaf3d322814176e59ff062cfc04c3e6c5c4c2f058bb2663b4499ed9f21 |
| Columna 3 | 606e938713878a0df23ad14e52bd30c8d8675d41d8b43c33a760227d18650d2e |
| Columna 4 | e297cdbf2ff08def1bd5b263293007fd7ab662fccea4462f170ff38574af10c9 |

El comprobador valida también las tablas de dimensiones por donante donde el formato del informe las presenta. Para estado y recibos la clasificación D/I/U comprende la fila del mecanismo y la de las dimensiones.

Comando agrupado, desde la raíz del candidato:

```bash
for report in compatibilidad-licencias-mantenimiento procedencia-identidad calidad-privacidad consentimiento-alcance-aislamiento estado-recibos interrupcion-recuperacion; do python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py tasks/evidence/JANOS-HARVEST-LENS/matriz.md "tasks/evidence/JANOS-HARVEST-LENS/$report.md" || exit; done
```

Salida literal, rc=0:

```text
PASS 56BB59AD292C: 7/7 unique donors, pins, dates, sections, D/I/U, five dimensions, reviewed snapshot intact
Scope: offline integrity and completeness; semantic conclusions rely on independent documentary review.
PASS F63E85C39D5F: 7/7 unique donors, pins, dates, sections, D/I/U, five dimensions, reviewed snapshot intact
Scope: offline integrity and completeness; semantic conclusions rely on independent documentary review.
PASS C84879F70C55: 7/7 unique donors, pins, dates, sections, D/I/U, five dimensions, reviewed snapshot intact
Scope: offline integrity and completeness; semantic conclusions rely on independent documentary review.
PASS 6BA7B71D29B2: 7/7 unique donors, pins, dates, sections, D/I/U, five dimensions, reviewed snapshot intact
Scope: offline integrity and completeness; semantic conclusions rely on independent documentary review.
PASS 4056EA9B76FD: 7/7 unique donors, pins, dates, sections, D/I/U, five dimensions, reviewed snapshot intact
Scope: offline integrity and completeness; semantic conclusions rely on independent documentary review.
PASS 8C74367EB619: 7/7 unique donors, pins, dates, sections, D/I/U, five dimensions, reviewed snapshot intact
Scope: offline integrity and completeness; semantic conclusions rely on independent documentary review.
```

Controles negativos sintéticos con el caso 4056 sobre el comprobador ampliado, salida literal:

```text
[missing] $ python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py /tmp/janos-luna-harvest-close-20261221/tasks/evidence/JANOS-HARVEST-LENS/.synthetic-04bfszvt/matriz.md tasks/evidence/JANOS-HARVEST-LENS/estado-recibos.md
FAIL 4056EA9B76FD: Missing or unexpected donor: matrix sources
rc=1
[duplicate] $ python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py /tmp/janos-luna-harvest-close-20261221/tasks/evidence/JANOS-HARVEST-LENS/.synthetic-04bfszvt/matriz.md tasks/evidence/JANOS-HARVEST-LENS/estado-recibos.md
FAIL 4056EA9B76FD: Duplicate donor: matrix sources
rc=1
[metadata] $ python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py /tmp/janos-luna-harvest-close-20261221/tasks/evidence/JANOS-HARVEST-LENS/.synthetic-04bfszvt/matriz.md tasks/evidence/JANOS-HARVEST-LENS/estado-recibos.md
FAIL 4056EA9B76FD: Incorrect matrix source metadata: Codex
rc=1
[projection] $ python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py /tmp/janos-luna-harvest-close-20261221/tasks/evidence/JANOS-HARVEST-LENS/.synthetic-04bfszvt/matriz.md tasks/evidence/JANOS-HARVEST-LENS/estado-recibos.md
FAIL 4056EA9B76FD: Reviewed matrix column changed: 3
rc=1
[report] $ python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py tasks/evidence/JANOS-HARVEST-LENS/matriz.md /tmp/janos-luna-harvest-close-20261221/tasks/evidence/JANOS-HARVEST-LENS/.synthetic-04bfszvt/estado-recibos.md
FAIL 4056EA9B76FD: Reviewed report changed: estado-recibos.md
rc=1
```

6/6 focales PASS, 5/5 alteraciones sintéticas rechazadas. La composición conserva el alcance documental, sin ejecución de asistentes, consultas externas ni garantías operativas.
