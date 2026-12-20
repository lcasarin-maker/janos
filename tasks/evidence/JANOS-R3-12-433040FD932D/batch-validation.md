# Conciliación local de titular de comparación y limitaciones

Base local `6c26f08d10a7245bc03c481fbacea622db4faafb`. Ficha `JANOS-R3-12-433040FD932D`, ROADMAP R3.12, línea 4439. Criterio vigente: «Titular conserva limitaciones de ambos lados en comparación». El commit de producto `58748a746357787f03828420cc05c61cb59a5aca`, [PR #1817](https://github.com/storytold/craft-anything/pull/1817), es ancestro de la base. Los blobs `application_tools.rs` (`ba51b099d66333f19c591ef2a0eadf36c909c883`) y `js_tools.rs` (`d05e8b787e7ec49f3ce6f442a9d1f522d6964723`) coinciden con U y BEAA. La comparación convierte las limitaciones de ambos lados en evidencia etiquetada left/right sin filtrar el tipo de limitación.

## Evidencia local vigente

Candidato BEAA `b734d9b1a15bbeec4ad33bd1dc418f44728a6d4f`, árbol `334b0a774896c2af624f6655162d74905f83170e`. Coinciden los blobs de Cargo.toml (`8de3eb684f40c186b237d69c27397b21571784a8`), Cargo.lock (`01433e4475ac4563a4276c4a46c0e972d86fa613`), el árbol Analysis (`2ca4485b30b94cdfa2a8341901cf84348c80f771`) y los dos módulos Engine citados.

Recibo `/tmp/janos-beaa-validation-20261221.receipts`, SHA-256 `94533e88ba069c3179c0950d33f902edac967543daea6fd67cdbe50afa055eab`, líneas 12–13. Log `/tmp/janos-beaa-validation-20261221.workspace.log`, SHA-256 `c7e27c55901f26543af290c61273ff9ed36ce1fd9784414bcc3d34c67f22734b`.

```text
cargo +stable test --offline --locked --workspace --no-fail-fast -- --test-threads=1
END workspace rc=101
```

Log, líneas 2450–2451:

```text
test tools::application_tools::tests::clean_comparisons_have_no_analysis_limitations ... ok
test tools::application_tools::tests::comparisons_keep_each_sides_analysis_limitations ... ok
```

La revisión independiente acredita el criterio genérico mediante ambas etiquetas, comparación limpia y rutas directa y por referencia ejercitadas, junto con la conversión genérica de las limitaciones sin filtro de tipo. El caso nominal usa un source map ilegible. El reanálisis paginado y ejemplos individuales de inventario truncado e IPC dinámico no se ejercitan directamente. La suite global BEAA mantiene rc 101, ajeno a los dos nominales. El control propuesto exigirá ambos positivos en el escaneo afectado del candidato final. Sin rojo histórico de esta absorción y sin cambio de producto nuevo. Cierre preparado en el candidato, condicionado al escaneo afectado y a su integración.
