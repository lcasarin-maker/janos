# Clío y Atlas como servidores MCP adicionales (`extra_mcp`)

Documento específico del fork `lcasarin-maker/janos` (decisión D10).

## 1. Clío (`packages/clio`)

### Punto de entrada MCP localizado

En `~/projects/delfos/packages/clio/`:

- Binario / script (`pyproject.toml`, `[project.scripts]`): `clio = "clio.cli:main"`
- Subcomando MCP (`src/clio/cli.py`): `clio serve` (servidor FastMCP en `src/clio/mcp/server.py`, transporte `stdio` por defecto)

### Cumplimiento de la regla 18 de `AGENTS.md`

La regla 18 de `AGENTS.md` exige que los puntos de entrada MCP de agentes exijan raíces de confinamiento de lectura y escritura (`--automation-read-root` y `--automation-write-root` en `<app>-cli mcp`) y rechacen cualquier acceso fuera de ellas.

En Clío, `clio serve` implementa este mismo confinamiento mediante los flags obligatorios `--read-root` y `--write-root` (`src/clio/cli.py`, verificado en `tests/test_mcp_file_roots.py`):

- Sin `--read-root` o sin `--write-root`, `clio serve` termina con código distinto de cero antes de iniciar el servidor.
- `_validate_root` y `_open_dir_nofollow` en `src/clio/mcp/server.py` rechazan componentes `..` y enlaces simbólicos fuera de las raíces declaradas.
- Los niveles permitidos por MCP se limitan a `public` y `private` (con permiso del operador vía `--private-access-file` si se habilita lectura privada); `sealed` permanece exclusivo de la CLI.

### Entrada en `craft.json` (`extra_mcp`)

En el manifiesto del proyecto (`craft.json`), `extra_mcp` declara el servidor adicional junto a `craft-anything`:

```json
{
  "extra_mcp": [
    {
      "name": "clio",
      "command": "clio",
      "args": [
        "serve",
        "--read-root", "/ruta/al/workspace",
        "--write-root", "/ruta/al/workspace"
      ]
    }
  ]
}
```

Notas operativas:
- Sustituye `/ruta/al/workspace` por las rutas absolutas permitidas para el proyecto (sin enlaces simbólicos ni `..`).
- Si se usa un archivo de base de datos específico de Clío, añade `"--db", "/ruta/a/clio.db"`.
- El nombre `"clio"` es válido; los adaptadores rechazan nombres vacíos, duplicados o `"craft-anything"`.

## 2. Atlas

Estado verificado en `~/projects/delfos/docs/canon/ESTRUCTURA.md` y `~/projects/delfos/packages/`:

- En la estructura actual, «Atlas» designa el repositorio canónico de gobierno/canon (actualmente `~/projects/delfos`).
- No existe ningún paquete `atlas` ni servidor MCP de Atlas en `~/projects/delfos/packages/` ni en `~/projects/`.
- Por lo tanto, no se declara ni se inventa ninguna entrada `extra_mcp` para Atlas. Si en el futuro se incorpora un servidor MCP de Atlas, seguirá el mismo patrón que Clío (entrada en `extra_mcp` con raíces de confinamiento explícitas conforme a la regla 18).
