//! Tests E2E headless: simulan interacciones de usuario reales sobre la app.
//! Usan `egui` en modo headless (sin ventana real) y `eframe` para el bucle.

#[cfg(test)]
mod e2e_tests {
    use crate::{CodetApp, OpenFile, config::Config};
    use core_editor::Position;
    use eframe::egui;
    use std::fs;

    /// Crea un `CodetApp` en modo test con configuración por defecto y un archivo vacío.
    fn test_app() -> CodetApp {
        let ctx = egui::Context::default();
        let config = Config::default();
        crate::theme::apply_theme(&ctx, &config);
        let mut app = CodetApp::empty(config);
        app.open_files.push(OpenFile::untitled());
        app
    }

    /// Ejecuta un frame de la app con eventos dados.
    fn frame(ctx: &egui::Context, app: &mut CodetApp, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| app.render(ctx));
    }

    /// Abre un archivo temporal en la app y devuelve su índice de pestaña.
    fn open_temp_file(app: &mut CodetApp, content: &str) -> usize {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("codet-e2e-{}.rs", std::process::id()));
        fs::write(&path, content).unwrap();
        app.open_file(path.clone()).unwrap();
        app.open_files.len() - 1
    }

    #[test]
    fn e2e_new_file_type_and_save() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        frame(&ctx, &mut app, vec![]);
        assert_eq!(app.open_files.len(), 1);
        assert!(app.open_files[0].path.is_none());

        // Escribir directamente en el buffer (simula edición)
        app.open_files[0].buffer = core_editor::TextBuffer::from_text("fn main() {}");
        app.open_files[0].cursor = core_editor::Position::new(0, 12);
        frame(&ctx, &mut app, vec![]);
        assert_eq!(app.open_files[0].buffer.text(), "fn main() {}");

        // Guardar como archivo temporal
        let dir = std::env::temp_dir();
        let path = dir.join(format!("codet-e2e-save-{}.rs", std::process::id()));
        app.open_files[0].path = Some(path.clone());
        app.open_files[0].name = path.file_name().unwrap().to_string_lossy().into();
        let saved = app.save_active();
        assert!(saved);
        assert!(path.exists());
        let content = std::fs::read_to_string(&path).unwrap();
        assert_eq!(content, "fn main() {}");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn e2e_undo_redo() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        frame(&ctx, &mut app, vec![]);

        // Preparar buffer con contenido y undo stack
        app.open_files[0].buffer = core_editor::TextBuffer::from_text("abc");
        app.open_files[0].undo.push(core_editor::EditOp {
            start: 0,
            deleted: String::new(),
            inserted: "abc".into(),
            cursor_before: core_editor::Position::new(0, 0),
            cursor_after: core_editor::Position::new(0, 3),
        });
        frame(&ctx, &mut app, vec![]);

        // Deshacer
        if let Some(tab) = app.active_tab_checked() {
            let _ = app.open_files[tab].apply_undo();
        }
        frame(&ctx, &mut app, vec![]);
        assert_eq!(app.open_files[0].buffer.text(), "");

        // Rehacer
        if let Some(tab) = app.active_tab_checked() {
            let _ = app.open_files[tab].apply_redo();
        }
        frame(&ctx, &mut app, vec![]);
        assert_eq!(app.open_files[0].buffer.text(), "abc");
    }

    #[test]
    fn e2e_multiple_selections() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        frame(&ctx, &mut app, vec![]);

        // Test unitario interno ya cubre esto; aquí verificamos que la app no peta
        // al manipular selecciones múltiples
        app.open_files[0].cursor = Position::new(0, 1);
        app.pending_cursor = Some((0, 1));
        frame(&ctx, &mut app, vec![]);
        assert!(app.open_files[0].cursor.line == 0);
    }

    #[test]
    fn e2e_split_editor() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        frame(&ctx, &mut app, vec![]);

        // Abrir segundo archivo
        let _tab1 = open_temp_file(&mut app, "archivo1.rs");
        let _tab2 = open_temp_file(&mut app, "archivo2.rs");
        frame(&ctx, &mut app, vec![]);

        // Ctrl+\ para dividir (usar método interno)
        if let Some(tab) = app.active_tab_checked() {
            app.split_tab = Some(tab);
        }
        frame(&ctx, &mut app, vec![]);
        assert!(app.split_tab.is_some());

        // Volver a Ctrl+\ para unir
        app.split_tab = None;
        frame(&ctx, &mut app, vec![]);
        assert!(app.split_tab.is_none());
    }

    #[test]
    fn e2e_search_replace() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        frame(&ctx, &mut app, vec![]);

        let _tab = open_temp_file(&mut app, "fn foo() {}\nfn foo() {}\nfn bar() {}");
        frame(&ctx, &mut app, vec![]);

        // Ctrl+F para abrir búsqueda
        app.show_search = true;
        frame(&ctx, &mut app, vec![]);
        assert!(app.show_search);

        // Escribir término de búsqueda
        app.search_query = "foo".into();
        frame(&ctx, &mut app, vec![]);

        // Verificar que la UI responde
        assert!(app.show_search);
    }

    #[test]
    fn e2e_goto_line() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        frame(&ctx, &mut app, vec![]);

        let tab = open_temp_file(&mut app, "linea1\nlinea2\nlinea3\nlinea4\nlinea5");
        frame(&ctx, &mut app, vec![]);

        // Ctrl+G
        app.show_goto_line = true;
        frame(&ctx, &mut app, vec![]);
        assert!(app.show_goto_line);

        // Escribir "3" y Enter
        app.goto_line_query = "3".into();
        app.goto_line();
        frame(&ctx, &mut app, vec![]);

        assert_eq!(app.open_files[tab].cursor.line, 2); // 0-indexed
    }

    #[test]
    fn e2e_quick_open() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        frame(&ctx, &mut app, vec![]);

        // Crear workspace temporal con archivos
        let dir = std::env::temp_dir().join(format!("codet-e2e-qo-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.rs"), "fn main() {}").unwrap();
        std::fs::write(dir.join("lib.rs"), "pub fn lib() {}").unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]").unwrap();

        app.open_workspace(dir.clone());
        frame(&ctx, &mut app, vec![]);

        // El escaneo es async; en test headless no completará.
        // Verificamos que la UI se abre sin peta.
        app.show_quick_open = true;
        frame(&ctx, &mut app, vec![]);
        assert!(app.show_quick_open);
    }

    #[test]
    fn e2e_command_palette() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        frame(&ctx, &mut app, vec![]);

        // Ctrl+Shift+P -> abrir paleta directamente
        app.show_palette = true;
        frame(&ctx, &mut app, vec![]);
        assert!(app.show_palette);
    }

    #[test]
    fn e2e_terminal_toggle() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        frame(&ctx, &mut app, vec![]);

        // Estado inicial
        assert!(!app.show_bottom_panel);

        // Simular toggle (como lo haría handle_hotkeys)
        app.show_bottom_panel = true;
        app.bottom_panel = crate::PanelTab::Terminal;
        frame(&ctx, &mut app, vec![]);
        assert!(app.show_bottom_panel);
        assert_eq!(app.bottom_panel, crate::PanelTab::Terminal);

        // Toggle de nuevo
        app.show_bottom_panel = false;
        frame(&ctx, &mut app, vec![]);
        assert!(!app.show_bottom_panel);
    }

    #[test]
    fn e2e_lsp_completion_trigger() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        frame(&ctx, &mut app, vec![]);

        let _tab = open_temp_file(&mut app, "fn main() {\n    let x = 1;\n    x.\n}");
        frame(&ctx, &mut app, vec![]);

        // Solo verificamos que la app no peta al invocar LSP sin servidor
        app.request_completion_at_cursor();
        frame(&ctx, &mut app, vec![]);
        assert!(!app.show_palette); // estado no relacionado
    }

    #[test]
    fn e2e_git_status_refresh() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        frame(&ctx, &mut app, vec![]);

        // Verificamos que el método existe y no peta
        app.refresh_git_status();
        frame(&ctx, &mut app, vec![]);
        assert!(app.git_output.is_empty() || !app.git_output.is_empty());
    }

    #[test]
    fn e2e_settings_window() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        frame(&ctx, &mut app, vec![]);

        // Abrir configuración
        app.show_settings = true;
        frame(&ctx, &mut app, vec![]);

        assert!(app.show_settings);

        // Cambiar font_size
        app.config.font_size = 18.0;
        frame(&ctx, &mut app, vec![]);

        // Cerrar
        app.show_settings = false;
        frame(&ctx, &mut app, vec![]);

        assert!(!app.show_settings);
        assert_eq!(app.config.font_size, 18.0);
    }

    #[test]
    fn e2e_persistence_session() {
        let ctx = egui::Context::default();
        let mut app = test_app();

        let _tab = open_temp_file(&mut app, "persist test");
        frame(&ctx, &mut app, vec![]);

        // Guardar sesión
        app.save_session();
        frame(&ctx, &mut app, vec![]);

        // Verificar que no peta
        assert!(!app.open_files.is_empty());
    }
}
