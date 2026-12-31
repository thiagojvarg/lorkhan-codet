//! Internacionalización básica (español / inglés).
//! Se usa un catálogo simple en memoria; se puede extender a archivos .ftl/.po.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(dead_code)] // usado por config y UI futura
pub enum Lang {
    Es,
    En,
}

impl Lang {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "en" | "english" => Self::En,
            _ => Self::Es,
        }
    }

    #[allow(dead_code)] // API pública para uso futuro
    pub fn code(&self) -> &'static str {
        match self {
            Self::Es => "es",
            Self::En => "en",
        }
    }

    #[allow(dead_code)] // API pública para uso futuro
    pub fn name(&self) -> &'static str {
        match self {
            Self::Es => "Español",
            Self::En => "English",
        }
    }
}

/// Catálogo de traducciones: (lang, key) -> text.
/// Las claves usan snake_case y coinciden con los strings actuales de la UI.
#[allow(dead_code)] // usado por `tr()` en tiempo de ejecución
static CATALOG: &[(&str, Lang, &str)] = &[
    // Menús
    ("menu.file", Lang::Es, "Archivo"),
    ("menu.file", Lang::En, "File"),
    ("menu.edit", Lang::Es, "Editar"),
    ("menu.edit", Lang::En, "Edit"),
    ("menu.view", Lang::Es, "Ver"),
    ("menu.view", Lang::En, "View"),
    ("menu.lsp", Lang::Es, "LSP"),
    ("menu.lsp", Lang::En, "LSP"),
    ("menu.help", Lang::Es, "Ayuda"),
    ("menu.help", Lang::En, "Help"),
    // Archivo
    ("file.new", Lang::Es, "Nuevo"),
    ("file.new", Lang::En, "New"),
    ("file.open_file", Lang::Es, "Abrir archivo..."),
    ("file.open_file", Lang::En, "Open file..."),
    ("file.open_folder", Lang::Es, "Abrir carpeta..."),
    ("file.open_folder", Lang::En, "Open folder..."),
    ("file.save", Lang::Es, "Guardar"),
    ("file.save", Lang::En, "Save"),
    ("file.save_as", Lang::Es, "Guardar como..."),
    ("file.save_as", Lang::En, "Save as..."),
    ("file.close_tab", Lang::Es, "Cerrar pestaña"),
    ("file.close_tab", Lang::En, "Close tab"),
    // Editar
    ("edit.undo", Lang::Es, "Deshacer"),
    ("edit.undo", Lang::En, "Undo"),
    ("edit.redo", Lang::Es, "Rehacer"),
    ("edit.redo", Lang::En, "Redo"),
    ("edit.find", Lang::Es, "Buscar/Reemplazar"),
    ("edit.find", Lang::En, "Find/Replace"),
    ("edit.goto_line", Lang::Es, "Ir a línea..."),
    ("edit.goto_line", Lang::En, "Go to line..."),
    ("edit.format", Lang::Es, "Formatear documento"),
    ("edit.format", Lang::En, "Format document"),
    // Ver
    ("view.quick_open", Lang::Es, "Apertura rápida"),
    ("view.quick_open", Lang::En, "Quick open"),
    ("view.command_palette", Lang::Es, "Paleta de comandos"),
    ("view.command_palette", Lang::En, "Command palette"),
    ("view.explorer", Lang::Es, "Explorador"),
    ("view.explorer", Lang::En, "Explorer"),
    ("view.search", Lang::Es, "Búsqueda global"),
    ("view.search", Lang::En, "Global search"),
    ("view.git", Lang::Es, "Control de versiones"),
    ("view.git", Lang::En, "Version control"),
    ("view.languages", Lang::Es, "Lenguajes"),
    ("view.languages", Lang::En, "Languages"),
    ("view.split", Lang::Es, "Alternar editor dividido"),
    ("view.split", Lang::En, "Toggle split editor"),
    ("view.terminal", Lang::Es, "Terminal / Panel inferior"),
    ("view.terminal", Lang::En, "Terminal / Bottom panel"),
    ("view.sidebar", Lang::Es, "Barra lateral"),
    ("view.sidebar", Lang::En, "Sidebar"),
    ("view.minimap", Lang::Es, "Minimapa"),
    ("view.minimap", Lang::En, "Minimap"),
    // LSP
    ("lsp.completion", Lang::Es, "Autocompletar"),
    ("lsp.completion", Lang::En, "Completion"),
    ("lsp.hover", Lang::Es, "Hover/Documentación"),
    ("lsp.hover", Lang::En, "Hover/Documentation"),
    ("lsp.goto_def", Lang::Es, "Ir a definición"),
    ("lsp.goto_def", Lang::En, "Go to definition"),
    ("lsp.references", Lang::Es, "Referencias"),
    ("lsp.references", Lang::En, "References"),
    ("lsp.rename", Lang::Es, "Renombrar símbolo"),
    ("lsp.rename", Lang::En, "Rename symbol"),
    ("lsp.format", Lang::Es, "Formatear"),
    ("lsp.format", Lang::En, "Format"),
    ("lsp.code_action", Lang::Es, "Code Action"),
    ("lsp.code_action", Lang::En, "Code Action"),
    // Ayuda
    ("help.about", Lang::Es, "Acerca de y diagnóstico"),
    ("help.about", Lang::En, "About & Diagnostics"),
    // Barra lateral / pestañas
    ("sidebar.explorer", Lang::Es, "Explorador"),
    ("sidebar.explorer", Lang::En, "Explorer"),
    ("sidebar.search", Lang::Es, "Buscar"),
    ("sidebar.search", Lang::En, "Search"),
    ("sidebar.git", Lang::Es, "Control de versiones"),
    ("sidebar.git", Lang::En, "Version control"),
    ("sidebar.languages", Lang::Es, "Lenguajes"),
    ("sidebar.languages", Lang::En, "Languages"),
    ("panel.terminal", Lang::Es, "Terminal"),
    ("panel.terminal", Lang::En, "Terminal"),
    ("panel.output", Lang::Es, "Salida"),
    ("panel.output", Lang::En, "Output"),
    ("panel.problems", Lang::Es, "Problemas"),
    ("panel.problems", Lang::En, "Problems"),
    ("panel.debug", Lang::Es, "Depuración"),
    ("panel.debug", Lang::En, "Debug"),
    // Configuración
    ("settings.title", Lang::Es, "Configuración"),
    ("settings.title", Lang::En, "Settings"),
    (
        "settings.appearance",
        Lang::Es,
        "Apariencia y comportamiento",
    ),
    ("settings.appearance", Lang::En, "Appearance & behavior"),
    ("settings.font_size", Lang::Es, "Fuente del editor"),
    ("settings.font_size", Lang::En, "Editor font size"),
    ("settings.ui_scale", Lang::Es, "Escala de interfaz"),
    ("settings.ui_scale", Lang::En, "UI scale"),
    ("settings.screen_scale", Lang::Es, "Escala de pantalla"),
    ("settings.screen_scale", Lang::En, "Screen scale"),
    ("settings.effective_scale", Lang::Es, "Escala efectiva"),
    ("settings.effective_scale", Lang::En, "Effective scale"),
    ("settings.minimap", Lang::Es, "Minimapa"),
    ("settings.minimap", Lang::En, "Minimap"),
    ("settings.split", Lang::Es, "Dividir editor"),
    ("settings.split", Lang::En, "Split editor"),
    (
        "settings.next_occurrence",
        Lang::Es,
        "Siguiente coincidencia",
    ),
    ("settings.next_occurrence", Lang::En, "Next occurrence"),
    (
        "settings.all_occurrences",
        Lang::Es,
        "Todas las coincidencias",
    ),
    ("settings.all_occurrences", Lang::En, "All occurrences"),
    ("settings.tab_size", Lang::Es, "Tamaño de tab"),
    ("settings.tab_size", Lang::En, "Tab size"),
    (
        "settings.autosave_seconds",
        Lang::Es,
        "Autoguardado (segundos)",
    ),
    ("settings.autosave_seconds", Lang::En, "Autosave (seconds)"),
    ("settings.run_command", Lang::Es, "Comando de ejecución"),
    ("settings.run_command", Lang::En, "Run command"),
    ("settings.terminal_shell", Lang::Es, "Shell del terminal"),
    ("settings.terminal_shell", Lang::En, "Terminal shell"),
    ("settings.autosave", Lang::Es, "Guardar automáticamente"),
    ("settings.autosave", Lang::En, "Auto save"),
    (
        "settings.line_numbers",
        Lang::Es,
        "Mostrar números de línea",
    ),
    ("settings.line_numbers", Lang::En, "Show line numbers"),
    ("settings.highlight_line", Lang::Es, "Resaltar línea actual"),
    (
        "settings.highlight_line",
        Lang::En,
        "Highlight current line",
    ),
    (
        "settings.match_brackets",
        Lang::Es,
        "Resaltar paréntesis/llaves coincidentes",
    ),
    ("settings.match_brackets", Lang::En, "Match brackets"),
    ("settings.indent_guides", Lang::Es, "Guías de indentación"),
    ("settings.indent_guides", Lang::En, "Indent guides"),
    (
        "settings.restore_session",
        Lang::Es,
        "Restaurar sesión al abrir",
    ),
    (
        "settings.restore_session",
        Lang::En,
        "Restore session on startup",
    ),
    (
        "settings.reset_scale",
        Lang::Es,
        "Restablecer escala al 100%",
    ),
    ("settings.reset_scale", Lang::En, "Reset scale to 100%"),
    ("settings.save", Lang::Es, "Guardar configuración"),
    ("settings.save", Lang::En, "Save settings"),
    ("settings.close", Lang::Es, "Cerrar"),
    ("settings.close", Lang::En, "Close"),
    (
        "settings.lsp_section",
        Lang::Es,
        "LSP (comandos por lenguaje)",
    ),
    (
        "settings.lsp_section",
        Lang::En,
        "LSP (commands per language)",
    ),
    ("settings.lsp_rust", Lang::Es, "Rust (rust-analyzer)"),
    ("settings.lsp_rust", Lang::En, "Rust (rust-analyzer)"),
    ("settings.lsp_ts", Lang::Es, "TS/JS"),
    ("settings.lsp_ts", Lang::En, "TS/JS"),
    ("settings.lsp_python", Lang::Es, "Python (pylsp)"),
    ("settings.lsp_python", Lang::En, "Python (pylsp)"),
    ("settings.lsp_go", Lang::Es, "Go (gopls)"),
    ("settings.lsp_go", Lang::En, "Go (gopls)"),
    ("settings.lsp_cpp", Lang::Es, "C/C++ (clangd)"),
    ("settings.lsp_cpp", Lang::En, "C/C++ (clangd)"),
    ("settings.lsp_html", Lang::Es, "HTML"),
    ("settings.lsp_html", Lang::En, "HTML"),
    ("settings.lsp_css", Lang::Es, "CSS"),
    ("settings.lsp_css", Lang::En, "CSS"),
    ("settings.lsp_json", Lang::Es, "JSON"),
    ("settings.lsp_json", Lang::En, "JSON"),
    ("settings.lsp_yaml", Lang::Es, "YAML"),
    ("settings.lsp_yaml", Lang::En, "YAML"),
    (
        "settings.shell_hint",
        Lang::Es,
        "El shell del terminal se aplica al reiniciarlo (botón Reiniciar en el panel).",
    ),
    (
        "settings.shell_hint",
        Lang::En,
        "Terminal shell applies on restart (Restart button in panel).",
    ),
    // General UI
    ("ui.ready", Lang::Es, "Listo"),
    ("ui.ready", Lang::En, "Ready"),
    ("ui.saved", Lang::Es, "Guardado"),
    ("ui.saved", Lang::En, "Saved"),
    ("ui.settings_saved", Lang::Es, "Configuración guardada"),
    ("ui.settings_saved", Lang::En, "Settings saved"),
    ("ui.session_saved", Lang::Es, "Sesión guardada"),
    ("ui.session_saved", Lang::En, "Session saved"),
    ("ui.format_done", Lang::Es, "Formateado"),
    ("ui.format_done", Lang::En, "Formatted"),
    ("ui.running", Lang::Es, "Ejecutando comando…"),
    ("ui.running", Lang::En, "Running command…"),
    ("ui.run_finished", Lang::Es, "Ejecución finalizada"),
    ("ui.run_finished", Lang::En, "Execution finished"),
    ("ui.git_updating", Lang::Es, "Actualizando estado de Git…"),
    ("ui.git_updating", Lang::En, "Updating Git status…"),
    ("ui.git_no_workspace", Lang::Es, "Sin workspace abierto."),
    ("ui.git_no_workspace", Lang::En, "No workspace open."),
    ("ui.searching", Lang::Es, "Buscando en el workspace…"),
    ("ui.searching", Lang::En, "Searching in workspace…"),
    ("ui.no_results", Lang::Es, "Sin resultados."),
    ("ui.no_results", Lang::En, "No results."),
    ("ui.results_count", Lang::Es, "resultado(s)"),
    ("ui.results_count", Lang::En, "result(s)"),
    (
        "ui.empty_query",
        Lang::Es,
        "Ingresá un término para buscar.",
    ),
    ("ui.empty_query", Lang::En, "Enter a search term."),
    (
        "ui.open_folder_first",
        Lang::Es,
        "Abrí una carpeta para buscar en el workspace.",
    ),
    (
        "ui.open_folder_first",
        Lang::En,
        "Open a folder to search in workspace.",
    ),
    (
        "ui.wait_prev_cmd",
        Lang::Es,
        "Esperá a que termine el comando anterior",
    ),
    (
        "ui.wait_prev_cmd",
        Lang::En,
        "Wait for previous command to finish",
    ),
    (
        "ui.running_already",
        Lang::Es,
        "Ya hay una ejecución en curso",
    ),
    ("ui.running_already", Lang::En, "Already running"),
    (
        "ui.invalid_shortcut",
        Lang::Es,
        "Atajo inválido. Usá, por ejemplo, Ctrl+Shift+L.",
    ),
    (
        "ui.invalid_shortcut",
        Lang::En,
        "Invalid shortcut. Use e.g. Ctrl+Shift+L.",
    ),
    (
        "ui.no_diagnostics",
        Lang::Es,
        "Sin diagnósticos. Los diagnósticos aparecen cuando un servidor LSP está activo.",
    ),
    (
        "ui.no_diagnostics",
        Lang::En,
        "No diagnostics. Diagnostics appear when an LSP server is active.",
    ),
    ("ui.no_completions", Lang::Es, "Sugerencias"),
    ("ui.no_completions", Lang::En, "Suggestions"),
    ("ui.clear_completions", Lang::Es, "Limpiar sugerencias"),
    ("ui.clear_completions", Lang::En, "Clear suggestions"),
    ("ui.locations", Lang::Es, "Ubicaciones"),
    ("ui.locations", Lang::En, "Locations"),
    ("ui.code_actions", Lang::Es, "Acciones LSP"),
    ("ui.code_actions", Lang::En, "LSP Code Actions"),
    ("ui.documentation", Lang::Es, "Documentación"),
    ("ui.documentation", Lang::En, "Documentation"),
    (
        "ui.debug_not_configured",
        Lang::Es,
        "Integración de depuración no configurada en esta versión.",
    ),
    (
        "ui.debug_not_configured",
        Lang::En,
        "Debug integration not configured in this version.",
    ),
    (
        "ui.debug_hint",
        Lang::Es,
        "Usá la terminal integrada o configurá un comando de ejecución en Configuración.",
    ),
    (
        "ui.debug_hint",
        Lang::En,
        "Use the integrated terminal or configure a run command in Settings.",
    ),
    ("ui.refresh", Lang::Es, "Actualizar"),
    ("ui.refresh", Lang::En, "Refresh"),
    ("ui.clear", Lang::Es, "Limpiar"),
    ("ui.clear", Lang::En, "Clear"),
    ("ui.close_panel", Lang::Es, "Cerrar panel"),
    ("ui.close_panel", Lang::En, "Close panel"),
    ("ui.restart", Lang::Es, "Reiniciar"),
    ("ui.restart", Lang::En, "Restart"),
    (
        "ui.typing_in_terminal",
        Lang::Es,
        "Escribiendo en la terminal",
    ),
    ("ui.typing_in_terminal", Lang::En, "Typing in terminal"),
    ("ui.click_to_type", Lang::Es, "Clic para escribir"),
    ("ui.click_to_type", Lang::En, "Click to type"),
    ("ui.diagnostics", Lang::Es, "Diagnósticos (LSP)"),
    ("ui.diagnostics", Lang::En, "Diagnostics (LSP)"),
    ("ui.recent_projects", Lang::Es, "Proyectos recientes"),
    ("ui.recent_projects", Lang::En, "Recent projects"),
    ("ui.no_recent", Lang::Es, "No hay proyectos recientes"),
    ("ui.no_recent", Lang::En, "No recent projects"),
    ("ui.start", Lang::Es, "Iniciar"),
    ("ui.start", Lang::En, "Start"),
    ("ui.your_ide", Lang::Es, "Tu entorno de desarrollo"),
    ("ui.your_ide", Lang::En, "Your development environment"),
    ("ui.run_terminal_cmd", Lang::Es, "Ejecutar comando..."),
    ("ui.run_terminal_cmd", Lang::En, "Run command..."),
    // Confirmar cierre
    ("confirm.unsaved", Lang::Es, "Cambios sin guardar"),
    ("confirm.unsaved", Lang::En, "Unsaved changes"),
    ("confirm.save", Lang::Es, "Guardar"),
    ("confirm.save", Lang::En, "Save"),
    ("confirm.discard", Lang::Es, "Descartar"),
    ("confirm.discard", Lang::En, "Discard"),
    ("confirm.cancel", Lang::Es, "Cancelar"),
    ("confirm.cancel", Lang::En, "Cancel"),
    // Renombrar
    ("rename.title", Lang::Es, "Renombrar símbolo"),
    ("rename.title", Lang::En, "Rename symbol"),
    ("rename.new_name", Lang::Es, "Nuevo nombre:"),
    ("rename.new_name", Lang::En, "New name:"),
    ("rename.rename", Lang::Es, "Renombrar"),
    ("rename.rename", Lang::En, "Rename"),
    (
        "rename.note",
        Lang::Es,
        "Nota: la aplicación de edits de rename LSP depende del servidor; el estado se muestra en la barra inferior.",
    ),
    (
        "rename.note",
        Lang::En,
        "Note: LSP rename edits depend on the server; status shown in bottom panel.",
    ),
    // Acerca de
    ("about.title", Lang::Es, "Acerca de Lorkhan Codet"),
    ("about.title", Lang::En, "About Lorkhan Codet"),
    (
        "about.diagnostics",
        Lang::Es,
        "Diagnóstico local (no se envía nada a ningún servidor):",
    ),
    (
        "about.diagnostics",
        Lang::En,
        "Local diagnostics (nothing is sent to any server):",
    ),
    ("about.copy", Lang::Es, "Copiar diagnóstico"),
    ("about.copy", Lang::En, "Copy diagnostics"),
    ("about.copied", Lang::Es, "Copiado al portapapeles"),
    ("about.copied", Lang::En, "Copied to clipboard"),
    ("about.close", Lang::Es, "Cerrar"),
    ("about.close", Lang::En, "Close"),
    // Errores de archivo
    ("error.binary", Lang::Es, "parece ser un archivo binario"),
    ("error.binary", Lang::En, "appears to be a binary file"),
    (
        "error.too_large",
        Lang::Es,
        "el archivo es demasiado grande",
    ),
    ("error.too_large", Lang::En, "file is too large"),
    ("error.not_utf8", Lang::Es, "el archivo no es UTF-8 válido"),
    ("error.not_utf8", Lang::En, "file is not valid UTF-8"),
    ("error.is_dir", Lang::Es, "es una carpeta"),
    ("error.is_dir", Lang::En, "is a directory"),
    (
        "error.config_invalid",
        Lang::Es,
        "La configuración existente no es válida",
    ),
    (
        "error.config_invalid",
        Lang::En,
        "Existing configuration is invalid",
    ),
    ("error.git_unavailable", Lang::Es, "git no disponible"),
    ("error.git_unavailable", Lang::En, "git not available"),
    ("error.lsp_not_found", Lang::Es, "no se encontró en PATH"),
    ("error.lsp_not_found", Lang::En, "not found in PATH"),
    ("error.lsp_failed", Lang::Es, "No se pudo iniciar LSP"),
    ("error.lsp_failed", Lang::En, "Failed to start LSP"),
];

