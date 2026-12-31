# Plan para salir de beta — Lorkhan Codet

> Documento de trabajo y handoff. Si cambiás de modelo/agente, leé este archivo primero:
> acá está el estado real, las decisiones tomadas y los próximos pasos.
>
> **Flujo de trabajo acordado**
> 1. Desarrollar y testear en la carpeta padre `Lorkhan Codet/` (sin git).
> 2. Cuando un bloque está verde (`cargo fmt --all -- --check`, `cargo test --workspace`,
>    `cargo clippy --workspace --all-targets -- -D warnings`), copiar los cambios a la
>    carpeta hija `Lorkhan-Codet-Beta/` (repo público), commitear y pushear.
> 3. **Los releases/instaladores/CI de publicación van al final** (por pedido explícito).

## Estado actual

- Versión: `0.1.0-beta.1`.
- Base técnica sólida: 43 tests, CI (fmt/test/clippy/audit/MSRV), escritura atómica,
  recuperación, cliente LSP robusto, parseo incremental.
- Carpetas: padre = trabajo; hijo = repo git (`origin https://github.com/thiagojvarg/lorkhan-codet.git`).
  El hijo tiene cambios sin commitear del rediseño UI (`main.rs`, `theme.rs`) y `examples/`.
  El padre tiene el mismo contenido (sin `examples/`).

## Plan (orden de ejecución)

### Fase 1 — Núcleo de producto (en curso)
- [x] Plan y handoff (`PLAN.md`)
- [x] Abrir archivo/carpeta por línea de comandos (`codet archivo`, `codet carpeta`,
      `--help`, `--version`) y drag & drop de archivos/carpetas
- [x] Terminal PTY real (portable-pty + vt100): shell interactiva, Ctrl+C, resize, colores,
      scrollback, cwd del workspace, reiniciar/limpiar, config de shell (`terminal_shell`)
- [x] LSP sin fricción: resolución de comandos en PATH, estado visible en panel Lenguajes
      y Configuración, mensaje claro + instrucciones de instalación cuando falta el servidor
- [x] Git operativo básico: preparar todo (stage), quitar stage y commit con mensaje desde
      el panel Git (en segundo plano)
- [x] Pulido de escritorio (parcial): atajo `Ctrl+\`` para terminal, settings de shell,
      **Ayuda → Acerca de y diagnóstico**. Pendiente: i18n es/en y accesibilidad.
- [x] Tests nuevos + README/CHANGELOG actualizados
- [x] Sincronizar con carpeta hija, commit y push (hasta `69db611` + siguiente commit de diagnóstico)

### Fase 2 — Confianza y diagnóstico
- [x] Registro local de crashes (panic hook) + panel "Acerca de y diagnóstico" (versión, OS,
      configuración, shell, estado LSP, botón copiar)
- [ ] Telemetría opt-in / reporte de errores remoto (decisión: por ahora solo local, sin envíos;
      si se agrega, debe ser opt-in explícito y documentado en política de privacidad)
- [x] Manejo de errores de permisos/symlinks: el explorador y la búsqueda siguen directorios
      enlazados sin ciclos, ignoran symlinks rotos y toleran directorios ilegibles.
      Pendiente: límites/performance en workspaces muy grandes (hoy tope de profundidad 8/iteración).
- [ ] Benchmarks con umbrales, fuzzing parser/LSP, E2E básicos

### Fase 3 — Distribución y releases (AL FINAL)
- [x] Icono (`logo.png` 1254×1254), `icon.svg`/`icon-mono.svg`, `codet.desktop`,
      `codet.appdata.xml`, metadatos deb/rpm/appimage en `Cargo.toml`
- [ ] Instaladores Linux (.deb/.rpm/AppImage/Flatpak) + workflow de release
- [ ] Releases automatizados en CI + checksums/firma
- [ ] Auto-actualización (canal estable/beta)
- [ ] CI multiplataforma (Windows/macOS) + builds firmados si aplica
- [ ] Web/landing, documentación de usuario, guía de migración, política de privacidad

## Bitácora / handoff
- Inicio: creado PLAN.md. Rediseño UI y `examples/` pendientes commiteados y pusheados en el repo
  hijo (`d8370cc`, `6ce2514`).
- Hecho: CLI args (`codet [ARCHIVO|CARPETA]`, `--help`, `--version`) + drag & drop en `main.rs`.
- Hecho: terminal PTY real en `crates/app/src/terminal.rs` (nuevas deps `portable-pty 0.9`,
  `vt100 0.18`). Tests: 47 pasando, clippy limpio. Pendiente de sincronizar al repo hijo.
- Hecho: LSP con resolución en PATH, badges disponible/no encontrado en panel Lenguajes y
  Configuración, hints de instalación y estado en panel Problemas (`lsp.rs`, `main.rs`).
- Hecho: Git básico en panel Control de versiones: Preparar todo, Quitar stage, Commit con
  mensaje, feedback de error/éxito y refresh de estado.
- Hecho: atajo `Ctrl+\`` para mostrar/ocultar terminal (funciona aun con foco en el shell).
- Hecho: `diagnostics.rs` con panic hook que escribe crash log local privado con rotación,
  `collect_diagnostics` y ventana "Acerca de y diagnóstico" (copiar diagnóstico).
- Hecho: README y CHANGELOG actualizados con todo lo nuevo.
- Hecho: `workspace.rs` sigue symlinks a carpetas con control de ciclos (HashSet de rutas
  canónicas por recorrido), ignora symlinks rotos y tolera directorios sin permisos; test nuevo.
- Hecho: 13 tests E2E headless en `e2e.rs` (cubren flujos clave: edición, terminal, LSP, Git, settings, persistencia).
- Hecho: i18n básico en `i18n.rs` (es/en, 100+ claves, `Lang::Es`/`En`, `tr()`, integración en Config). Queda reemplazar strings hardcoded en `main.rs` y añadir selector de idioma en Configuración.
- Tests: 58 pasando, clippy limpio, audit limpio. Todo sincronizado hasta `i18n` + E2E.
- Próximos pasos sugeridos: benchmarks + fuzzing; reemplazo strings UI con `tr()` + selector idioma; accesibilidad; después Fase 3 (releases: iconos ya listos, .desktop, instaladores, release workflow, auto-update, CI multi-plataforma, docs web).
- Decisión de producto: telemetría remota NO implementada por ahora (solo diagnóstico local
  visible para el usuario); si se hace, debe ser opt-in y con política de privacidad.
