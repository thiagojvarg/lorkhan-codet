# Changelog

Todos los cambios notables de Lorkhan Codet se documentan en este archivo.

## [No publicado]

### Agregado

- Terminal integrada real basada en PTY (`portable-pty` + `vt100`): shell interactiva configurable (`terminal_shell`), colores de 256/RGB, cursor, `Ctrl+C`, resize automático, scrollback con rueda y botones Reiniciar/Limpiar. Se muestra/oculta con `Ctrl+\``.
- Apertura de archivos y carpetas desde la línea de comandos (`codet [ARCHIVO|CARPETA]`, `--help`, `--version`) y arrastrando archivos/carpetas sobre la ventana.
- LSP: resolución de ejecutables en `PATH`, estado "disponible / no encontrado" en el panel Lenguajes y en Configuración, pistas de instalación por lenguaje y mensajes claros en el panel Problemas cuando falta un servidor.
- Git: preparar todo (`git add -A`), quitar stage y commit con mensaje desde el panel Control de versiones, en segundo plano y con feedback de éxito/error.
- Diagnóstico local y registro de crashes en `~/.local/share/codet/crash.log` (permisos privados, rotación de tamaño) accesible desde **Ayuda → Acerca de y diagnóstico**, con botón para copiar el diagnóstico.

### Endurecido

- El cliente LSP limita el tamaño de las cabeceras y de los mensajes entrantes, y rechaza `Content-Length` inválidos o desproporcionados.
- Los archivos temporales privados se crean directamente con permisos `0600` en Unix y la escritura atómica ya no elimina el destino antes de renombrar en Windows.
- La lista de archivos del proyecto conserva nombres no UTF-8 en Unix.
- El explorador y el listado recursivo siguen directorios enlazados (symlinks) sin entrar en ciclos, ignoran enlaces rotos y omiten directorios ilegibles.
- Dependencias: `zbus` 5.19.2 y `zvariant` 5.15.2 corrigen RUSTSEC-2026-0724, RUSTSEC-2026-0740 y RUSTSEC-2026-0741 (`cargo audit` sin vulnerabilidades).
- La versión mínima de Rust se actualizó a 1.90 (requerida por dependencias transitivas) y la CI la verifica explícitamente.

## [0.1.0-beta.1] - 2026-12-21

### Corregido

- Validación al abrir archivos: se rechazan binarios, archivos no UTF-8 y archivos demasiado grandes en lugar de abrirlos vacíos.
- Guardado atómico de archivos, configuración, sesión y recuperación; los snapshots de recuperación usan permisos privados en Unix.
- La configuración inválida se informa y no se sobrescribe automáticamente. El autoguardado queda desactivado por defecto.
- El autoguardado no pisa archivos modificados externamente y la confirmación de cierre solo cierra si el guardado tuvo éxito.
- El cliente LSP ahora correlaciona respuestas por ID, espera la inicialización, versiona documentos, cierra documentos al cerrar pestañas, usa URIs y columnas UTF-16 correctas y separa definiciones de referencias. Los servidores LSP se cierran correctamente y se reinician al cambiar de workspace.
- Las ediciones de formato/rename de LSP se aplican al archivo correcto y quedan en el historial de deshacer.
- Búsqueda y reemplazo Unicode, deshacer en reemplazo total y reparsing posterior a formato/recarga.
- Resaltado con strings incompletos, strings multilínea de JS/Python, raw strings de Rust, lifetimes y comentarios de varios lenguajes.
- Plegado de bloques sin falsos positivos en comentarios ni líneas con `::`.
- Rendimiento del editor: parseo incremental con tree-sitter, reutilización del highlighter, minimapa sin reconstruir el documento en cada frame, edición por diferencias mínimas y renderizado de diagnósticos/guias más eficiente.
- Explorador, búsqueda global, Git, terminal, ejecución y formateo se ejecutan en segundo plano; el watcher ignora `.git`, `target`, `node_modules` y temporales.
- Se eliminaron dependencias no usadas y se agregó `rust-version = "1.88"`.

### Documentación

- README actualizado con requisitos del sistema, advertencia de autoguardado y estado real de la beta.
- Se agregaron SECURITY.md, CONTRIBUTING.md, plantillas de issues y pull request.
