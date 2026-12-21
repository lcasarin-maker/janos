# Integración local parcial del detector de cobertura i18n

El coordinador comunicó el 21 de diciembre de 2026 la decisión de Luis de
permitir la integración parcial de CFA695B5CF40, condicionada al control rojo
causal, prueba verde, cobertura actual y revisión independiente. La excepción
específica alcanza la suite completa y la guarda pendiente de `8A4267E2F6E9`.
Se limita a la integración local del candidato identificado abajo. La revisión
independiente de este recibo y de su composición final precede al fast-forward.

- Base local `0b299ffe1b8e6f7b1dbc9dcee16517a5ef462582`.
- Producto candidato `194130588f47853d37a61d78b404f28d519541ff`, árbol
  `0170f312ec43a52e6068c75d5fd77600db293d70`.
- Control negativo `b4f9edac6ee432587f1e621595fe9bdb8169d6df`, árbol
  `c029849bd496d0b771005f95875b45b6a9dc8c2f`.
- Evidencia detallada en [batch-validation.md](../JANOS-R5-2-CFA695B5CF40/batch-validation.md).

| Control | Resultado y alcance |
|---|---|
| Rojo focal del detector | rc101, 1 fallo causal, faltan dos claves de accesibilidad reales |
| Verde focal del detector | rc0, 1 PASS, 0 FAIL |
| Cobertura real verde | rc0, 14 catálogos, 1197 claves, 0 ausentes, 195 pendientes de traducción por catálogo |
| Seis nominales históricos y suite xtask (44 PASS) | Evidencia previa de alcance histórico; sin resultado de suite nuevo sobre la composición actual |
| Suite completa y Clippy del candidato actual | Pendientes; suite completa amparada por la excepción específica |
| Escaneo dinámico afectado | Pendiente; no ejecutado, sin resultado PASS global |
| `8A4267E2F6E9` (cerrada) | Selección por `awaiting.txt`, guardia nominal pendiente amparada por la excepción |
| `CFA695B5CF40` (abierta) | Cobertura focal PASS; criterio integral, estado y cierre pendientes |

El recibo canónico de los tres controles exactos tiene SHA-256
`04467e10addd456dac77efb09f6020616d5b5700001efa301f5b5ac936f5ae79`.
El control de cobertura real tiene log SHA-256
`a213ca51e8a8668c7586cbae4a2fa9bab9b9cb78e0c6384a992632b4d4403c53`.
El recibo registra liberación de la única carga Janos y los cuatro candados
libres al terminar. Los resultados dinámicos corresponden al candidato de
producto indicado, y este registro documental no modifica sus fuentes.

La excepción no cambia las reglas, los catálogos, el criterio de la ficha ni
las guardas. CFA conserva su estado abierto y clasificación delicada. Toda
publicación o cierre posterior requiere su autorización y evidencia propias.
Si una comprobación pendiente identifica una regresión atribuible al producto,
corresponde resolverla por vía ordinaria o revertir el delta de integración
mediante un commit local que preserve el historial y el recibo.
