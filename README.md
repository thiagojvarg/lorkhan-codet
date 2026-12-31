# Lorkhan Codet

**Un editor de código nativo en Rust para trabajar con proyectos desde una sola ventana.**

Lorkhan Codet reúne un editor con resaltado de sintaxis, explorador de archivos y herramientas de navegación en una interfaz de escritorio inspirada en VS Code. Está pensado para quienes buscan un entorno de desarrollo ligero y personalizable.

> **Beta · 0.1.0-beta.1**
> La aplicación sigue en desarrollo. Algunas funciones y detalles visuales todavía están en revisión. Guardá una copia de tus proyectos importantes.

## Qué podés hacer

- Abrir carpetas y archivos (también con `codet archivo` / `codet carpeta` o arrastrándolos a la ventana), trabajar con pestañas y dividir el editor en dos paneles.
- Editar con múltiples selecciones, plegar bloques e insertar plantillas con Tab.
- Buscar y reemplazar texto y abrir archivos rápidamente con `Ctrl+P`.
- Usar una terminal integrada real (PTY): shell interactiva, colores, `Ctrl+C`, redimensionado y scrollback. Se configura el shell en Configuración (`terminal_shell`) y se alterna con `Ctrl+\``.
- Consultar el estado de Git, preparar cambios (stage), quitarlos y hacer commits con mensaje desde el panel Control de versiones.
- Ajustar la fuente, activar el minimapa y configurar atajos.
- Usar autocompletado, diagnósticos y navegación de símbolos con servidores LSP compatibles; la app detecta si cada servidor está disponible en el `PATH` y muestra instrucciones si falta.
- Recuperar cambios sin guardar después de un cierre inesperado.
- Consultar el diagnóstico local (versión, sistema, servidores LSP) y el registro local de crashes desde **Ayuda → Acerca de y diagnóstico**.

El resaltado integrado incluye Rust, JavaScript, TypeScript, TSX, Python, C, C++, Go, HTML, CSS, JSON, TOML, YAML y Bash.

## Empezar

Necesitás Rust 1.90 o posterior (la aplicación usa la edición 2024) y las bibliotecas gráficas de tu sistema.

En Debian/Ubuntu:

```bash
sudo apt-get update && sudo apt-get install -y \
  build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev \
  libxi-dev libxcursor-dev libxinerama-dev
```

Luego:

```bash
git clone https://github.com/thiagojvarg/lorkhan-codet.git
cd lorkhan-codet
cargo run -p codet
```

Para trabajar con un proyecto, elegí **Archivo → Abrir carpeta**. Desde el explorador podés abrir archivos en pestañas.

## Atajos útiles

| Atajo | Acción |
| --- | --- |
| `Ctrl+P` | Abrir archivo rápidamente |
| `Ctrl+Shift+P` | Abrir la paleta de comandos |
| `Ctrl+D` | Seleccionar la siguiente coincidencia |
| `Ctrl+Shift+L` | Seleccionar todas las coincidencias |
| `Ctrl+\` | Dividir el editor |
| `Ctrl+Space` | Solicitar autocompletado |
| `F12` / `Shift+F12` | Ir a definición / referencias |
| `Shift+Alt+F` | Formatear con el servidor LSP |
| `Ctrl+\`` | Mostrar/ocultar la terminal integrada |
| `Ctrl+S` | Guardar |

Desde la línea de comandos:

```bash
codet                 # restaura la sesión anterior
codet ruta/al/archivo # abre uno o más archivos
codet ruta/a/carpeta  # abre un proyecto
codet --help          # ayuda
```

## Guardado y seguridad de datos

- **El autoguardado está desactivado por defecto.** Si lo activás en Configuración, se omite cuando el archivo cambió fuera de la aplicación para no pisar cambios externos.
- Los guardados usan escritura atómica (archivo temporal + renombrado) para evitar archivos truncados si la aplicación se cierra o el disco se llena.
- Los archivos binarios, mayores a 16 MB o que no son UTF-8 válido se rechazan al abrirlos en lugar de mostrarse vacíos.
- Los cambios sin guardar se respaldan en un directorio privado de recuperación. En Linux la configuración se guarda en `~/.config/codet/config.toml`; si el archivo existente es inválido, la aplicación avisa y no lo sobrescribe automáticamente.
- La ventana de confirmación al cerrar una pestaña solo la cierra si el guardado terminó correctamente.
- Si la aplicación falla por un error interno, se guarda un reporte local en `~/.local/share/codet/crash.log` (con permisos privados y rotación de tamaño). No se envía nada a internet; se puede consultar desde **Ayuda → Acerca de y diagnóstico**.

## Inteligencia de código

El resaltado funciona sin instalar herramientas adicionales. Para obtener sugerencias, diagnósticos y navegación semántica, instalá el servidor de lenguaje correspondiente y asegurate de que su ejecutable esté en tu `PATH` (o configurá la ruta en **Configuración**).

En el panel **Lenguajes** y en **Configuración** se muestra si cada servidor está disponible o no encontrado, junto con una pista de instalación (por ejemplo, `rustup component add rust-analyzer`, `npm install -g typescript typescript-language-server`, `pip install python-lsp-server`). En el panel **Problemas** se ve el estado del LSP y el motivo si no pudo iniciarse.

Por ejemplo, para TypeScript podés usar `typescript-language-server --stdio` si está instalado y disponible en tu `PATH`; los comandos de LSP por lenguaje son configurables. Los servidores LSP se inician solo cuando abrís archivos de ese lenguaje dentro de una carpeta de trabajo y se cierran al cambiar de proyecto o salir.

## Estado de la beta

El panel secundario ofrece edición básica. El plegado y las selecciones múltiples funcionan en el panel principal. La terminal integrada es una PTY real (shell interactiva, colores, `Ctrl+C`, resize y scrollback). La depuración integrada, el sistema de extensiones y los instaladores/releases automáticos siguen pendientes. Git se limita a estado/diff, stage, quitar stage y commit; las operaciones avanzadas (ramas, merge, push/pull) todavía se hacen desde la terminal.

## Desarrollo

El proyecto está organizado como un workspace de Rust.

- `crates/app` contiene la interfaz de escritorio, la configuración, la terminal PTY (`terminal.rs`), el diagnóstico local (`diagnostics.rs`) y la integración con el sistema.
- `crates/core_editor` contiene el modelo de texto, el historial de edición y la búsqueda.
- `crates/syntax` contiene la detección y el análisis de lenguajes con tree-sitter.
- `crates/lsp_client` contiene el cliente del protocolo LSP.

Antes de enviar cambios:

```bash
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo audit
```

Las pruebas de interfaz usan egui de forma headless, por lo que no necesitan una pantalla. Mirá [CONTRIBUTING.md](CONTRIBUTING.md) para más detalles.

## Seguridad

Para reportar una vulnerabilidad, seguí las instrucciones de [SECURITY.md](SECURITY.md). No publiques detalles explotables en un issue público.

## Licencia

[MIT](LICENSE)
