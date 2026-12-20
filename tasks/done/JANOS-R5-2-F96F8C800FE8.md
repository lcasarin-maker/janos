---
id: "JANOS-R5-2-F96F8C800FE8"
kind: "debt"
title: "Check the action runtime declarations reachable from `ci.yml`, `freebsd.yml` and `windows-arm64.yml`; these workflow entry points were outside the `re…"
status: "done"
closed_at: "2026-12-20"
severity: "P2"
efecto: "documental"
tipo_tarea: "rutinario"
madurez: "lista"
depende_de: []
close_check: {"cmd": "python3 tasks/evidence/JANOS-R5-2-F96F8C800FE8/check_runtime_snapshot.py", "expect": "exit_zero"}
owns: [".github/workflows/ci.yml", ".github/workflows/freebsd.yml", ".github/workflows/windows-arm64.yml", "docs/ROADMAP.md", "tasks/done/JANOS-R5-2-F96F8C800FE8.md", "tasks/evidence/JANOS-R5-2-F96F8C800FE8/runtime-audit.json", "tasks/evidence/JANOS-R5-2-F96F8C800FE8/check_runtime_snapshot.py"]
roadmap_group: "R5.2"
roadmap_line: 332
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:332` (R5.2)

> Check the action runtime declarations reachable from `ci.yml`, `freebsd.yml` and `windows-arm64.yml`; these workflow entry points were outside the `release.yml` audit.

## Triaje

Las tres entradas invocan workflows `@main` del repositorio común; sus declaraciones runtime se verificaron en una instantánea identificada por commit completo. La auditoría anterior de release.yml (2026-11-20, `ab4f4278458c4daa3912211f448b3233929d9638`) no cubría estas entradas.

## Criterio de cierre

Auditar cadena transitiva del repo común y resolver incompatibilidades.

## Evidencia de cierre

El 2026-12-20 se obtuvo el commit de `main` de [craft-common-actions](https://github.com/storytold/craft-common-actions/commit/54bbff3c23ce7cdc47b9c1673e822427f4a49853): `54bbff3c23ce7cdc47b9c1673e822427f4a49853`. Los tres workflows locales de Janos en `6c26f08d10a7245bc03c481fbacea622db4faafb` son byte-idénticos a los de upstream `7a7c4017adddccf4f41d9dfefa854d81c30f9e0f`.

Se leyó el contenido YAML por referencia exacta utilizando los conectores GitHub `github_fetch_commit` (`main`) y `github_fetch_file` (repositorio, commit y path). Se recorrieron las declaraciones `uses` de cada workflow reutilizable y de cada composite alcanzado; las referencias internas `$/` se normalizaron al repositorio de ese workflow. Las referencias `@main` del repositorio común se fijaron al SHA de la instantánea para la consulta, y cada acción externa se leyó en su pin declarado. La [matriz de auditoría](../evidence/JANOS-R5-2-F96F8C800FE8/runtime-audit.json) conserva referencias, rutas y blob SHA de cada declaración, aristas del recorrido y entradas que la alcanzan.

| Entrada | Declaraciones únicas | Node.js 24 | Composite |
|---|---:|---:|---:|
| ci.yml | 22 | 9 | 13 |
| freebsd.yml | 11 | 6 | 5 |
| windows-arm64.yml | 10 | 5 | 5 |
| Unión de las tres | 31 | 10 | 21 |

No se encontró ninguna declaración desconocida o incompatible con el criterio de Node.js 24 del antecedente de release. No fue necesario cambiar workflows ni acciones. La comprobación focal local, que recalcula los blobs de los wrappers y reconcilia referencias, clausura transitiva y conteos de la matriz, devolvió:

```text
$ python3 tasks/evidence/JANOS-R5-2-F96F8C800FE8/check_runtime_snapshot.py
ci: 22 declarations (9 node24, 13 composite)
freebsd: 11 declarations (6 node24, 5 composite)
windows-arm64: 10 declarations (5 node24, 5 composite)
Snapshot: 3 workflows, 31 distinct declarations, 10 node24, 21 composite
```

Código de salida 0. El chequeo local acredita la coherencia del inventario y la identidad de las entradas locales; las declaraciones remotas se acreditan mediante las lecturas de GitHub y su revisión independiente. El resultado declara compatibilidad de runtime para esa instantánea; la ejecución en runners y las futuras referencias móviles `@main` quedan fuera de esta comprobación. Repetir la auditoría cuando cambien workflows compartidos o referencias de acciones.

Se ejercitaron dos controles negativos en copias temporales independientes, utilizando el mismo comprobador desde cada raíz. En el primero se añadió `\n# synthetic change\n` al wrapper de CI de la copia (SHA-256 `d4bd5ed75bd17bf394492c5d0641e6539cf6a65940bcb01a3baeaee1ac96ff0a`); en el segundo se cambió únicamente `runs_using` de la primera fila del JSON a `node20` (SHA-256 `aa445a2f4e06b03090751362b4496a4cfe9c3a4f3c80bc26ae1329da7e4930b1`, serialización `json.dumps`). Resultados literales:

```text
$ python3 tasks/evidence/JANOS-R5-2-F96F8C800FE8/check_runtime_snapshot.py
Local workflow changed: ci
$ python3 tasks/evidence/JANOS-R5-2-F96F8C800FE8/check_runtime_snapshot.py
Runtime outside audited set: actions/cache/restore@caa296126883cff596d87d8935842f9db880ef25
```

Ambos comandos devolvieron 1. Las copias se eliminaron al finalizar. Los tres wrappers figuran en `owns` para que sus cambios activen el chequeo de deuda; permanecen intactos en este candidato.
