# Clío y Atlas como servidores MCP adicionales (`extra_mcp`)

Documento específico del fork `lcasarin-maker/janos` (decisión D10).

## 1. Clío (`packages/clio`)

### Punto de entrada MCP localizado

En el paquete `packages/clio` del repositorio de gobierno:

- Binario / script (`pyproject.toml`, `[project.scripts]`): `clio = "clio.cli:main"`
- Subcomando MCP (`src/clio/cli.py`): `clio serve` (servidor FastMCP en `src/clio/mcp/server.py`, transporte `stdio` por defecto)

### Cumplimiento de la regla 18 de `AGENTS.md`

La regla 18 de `AGENTS.md` exige que los puntos de entrada MCP de agentes exijan raíces de confinamiento de lectura y escritura (`--automation-read-root` y `--automation-write-root` en `<app>-cli mcp`) y rechacen cualquier acceso fuera de ellas.

En Clío, `clio serve` implementa este mismo confinamiento mediante los flags obligatorios `--read-root` y `--write-root` (`src/clio/cli.py`, verificado en `tests/test_mcp_file_roots.py`):

- Sin `--read-root` o sin `--write-root`, `clio serve` termina con código `2` antes de iniciar el servidor (`the following arguments are required: --read-root, --write-root`).
- `_validate_root` y `_open_dir_nofollow` en `src/clio/mcp/server.py` rechazan componentes `..` y enlaces simbólicos fuera de las raíces declaradas.
- Adicionalmente, `clio serve` valida que el archivo de configuración de Clío (`~/.config/clio/config.json`) esté dentro de `--read-root` y que la base de datos de Clío (`get_db_path()` o `--db`) esté dentro de `--read-root` y `--write-root`. Por ello, apuntar `--read-root` y `--write-root` únicamente a la carpeta de trabajo de Janos falla con `PermissionError: config path is outside configured read root` (`rc=1`).

### Arranque verificado (`rc=0`)

Prueba realizada sobre `clio serve` enviando `initialize` por `stdin`:

- **Comando con configuración y base por defecto del usuario (`rc=0`)**:
  ```sh
  clio serve --read-root "$HOME" --write-root "$HOME"
  ```
  Respuesta observada en `stdout` (`rc=0`):
  `{"jsonrpc":"2.0","id":1,"result":{"capabilities":{"prompts":{"listChanged":false},"resources":{"listChanged":false,"subscribe":false},"tools":{"listChanged":false}},"protocolVersion":"2024-11-05","serverInfo":{"name":"Clio","version":""}}}`
- **Control negativo (`rc=2`)**:
  `clio serve` sin `--read-root` ni `--write-root` falla con `rc=2`.
- **Alternativa con raíz acotada**: si se desea restringir aún más las raíces fuera de `$HOME`, se debe colocar `config.json` (vía `XDG_CONFIG_HOME` o directorio dedicado) y `--db` dentro de un mismo directorio `<clio_root>` y pasar `--read-root <clio_root> --write-root <clio_root>`.

### Entrada en `config.toml` (`[[extra_mcp]]`)

Por seguridad, `extra_mcp` se configura exclusivamente en `config.toml` del operador (fuera del workspace editable por el builder) y sólo se adjunta en ejecuciones locales en modo **Deep** (`deep_mode = true`, sin `ssh_host`):

```toml
[[extra_mcp]]
name = "clio"
command = "clio"
args = [
  "serve",
  "--read-root", "/home/<usuario>",
  "--write-root", "/home/<usuario>",
]
```

Notas operativas:
- Sustituye `/home/<usuario>` por la ruta absoluta real de `$HOME` (o por `<clio_root>` si usas `--db` y configuración dedicados dentro de ese directorio, sin enlaces simbólicos ni `..`).
- El nombre debe cumplir `[A-Za-z0-9_-]`, sin `__`, sin prefijo `craft-anything` ni `craft_anything`, y sin colisiones tras normalizar.

## 2. Atlas

Estado verificado en `docs/canon/ESTRUCTURA.md` y `packages/` del repositorio de gobierno:

- En la estructura actual, «Atlas» designa el propio repositorio canónico de gobierno/canon.
- No existe ningún paquete `atlas` ni servidor MCP de Atlas.
- Por lo tanto, no se declara ni se inventa ninguna entrada `extra_mcp` para Atlas. Si en el futuro se incorpora un servidor MCP de Atlas, seguirá el mismo patrón que Clío (entrada en `[[extra_mcp]]` de `config.toml` con raíces de confinamiento explícitas conforme a la regla 18).
