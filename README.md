# Lorkhan Codet

**Estado beta · 0.1.0-beta.1**

La interfaz y varias funciones siguen en desarrollo. Se recomienda guardar copias de los proyectos importantes.

Editor de código nativo en Rust con interfaz de escritorio.

## Objetivo
Reemplazo ligero diario para programar, con prioridad máxima en rendimiento y simplicidad.

## Funciones actuales
- GUI nativa con `eframe/egui` (oscuro, minimalista).
- Abrir carpeta/archivos, pestañas múltiples, árbol de archivos.
- Buffer de texto basado en `ropey` (ediciones eficientes).
- Deshacer/rehacer ilimitado por buffer (stack de operaciones).
- Buscar/reemplazar en archivo actual.
- Ir a línea.
- Autoguardado.
- Recarga automática cuando el archivo cambia en disco (si no hay cambios locales).
- Confirmación al cerrar pestaña con cambios sin guardar.
- Restauración de sesión (carpeta + pestañas abiertas).
- Terminal integrada (panel de comandos).
- Git básico (panel de estado).
- Apertura rápida de archivos y paleta de comandos.
- Configuración TOML (`~/.config/codet/config.toml`).
- Resaltado de sintaxis con Tree-sitter para Rust, JavaScript, TypeScript, TSX, Python, C, C++, Go, HTML, CSS, JSON, TOML, YAML y Bash.
- Íconos por tipo de archivo en el explorador y las pestañas.
- Cliente LSP por stdio (`crates/lsp_client`) como base para diagnósticos/autocompletado/hover/definición/referencias/rename/code actions/formato.
- Formateo manual por comando/atajo (usa formateador externo por lenguaje).
- Sin telemetría.

## Requisitos definidos (resumen)
- Plataformas: Linux y Windows.
- No modal, sin multi-cursor en v1.
- Solo UTF-8.
- Sin compatibilidad VS Code, sin plugins (núcleo cerrado).
- Atajos propios fijos.
- Visual: números de línea, resaltado de línea actual, resaltado de paréntesis/llaves.

## Estructura
- `crates/core_editor`: buffer, cursor/selección, undo/redo, búsqueda.
- `crates/syntax`: detección de lenguaje y parsing Tree-sitter.
- `crates/lsp_client`: cliente JSON-RPC/LSP por stdio.
- `crates/app`: app GUI (Codet).
- `docs_vscode_core_study.md`: estudio del núcleo de VS Code.

## Ejecutar
```bash
cargo run -p codet
```

## Pruebas
```bash
cargo test -p core_editor
cargo test -p syntax
cargo check -p codet
```

## Configuración
La fuente del editor se ajusta desde Configuración. La escala de interfaz controla el tamaño general de la ventana y se conserva por separado. Los tamaños predeterminados antiguos de fuente se actualizan a 17 al cargar la configuración.
Archivo: `~/.config/codet/config.toml` (se crea por defecto al guardar). Ejemplo:

```toml
theme = "dark"
font_size = 17.0
typography_version = 1
tab_size = 4
autosave_seconds = 2
autosave = true
format_on_save = false
restore_session = true
line_numbers = true
highlight_current_line = true
match_brackets = true

[lsp]
rust_analyzer = "rust-analyzer"
typescript_language_server = "typescript-language-server"
pylsp = "pylsp"
gopls = "gopls"
clangd = "clangd"
html_language_server = "vscode-html-language-server"
css_language_server = "vscode-css-language-server"
json_language_server = "vscode-json-language-server"
yaml_language_server = "yaml-language-server"
```

El resaltado funciona sin instalar herramientas adicionales. Para usar autocompletado y otras funciones LSP de HTML, CSS, JSON o YAML, instalá el servidor correspondiente y asegurate de que su ejecutable esté disponible en el PATH, o indicá su ruta en la configuración. Los servidores se inician bajo demanda. TOML y Bash tienen resaltado integrado, sin servidor LSP configurado.

## Atajos (fijos)
- `Ctrl+N`: nuevo archivo
- `Ctrl+O`: abrir archivo
- `Ctrl+Shift+O`: abrir carpeta
- `Ctrl+S`: guardar
- `Ctrl+Shift+S`: guardar como
- `Ctrl+W`: cerrar pestaña
- `Ctrl+F`: buscar/reemplazar
- `Ctrl+G`: ir a línea
- `Ctrl+P`: apertura rápida
- `Ctrl+Shift+P`: paleta de comandos
- `Shift+Alt+F`: formatear documento
- `Ctrl+Z`: deshacer
- `Ctrl+Y` / `Ctrl+Shift+Z`: rehacer

## Herramientas de edición

- **Ctrl+D** selecciona la palabra actual y agrega la siguiente coincidencia al repetirlo.
- **Ctrl+Shift+L** selecciona todas las coincidencias del texto seleccionado o de la palabra actual.
- **Ctrl+\\** alterna el editor dividido. Elegí el archivo del panel derecho en su selector.
- Los bloques plegables muestran una flecha junto al número de línea. También podés usar las acciones de plegado de la paleta de comandos.
- El minimapa se activa desde **Ver** o **Configuración**. Hacé clic para desplazarte.
- Escribí un prefijo de plantilla y presioná **Tab**. Hay ejemplos como `html` y `div` en HTML, `fn` en Rust, `def` en Python y `log` en JavaScript y TypeScript.

Los atajos de división y selección se pueden cambiar desde Configuración. También se admiten plantillas propias en el archivo de configuración. El carácter `|` marca la posición final del cursor.

```toml
[keybindings]
split = "Ctrl+Backslash"
next_occurrence = "Ctrl+D"
all_occurrences = "Ctrl+Shift+L"

[snippets.html]
card = "<div class=\"card\">|</div>"
```

El plegado reconoce bloques por indentación y delimitadores habituales. Al editar un documento plegado, los bloques se despliegan para conservar el texto oculto. El panel secundario permite edición básica y resaltado de sintaxis. Las selecciones múltiples y el plegado se manejan en el editor principal.

## Notas de diseño
El diseño toma ideas del núcleo de VS Code (separación modelo/vista, buffer eficiente tipo piece tree/rope, operaciones invertibles para undo, eventos, providers de lenguaje desacoplados) pero con una implementación minimalista en Rust, sin DI, sin Electron y sin plugins.

## Limitaciones conocidas

- El editor dividido ofrece edición básica en el panel secundario. El plegado y multicursor se gestionan en el principal.
- El soporte LSP requiere servidores externos compatibles. Para TypeScript se verificó con TypeScript 5.9 y typescript-language-server.
- La depuración integrada y el sistema de extensiones siguen pendientes. La terminal actual ejecuta comandos desde un panel.
- El aspecto visual continúa en fase de pulido.

## Requisitos y desarrollo

Se necesita Rust estable con soporte para la edición 2024. En Linux también hacen falta las bibliotecas gráficas del sistema.

```bash
cargo run -p codet
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Licencia

MIT. Consultá [LICENSE](LICENSE).
