# Marcador de ganancia — `janos` (`/ponytail-gain` + `wc -l`)

Fecha: 2026-12-24
Rama: `lcasarin-maker/debt-janos-hiper` (base `a37362f4`)

## 1. Línea base medida (`wc -l` sobre archivos rastreados)

Comando ejecutado:

```text
git ls-files '*.py' '*.sh' '*.js' | xargs -r wc -l
```

Salida literal (total): `3867 total` (`1,890` LOC en `.py`, `1,966` LOC en `.sh`, `11` LOC en `.js`).

Conteo Rust (`git ls-files '*.rs'`): **471,001 LOC** en **1,172** archivos:
- `crates/`: **344,367 LOC**
- `vendor/`: **117,767 LOC**
- `apps/`: **5,875 LOC**
- `xtask/`: **2,876 LOC**
- `examples/`: **116 LOC**

Módulos `*_legacy*.rs` candidatos en `crates/formats/src/` (`git ls-files 'crates/formats/src/*legacy*' | xargs wc -l`): **11,356 LOC** en 16 archivos (medido dentro de los `11,541 total` de `git ls-files '*legacy*' | xargs wc -l`, donde los 185 LOC restantes corresponden a 3 archivos de pruebas en `crates/analysis/tests/`, `crates/formats/tests/` y `crates/js/tests/`).

## 2. Marcador `/ponytail-gain` (cambios aplicados y medidos en historial Git)

Comandos ejecutados:

```text
git rev-parse --is-shallow-repository
```
Salida literal:
```text
false
```

```text
git log --exclude=refs/stash --all -i --grep='ponytail' --date=short --format='%h %ad %s' --shortstat
```
Salida literal: *(vacía, 0 commits coincidentes)*.

### Resultado

`No measured gains recorded. Nothing to claim.`

*(Nota: esta ficha ejecutó únicamente la fase de auditoría y planeación sin aplicar recortes al código fuente; los recortes reales se medirán con `/ponytail-gain` una vez integrados los commits de las Olas 1–5.)*
