---
id: JANOS-HARVEST-6BA7B71D29B2
kind: debt
title: Harvest Lens — Consentimiento, alcance y aislamiento declarado
status: done
closed_at: "2026-12-21"
severity: P2
efecto: documental
tipo_tarea: rutinario
madurez: lista
depende_de: []
close_check: {"cmd": "python3 tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py tasks/evidence/JANOS-HARVEST-LENS/matriz.md tasks/evidence/JANOS-HARVEST-LENS/consentimiento-alcance-aislamiento.md", "expect": "exit_zero"}
owns: ["tasks/done/JANOS-HARVEST-6BA7B71D29B2.md", "tasks/evidence/JANOS-HARVEST-LENS/matriz.md", "tasks/evidence/JANOS-HARVEST-LENS/consentimiento-alcance-aislamiento.md", "tasks/evidence/JANOS-HARVEST-LENS/check_documentary_snapshot.py", "tasks/evidence/JANOS-HARVEST-LENS/cierre-documental.md"]
triage: viable
---

## Criterio de cierre

Contrastar declaraciones de consentimiento y alcance sin inferir garantía de aislamiento. Revisar los siete donantes de la [matriz común](../evidence/JANOS-HARVEST-LENS/matriz.md) y dejar un dictamen documental separado para este mecanismo. Reconocer D (documentado), I (inferencia identificada) y U (desconocido) por cada fuente aplicable. Cotejar al menos tres aspectos cuando consten: consentimiento declarado; alcance declarado; separación entre descripción y garantía. Reconciliar 7/7 fuentes, 100 % de datos declarativos con pin, fecha y sección, cero afirmaciones sin respaldo, cero divulgaciones o efectos externos, cero conclusiones de runtime o latencia inferidas.

## Plano A

Revisar la columna 2 de la matriz y los registros originales fijados por commit. Evaluar COS (alcance y coste de evaluación documental), MAD (madurez acreditada), LIC-INF-TOS (licencia, información y condiciones), DOM (pertinencia del mecanismo), EVI (evidencia). Registrar explícitamente las dimensiones sin datos; no asignar puntuaciones por intuición.

## Plano B

Si falta evidencia, formular únicamente una comprobación documental estática o de registros sintéticos inocuos, sin asistentes en ejecución, sin conexiones, sin datos privados ni efectos externos. La comprobación futura necesita su propio alcance y evidencia. Esta ficha registra un resultado documental verificable, no una implementación.

## Antecedente

Evaluación de Delfos fijada en `9eb9ac41d8907267b3b04331a4196c3e581204d3`, artefactos de ATENEA-COORDINACION-ESTADO-DEL-ARTE-01. Relación con JANOS-12-HARVEST y JANOS-DONANTE-SYMPHONY-01. JANOS-15-GOLD-CASE supersedido según despacho. La matriz sirvió de reconciliación preliminar para los dictámenes independientes.

Preparación documental: [dictamen consentimiento, alcance y aislamiento](../evidence/JANOS-HARVEST-LENS/consentimiento-alcance-aislamiento.md). Reconciliación de 7/7 expedientes locales, con los tres aspectos, procedencia y distinción D/I/U. Dictamen independiente recibido; las garantías de aislamiento efectivo permanecen desconocidas.

## Cierre documental

El dictamen independiente sobre el informe fijado cotejó los siete registros de Delfos y no registró hallazgos P0–P3: 7/7 donantes, procedencia declarativa con pin, fecha y secciones, clasificación D/I/U, cinco dimensiones y límites de la evaluación. El informe conserva los bytes auditados. El [recibo común](../evidence/JANOS-HARVEST-LENS/cierre-documental.md) identifica el snapshot y las comprobaciones locales de integridad y completitud. Los resultados se circunscriben a la evidencia documental. El comportamiento real, efectividad, latencia y demás magnitudes sin medición quedan desconocidos. Sin conexiones, divulgaciones ni efectos externos durante este cierre.
