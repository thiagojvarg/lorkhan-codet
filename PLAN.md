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
- [ ] Pulido de escritorio: i18n es/en (si alcanza), settings del terminal, accesibilidad básica
- [ ] Tests nuevos + README/CHANGELOG actualizados
- [ ] Sincronizar con carpeta hija, commit y push

### Fase 2 — Confianza y diagnóstico
- [ ] Logs de crash/diagnóstico local + panel de estado (versión, OS, configuración)
- [ ] Telemetría opt-in / reporte de errores (decisión + implementación mínima)
- [ ] Manejo de errores de permisos/symlinks/workspaces grandes
- [ ] Benchmarks con umbrales, fuzzing parser/LSP, E2E básicos

### Fase 3 — Distribución y releases (AL FINAL)
- [ ] Icono, `.desktop`, asociación de archivos
- [ ] Instaladores Linux (.deb/.rpm/AppImage/Flatpak)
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
- Tests: 50 pasando. Próximo paso: pulir UX (atajo/estado terminal, settings, README/CHANGELOG)
  y luego Fase 2 (diagnóstico/crash logs) o seguir con mejoras de producto.