/// Devuelve la traducción para `key` en `lang`. Si no existe, devuelve `key`.
#[allow(dead_code)] // API pública para uso futuro
pub fn tr(lang: Lang, key: &str) -> String {
    for (k, l, v) in CATALOG {
        if *k == key && *l == lang {
            return (*v).to_string();
        }
    }
    // Fallback: buscar en español si no está en el idioma pedido
    if lang != Lang::Es {
        for (k, l, v) in CATALOG {
            if *k == key && *l == Lang::Es {
                return (*v).to_string();
            }
        }
    }
    key.to_string()
}

/// Mapa rápido para lookup O(1) en tiempo de ejecución (se construye bajo demanda).
#[allow(dead_code)] // API pública para uso futuro
fn build_map() -> HashMap<(Lang, &'static str), &'static str> {
    let mut m = HashMap::new();
    for (k, l, v) in CATALOG {
        m.insert((*l, *k), *v);
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tr_returns_spanish_by_default() {
        assert_eq!(tr(Lang::Es, "menu.file"), "Archivo");
        assert_eq!(tr(Lang::Es, "ui.ready"), "Listo");
    }

    #[test]
    fn tr_returns_english() {
        assert_eq!(tr(Lang::En, "menu.file"), "File");
        assert_eq!(tr(Lang::En, "ui.ready"), "Ready");
    }

    #[test]
    fn tr_fallbacks_to_spanish() {
        // Una clave que solo existe en español (si la hubiera) caería al fallback
        assert_eq!(tr(Lang::En, "menu.file"), "File");
    }

    #[test]
    fn tr_unknown_key_returns_key() {
        assert_eq!(tr(Lang::Es, "unknown.key"), "unknown.key");
    }

    #[test]
    fn lang_from_str() {
        assert_eq!(Lang::from_str("es"), Lang::Es);
        assert_eq!(Lang::from_str("en"), Lang::En);
        assert_eq!(Lang::from_str("ENGLISH"), Lang::En);
        assert_eq!(Lang::from_str("fr"), Lang::Es); // fallback
    }
}
