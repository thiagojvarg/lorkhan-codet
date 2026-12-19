# Lorkhan Codet

**Un editor de código nativo en Rust para trabajar con proyectos desde una sola ventana.**

Lorkhan Codet reúne un editor con resaltado de sintaxis, explorador de archivos y herramientas de navegación en una interfaz de escritorio inspirada en VS Code. Está pensado para quienes buscan un entorno de desarrollo ligero y personalizable.

> **Beta · 0.1.0-beta.1**  
> La aplicación sigue en desarrollo. Algunas funciones y detalles visuales todavía están en revisión. Guardá una copia de tus proyectos importantes.

## Qué podés hacer

- Abrir carpetas y archivos, trabajar con pestañas y dividir el editor en dos paneles.
- Editar con múltiples selecciones, plegar bloques e insertar plantillas con Tab.
- Buscar texto, reemplazarlo y abrir archivos rápidamente desde la paleta.
- Consultar el estado de Git y ejecutar comandos desde el panel inferior.
- Ajustar la fuente, activar el minimapa y configurar atajos.
- Usar autocompletado, diagnósticos y navegación de símbolos con servidores LSP compatibles.

El resaltado integrado incluye Rust, JavaScript, TypeScript, TSX, Python, C, C++, Go, HTML, CSS, JSON, TOML, YAML y Bash.

## Empezar

Necesitás Rust estable con soporte para la edición 2024 y las bibliotecas gráficas de tu sistema.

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
| `F12` | Ir a definición |
| `Ctrl+S` | Guardar |

## Inteligencia de código

El resaltado funciona sin instalar herramientas adicionales. Para obtener sugerencias, diagnósticos y navegación semántica, instalá el servidor de lenguaje correspondiente y configurá su ejecutable en **Configuración**.

Por ejemplo, TypeScript funciona con `typescript-language-server` y una instalación compatible de TypeScript. La prueba de integración se realizó con TypeScript 5.9.

## Estado de la beta

El panel secundario ofrece edición básica. El plegado y las selecciones múltiples funcionan en el panel principal. La depuración integrada y el sistema de extensiones siguen pendientes. La terminal actual ejecuta comandos desde un panel.

## Desarrollo

El proyecto está organizado como un workspace de Rust.

- `crates/app` contiene la interfaz de escritorio.
- `crates/core_editor` contiene el modelo de texto y las operaciones de edición.
- `crates/syntax` contiene la detección y el análisis de lenguajes.
- `crates/lsp_client` contiene el cliente del protocolo LSP.

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Licencia

[MIT](LICENSE)
