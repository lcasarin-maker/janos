---
id: JANOS-HARVEST-8C74367EB619
kind: debt
title: Harvest Lens — Interrupción y recuperación como contrato documental
status: open
severity: P2
efecto: documental
tipo_tarea: rutinario
madurez: idea
depende_de: []
close_check:
  cmd: 'echo COULD_NOT_RUN: conciliación documental independiente pendiente; exit
    2'
  expect: exit_zero
owns:
- tasks/backlog/JANOS-HARVEST-8C74367EB619.md
- tasks/evidence/JANOS-HARVEST-LENS/interrupcion-recuperacion.md
triage: unclear
---

## Criterio de cierre

Contrastar las declaraciones sobre interrupción y recuperación; distinguir alegación de comportamiento comprobado. Revisar los siete donantes de la [matriz común](../evidence/JANOS-HARVEST-LENS/matriz.md) y dejar un dictamen documental separado para este mecanismo. Reconocer D (documentado), I (inferencia identificada) y U (desconocido) por cada fuente aplicable. Cotejar al menos tres aspectos cuando consten: interrupción declarada; recuperación declarada; incertidumbre sobre durabilidad y efectos. Reconciliar 7/7 fuentes, 100 % de datos declarativos con pin, fecha y sección, cero afirmaciones sin respaldo, cero divulgaciones o efectos externos, cero conclusiones de runtime o latencia inferidas.

## Plano A

Revisar la columna 4 de la matriz y los registros originales fijados por commit. Evaluar COS (alcance y coste de evaluación documental), MAD (madurez acreditada), LIC-INF-TOS (licencia, información y condiciones), DOM (pertinencia del mecanismo), EVI (evidencia). Registrar explícitamente las dimensiones sin datos; no asignar puntuaciones por intuición.

## Plano B

Si falta evidencia, formular únicamente una comprobación documental estática o de registros sintéticos inocuos, sin asistentes en ejecución, sin conexiones, sin datos privados ni efectos externos. La comprobación futura necesita su propio alcance y evidencia. Esta ficha registra un resultado documental verificable, no una implementación.

## Antecedente

Evaluación de Delfos fijada en `9eb9ac41d8907267b3b04331a4196c3e581204d3`, artefactos de ATENEA-COORDINACION-ESTADO-DEL-ARTE-01. Relación con JANOS-12-HARVEST y JANOS-DONANTE-SYMPHONY-01. JANOS-15-GOLD-CASE supersedido según despacho. La matriz es una reconciliación preliminar; falta dictamen de revisión.

[Dictamen del mecanismo](../evidence/JANOS-HARVEST-LENS/interrupcion-recuperacion.md). Conciliación documental preparada; revisión independiente pendiente.
