mod config;
mod editor_features;
mod lsp;
mod recovery;
mod session;
mod workspace;

use anyhow::Result;
use config::Config;
use core_editor::{
    EditOp, Position, SearchOptions, TextBuffer, UndoStack, find_in_buffer, replace_all,
};
use eframe::egui;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use session::SessionData;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};
use workspace::{FileEntry, list_files_recursive, read_dir_tree};

mod palette {
    use eframe::egui::Color32;
    pub const HEADER: Color32 = Color32::from_rgb(23, 28, 36);
    pub const EDITOR: Color32 = Color32::from_rgb(20, 24, 31);
    pub const SURFACE: Color32 = Color32::from_rgb(37, 37, 38);
    pub const BADGE: Color32 = Color32::from_rgb(37, 46, 59);
    pub const BORDER: Color32 = Color32::from_rgb(48, 58, 73);
    pub const TEXT: Color32 = Color32::from_rgb(225, 233, 244);
    pub const MUTED: Color32 = Color32::from_rgb(155, 170, 190);
    pub const ACCENT: Color32 = Color32::from_rgb(112, 181, 255);
    pub const SUCCESS: Color32 = Color32::from_rgb(100, 201, 149);
}

// Interface typography stays independent of the physical UI scale.
const UI_META: f32 = 13.0;
const UI_CAPTION: f32 = 14.0;
const UI_LABEL: f32 = 15.0;
const UI_FILE_LABEL: f32 = 15.5;
const UI_EMPHASIS: f32 = 16.0;
const UI_SUBTITLE: f32 = 17.0;
const UI_HEADING: f32 = 20.0;
const UI_BRAND: f32 = 34.0;

#[derive(Clone, Copy)]
enum UiIcon {
    Code,
    Folder,
    File,
    Search,
    Branch,
    Settings,
    Play,
    Debug,
    Html,
    Css,
    Braces,
    Terminal,
    Layers,
    FileMark(&'static str),
}

fn draw_icon(ui: &egui::Ui, rect: egui::Rect, icon: UiIcon, color: egui::Color32) {
    let painter = ui.painter();
    let point = |x: f32, y: f32| {
        egui::pos2(
            rect.left() + x * rect.width(),
            rect.top() + y * rect.height(),
        )
    };
    let stroke = egui::Stroke::new(1.5_f32, color);
    let line = |points: &[(f32, f32)]| {
        for pair in points.windows(2) {
            painter.line_segment(
                [point(pair[0].0, pair[0].1), point(pair[1].0, pair[1].1)],
                stroke,
            );
        }
    };
    let circle = |x, y, r: f32| {
        painter.circle_stroke(point(x, y), rect.width() * r, stroke);
    };
    match icon {
        UiIcon::Code => {
            line(&[(0.34, 0.27), (0.12, 0.5), (0.34, 0.73)]);
            line(&[(0.66, 0.27), (0.88, 0.5), (0.66, 0.73)]);
            line(&[(0.56, 0.2), (0.44, 0.8)]);
        }
        UiIcon::Folder => {
            line(&[
                (0.1, 0.78),
                (0.1, 0.25),
                (0.42, 0.25),
                (0.53, 0.38),
                (0.9, 0.38),
                (0.9, 0.78),
                (0.1, 0.78),
            ]);
        }
        UiIcon::File => {
            line(&[
                (0.24, 0.12),
                (0.60, 0.12),
                (0.79, 0.32),
                (0.79, 0.88),
                (0.24, 0.88),
                (0.24, 0.12),
            ]);
            line(&[(0.60, 0.12), (0.60, 0.32), (0.79, 0.32)]);
        }
        UiIcon::Html => {
            line(&[(0.32, 0.16), (0.08, 0.5), (0.32, 0.84)]);
            line(&[(0.68, 0.16), (0.92, 0.5), (0.68, 0.84)]);
            line(&[(0.57, 0.22), (0.43, 0.78)]);
        }
        UiIcon::Css => {
            line(&[(0.15, 0.25), (0.85, 0.25)]);
            line(&[(0.15, 0.5), (0.85, 0.5)]);
            line(&[(0.15, 0.75), (0.85, 0.75)]);
            for (x, y) in [(0.35, 0.25), (0.65, 0.5), (0.43, 0.75)] {
                painter.circle_filled(point(x, y), rect.width() * 0.10, color);
            }
        }
        UiIcon::Braces => {
            line(&[
                (0.38, 0.12),
                (0.25, 0.16),
                (0.25, 0.39),
                (0.14, 0.5),
                (0.25, 0.61),
                (0.25, 0.84),
                (0.38, 0.88),
            ]);
            line(&[
                (0.62, 0.12),
                (0.75, 0.16),
                (0.75, 0.39),
                (0.86, 0.5),
                (0.75, 0.61),
                (0.75, 0.84),
                (0.62, 0.88),
            ]);
        }
        UiIcon::Terminal => {
            line(&[
                (0.12, 0.24),
                (0.88, 0.24),
                (0.88, 0.78),
                (0.12, 0.78),
                (0.12, 0.24),
            ]);
            line(&[(0.26, 0.38), (0.43, 0.51), (0.26, 0.64)]);
            line(&[(0.5, 0.65), (0.71, 0.65)]);
        }
        UiIcon::Layers => {
            line(&[
                (0.1, 0.35),
                (0.5, 0.12),
                (0.9, 0.35),
                (0.5, 0.58),
                (0.1, 0.35),
            ]);
            line(&[(0.1, 0.53), (0.5, 0.76), (0.9, 0.53)]);
            line(&[(0.1, 0.71), (0.5, 0.94), (0.9, 0.71)]);
        }
        UiIcon::FileMark(mark) => {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                mark,
                egui::FontId::monospace(rect.width() * 0.76),
                color,
            );
        }
        UiIcon::Search => {
            circle(0.42, 0.42, 0.25);
            line(&[(0.6, 0.6), (0.87, 0.87)]);
        }
        UiIcon::Branch => {
            circle(0.27, 0.18, 0.1);
            circle(0.27, 0.82, 0.1);
            circle(0.76, 0.25, 0.1);
            line(&[(0.27, 0.28), (0.27, 0.72)]);
            line(&[(0.76, 0.35), (0.7, 0.52), (0.27, 0.6)]);
        }
        UiIcon::Settings => {
            circle(0.5, 0.5, 0.28);
            circle(0.5, 0.5, 0.1);
            for n in 0..8 {
                let a = n as f32 * std::f32::consts::TAU / 8.0;
                line(&[
                    (0.5 + 0.28 * a.cos(), 0.5 + 0.28 * a.sin()),
                    (0.5 + 0.4 * a.cos(), 0.5 + 0.4 * a.sin()),
                ]);
            }
        }
        UiIcon::Play => {
            circle(0.5, 0.5, 0.38);
            line(&[(0.41, 0.3), (0.7, 0.5), (0.41, 0.7), (0.41, 0.3)]);
        }
        UiIcon::Debug => {
            circle(0.5, 0.3, 0.14);
            line(&[
                (0.29, 0.5),
                (0.71, 0.5),
                (0.66, 0.78),
                (0.5, 0.88),
                (0.34, 0.78),
                (0.29, 0.5),
            ]);
            for y in [0.48, 0.65] {
                line(&[(0.12, y), (0.3, y + 0.04)]);
                line(&[(0.7, y + 0.04), (0.88, y)]);
            }
        }
    }
}

fn file_icon(path: &Path) -> (UiIcon, egui::Color32) {
    use egui::Color32 as C;
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "html" | "htm" => (UiIcon::Html, C::from_rgb(242, 131, 91)),
        "css" => (UiIcon::Css, C::from_rgb(100, 174, 240)),
        "json" => (UiIcon::Braces, C::from_rgb(224, 192, 111)),
        "yaml" | "yml" => (UiIcon::FileMark("Y"), C::from_rgb(195, 144, 229)),
        "toml" => (UiIcon::FileMark("T"), C::from_rgb(221, 168, 112)),
        "sh" | "bash" => (UiIcon::Terminal, C::from_rgb(110, 197, 151)),
        "rs" => (UiIcon::FileMark("R"), C::from_rgb(223, 151, 106)),
        "js" | "mjs" | "cjs" | "jsx" => (UiIcon::FileMark("JS"), C::from_rgb(230, 198, 91)),
        "ts" | "mts" | "cts" | "tsx" => (UiIcon::FileMark("TS"), C::from_rgb(105, 171, 238)),
        "py" => (UiIcon::FileMark("Py"), C::from_rgb(111, 183, 207)),
        "go" => (UiIcon::FileMark("Go"), C::from_rgb(100, 200, 207)),
        "c" | "h" => (UiIcon::FileMark("C"), C::from_rgb(130, 164, 223)),
        "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" => {
            (UiIcon::FileMark("C++"), C::from_rgb(130, 164, 223))
        }
        "md" => (UiIcon::FileMark("M"), C::from_rgb(136, 184, 229)),
        _ => (UiIcon::File, palette::MUTED),
    }
}

fn icon_tool(ui: &mut egui::Ui, icon: UiIcon, label: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::click());
    if response.hovered() || response.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 6, palette::BADGE);
    }
    draw_icon(
        ui,
        egui::Rect::from_center_size(rect.center(), egui::vec2(19.0, 19.0)),
        icon,
        palette::MUTED,
    );
    response.on_hover_text(label)
}

fn icon_action(
    ui: &mut egui::Ui,
    icon: UiIcon,
    label: &str,
    color: egui::Color32,
) -> egui::Response {
    let font = egui::FontId::proportional(15.0);
    let text_size = ui.fonts(|fonts| {
        fonts
            .layout_no_wrap(label.to_owned(), font.clone(), color)
            .size()
    });
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(text_size.x + 34.0, 28.0), egui::Sense::click());
    if response.hovered() || response.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 5, palette::BADGE);
    }
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 13.0, rect.center().y),
        egui::vec2(17.0, 17.0),
    );
    draw_icon(ui, icon_rect, icon, color);
    ui.painter().text(
        egui::pos2(rect.left() + 25.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        color,
    );
    response
}

fn main() -> eframe::Result<()> {
    env_logger::init();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 760.0])
            .with_min_inner_size([640.0, 400.0])
            .with_title("Lorkhan Codet"),
        ..Default::default()
    };
    eframe::run_native(
        "Lorkhan Codet",
        options,
        Box::new(|cc| Ok(Box::new(CodetApp::new(cc)))),
    )
}

struct OpenFile {
    path: Option<PathBuf>,
    name: String,
    buffer: TextBuffer,
    undo: UndoStack,
    cursor: Position,
    desired_col: usize,
    selection_anchor: Option<Position>,
    scroll_to_line: Option<usize>,
    last_saved_text: String,
    last_disk_mtime: Option<std::time::SystemTime>,
    dirty_on_disk: bool, // changed externally
    language: String,
    syntax_spans: Vec<syntax::HighlightSpan>,
    folded: HashSet<usize>,
}

impl OpenFile {
    fn from_path(path: PathBuf) -> Result<Self> {
        let text = fs::read_to_string(&path).unwrap_or_default();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let language = detect_language(&path);
        let mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
        let mut f = Self {
            path: Some(path),
            name,
            buffer: TextBuffer::from_text(&text),
            undo: UndoStack::new(),
            cursor: Position::zero(),
            desired_col: 0,
            selection_anchor: None,
            scroll_to_line: None,
            last_saved_text: text,
            last_disk_mtime: mtime,
            dirty_on_disk: false,
            language,
            syntax_spans: Vec::new(),
            folded: HashSet::new(),
        };
        f.reparse_syntax();
        Ok(f)
    }

    fn untitled() -> Self {
        Self {
            path: None,
            name: "untitled".into(),
            buffer: TextBuffer::new(),
            undo: UndoStack::new(),
            cursor: Position::zero(),
            desired_col: 0,
            selection_anchor: None,
            scroll_to_line: None,
            last_saved_text: String::new(),
            last_disk_mtime: None,
            dirty_on_disk: false,
            language: "plain".into(),
            syntax_spans: Vec::new(),
            folded: HashSet::new(),
        }
    }

    fn is_dirty(&self) -> bool {
        self.buffer.text() != self.last_saved_text
    }

    fn title(&self) -> String {
        if self.is_dirty() {
            format!("● {}", self.name)
        } else {
            self.name.clone()
        }
    }

    fn apply_undo(&mut self) {
        if let Some(op) = self.undo.undo() {
            if !op.deleted.is_empty() {
                let end = op.start + op.deleted.chars().count();
                self.buffer.remove(op.start, end);
            }
            if !op.inserted.is_empty() {
                self.buffer.insert(op.start, &op.inserted);
            }
            self.cursor = self.buffer.clamp_pos(op.cursor_after);
            self.desired_col = self.cursor.col;
            self.selection_anchor = None;
            self.reparse_syntax();
        }
    }

    fn apply_redo(&mut self) {
        if let Some(op) = self.undo.redo() {
            if !op.deleted.is_empty() {
                let end = op.start + op.deleted.chars().count();
                self.buffer.remove(op.start, end);
            }
            if !op.inserted.is_empty() {
                self.buffer.insert(op.start, &op.inserted);
            }
            self.cursor = self.buffer.clamp_pos(op.cursor_after);
            self.desired_col = self.cursor.col;
            self.selection_anchor = None;
            self.reparse_syntax();
        }
    }

    fn reparse_syntax(&mut self) {
        let lang = syntax::Lang::from_name(&self.language);
        if lang == syntax::Lang::Plain {
            // try by extension-less name? keep plain
        }
        if let Ok(mut h) = syntax::SyntaxHighlighter::new(lang) {
            let text = self.buffer.text();
            h.parse(&text);
            self.syntax_spans = h.highlight_spans(&text);
        } else {
            self.syntax_spans.clear();
        }
    }
}

fn detect_language(path: &Path) -> String {
    let lang = syntax::Lang::from_path(&path.to_string_lossy());
    if lang == syntax::Lang::Plain
        && path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("md"))
    {
        "markdown".into()
    } else {
        lang.name().into()
    }
}

#[derive(PartialEq, Clone, Copy)]
enum PanelTab {
    Terminal,
    Output,
    Problems,
    Debug,
}

#[derive(PartialEq, Clone, Copy)]
enum SidebarMode {
    Explorer,
    Search,
    Git,
    Extensions,
}

struct CodetApp {
    config: Config,
    workspace_root: Option<PathBuf>,
    recent_workspaces: Vec<PathBuf>,
    sidebar_preview: bool,
    completion_anchor: Option<(usize, usize)>,
    completion_selected: usize,
    tree: Vec<FileEntry>,
    collapsed_dirs: HashSet<PathBuf>,
    open_files: Vec<OpenFile>,
    active_tab: usize,
    split_tab: Option<usize>,
    multi: Option<(usize, Vec<std::ops::Range<usize>>)>,
    editor_selection: Option<(usize, std::ops::Range<usize>)>,
    pending_cursor: Option<(usize, usize)>,
    lsp: lsp::LspManager,
    // search (in-file)
    show_search: bool,
    search_query: String,
    replace_query: String,
    search_case_sensitive: bool,
    search_status: String,
    // goto line
    show_goto_line: bool,
    goto_line_query: String,
    // quick open
    show_quick_open: bool,
    quick_open_query: String,
    quick_open_files: Vec<PathBuf>,
    quick_open_selected: usize,
    // command palette
    show_palette: bool,
    palette_query: String,
    palette_selected: usize,
    // lsp ui
    show_rename: bool,
    rename_text: String,
    show_hover_panel: bool,
    // ui
    status: String,
    bottom_panel: PanelTab,
    show_bottom_panel: bool,
    show_sidebar: bool,
    sidebar_mode: SidebarMode,
    terminal_output: String,
    terminal_input: String,
    output_text: String,
    git_output: String,
    // global search
    global_search_query: String,
    global_search_results: Vec<(PathBuf, usize, String)>,
    global_search_status: String,
    // run
    show_settings: bool,
    show_beta_notice: bool,
    // file watcher
    watcher: Option<RecommendedWatcher>,
    watch_rx: Option<Receiver<notify::Result<notify::Event>>>,
    last_autosave: Instant,
    last_watch_poll: Instant,
    // confirm close
    confirm_close_tab: Option<usize>,
    // session
    restore_done: bool,
}

impl CodetApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = Config::load();
        apply_theme(&cc.egui_ctx, &config);

        let mut app = Self::empty(config);
        app.show_beta_notice = true;

        // restore session
        let session = SessionData::load();
        app.recent_workspaces = session
            .recent_workspaces
            .iter()
            .map(PathBuf::from)
            .filter(|p| p.is_dir())
            .collect();
        if let Some(path) = session
            .workspace
            .as_ref()
            .map(PathBuf::from)
            .filter(|p| p.is_dir())
        {
            app.recent_workspaces.retain(|p| p != &path);
            app.recent_workspaces.insert(0, path);
        }
        if app.config.restore_session {
            if let Some(ws) = session.workspace.clone() {
                let p = PathBuf::from(&ws);
                if p.is_dir() {
                    app.open_workspace(p);
                }
            }
            for f in session.open_files {
                let p = PathBuf::from(&f);
                if p.is_file() {
                    let _ = app.open_file(p);
                }
            }
            if let Some(active) = session.active_file {
                let ap = PathBuf::from(active);
                if let Some(idx) = app
                    .open_files
                    .iter()
                    .position(|f| f.path.as_ref() == Some(&ap))
                {
                    app.active_tab = idx;
                }
            }
        }
        if app.open_files.is_empty() {
            app.open_files.push(OpenFile::untitled());
        }
        app.recover_unsaved();
        app.restore_done = true;
        app.refresh_git_status();
        app
    }

    fn empty(config: Config) -> Self {
        Self {
            config,
            workspace_root: None,
            recent_workspaces: Vec::new(),
            sidebar_preview: false,
            completion_anchor: None,
            completion_selected: 0,
            tree: Vec::new(),
            collapsed_dirs: HashSet::new(),
            open_files: Vec::new(),
            active_tab: 0,
            split_tab: None,
            multi: None,
            editor_selection: None,
            pending_cursor: None,
            lsp: lsp::LspManager::new(),
            show_search: false,
            search_query: String::new(),
            replace_query: String::new(),
            search_case_sensitive: false,
            search_status: String::new(),
            show_goto_line: false,
            goto_line_query: String::new(),
            show_quick_open: false,
            quick_open_query: String::new(),
            quick_open_files: Vec::new(),
            quick_open_selected: 0,
            show_palette: false,
            palette_query: String::new(),
            palette_selected: 0,
            show_rename: false,
            rename_text: String::new(),
            show_hover_panel: false,
            status: "Listo".into(),
            bottom_panel: PanelTab::Terminal,
            show_bottom_panel: false,
            show_sidebar: true,
            sidebar_mode: SidebarMode::Explorer,
            terminal_output: String::new(),
            terminal_input: String::new(),
            output_text: String::new(),
            git_output: String::new(),
            global_search_query: String::new(),
            global_search_results: Vec::new(),
            global_search_status: String::new(),
            show_settings: false,
            show_beta_notice: false,
            watcher: None,
            watch_rx: None,
            last_autosave: Instant::now(),
            last_watch_poll: Instant::now(),
            confirm_close_tab: None,
            restore_done: false,
        }
    }

    fn open_workspace(&mut self, path: PathBuf) {
        self.collapsed_dirs.clear();
        self.recent_workspaces.retain(|p| p != &path);
        self.recent_workspaces.insert(0, path.clone());
        self.recent_workspaces.truncate(10);
        self.workspace_root = Some(path.clone());
        self.tree = read_dir_tree(&path, 12);
        self.quick_open_files = list_files_recursive(&path);
        self.setup_watcher(&path);
        self.status = format!("Workspace: {}", path.display());
        self.refresh_git_status();
    }

    fn setup_watcher(&mut self, root: &Path) {
        let (tx, rx) = channel();
        let mut watcher = notify::recommended_watcher(move |res| {
            let _ = tx.send(res);
        })
        .ok();
        if let Some(w) = watcher.as_mut() {
            let _ = w.watch(root, RecursiveMode::Recursive);
        }
        self.watcher = watcher;
        self.watch_rx = Some(rx);
    }

    fn create_file(&mut self) {
        self.open_files.push(OpenFile::untitled());
        self.active_tab = self.open_files.len() - 1;
        self.pending_cursor = Some((self.active_tab, 0));
        self.multi = None;
        self.editor_selection = None;
    }

    fn focus_tab(&mut self, tab: usize) {
        if tab < self.open_files.len() {
            self.active_tab = tab;
            let file = &self.open_files[tab];
            self.pending_cursor = Some((tab, file.buffer.pos_to_char(file.cursor)));
            self.multi = None;
            self.editor_selection = None;
        }
    }

    fn open_file(&mut self, path: PathBuf) -> Result<()> {
        if let Some(idx) = self
            .open_files
            .iter()
            .position(|f| f.path.as_ref() == Some(&path))
        {
            self.focus_tab(idx);
            return Ok(());
        }
        let file = OpenFile::from_path(path.clone())?;
        let lang = file.language.clone();
        let text = file.buffer.text();
        self.open_files.push(file);
        self.focus_tab(self.open_files.len() - 1);
        self.status = format!("Abierto: {}", path.display());
        if let Some(root) = self.workspace_root.clone() {
            self.lsp.did_open(&lang, &root, &path, &text, &self.config);
        }
        Ok(())
    }

    fn active_file(&self) -> Option<&OpenFile> {
        self.open_files.get(self.active_tab)
    }

    fn active_file_mut(&mut self) -> Option<&mut OpenFile> {
        self.open_files.get_mut(self.active_tab)
    }

    fn save_active(&mut self) {
        let Some(tab) = self.active_tab_checked() else {
            return;
        };
        let (path_opt, text) = {
            let f = &self.open_files[tab];
            (f.path.clone(), f.buffer.text())
        };
        let path = match path_opt {
            Some(p) => p,
            None => {
                // save as
                if let Some(p) = rfd::FileDialog::new().save_file() {
                    self.open_files[tab].path = Some(p.clone());
                    self.open_files[tab].name = p
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    self.open_files[tab].language = detect_language(&p);
                    p
                } else {
                    return;
                }
            }
        };
        if let Err(e) = fs::write(&path, &text) {
            self.status = format!("Error al guardar: {e}");
            return;
        }
        let f = &mut self.open_files[tab];
        f.last_saved_text = text;
        f.last_disk_mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
        f.buffer.mark_clean();
        f.dirty_on_disk = false;
        let lang = f.language.clone();
        let p2 = path.clone();
        if let Some(root) = self.workspace_root.clone() {
            self.lsp.did_save(&lang, &p2);
            let _ = root;
        }
        self.status = format!("Guardado: {}", path.display());
    }

    fn save_active_as(&mut self) {
        let Some(tab) = self.active_tab_checked() else {
            return;
        };
        if let Some(p) = rfd::FileDialog::new().save_file() {
            let text = self.open_files[tab].buffer.text();
            if let Err(e) = fs::write(&p, &text) {
                self.status = format!("Error al guardar: {e}");
                return;
            }
            let f = &mut self.open_files[tab];
            f.path = Some(p.clone());
            f.name = p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            f.language = detect_language(&p);
            f.last_saved_text = text;
            f.last_disk_mtime = fs::metadata(&p).and_then(|m| m.modified()).ok();
            f.buffer.mark_clean();
            f.dirty_on_disk = false;
            self.status = format!("Guardado: {}", p.display());
        }
    }

    fn active_tab_checked(&self) -> Option<usize> {
        if self.open_files.is_empty() {
            None
        } else {
            Some(self.active_tab.min(self.open_files.len() - 1))
        }
    }

    fn close_tab(&mut self, idx: usize) {
        if idx >= self.open_files.len() {
            return;
        }
        if self.open_files[idx].is_dirty() {
            self.confirm_close_tab = Some(idx);
            return;
        }
        self.do_close_tab(idx);
    }

    fn do_close_tab(&mut self, idx: usize) {
        if idx >= self.open_files.len() {
            return;
        }
        self.open_files.remove(idx);
        self.split_tab = match self.split_tab {
            Some(i) if i == idx => None,
            Some(i) if i > idx => Some(i - 1),
            other => other,
        };
        self.multi = None;
        self.editor_selection = None;
        if self.open_files.is_empty() {
            self.open_files.push(OpenFile::untitled());
        }
        if self.active_tab >= self.open_files.len() {
            self.active_tab = self.open_files.len() - 1;
        } else if self.active_tab > idx {
            self.active_tab -= 1;
        }
    }

    fn notify_file_changed(&mut self, tab: usize) {
        let file = &self.open_files[tab];
        if let (Some(root), Some(path)) = (self.workspace_root.as_ref(), file.path.as_ref()) {
            self.lsp.did_change(
                &file.language,
                root,
                path,
                &file.buffer.text(),
                &self.config,
            );
        }
    }

    fn commit_text(&mut self, tab: usize, text: String, cursor: usize) {
        let file = &mut self.open_files[tab];
        let old = file.buffer.text();
        if old == text {
            return;
        }
        let before = file.cursor;
        let buffer = TextBuffer::from_text(&text);
        let after = buffer.char_to_pos(cursor.min(buffer.len_chars()));
        file.undo.push(EditOp {
            start: 0,
            deleted: old,
            inserted: text,
            cursor_before: before,
            cursor_after: after,
        });
        file.buffer = buffer;
        file.cursor = after;
        file.desired_col = after.col;
        file.folded.clear();
        file.reparse_syntax();
        self.notify_file_changed(tab);
    }

    fn format_active(&mut self) {
        let Some(tab) = self.active_tab_checked() else {
            return;
        };
        let (path, lang) = {
            let f = &self.open_files[tab];
            (f.path.clone(), f.language.clone())
        };
        let Some(path) = path else {
            self.status = "Guardar el archivo antes de formatear".into();
            return;
        };
        // save first so formatter reads disk
        self.save_active();
        let result = run_formatter(&lang, &path);
        match result {
            Ok(()) => {
                // reload
                if let Ok(text) = fs::read_to_string(&path) {
                    let f = &mut self.open_files[tab];
                    let cursor = f.cursor;
                    f.buffer = TextBuffer::from_text(&text);
                    f.last_saved_text = text;
                    f.cursor = f.buffer.clamp_pos(cursor);
                    f.undo.clear();
                    f.folded.clear();
                    f.reparse_syntax();
                    f.last_disk_mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
                    self.status = "Formateado".into();
                    self.notify_file_changed(tab);
                }
            }
            Err(e) => {
                self.status = format!("Formato no disponible: {e}");
            }
        }
    }

    fn refresh_git_status(&mut self) {
        let Some(root) = self.workspace_root.clone() else {
            self.git_output = "Sin workspace abierto.".into();
            return;
        };
        let status = std::process::Command::new("git")
            .args(["status", "--short", "--branch"])
            .current_dir(&root)
            .output();
        let diff = std::process::Command::new("git")
            .args(["diff", "--stat", "--patch", "--unified=3"])
            .current_dir(&root)
            .output();
        let mut s = String::new();
        match status {
            Ok(o) => {
                s.push_str("== status ==\n");
                s.push_str(&String::from_utf8_lossy(&o.stdout));
                let err = String::from_utf8_lossy(&o.stderr);
                if !err.trim().is_empty() {
                    s.push_str(&err);
                }
            }
            Err(e) => {
                s.push_str(&format!("git no disponible: {e}"));
                self.git_output = s;
                return;
            }
        }
        if let Ok(o) = diff {
            let d = String::from_utf8_lossy(&o.stdout);
            if d.trim().is_empty() {
                s.push_str("\n(sin diff sin stage)");
            } else {
                s.push_str("\n== diff ==\n");
                // limit size
                let max = 12000usize;
                if d.len() > max {
                    let mut end = max;
                    while !d.is_char_boundary(end) {
                        end -= 1;
                    }
                    s.push_str(&d[..end]);
                    s.push_str("\n... (diff truncado) ...\n");
                } else {
                    s.push_str(&d);
                }
            }
        }
        if s.trim().is_empty() {
            s = "(sin cambios)".into();
        }
        self.git_output = s;
    }

    fn run_terminal_command(&mut self) {
        let cmd = self.terminal_input.trim().to_string();
        if cmd.is_empty() {
            return;
        }
        let cwd = self
            .workspace_root
            .clone()
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
        self.terminal_output.push_str(&format!("$ {cmd}\n"));
        let out = if cfg!(target_os = "windows") {
            std::process::Command::new("cmd")
                .args(["/C", &cmd])
                .current_dir(&cwd)
                .output()
        } else {
            std::process::Command::new("sh")
                .args(["-lc", &cmd])
                .current_dir(&cwd)
                .output()
        };
        match out {
            Ok(o) => {
                let stdout = String::from_utf8_lossy(&o.stdout);
                let stderr = String::from_utf8_lossy(&o.stderr);
                self.terminal_output.push_str(&stdout);
                self.terminal_output.push_str(&stderr);
                self.output_text
                    .push_str(&format!("$ {cmd}\n{}{}", stdout, stderr));
                if !o.status.success() {
                    self.output_text
                        .push_str(&format!("[salida: {}]\n", o.status));
                }
            }
            Err(e) => {
                let msg = format!("error: {e}\n");
                self.terminal_output.push_str(&msg);
                self.output_text.push_str(&msg);
            }
        }
        self.terminal_input.clear();
        self.show_bottom_panel = true;
        self.bottom_panel = PanelTab::Terminal;
    }

    fn run_project_command(&mut self) {
        let cmd = self.config.run_command.trim().to_string();
        let cmd = if cmd.is_empty() {
            "cargo check".to_string()
        } else {
            cmd
        };
        let cwd = self
            .workspace_root
            .clone()
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
        self.output_text.push_str(&format!("$ {cmd}\n"));
        let out = if cfg!(target_os = "windows") {
            std::process::Command::new("cmd")
                .args(["/C", &cmd])
                .current_dir(&cwd)
                .output()
        } else {
            std::process::Command::new("sh")
                .args(["-lc", &cmd])
                .current_dir(&cwd)
                .output()
        };
        match out {
            Ok(o) => {
                let stdout = String::from_utf8_lossy(&o.stdout);
                let stderr = String::from_utf8_lossy(&o.stderr);
                self.output_text.push_str(&stdout);
                self.output_text.push_str(&stderr);
                if o.status.success() {
                    self.status = "Ejecución finalizada".into();
                } else {
                    self.status = format!("Ejecución terminó con {}", o.status);
                    self.output_text
                        .push_str(&format!("[salida: {}]\n", o.status));
                }
            }
            Err(e) => {
                let msg = format!("error al ejecutar: {e}\n");
                self.output_text.push_str(&msg);
                self.status = "Error al ejecutar comando".into();
            }
        }
        self.show_bottom_panel = true;
        self.bottom_panel = PanelTab::Output;
    }

    fn run_global_search(&mut self) {
        let q = self.global_search_query.trim().to_string();
        self.global_search_results.clear();
        if q.is_empty() {
            self.global_search_status = "Ingresá un término para buscar.".into();
            return;
        }
        let Some(root) = self.workspace_root.clone() else {
            self.global_search_status = "Abrí una carpeta para buscar en el workspace.".into();
            return;
        };
        let ql = q.to_lowercase();
        let mut count = 0usize;
        let mut files_scanned = 0usize;
        for path in list_files_recursive(&root) {
            files_scanned += 1;
            if files_scanned > 2000 {
                break;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            for (i, line) in text.lines().enumerate() {
                if line.to_lowercase().contains(&ql) {
                    self.global_search_results.push((
                        path.clone(),
                        i + 1,
                        line.trim().chars().take(180).collect(),
                    ));
                    count += 1;
                    if count >= 200 {
                        break;
                    }
                }
            }
            if count >= 200 {
                break;
            }
        }
        self.global_search_status = if count == 0 {
            "Sin resultados.".into()
        } else {
            format!("{} resultado(s)", count)
        };
    }

    fn poll_watcher(&mut self) {
        let mut changed = false;
        if let Some(rx) = &self.watch_rx {
            while let Ok(_ev) = rx.try_recv() {
                changed = true;
            }
        }
        if changed {
            if let Some(root) = self.workspace_root.clone() {
                self.tree = read_dir_tree(&root, 12);
                self.quick_open_files = list_files_recursive(&root);
            }
            // check open files for external changes
            for f in &mut self.open_files {
                if let Some(path) = &f.path
                    && let Ok(meta) = fs::metadata(path)
                    && let Ok(mtime) = meta.modified()
                    && let Some(last) = f.last_disk_mtime
                {
                    if mtime != last && !f.is_dirty() {
                        // reload silently
                        if let Ok(text) = fs::read_to_string(path) {
                            let cursor = f.cursor;
                            f.buffer = TextBuffer::from_text(&text);
                            f.last_saved_text = text.clone();
                            f.cursor = f.buffer.clamp_pos(cursor);
                            f.last_disk_mtime = Some(mtime);
                            f.dirty_on_disk = false;
                            f.folded.clear();
                            f.reparse_syntax();
                        }
                    } else if mtime != last && f.is_dirty() {
                        f.dirty_on_disk = true;
                    }
                }
            }
            self.refresh_git_status();
        }
    }

    fn autosave(&mut self) {
        if self.last_autosave.elapsed() < Duration::from_secs(self.config.autosave_seconds.max(1)) {
            return;
        }
        self.last_autosave = Instant::now();

        // Recovery snapshot for dirty buffers (crash safety).
        self.save_recovery_snapshot();

        if !self.config.autosave {
            return;
        }
        for f in &mut self.open_files {
            if f.is_dirty()
                && let Some(path) = &f.path
            {
                let text = f.buffer.text();
                if fs::write(path, &text).is_ok() {
                    f.last_saved_text = text;
                    f.last_disk_mtime = fs::metadata(path).and_then(|m| m.modified()).ok();
                    f.buffer.mark_clean();
                }
            }
        }
    }

    fn save_session(&self) {
        let session = SessionData {
            recent_workspaces: self
                .recent_workspaces
                .iter()
                .map(|p| p.display().to_string())
                .collect(),
            workspace: self
                .workspace_root
                .as_ref()
                .map(|p| p.display().to_string()),
            open_files: self
                .open_files
                .iter()
                .filter_map(|f| f.path.as_ref().map(|p| p.display().to_string()))
                .collect(),
            active_file: self
                .active_file()
                .and_then(|f| f.path.as_ref().map(|p| p.display().to_string())),
        };
        let _ = session.save();
        let _ = self.config.save();
        self.save_recovery_snapshot();
    }

    fn save_recovery_snapshot(&self) {
        let entries: Vec<recovery::RecoveryEntry> = self
            .open_files
            .iter()
            .filter(|f| f.is_dirty())
            .map(|f| recovery::RecoveryEntry {
                original_path: f.path.as_ref().map(|p| p.display().to_string()),
                name: f.name.clone(),
                text: f.buffer.text(),
            })
            .collect();
        if entries.is_empty() {
            let _ = recovery::clear_recovery();
        } else {
            let _ = recovery::save_recovery(&entries);
        }
    }

    fn recover_unsaved(&mut self) {
        let entries = recovery::load_recovery();
        if entries.is_empty() {
            return;
        }
        for e in entries {
            if let Some(path_str) = e.original_path {
                let path = PathBuf::from(&path_str);
                if let Some(existing) = self
                    .open_files
                    .iter_mut()
                    .find(|f| f.path.as_ref() == Some(&path))
                {
                    existing.buffer = TextBuffer::from_text(&e.text);
                    existing.last_saved_text = fs::read_to_string(&path).unwrap_or_default();
                    existing.dirty_on_disk = false;
                    self.status = "Recuperados cambios no guardados".into();
                } else {
                    let mut f = OpenFile::untitled();
                    f.name = e.name;
                    f.path = Some(path.clone());
                    f.buffer = TextBuffer::from_text(&e.text);
                    f.last_saved_text = fs::read_to_string(&path).unwrap_or_default();
                    f.language = detect_language(&path);
                    self.open_files.push(f);
                    self.status = "Recuperados cambios no guardados".into();
                }
            } else {
                let mut f = OpenFile::untitled();
                f.name = e.name;
                f.buffer = TextBuffer::from_text(&e.text);
                f.last_saved_text = String::new();
                self.open_files.push(f);
                self.status = "Recuperados cambios no guardados".into();
            }
        }
        let _ = recovery::clear_recovery();
    }

    fn handle_hotkeys(&mut self, ctx: &egui::Context) {
        let mut save = false;
        let mut save_as = false;
        let mut open_file = false;
        let mut open_folder = false;
        let mut find = false;
        let mut goto = false;
        let mut quick_open = false;
        let mut palette = false;
        let mut close_tab = false;
        let mut format = false;
        let mut new_file = false;
        let mut lsp_complete = false;
        let mut lsp_hover = false;
        let mut lsp_def = false;
        let mut lsp_refs = false;
        let mut lsp_rename = false;
        let mut lsp_action = false;
        ctx.input(|i| {
            let ctrl = i.modifiers.command || i.modifiers.ctrl;
            if ctrl && i.key_pressed(egui::Key::S) && i.modifiers.shift {
                save_as = true;
            } else if ctrl && i.key_pressed(egui::Key::S) {
                save = true;
            }
            if ctrl && i.key_pressed(egui::Key::O) && i.modifiers.shift {
                open_folder = true;
            } else if ctrl && i.key_pressed(egui::Key::O) {
                open_file = true;
            }
            if ctrl && i.key_pressed(egui::Key::F) {
                find = true;
            }
            if ctrl && i.key_pressed(egui::Key::G) {
                goto = true;
            }
            if ctrl && i.key_pressed(egui::Key::P) && i.modifiers.shift {
                palette = true;
            } else if ctrl && i.key_pressed(egui::Key::P) {
                quick_open = true;
            }
            if ctrl && i.key_pressed(egui::Key::W) {
                close_tab = true;
            }
            if i.modifiers.shift && i.modifiers.alt && i.key_pressed(egui::Key::F) {
                format = true;
            }
            if ctrl && i.key_pressed(egui::Key::N) {
                new_file = true;
            }
            if ctrl && i.key_pressed(egui::Key::Space) {
                lsp_complete = true;
            }
            if ctrl && i.key_pressed(egui::Key::K) {
                lsp_hover = true;
            }
            if i.key_pressed(egui::Key::F12) && i.modifiers.shift {
                lsp_refs = true;
            } else if i.key_pressed(egui::Key::F12) {
                lsp_def = true;
            }
            if i.key_pressed(egui::Key::F2) {
                lsp_rename = true;
            }
            if ctrl && i.key_pressed(egui::Key::Period) {
                lsp_action = true;
            }
        });
        let split = editor_features::consume_binding(ctx, &self.config.keybindings.split);
        if save {
            self.save_active();
        }
        if save_as {
            self.save_active_as();
        }
        if open_file && let Some(p) = rfd::FileDialog::new().pick_file() {
            let _ = self.open_file(p);
        }
        if open_folder && let Some(p) = rfd::FileDialog::new().pick_folder() {
            self.open_workspace(p);
        }
        if find {
            self.show_search = !self.show_search;
        }
        if goto {
            self.show_goto_line = !self.show_goto_line;
        }
        if quick_open {
            if let Some(root) = &self.workspace_root {
                self.quick_open_files = list_files_recursive(root);
            }
            self.show_quick_open = true;
            self.quick_open_query.clear();
            self.quick_open_selected = 0;
        }
        if palette {
            self.show_palette = true;
            self.palette_query.clear();
            self.palette_selected = 0;
        }
        if close_tab && let Some(tab) = self.active_tab_checked() {
            self.close_tab(tab);
        }
        if format {
            self.format_active();
        }
        if split && let Some(tab) = self.active_tab_checked() {
            self.split_tab = if self.split_tab.is_some() {
                None
            } else {
                Some(tab)
            };
        }
        if new_file {
            self.create_file();
        }
        if lsp_complete {
            self.request_completion_at_cursor();
        }
        if lsp_hover {
            self.request_hover_at_cursor();
        }
        if lsp_def {
            self.request_definition_at_cursor();
        }
        if lsp_refs {
            self.request_references_at_cursor();
        }
        if lsp_rename {
            self.show_rename = true;
        }
        if lsp_action {
            self.request_code_action_at_cursor();
        }
    }

    fn goto_line(&mut self) {
        let q = self.goto_line_query.trim().to_string();
        if let Ok(n) = q.parse::<usize>() {
            if n == 0 {
                return;
            }
            let Some(tab) = self.active_tab_checked() else {
                return;
            };
            let f = &mut self.open_files[tab];
            let line = (n - 1).min(f.buffer.line_count().saturating_sub(1));
            f.cursor = Position::new(line, 0);
            f.desired_col = 0;
            f.scroll_to_line = Some(line);
            self.status = format!("Ir a línea {n}");
            self.show_goto_line = false;
        }
    }

    fn lsp_ctx(&self) -> Option<(String, PathBuf, PathBuf, u32, u32)> {
        let root = self.workspace_root.clone()?;
        let f = self.active_file()?;
        let path = f.path.clone()?;
        Some((
            f.language.clone(),
            root,
            path,
            f.cursor.line as u32,
            f.cursor.col as u32,
        ))
    }

    fn request_completion_at_cursor(&mut self) {
        if let Some((lang, root, path, line, col)) = self.lsp_ctx() {
            if let Err(error) = self.lsp.ensure_server(&lang, &root, &self.config) {
                self.status = format!("No se pudo iniciar el servidor de lenguaje: {error}");
                return;
            }
            self.lsp.last_completions.clear();
            self.completion_selected = 0;
            self.completion_anchor = self
                .active_file()
                .map(|f| (self.active_tab, f.buffer.pos_to_char(f.cursor)));
            self.lsp.request_completion(&lang, &path, line, col);
            self.status = "LSP: completado solicitado".into();
        } else {
            self.status = "LSP: abre una carpeta y un archivo".into();
        }
    }

    fn request_hover_at_cursor(&mut self) {
        if let Some((lang, root, path, line, col)) = self.lsp_ctx() {
            let _ = self.lsp.ensure_server(&lang, &root, &self.config);
            self.lsp.request_hover(&lang, &path, line, col);
            self.show_hover_panel = true;
            self.show_bottom_panel = true;
            self.bottom_panel = PanelTab::Problems;
            self.status = "LSP: hover solicitado".into();
        }
    }

    fn request_definition_at_cursor(&mut self) {
        if let Some((lang, root, path, line, col)) = self.lsp_ctx() {
            let _ = self.lsp.ensure_server(&lang, &root, &self.config);
            self.lsp.request_definition(&lang, &path, line, col);
            self.status = "LSP: definición solicitada".into();
        }
    }

    fn request_references_at_cursor(&mut self) {
        if let Some((lang, root, path, line, col)) = self.lsp_ctx() {
            let _ = self.lsp.ensure_server(&lang, &root, &self.config);
            self.lsp.request_references(&lang, &path, line, col);
            self.show_bottom_panel = true;
            self.bottom_panel = PanelTab::Problems;
            self.status = "LSP: referencias solicitadas".into();
        }
    }

    fn request_format_at_cursor(&mut self) {
        if let Some((lang, root, path, _line, _col)) = self.lsp_ctx() {
            let _ = self.lsp.ensure_server(&lang, &root, &self.config);
            self.lsp.request_formatting(&lang, &path);
            self.status = "LSP: formateo solicitado".into();
        }
    }

    fn request_code_action_at_cursor(&mut self) {
        if let Some((lang, root, path, line, col)) = self.lsp_ctx() {
            let _ = self.lsp.ensure_server(&lang, &root, &self.config);
            self.lsp.request_code_action(&lang, &path, line, col);
            self.show_bottom_panel = true;
            self.bottom_panel = PanelTab::Problems;
            self.status = "LSP: code action solicitada".into();
        }
    }

    fn request_rename_at_cursor(&mut self) {
        let new_name = self.rename_text.trim().to_string();
        if new_name.is_empty() {
            return;
        }
        if let Some((lang, root, path, line, col)) = self.lsp_ctx() {
            let _ = self.lsp.ensure_server(&lang, &root, &self.config);
            self.lsp.request_rename(&lang, &path, line, col, &new_name);
            self.status = format!("LSP: rename -> {new_name}");
            self.show_rename = false;
        }
    }

    fn apply_lsp_navigation(&mut self) {
        if let Some(loc) = self.lsp.last_locations.first().cloned() {
            let _ = self.open_file(loc.path.clone());
            if let Some(f) = self.active_file_mut() {
                f.cursor = Position::new(loc.line as usize, loc.col as usize);
                f.scroll_to_line = Some(loc.line as usize);
                self.status = format!("Ir a {}:{}", loc.path.display(), loc.line + 1);
            }
            self.lsp.last_locations.clear();
        }
    }

    fn apply_lsp_edits(&mut self) {
        if self.lsp.last_format_edits.is_empty() {
            return;
        }
        let edits = std::mem::take(&mut self.lsp.last_format_edits);
        let Some(tab) = self.active_tab_checked() else {
            return;
        };
        let f = &mut self.open_files[tab];
        let before_cursor = f.cursor;
        let mut text = f.buffer.text();
        // Convert to line/col char-based edits; apply from end to start.
        let mut edits = edits;
        edits.sort_by_key(|a| std::cmp::Reverse((a.0, a.1)));
        for (sl, sc, el, ec, new_text) in edits {
            let start = lsp_pos_to_char(&text, sl as usize, sc as usize);
            let end = lsp_pos_to_char(&text, el as usize, ec as usize);
            if start <= end && end <= text.chars().count() {
                // rebuild string by char indices (simple but fine for format)
                let chars: Vec<char> = text.chars().collect();
                let mut out = String::new();
                out.extend(chars[..start].iter());
                out.push_str(&new_text);
                out.extend(chars[end..].iter());
                text = out;
            }
        }
        let old = f.buffer.text();
        if old != text {
            let op = core_editor::EditOp {
                start: 0,
                deleted: old,
                inserted: text.clone(),
                cursor_before: before_cursor,
                cursor_after: before_cursor,
            };
            f.buffer = TextBuffer::from_text(&text);
            f.undo.push(op);
            f.cursor = f.buffer.clamp_pos(before_cursor);
            f.reparse_syntax();
            self.status = "Formato LSP aplicado".into();
        }
    }
}

// Treat the saved scale as the desired physical pixels per UI point. On a
// display reporting 2x DPI, a zoom of 0.5 gives a 100% physical UI scale.
fn sync_ui_scale(ctx: &egui::Context, requested_scale: f32) {
    let Some(native_scale) = ctx.native_pixels_per_point() else {
        return;
    };
    if !native_scale.is_finite() || native_scale <= 0.0 {
        return;
    }
    let physical_scale = if (0.75..=2.0).contains(&requested_scale) {
        requested_scale
    } else {
        1.0
    };
    let zoom = physical_scale / native_scale;
    if (ctx.zoom_factor() - zoom).abs() > 0.0001 {
        log::info!(
            "UI scale: native {native_scale:.2}, zoom {zoom:.2}, physical {physical_scale:.2}"
        );
        ctx.set_zoom_factor(zoom);
    }
}

fn apply_theme(ctx: &egui::Context, config: &Config) {
    ctx.options_mut(|options| options.zoom_with_keyboard = false);
    sync_ui_scale(ctx, config.ui_scale);
    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        egui::FontId::new(config.font_size, egui::FontFamily::Monospace),
    );
    for (kind, size) in [
        (egui::TextStyle::Body, 16.0),
        (egui::TextStyle::Button, 15.0),
        (egui::TextStyle::Small, 14.0),
    ] {
        style
            .text_styles
            .insert(kind, egui::FontId::proportional(size));
    }
    style.spacing.item_spacing = egui::vec2(8.0, 5.0);
    style.spacing.button_padding = egui::vec2(9.0, 5.0);
    style.spacing.indent = 16.0;
    style.spacing.interact_size = egui::vec2(24.0, 26.0);
    ctx.set_style(style);
    let bg = palette::EDITOR;
    let surface = palette::SURFACE;
    let surface_2 = palette::BADGE;
    let border = palette::BORDER;
    let text = palette::TEXT;
    let muted = palette::MUTED;
    let accent = palette::ACCENT;

    let mut v = egui::Visuals::dark();
    v.override_text_color = Some(text);
    v.panel_fill = palette::HEADER;
    v.window_fill = surface;
    v.extreme_bg_color = bg;
    v.faint_bg_color = surface_2;
    v.code_bg_color = bg;
    v.hyperlink_color = accent;
    v.selection.bg_fill = palette::BADGE;
    v.selection.stroke = egui::Stroke::new(1.0_f32, accent);

    v.widgets.noninteractive.bg_fill = surface;
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, text);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, border);
    v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(4);

    v.widgets.inactive.bg_fill = surface_2;
    v.widgets.inactive.weak_bg_fill = surface_2;
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, muted);
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, border);
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(4);

    v.widgets.hovered.bg_fill = egui::Color32::from_rgb(40, 48, 62);
    v.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(40, 48, 62);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, text);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(66, 79, 98));
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(4);

    v.widgets.active.bg_fill = egui::Color32::from_rgb(45, 58, 76);
    v.widgets.active.weak_bg_fill = egui::Color32::from_rgb(45, 58, 76);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, text);
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, accent);
    v.widgets.active.corner_radius = egui::CornerRadius::same(4);

    v.widgets.open.bg_fill = surface_2;
    v.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, text);
    v.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, border);

    ctx.set_visuals(v);
}

fn run_formatter(lang: &str, path: &Path) -> Result<(), String> {
    let (cmd, args): (&str, Vec<String>) = match lang {
        "rust" => ("rustfmt", vec![path.display().to_string()]),
        "python" => ("ruff", vec!["format".into(), path.display().to_string()]),
        "go" => ("gofmt", vec!["-w".into(), path.display().to_string()]),
        "c" | "cpp" => (
            "clang-format",
            vec!["-i".into(), path.display().to_string()],
        ),
        "javascript" | "typescript" | "tsx" | "json" | "html" | "css" | "yaml" => (
            "prettier",
            vec!["--write".into(), path.display().to_string()],
        ),
        _ => return Err("no hay formateador configurado para este lenguaje".into()),
    };
    let out = std::process::Command::new(cmd)
        .args(&args)
        .output()
        .map_err(|e| format!("{cmd}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(err.trim().to_string())
    }
}

impl CodetApp {
    fn render(&mut self, ctx: &egui::Context) {
        // The native scale is only available after the viewport starts.
        // Recalculate when the window moves between monitors as well.
        sync_ui_scale(ctx, self.config.ui_scale);
        self.handle_hotkeys(ctx);

        if self.last_watch_poll.elapsed() > Duration::from_millis(500) {
            self.poll_watcher();
            self.lsp.poll();
            self.apply_lsp_navigation();
            self.apply_lsp_edits();
            self.last_watch_poll = Instant::now();
        }
        self.autosave();

        // Keep the workbench inset from the window edges.
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(palette::HEADER).inner_margin(egui::Margin::same(0)))
            .show(ctx, |root_ui| {
        // Application header and workspace actions.
        egui::TopBottomPanel::top("menu")
            .frame(
                egui::Frame::new()
                    .fill(palette::HEADER)
                    .inner_margin(egui::Margin::symmetric(16, 8))
                    .stroke(egui::Stroke::new(1.0_f32, palette::BORDER)),
            )
            .show_inside(root_ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (rect, response) =
                        ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 7, egui::Color32::from_rgb(44, 72, 104));
                    draw_icon(ui, rect.shrink(6.0), UiIcon::Code, egui::Color32::from_rgb(157, 204, 255));
                    response.on_hover_text("Lorkhan Codet");
                    ui.label(egui::RichText::new("Lorkhan Codet").strong().size(UI_EMPHASIS).color(palette::TEXT));
                    ui.add_space(12.0);
                    // Menus
                    ui.menu_button(
                        egui::RichText::new("Archivo")
                            .size(UI_LABEL)
                            .color(egui::Color32::from_rgb(188, 196, 206)),
                        |ui| {
                            if ui.button("Nuevo (Ctrl+N)").clicked() {
                                self.create_file();
                                ui.close_menu();
                            }
                            if ui.button("Abrir archivo... (Ctrl+O)").clicked() {
                                if let Some(p) = rfd::FileDialog::new().pick_file() {
                                    let _ = self.open_file(p);
                                }
                                ui.close_menu();
                            }
                            if ui.button("Abrir carpeta... (Ctrl+Shift+O)").clicked() {
                                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                                    self.open_workspace(p);
                                }
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Guardar (Ctrl+S)").clicked() {
                                self.save_active();
                                ui.close_menu();
                            }
                            if ui.button("Guardar como... (Ctrl+Shift+S)").clicked() {
                                self.save_active_as();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Cerrar pestaña (Ctrl+W)").clicked() {
                                if let Some(t) = self.active_tab_checked() {
                                    self.close_tab(t);
                                }
                                ui.close_menu();
                            }
                        },
                    );
                    ui.menu_button(
                        egui::RichText::new("Editar")
                            .size(UI_LABEL)
                            .color(egui::Color32::from_rgb(188, 196, 206)),
                        |ui| {
                            if ui.button("Deshacer (Ctrl+Z)").clicked() {
                                if let Some(f) = self.active_file_mut() {
                                    f.apply_undo();
                                }
                                ui.close_menu();
                            }
                            if ui.button("Rehacer (Ctrl+Y)").clicked() {
                                if let Some(f) = self.active_file_mut() {
                                    f.apply_redo();
                                }
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Buscar/Reemplazar (Ctrl+F)").clicked() {
                                self.show_search = !self.show_search;
                                ui.close_menu();
                            }
                            if ui.button("Ir a línea (Ctrl+G)").clicked() {
                                self.show_goto_line = !self.show_goto_line;
                                ui.close_menu();
                            }
                            if ui.button("Formatear documento (Shift+Alt+F)").clicked() {
                                self.format_active();
                                ui.close_menu();
                            }
                        },
                    );
                    ui.menu_button(
                        egui::RichText::new("Ver")
                            .size(UI_LABEL)
                            .color(egui::Color32::from_rgb(188, 196, 206)),
                        |ui| {
                            if ui.button("Apertura rápida (Ctrl+P)").clicked() {
                                if let Some(root) = &self.workspace_root {
                                    self.quick_open_files = list_files_recursive(root);
                                }
                                self.show_quick_open = true;
                                self.quick_open_query.clear();
                                ui.close_menu();
                            }
                            if ui.button("Paleta de comandos (Ctrl+Shift+P)").clicked() {
                                self.show_palette = true;
                                self.palette_query.clear();
                                ui.close_menu();
                            }
                            if ui.button("Explorador").clicked() {
                                self.sidebar_mode = SidebarMode::Explorer;
                                self.show_sidebar = true;
                                ui.close_menu();
                            }
                            if ui.button("Búsqueda global").clicked() {
                                self.sidebar_mode = SidebarMode::Search;
                                self.show_sidebar = true;
                                ui.close_menu();
                            }
                            if ui.button("Control de versiones").clicked() {
                                self.sidebar_mode = SidebarMode::Git;
                                self.show_sidebar = true;
                                self.refresh_git_status();
                                ui.close_menu();
                            }
                            if ui.button("Lenguajes").clicked() {
                                self.sidebar_mode = SidebarMode::Extensions;
                                self.show_sidebar = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Alternar editor dividido (Ctrl+\\)").clicked() {
                                self.split_tab = if self.split_tab.is_some() { None } else { self.active_tab_checked() };
                                ui.close_menu();
                            }
                            if ui.checkbox(&mut self.config.minimap, "Minimapa").changed() {
                                ui.close_menu();
                            }
                            if ui.button("Terminal / Panel inferior").clicked() {
                                self.show_bottom_panel = !self.show_bottom_panel;
                                ui.close_menu();
                            }
                            if ui.button("Barra lateral").clicked() {
                                self.show_sidebar = !self.show_sidebar;
                                ui.close_menu();
                            }
                        },
                    );
                    ui.menu_button(
                        egui::RichText::new("LSP")
                            .size(UI_LABEL)
                            .color(egui::Color32::from_rgb(188, 196, 206)),
                        |ui| {
                            if ui.button("Autocompletar (Ctrl+Space)").clicked() {
                                self.request_completion_at_cursor();
                                ui.close_menu();
                            }
                            if ui.button("Hover/Documentación (Ctrl+K)").clicked() {
                                self.request_hover_at_cursor();
                                ui.close_menu();
                            }
                            if ui.button("Ir a definición (F12)").clicked() {
                                self.request_definition_at_cursor();
                                ui.close_menu();
                            }
                            if ui.button("Referencias (Shift+F12)").clicked() {
                                self.request_references_at_cursor();
                                ui.close_menu();
                            }
                            if ui.button("Renombrar símbolo (F2)").clicked() {
                                self.show_rename = true;
                                ui.close_menu();
                            }
                            if ui.button("Formatear (LSP)").clicked() {
                                self.request_format_at_cursor();
                                ui.close_menu();
                            }
                            if ui.button("Code Action").clicked() {
                                self.request_code_action_at_cursor();
                                ui.close_menu();
                            }
                        },
                    );


                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let search_clicked = if ctx.screen_rect().width() < 1100.0 {
                            icon_tool(ui, UiIcon::Search, "Buscar archivos · Ctrl+P").clicked()
                        } else {
                            ui.add(egui::Button::new("Buscar archivos…   Ctrl+P")
                                .min_size(egui::vec2(220.0, 30.0))).clicked()
                        };
                        if search_clicked {
                            self.quick_open_query.clear();
                            self.quick_open_files = self.workspace_root.as_ref().map(|p| list_files_recursive(p)).unwrap_or_default();
                            self.show_quick_open = true;
                        }
                        if icon_tool(ui, UiIcon::Settings, "Configuración")
                            .clicked()
                        {
                            self.show_settings = !self.show_settings;
                        }
                        if icon_tool(ui, UiIcon::Branch, "Git").clicked() {
                            self.refresh_git_status();
                            self.sidebar_mode = SidebarMode::Git;
                            self.show_sidebar = true;
                        }
                        let (dot_rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 18.0), egui::Sense::hover());
                        ui.painter().circle_filled(dot_rect.center(), 3.5, palette::SUCCESS);
                        ui.label(egui::RichText::new("Listo").size(UI_LABEL).color(palette::SUCCESS));
                    });
                });
            });
        egui::TopBottomPanel::top("workspace_bar")
            .frame(
                egui::Frame::new()
                    .fill(palette::HEADER)
                    .inner_margin(egui::Margin::symmetric(16, 6))
                    .stroke(egui::Stroke::new(1.0_f32, palette::BORDER)),
            )
            .show_inside(root_ui, |ui| {
                ui.horizontal(|ui| {
                    let project = self
                        .workspace_root
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "Sin proyecto".into());
                    if icon_action(ui, UiIcon::Folder, &project, palette::TEXT).clicked()
                        && let Some(p) = rfd::FileDialog::new().pick_folder() {
                            self.open_workspace(p);
                        }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_action(ui, UiIcon::Debug, "Depurar", palette::MUTED).clicked() {
                            self.show_bottom_panel = true;
                            self.bottom_panel = PanelTab::Debug;
                            self.status = "Panel de depuración (configuración manual)".into();
                        }
                        if icon_action(ui, UiIcon::Play, "Ejecutar", palette::SUCCESS).clicked() {
                            self.run_project_command();
                        }
                    });
                });
            });

        // status bar
        egui::TopBottomPanel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(palette::HEADER)
                    .inner_margin(egui::Margin::symmetric(14, 4))
                    .stroke(egui::Stroke::new(1.0_f32, palette::BORDER)),
            )
            .show_inside(root_ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.label(
                        egui::RichText::new(&self.status)
                            .size(UI_LABEL)
                            .color(egui::Color32::from_rgb(150, 160, 174)),
                    );
                    ui.separator();
                    if let Some(f) = self.active_file() {
                        ui.label(
                            egui::RichText::new(format!(
                                "Ln {}, Col {}",
                                f.cursor.line + 1,
                                f.cursor.col + 1
                            ))
                            .size(UI_LABEL)
                            .color(egui::Color32::from_rgb(150, 160, 174)),
                        );
                        ui.separator();
                        ui.label(
                            egui::RichText::new("UTF-8")
                                .size(UI_LABEL)
                                .color(egui::Color32::from_rgb(140, 150, 163)),
                        );
                        ui.separator();
                        ui.label(
                            egui::RichText::new(&f.language)
                                .size(UI_LABEL)
                                .color(egui::Color32::from_rgb(140, 150, 163)),
                        );
                        ui.separator();
                        let (st, col) = if f.is_dirty() {
                            ("Modificado", egui::Color32::from_rgb(226, 185, 95))
                        } else {
                            ("Guardado", egui::Color32::from_rgb(130, 175, 135))
                        };
                        ui.label(egui::RichText::new(st).size(UI_LABEL).color(col));
                        if f.dirty_on_disk {
                            ui.separator();
                            ui.label(
                                egui::RichText::new("Cambió en disco")
                                    .size(UI_LABEL)
                                    .color(egui::Color32::from_rgb(226, 185, 95)),
                            );
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let name = if let Some(ws) = &self.workspace_root {
                            ws.file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string()
                        } else {
                            "sin workspace".to_string()
                        };
                        ui.label(
                            egui::RichText::new(format!("Lorkhan Codet  ·  {}", name))
                                .size(UI_LABEL)
                                .color(egui::Color32::from_rgb(130, 140, 154)),
                        );
                    });
                });
            });

        // bottom panel
        if self.show_bottom_panel {
            egui::TopBottomPanel::bottom("bottom_panel")
                .resizable(true)
                .default_height((ctx.screen_rect().height() * 0.22).clamp(100.0, 200.0))
                .height_range(90.0..=(ctx.screen_rect().height() * 0.34).max(100.0))
                .frame(egui::Frame::new().fill(palette::SURFACE)
                    .corner_radius(8)
                    .outer_margin(egui::Margin { left: 0, right: 0, top: 10, bottom: 0 })
                    .inner_margin(egui::Margin::symmetric(14, 8))
                    .stroke(egui::Stroke::new(1.0_f32, palette::BORDER)))
                .show_inside(root_ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let diag_count: usize = self.lsp.all_diagnostics().len();
                    for (tab, label) in [(PanelTab::Terminal, "Terminal".to_string()), (PanelTab::Output, "Salida".to_string()), (PanelTab::Problems, if diag_count > 0 { format!("Problemas ({})", diag_count) } else { "Problemas".to_string() }), (PanelTab::Debug, "Depuración".to_string())] {
                        let active = self.bottom_panel == tab;
                        let col = if active { egui::Color32::from_rgb(232,236,242) } else { egui::Color32::from_rgb(138,146,158) };
                        let resp = ui.add(egui::Button::new(egui::RichText::new(label).size(UI_LABEL).color(col)).frame(false));
                        if active {
                            let r = resp.rect;
                            ui.painter().line_segment([r.left_bottom(), r.right_bottom()], egui::Stroke::new(2.0_f32, palette::ACCENT));
                        }
                        if resp.clicked() { self.bottom_panel = tab; }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(egui::RichText::new("×").size(UI_EMPHASIS).color(egui::Color32::from_rgb(150,158,170))).frame(false)).clicked() {
                            self.show_bottom_panel = false;
                        }

                    });
                });
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
                match self.bottom_panel {
                    PanelTab::Terminal => {
                        let avail = ui.available_height();
                        egui::ScrollArea::vertical().id_salt("term_scroll").max_height((avail - 50.0).clamp(20.0, 120.0)).stick_to_bottom(true).show(ui, |ui| {
                            ui.add(egui::TextEdit::multiline(&mut self.terminal_output)
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY)
                                .desired_rows(1)
                                .frame(false)
                                .lock_focus(false));
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("$").monospace().color(egui::Color32::from_rgb(122, 180, 255)));
                            let resp = ui.add(egui::TextEdit::singleline(&mut self.terminal_input).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).hint_text("Ejecutar comando..."));
                            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                self.run_terminal_command();
                            }
                        });
                    }
                    PanelTab::Output => {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Salida de compilación / ejecución").size(UI_LABEL).color(egui::Color32::from_rgb(146,153,166)));
                            if ui.small_button("Limpiar").clicked() { self.output_text.clear(); }
                        });
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical().id_salt("out_scroll").show(ui, |ui| {
                            ui.add(egui::TextEdit::multiline(&mut self.output_text)
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY)
                                .desired_rows(8)
                                .frame(false));
                        });
                    }
                    PanelTab::Problems => {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Diagnósticos (LSP)").size(UI_LABEL).color(egui::Color32::from_rgb(200,206,214)));
                            if ui.small_button("Actualizar").clicked() { self.lsp.poll(); }
                        });
                        ui.add_space(4.0);
                        let mut items = self.lsp.all_diagnostics();
                        items.sort_by(|a,b| a.0.cmp(&b.0).then(a.1.line.cmp(&b.1.line)));
                        if items.is_empty() {
                            ui.label(egui::RichText::new("Sin diagnósticos. Los diagnósticos aparecen cuando un servidor LSP está activo.").size(UI_LABEL).color(egui::Color32::from_rgb(130,138,150)));
                        } else {
                            egui::ScrollArea::vertical().id_salt("problems_scroll").show(ui, |ui| {
                                for (uri, d) in items.iter().take(200) {
                                    let path = lsp::uri_to_path(uri);
                                    let sev_color = match d.severity.as_str() { "error" => egui::Color32::from_rgb(235,110,110), "warning" => egui::Color32::from_rgb(230,190,100), _ => egui::Color32::from_rgb(150,160,175) };
                                    let label = format!("{}  {}:{}:{}", d.message, path.display(), d.line + 1, d.col + 1);
                                    let resp = ui.selectable_label(false, egui::RichText::new(label).size(UI_LABEL).color(sev_color));
                                    if resp.clicked() {
                                        let p = path.clone();
                                        let line = d.line as usize;
                                        let col = d.col as usize;
                                        let _ = self.open_file(p);
                                        if let Some(f) = self.active_file_mut() {
                                            f.cursor = Position::new(line, col);
                                            f.scroll_to_line = Some(line);
                                        }
                                    }
                                }
                            });
                        }
                        ui.add_space(6.0);
                        ui.separator();
                        if !self.lsp.last_completions.is_empty() {
                            ui.label(egui::RichText::new("Sugerencias").size(UI_LABEL).color(egui::Color32::from_rgb(146,153,166)));
                            egui::ScrollArea::vertical().id_salt("comp_scroll").max_height(100.0).show(ui, |ui| {
                                let comps = self.lsp.last_completions.clone();
                                for c in comps.iter().take(30) {
                                    let label = if c.detail.is_empty() { c.label.clone() } else { format!("{}  {}", c.label, c.detail) };
                                    if ui.selectable_label(false, egui::RichText::new(label).size(UI_LABEL)).clicked()
                                        && let Some(f) = self.active_file_mut() {
                                            let pos = f.cursor;
                                            let idx = f.buffer.pos_to_char(pos);
                                            let insert = if c.insert_text.is_empty() { c.label.clone() } else { c.insert_text.clone() };
                                            let before = f.cursor;
                                            f.buffer.insert(idx, &insert);
                                            let after = f.buffer.char_to_pos(idx + insert.chars().count());
                                            let op = core_editor::EditOp { start: idx, deleted: String::new(), inserted: insert.clone(), cursor_before: before, cursor_after: after };
                                            f.undo.push(op);
                                            f.cursor = after;
                                            f.desired_col = after.col;
                                            f.reparse_syntax();
                                            let lang = f.language.clone();
                                            let path = f.path.clone();
                                            let text2 = f.buffer.text();
                                            if let (Some(root), Some(path)) = (self.workspace_root.clone(), path) {
                                                self.lsp.did_change(&lang, &root, &path, &text2, &self.config);
                                            }
                                        }
                                }
                            });
                            if ui.small_button("Limpiar sugerencias").clicked() { self.lsp.last_completions.clear(); }
                        }
                        if !self.lsp.last_locations.is_empty() {
                            ui.label(egui::RichText::new("Ubicaciones").size(UI_LABEL).color(egui::Color32::from_rgb(146,153,166)));
                            let locs = self.lsp.last_locations.clone();
                            for loc in locs.iter().take(50) {
                                let label = format!("{}:{}:{}", loc.path.display(), loc.line+1, loc.col+1);
                                if ui.selectable_label(false, egui::RichText::new(label).size(UI_LABEL)).clicked() {
                                    let p = loc.path.clone();
                                    let line = loc.line as usize;
                                    let col = loc.col as usize;
                                    let _ = self.open_file(p);
                                    if let Some(f) = self.active_file_mut() { f.cursor = Position::new(line, col); f.scroll_to_line = Some(line); }
                                }
                            }
                        }
                        if !self.lsp.last_actions.is_empty() {
                            ui.label(egui::RichText::new("Acciones LSP").size(UI_LABEL).color(egui::Color32::from_rgb(146,153,166)));
                            for a in &self.lsp.last_actions { ui.label(egui::RichText::new(a).size(UI_LABEL)); }
                        }
                        if let Some(hover) = &self.lsp.last_hover {
                            ui.label(egui::RichText::new("Documentación").size(UI_LABEL).color(egui::Color32::from_rgb(146,153,166)));
                            ui.label(egui::RichText::new(hover).size(UI_LABEL));
                        }
                    }
                    PanelTab::Debug => {
                        ui.label(egui::RichText::new("Depuración").size(UI_LABEL).color(egui::Color32::from_rgb(200,206,214)));
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Integración de depuración no configurada en esta versión.").size(UI_LABEL).color(egui::Color32::from_rgb(146,153,166)));
                        ui.label(egui::RichText::new("Usá la terminal integrada o configurá un comando de ejecución en Configuración.").size(UI_LABEL).color(egui::Color32::from_rgb(120,128,140)));
                    }
                }
            });
        }

        // Activity bar. Hover opens a temporary preview when the sidebar is hidden.
        let rail = egui::SidePanel::left("activity_bar")
            .resizable(false).exact_width(44.0)
            .frame(egui::Frame::new().fill(palette::HEADER).inner_margin(egui::Margin::same(4)))
            .show_inside(root_ui, |ui| {
                for (mode, icon, label) in [
                    (SidebarMode::Explorer, UiIcon::Folder, "Explorador"),
                    (SidebarMode::Search, UiIcon::Search, "Buscar"),
                    (SidebarMode::Git, UiIcon::Branch, "Control de versiones"),
                    (SidebarMode::Extensions, UiIcon::Layers, "Lenguajes"),
                ] {
                    let (rect, response) = ui.allocate_exact_size(egui::vec2(36.0, 42.0), egui::Sense::click());
                    let active = self.show_sidebar && self.sidebar_mode == mode;
                    if active {
                        ui.painter().rect_filled(egui::Rect::from_min_size(rect.min, egui::vec2(2.0, rect.height())), 0, palette::ACCENT);
                    }
                    draw_icon(ui, egui::Rect::from_center_size(rect.center(), egui::vec2(22.0, 22.0)), icon,
                        if active { palette::TEXT } else { palette::MUTED });
                    if response.clicked() {
                        if active && !self.sidebar_preview { self.show_sidebar = false; }
                        else {
                            self.sidebar_mode = mode;
                            self.show_sidebar = true;
                            self.sidebar_preview = false;
                            if mode == SidebarMode::Git { self.refresh_git_status(); }
                        }
                    } else if response.hovered() && (!self.show_sidebar || self.sidebar_preview) {
                        self.sidebar_mode = mode;
                        self.show_sidebar = true;
                        self.sidebar_preview = true;
                        if mode == SidebarMode::Git { self.refresh_git_status(); }
                    }
                    response.on_hover_text(label);
                }
            });
        let mut sidebar_rect = None;
        // left sidebar
        if self.show_sidebar {
            let sidebar = egui::SidePanel::left("tree")
                .resizable(true)
                .default_width((ctx.screen_rect().width() * 0.24).clamp(215.0, 320.0))
                .width_range(190.0..=(ctx.screen_rect().width() * 0.38).clamp(210.0, 440.0))
                .frame(
                    egui::Frame::new()
                        .fill(palette::SURFACE)
                        .corner_radius(8)
                        .outer_margin(egui::Margin { left: 0, right: 8, top: 0, bottom: 0 })
                        .inner_margin(egui::Margin::same(12))
                        .stroke(egui::Stroke::new(1.0_f32, palette::BORDER)),
                )
                .show_inside(root_ui, |ui| {
                    // Keep navigation in a compact menu so the tree gets the full width.
                    ui.horizontal(|ui| {
                        let title = match self.sidebar_mode {
                            SidebarMode::Explorer => "EXPLORADOR",
                            SidebarMode::Search => "BÚSQUEDA",
                            SidebarMode::Git => "CONTROL DE VERSIONES",
                            SidebarMode::Extensions => "LENGUAJES",
                        };
                        ui.label(egui::RichText::new(title).size(UI_LABEL).strong().color(palette::TEXT));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.menu_button("•••", |ui| {
                                for (mode, label) in [
                                    (SidebarMode::Explorer, "Explorador"),
                                    (SidebarMode::Search, "Búsqueda global"),
                                    (SidebarMode::Git, "Control de versiones"),
                                    (SidebarMode::Extensions, "Lenguajes"),
                                ] {
                                    if ui.selectable_label(self.sidebar_mode == mode, label).clicked() {
                                        self.sidebar_mode = mode;
                                        if mode == SidebarMode::Git { self.refresh_git_status(); }
                                        ui.close_menu();
                                    }
                                }
                                ui.separator();
                                if ui.button("Ocultar barra lateral").clicked() {
                                    self.show_sidebar = false;
                                    ui.close_menu();
                                }
                            });
                        });
                    });
                    ui.add_space(8.0);

                    egui::ScrollArea::vertical().id_salt("sidebar_content").auto_shrink([false, false]).show(ui, |ui| {
                    match self.sidebar_mode {
                        SidebarMode::Explorer => {
                            if self.workspace_root.is_none() {
                                if ui.add(egui::Button::new("Abrir carpeta").min_size(egui::vec2(ui.available_width(), 32.0))).clicked()
                                    && let Some(p) = rfd::FileDialog::new().pick_folder() { self.open_workspace(p); }
                                ui.add_space(8.0);
                            }
                            if let Some(root) = &self.workspace_root {
                                let name = root.file_name().unwrap_or_default().to_string_lossy().to_string();
                                ui.label(egui::RichText::new(name.to_uppercase()).size(UI_LABEL).color(egui::Color32::from_rgb(175, 184, 196)).strong());
                                ui.add_space(6.0);
                                let tree = self.tree.clone();
                                let mut hidden_depth: Option<usize> = None;
                                egui::ScrollArea::both().id_salt("file_tree").max_height((ctx.screen_rect().height() * 0.48 - 140.0).clamp(70.0, 500.0)).show(ui, |ui| {
                                    for entry in &tree {
                                        if let Some(depth) = hidden_depth {
                                            if entry.depth > depth { continue; }
                                            hidden_depth = None;
                                        }
                                        let collapsed = self.collapsed_dirs.contains(&entry.path);
                                        let active = self.active_file().and_then(|f| f.path.as_ref()) == Some(&entry.path);
                                        ui.horizontal(|ui| {
                                            ui.add_space(entry.depth as f32 * 15.0);
                                            let (icon, color) = if entry.is_dir {
                                                (UiIcon::Folder, egui::Color32::from_rgb(210, 177, 112))
                                            } else {
                                                file_icon(&entry.path)
                                            };
                                            let (icon_rect, icon_response) = ui.allocate_exact_size(egui::vec2(16.0, 20.0), egui::Sense::click());
                                            let icon_rect = egui::Rect::from_center_size(icon_rect.center(), egui::vec2(15.0, 15.0));
                                            draw_icon(ui, icon_rect, icon, color);
                                            let response = ui.selectable_label(active, egui::RichText::new(&entry.name)
                                                .size(UI_FILE_LABEL).color(palette::TEXT)).union(icon_response);
                                            if response.clicked() {
                                                if entry.is_dir {
                                                    if !self.collapsed_dirs.remove(&entry.path) {
                                                        self.collapsed_dirs.insert(entry.path.clone());
                                                    }
                                                } else { let _ = self.open_file(entry.path.clone()); }
                                            }
                                        });
                                        if entry.is_dir && collapsed { hidden_depth = Some(entry.depth); }
                                    }
                                });
                            } else {
                                ui.add_space(4.0);
                                ui.label(egui::RichText::new("Sin carpeta abierta").size(UI_LABEL).color(palette::MUTED));
                            }
                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(6.0);
                            ui.label(egui::RichText::new("ESTRUCTURA").size(UI_LABEL).color(palette::MUTED).strong());
                            for (mode, label) in [(SidebarMode::Search, "Buscar"),
                                (SidebarMode::Git, "Control de versiones")] {
                                if ui.add(egui::Button::new(label).frame(false)).clicked() {
                                    self.sidebar_mode = mode;
                                    if mode == SidebarMode::Git { self.refresh_git_status(); }
                                }
                            }
                        }
                        SidebarMode::Search => {
                            ui.add_space(8.0);
                            let resp = ui.add(egui::TextEdit::singleline(&mut self.global_search_query).hint_text("Buscar en archivos...").desired_width(f32::INFINITY));
                            ui.add_space(6.0);
                            let do_search = ui.add(egui::Button::new("Buscar en workspace").min_size(egui::vec2(ui.available_width(), 28.0))).clicked()
                                || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                            if do_search { self.run_global_search(); }
                            ui.add_space(8.0);
                            if !self.global_search_status.is_empty() {
                                ui.label(egui::RichText::new(&self.global_search_status).size(UI_LABEL).color(egui::Color32::from_rgb(140,150,163)));
                                ui.add_space(6.0);
                            }
                            egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui, |ui| {
                                let results = self.global_search_results.clone();
                                for (path, line, text) in results.iter().take(200) {
                                    let name = if let Some(root) = &self.workspace_root { path.strip_prefix(root).unwrap_or(path).display().to_string() } else { path.display().to_string() };
                                    let label = format!("{}:{}  {}", name, line, text);
                                    if ui.selectable_label(false, egui::RichText::new(label).size(UI_LABEL).color(egui::Color32::from_rgb(185, 194, 206))).clicked() {
                                        let p = path.clone();
                                        let ln = *line;
                                        let _ = self.open_file(p);
                                        if let Some(f) = self.active_file_mut() { f.cursor = Position::new(ln.saturating_sub(1), 0); f.scroll_to_line = Some(ln.saturating_sub(1)); }
                                    }
                                }
                            });
                        }
                        SidebarMode::Git => {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Estado del repositorio").size(UI_LABEL).color(palette::MUTED));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("Actualizar").clicked() { self.refresh_git_status(); }
                                });
                            });
                            ui.add_space(8.0);
                            egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui, |ui| {
                                ui.add(egui::TextEdit::multiline(&mut self.git_output)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(20)
                                    .frame(false));
                            });
                        }
                        SidebarMode::Extensions => {
                            ui.add_space(8.0);
                            ui.label(egui::RichText::new("LENGUAJES INTEGRADOS").size(UI_CAPTION).strong().color(palette::MUTED));
                            ui.add_space(6.0);
                            egui::ScrollArea::vertical().id_salt("languages").show(ui, |ui| {
                                for (name, extension, lsp) in [
                                    ("HTML", "html", true), ("CSS", "css", true),
                                    ("JavaScript", "js", true), ("TypeScript", "ts", true),
                                    ("Rust", "rs", true), ("Python", "py", true),
                                    ("C", "c", true), ("C++", "cpp", true), ("Go", "go", true),
                                    ("JSON", "json", true), ("YAML", "yaml", true),
                                    ("TOML", "toml", false), ("Bash", "sh", false),
                                ] {
                                    let (icon, color) = file_icon(Path::new(extension).with_extension(extension).as_path());
                                    egui::Frame::new().fill(palette::BADGE).corner_radius(5)
                                        .inner_margin(egui::Margin::symmetric(8, 5)).show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            let (rect, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
                                            draw_icon(ui, rect.shrink(2.0), icon, color);
                                            ui.vertical(|ui| {
                                                ui.label(egui::RichText::new(name).size(UI_LABEL).color(palette::TEXT));
                                                ui.label(egui::RichText::new(if lsp { "Sintaxis · LSP opcional" } else { "Sintaxis" })
                                                    .size(UI_META).color(palette::MUTED));
                                            });
                                        });
                                    });
                                    ui.add_space(4.0);
                                }
                            });
                        }
                    }
                    });
                });
            sidebar_rect = Some(sidebar.response.rect);
        }
        if self.sidebar_preview {
            let over = ctx.pointer_hover_pos().is_some_and(|p|
                rail.response.rect.contains(p) || sidebar_rect.is_some_and(|r| r.contains(p)));
            if !over {
                self.show_sidebar = false;
                self.sidebar_preview = false;
            }
        }


        // central editor
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(palette::EDITOR)
                    .corner_radius(8)
                    .inner_margin(egui::Margin::same(0)),
            )
            .show_inside(root_ui, |ui| {
                if let Some(tab) = self.split_tab.filter(|&i| i < self.open_files.len()) {
                    egui::SidePanel::right("split_editor")
                        .resizable(true).default_width(ui.available_width() * 0.47)
                        .width_range(180.0..=(ui.available_width() * 0.70).max(180.0))
                        .frame(egui::Frame::new().fill(palette::EDITOR)
                            .stroke(egui::Stroke::new(1.0_f32, palette::BORDER)).inner_margin(8))
                        .show_inside(ui, |ui| {
                            let mut selected = tab;
                            ui.horizontal(|ui| {
                                egui::ComboBox::from_id_salt("split_file")
                                    .selected_text(&self.open_files[tab].name)
                                    .show_ui(ui, |ui| {
                                        for (i, file) in self.open_files.iter().enumerate() {
                                            ui.selectable_value(&mut selected, i, &file.name);
                                        }
                                    });
                                if ui.small_button("×").on_hover_text("Cerrar división").clicked() {
                                    self.split_tab = None;
                                }
                            });
                            if selected != tab { self.split_tab = Some(selected); }
                            let file = &self.open_files[tab];
                            let old = file.buffer.text();
                            let mut text = old.clone();
                            let spans = file.syntax_spans.clone();
                            let language = file.language.clone();
                            let font_size = self.config.font_size;
                            let mut layout = |ui: &egui::Ui, text: &str, width: f32| {
                                let mut job = syntax_highlight_layout(text, &language, LayoutOptions {
                                    font_size, current_line: 0, highlight_current: false,
                                    match_brackets: false, cursor_char: 0,
                                }, &spans);
                                job.wrap.max_width = width;
                                ui.fonts(|f| f.layout_job(job))
                            };
                            let output = egui::ScrollArea::both().id_salt(("split_scroll", tab))
                                .show(ui, |ui| egui::TextEdit::multiline(&mut text)
                                    .id(egui::Id::new(("split_text", tab))).font(egui::TextStyle::Monospace)
                                    .desired_width(f32::INFINITY).desired_rows(24).frame(false)
                                    .layouter(&mut layout).show(ui)).inner;
                            let undo = output.response.has_focus() && ui.input(|i|
                                (i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(egui::Key::Z) && !i.modifiers.shift);
                            let redo = output.response.has_focus() && ui.input(|i|
                                (i.modifiers.command || i.modifiers.ctrl) &&
                                (i.key_pressed(egui::Key::Y) || (i.modifiers.shift && i.key_pressed(egui::Key::Z))));
                            if undo || redo {
                                if undo { self.open_files[tab].apply_undo(); } else { self.open_files[tab].apply_redo(); }
                                self.notify_file_changed(tab);
                            } else if output.response.changed() && text != old {
                                let cursor = output.cursor_range.map_or(0, |r| r.primary.ccursor.index);
                                self.commit_text(tab, text, cursor);
                            }
                        });
                }
                if self.config.minimap {
                    let active = self.active_tab;
                    if let Some(file) = self.open_files.get(active) {
                        let source = file.buffer.text();
                        let line_count = file.buffer.line_count();
                        let cursor_line = file.cursor.line;
                        egui::SidePanel::right("minimap").exact_width(68.0).resizable(false)
                            .frame(egui::Frame::new().fill(palette::HEADER).inner_margin(4))
                            .show_inside(ui, |ui| {
                                let (rect, response) = ui.allocate_exact_size(
                                    egui::vec2(ui.available_width(), ui.available_height()), egui::Sense::click_and_drag());
                                let step = (rect.height() / line_count as f32).min(3.0);
                                for (n, line) in source.split('\n').enumerate() {
                                    let y = rect.top() + n as f32 * step;
                                    let indent = line.len() - line.trim_start().len();
                                    let x = rect.left() + (indent as f32 * 1.2).min(rect.width());
                                    let end = (x + line.trim().chars().count() as f32 * 1.2).min(rect.right());
                                    if end > x { ui.painter().line_segment([egui::pos2(x, y), egui::pos2(end, y)],
                                        egui::Stroke::new(1.0_f32, palette::MUTED)); }
                                }
                                let y = rect.top() + cursor_line as f32 * step;
                                ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(rect.left(), y),
                                    egui::vec2(rect.width(), step.max(3.0))), 1, palette::ACCENT);
                                if let Some(pos) = response.interact_pointer_pos() {
                                    let line = ((pos.y - rect.top()) / step.max(0.01)) as usize;
                                    self.open_files[active].scroll_to_line = Some(line.min(line_count - 1));
                                }
                            });
                    }
                }
                if self.workspace_root.is_none() && self.open_files.len() == 1
                    && self.open_files[0].path.is_none() && self.open_files[0].buffer.text().is_empty() {
                    ui.add_space(48.0);
                    ui.horizontal(|ui| {
                        ui.add_space(48.0);
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("Lorkhan Codet").size(UI_BRAND).color(palette::TEXT));
                            ui.label(egui::RichText::new("Tu entorno de desarrollo").size(UI_SUBTITLE).color(palette::MUTED));
                            ui.add_space(24.0);
                            ui.label(egui::RichText::new("Iniciar").size(UI_HEADING).color(palette::TEXT));
                            if ui.link("Abrir carpeta…").clicked()
                                && let Some(p) = rfd::FileDialog::new().pick_folder() { self.open_workspace(p); }
                            if ui.link("Abrir archivo…").clicked()
                                && let Some(p) = rfd::FileDialog::new().pick_file() { let _ = self.open_file(p); }
                            if ui.link("Nuevo archivo").clicked() { self.create_file(); }
                            ui.add_space(18.0);
                            ui.label(egui::RichText::new("Proyectos recientes").size(UI_HEADING).color(palette::TEXT));
                            let recent = self.recent_workspaces.clone();
                            if recent.is_empty() { ui.label(egui::RichText::new("No hay proyectos recientes").color(palette::MUTED)); }
                            for path in recent {
                                if ui.link(path.display().to_string()).clicked() && path.is_dir() { self.open_workspace(path); }
                            }
                        });
                    });
                    return;
                }
                // tabs bar
                egui::Frame::new()
                    .fill(palette::EDITOR)
                    .inner_margin(egui::Margin {
                        left: 6,
                        right: 6,
                        top: 4,
                        bottom: 0,
                    })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            let mut to_close: Option<usize> = None;
                            let mut to_activate: Option<usize> = None;
                            for i in 0..self.open_files.len() {
                                let title = self.open_files[i].title();
                                let active = i == self.active_tab;
                                let (bg, text_col) = if active {
                                    (palette::BADGE, palette::TEXT)
                                } else {
                                    (palette::SURFACE, palette::MUTED)
                                };
                                let frame = egui::Frame::new()
                                    .fill(bg)
                                    .corner_radius(0)
                                    .inner_margin(egui::Margin::symmetric(10, 4));
                                let tab_frame = frame.show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (icon, color) = self.open_files[i].path.as_deref()
                                            .map(file_icon).unwrap_or((UiIcon::File, palette::MUTED));
                                        let (rect, response) = ui.allocate_exact_size(egui::vec2(16.0, 18.0), egui::Sense::click());
                                        draw_icon(ui, egui::Rect::from_center_size(rect.center(), egui::vec2(15.0, 15.0)), icon, color);
                                        if response.clicked() { to_activate = Some(i); }
                                        let name_resp = ui.add(
                                            egui::Button::new(
                                                egui::RichText::new(title)
                                                    .size(UI_LABEL)
                                                    .color(text_col),
                                            )
                                            .frame(false),
                                        );
                                        if name_resp.clicked() {
                                            to_activate = Some(i);
                                        }
                                        let close_resp = ui.add(
                                            egui::Button::new(
                                                egui::RichText::new("×").size(UI_LABEL).color(
                                                    if active {
                                                        egui::Color32::from_rgb(170, 178, 190)
                                                    } else {
                                                        egui::Color32::from_rgb(110, 118, 130)
                                                    },
                                                ),
                                            )
                                            .frame(false),
                                        );
                                        if close_resp.clicked() {
                                            to_close = Some(i);
                                        }
                                    });
                                });
                                if active {
                                    let rect = tab_frame.response.rect;
                                    ui.painter().line_segment(
                                        [rect.left_top(), rect.right_top()],
                                        egui::Stroke::new(2.0_f32, palette::ACCENT),
                                    );
                                }
                            }
                            if let Some(i) = to_activate {
                                self.focus_tab(i);
                            }
                            if let Some(i) = to_close {
                                self.close_tab(i);
                            }
                        });
                    });

                // search / goto bars
                if self.show_search || self.show_goto_line {
                    egui::Frame::new()
                        .fill(palette::HEADER)
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .stroke(egui::Stroke::new(1.0_f32, palette::BORDER))
                        .show(ui, |ui| {
                            if self.show_search {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("Buscar")
                                            .size(UI_LABEL)
                                            .color(egui::Color32::from_rgb(160, 168, 180)),
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.search_query)
                                            .desired_width(220.0),
                                    );
                                    ui.label(
                                        egui::RichText::new("Reemplazar")
                                            .size(UI_LABEL)
                                            .color(egui::Color32::from_rgb(160, 168, 180)),
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.replace_query)
                                            .desired_width(220.0),
                                    );
                                    ui.checkbox(&mut self.search_case_sensitive, "Aa");
                                    if ui.button("Buscar").clicked() {
                                        self.do_search(false);
                                    }
                                    if ui.button("Siguiente").clicked() {
                                        self.do_search(true);
                                    }
                                    if ui.button("Reemplazar todo").clicked()
                                        && let Some(tab) = self.active_tab_checked() {
                                            let q = self.search_query.clone();
                                            let r = self.replace_query.clone();
                                            let opts = SearchOptions {
                                                case_sensitive: self.search_case_sensitive,
                                            };
                                            let mut buffer = self.open_files[tab].buffer.clone();
                                            let count = replace_all(&mut buffer, &q, &r, &opts);
                                            if count > 0 {
                                                let cursor = buffer.pos_to_char(self.open_files[tab].cursor);
                                                self.commit_text(tab, buffer.text(), cursor);
                                            }
                                            self.search_status = format!("{count} reemplazos");
                                            self.status = self.search_status.clone();
                                        }
                                    if ui.button("Cerrar").clicked() {
                                        self.show_search = false;
                                    }
                                    if !self.search_status.is_empty() {
                                        ui.label(
                                            egui::RichText::new(&self.search_status)
                                                .size(UI_LABEL)
                                                .color(egui::Color32::from_rgb(140, 150, 163)),
                                        );
                                    }
                                });
                            }
                            if self.show_goto_line {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("Ir a línea")
                                            .size(UI_LABEL)
                                            .color(egui::Color32::from_rgb(160, 168, 180)),
                                    );
                                    let resp = ui.add(
                                        egui::TextEdit::singleline(&mut self.goto_line_query)
                                            .desired_width(100.0),
                                    );
                                    if ui.button("Ir").clicked()
                                        || (resp.lost_focus()
                                            && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                                    {
                                        self.goto_line();
                                    }
                                    if ui.button("Cerrar").clicked() {
                                        self.show_goto_line = false;
                                    }
                                });
                            }
                        });
                }

                // main editor
                let active = self.active_tab.min(self.open_files.len().saturating_sub(1));
                let mut editor_action: Option<EditorAction> = None;
                let font_size = self.config.font_size;
                let line_numbers = self.config.line_numbers;
                let highlight_current = self.config.highlight_current_line;
                let match_brackets = self.config.match_brackets;
                let scroll_to = self.open_files.get(active).and_then(|f| f.scroll_to_line);

                // get editor text and info
                let (mut text, cursor_line, _cursor_col, lang, _is_dirty, path_display) = {
                    let f = &self.open_files[active];
                    (
                        f.buffer.text(),
                        f.cursor.line,
                        f.cursor.col,
                        f.language.clone(),
                        f.is_dirty(),
                        f.path
                            .as_ref()
                            .map(|p| {
                                self.workspace_root
                                    .as_ref()
                                    .and_then(|root| p.strip_prefix(root).ok())
                                    .unwrap_or(p)
                                    .display()
                                    .to_string()
                            })
                            .unwrap_or_default(),
                    )
                };
                let diagnostics_for_file: Vec<lsp::Diagnostic> = {
                    let uri = self
                        .open_files
                        .get(active)
                        .and_then(|f| f.path.as_ref())
                        .map(|p| lsp::path_to_uri(p));
                    if let Some(uri) = uri {
                        self.lsp.diagnostics.get(&uri).cloned().unwrap_or_default()
                    } else {
                        Vec::new()
                    }
                };

                if !path_display.is_empty() {
                // File path above the editor.
                let file_name = self
                    .open_files
                    .get(active)
                    .map(|f| f.name.clone())
                    .unwrap_or_else(|| "untitled".into());
                let is_dirty = self
                    .open_files
                    .get(active)
                    .map(|f| f.is_dirty())
                    .unwrap_or(false);
                egui::Frame::new()
                    .fill(palette::EDITOR)
                    .inner_margin(egui::Margin {
                        left: 10,
                        right: 10,
                        top: 6,
                        bottom: 4,
                    })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(if path_display.is_empty() {
                                    file_name.clone()
                                } else {
                                    path_display.replace(std::path::MAIN_SEPARATOR, "  ›  ")
                                })
                                .size(UI_LABEL)
                                .color(palette::MUTED),
                            );
                            if is_dirty {
                                ui.label(
                                    egui::RichText::new("●")
                                        .size(UI_LABEL)
                                        .color(egui::Color32::from_rgb(226, 185, 95)),
                                );
                            }

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(&lang)
                                            .size(UI_LABEL)
                                            .color(egui::Color32::from_rgb(140, 150, 163)),
                                    );
                                },
                            );
                        });
                    });
                ui.separator();

                }
                let source_text = text.clone();
                let regions = editor_features::fold_regions(&source_text);
                let fold_starts: HashSet<_> = regions.iter().map(|r| r.start_line).collect();
                let fold_view = if self.open_files[active].folded.is_empty() { None } else {
                    Some(editor_features::FoldView::new(&source_text, &regions, &self.open_files[active].folded))
                };
                let source_cursor = self.open_files[active].buffer.pos_to_char(self.open_files[active].cursor);
                let display_cursor = fold_view.as_ref().map_or(source_cursor, |v| v.display_index(source_cursor));
                if let Some(view) = &fold_view { text = view.text.clone(); }
                let cursor_line = if fold_view.is_some() {
                    text.chars().take(display_cursor).filter(|&c| c == '\n').count()
                } else { cursor_line };
                let total_lines = text.bytes().filter(|&b| b == b'\n').count() + 1;
                let editor_frame =
                    egui::Frame::new()
                        .fill(palette::EDITOR)
                        .inner_margin(egui::Margin {
                            left: 8,
                            right: 12,
                            top: 12,
                            bottom: 8,
                        });
                editor_frame.show(ui, |ui| {
                    let mut scroll = egui::ScrollArea::both().auto_shrink([false, false])
                        .id_salt(("editor_scroll2", active));
                    if let Some(line) = scroll_to {
                        scroll = scroll.vertical_scroll_offset(line as f32 * (font_size + 3.0));
                    }
                    scroll.show(ui, |ui| {
                            ui.horizontal_top(|ui| {
                                let mut defer_cursor = false;
                                // The gutter uses the same row height as the editor.
                                if line_numbers || !regions.is_empty() {
                                    let font = egui::FontId::monospace(font_size);
                                    let height = ui.fonts(|f| f.row_height(&font));
                                    let digits = self.open_files[active].buffer.line_count().to_string().len().max(2);
                                    let width = (digits as f32 + 1.0) * font_size * 0.65 + 18.0;
                                    let mut toggle = None;
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 0.0;
                                        for row in 0..total_lines {
                                            let line = fold_view.as_ref().and_then(|v| v.lines.get(row)).copied().unwrap_or(row);
                                            let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
                                            if line_numbers {
                                                ui.painter().text(egui::pos2(rect.right() - 17.0, rect.center().y),
                                                    egui::Align2::RIGHT_CENTER, (line + 1).to_string(), font.clone(),
                                                    if line == self.open_files[active].cursor.line { palette::TEXT } else { palette::MUTED });
                                            }
                                            if fold_starts.contains(&line) {
                                                let folded = self.open_files[active].folded.contains(&line);
                                                let center = egui::pos2(rect.right() - 7.0, rect.center().y);
                                                let points = if folded {
                                                    vec![center + egui::vec2(-2.5, -4.0), center + egui::vec2(3.0, 0.0), center + egui::vec2(-2.5, 4.0)]
                                                } else {
                                                    vec![center + egui::vec2(-4.0, -2.5), center + egui::vec2(4.0, -2.5), center + egui::vec2(0.0, 3.0)]
                                                };
                                                ui.painter().add(egui::Shape::convex_polygon(points, palette::MUTED, egui::Stroke::NONE));
                                                if response.clicked() { toggle = Some(line); }
                                                response.on_hover_text("Plegar o desplegar bloque");
                                            }
                                        }
                                    });
                                    if let Some(line) = toggle {
                                        let file = &mut self.open_files[active];
                                        if !file.folded.remove(&line) { file.folded.insert(line); }
                                        self.multi = None;
                                        self.pending_cursor = Some((active, source_cursor));
                                        defer_cursor = true;
                                    }
                                    ui.add_space(6.0);
                                }

                                // editor text
                                let syntax_spans = if let Some(view) = &fold_view {
                                    folded_highlights(&source_text, view, &self.open_files[active].syntax_spans)
                                } else { self.open_files[active].syntax_spans.clone() };
                                let cursor_idx_for_layout = display_cursor;
                                let editor_id = egui::Id::new(("main_editor", active));
                                let focused = ctx.memory(|m| m.has_focus(editor_id));
                                if self.multi.as_ref().is_some_and(|(tab, _)| *tab != active) { self.multi = None; }
                                let mut selection_to_set = None;
                                if focused {
                                    let all = editor_features::consume_binding(ctx, &self.config.keybindings.all_occurrences);
                                    let next = !all && editor_features::consume_binding(ctx, &self.config.keybindings.next_occurrence);
                                    if next || all {
                                        // Expand folded blocks before creating multiple selections.
                                        if fold_view.is_some() {
                                            self.open_files[active].folded.clear();
                                            self.pending_cursor = Some((active, source_cursor));
                                            defer_cursor = true;
                                            self.status = "Bloques desplegados. Repetí el atajo para seleccionar.".into();
                                        } else {
                                            let chars: Vec<char> = text.chars().collect();
                                            let initial = self.editor_selection.as_ref().filter(|(tab, _)| *tab == active)
                                                .map(|(_, r)| r.clone()).filter(|r| !r.is_empty())
                                                .unwrap_or_else(|| editor_features::word_at(&chars, source_cursor));
                                            if !initial.is_empty() && initial.end <= chars.len() {
                                                let needle = &chars[initial.clone()];
                                                let matches = editor_features::occurrences(&chars, needle, if all { 0 } else { initial.start });
                                                let mut ranges = self.multi.take().filter(|(tab, _)| *tab == active)
                                                    .map(|(_, r)| r).unwrap_or_else(|| vec![initial.clone()]);
                                                if all { ranges = matches; }
                                                else if self.multi.is_none() && ranges.len() == 1 && ranges[0] == initial {
                                                    // First press selects the word; subsequent presses add a match.
                                                    if self.editor_selection.as_ref().is_some_and(|(t, r)| *t == active && !r.is_empty())
                                                        && let Some(next) = matches.iter().find(|m| m.start >= ranges.last().unwrap().end) { ranges.push(next.clone()); }
                                                } else if let Some(next) = matches.iter().find(|m| m.start >= ranges.last().unwrap().end) {
                                                    ranges.push(next.clone());
                                                }
                                                if let Some(first) = ranges.first() { selection_to_set = Some(first.clone()); }
                                                self.multi = Some((active, ranges));
                                            }
                                        }
                                    }
                                }
                                if !defer_cursor && let Some((tab, index)) = self.pending_cursor.take()
                                    && tab == active {
                                    let idx = fold_view.as_ref().map_or(index, |v| v.display_index(index));
                                    selection_to_set = Some(idx..idx);
                                    ctx.memory_mut(|m| m.request_focus(editor_id));
                                }
                                if let Some(range) = selection_to_set {
                                    let mut state = egui::TextEdit::load_state(ctx, editor_id).unwrap_or_default();
                                    state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                                        egui::text::CCursor::new(range.start), egui::text::CCursor::new(range.end))));
                                    egui::TextEdit::store_state(ctx, editor_id, state);
                                }
                                let mut accept_completion = false;
                                if focused && !self.lsp.last_completions.is_empty()
                                    && self.completion_anchor.is_some_and(|(tab, idx)| tab == active && idx == source_cursor) {
                                    let count = self.lsp.last_completions.len();
                                    ctx.input_mut(|i| {
                                        if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
                                            self.completion_selected = (self.completion_selected + 1) % count;
                                        }
                                        if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                                            self.completion_selected = (self.completion_selected + count - 1) % count;
                                        }
                                        accept_completion = i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                                            || i.consume_key(egui::Modifiers::NONE, egui::Key::Tab);
                                    });
                                } else if self.completion_anchor.is_some_and(|(tab, idx)| tab != active || idx != source_cursor) {
                                    self.lsp.last_completions.clear();
                                    self.completion_anchor = None;
                                }
                                let mut snippet_cursor = None;
                                if focused && !accept_completion && self.lsp.last_completions.is_empty() && fold_view.is_none() && self.multi.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Tab)) {
                                    let chars: Vec<char> = text.chars().collect();
                                    let word = editor_features::word_at(&chars, source_cursor);
                                    let prefix: String = chars[word.clone()].iter().collect();
                                    if word.end == source_cursor
                                        && let Some((template, caret)) = editor_features::configured_snippet(&prefix, &lang, &self.config) {
                                            ctx.input_mut(|i| { i.consume_key(egui::Modifiers::NONE, egui::Key::Tab); });
                                            let mut chars = chars;
                                            chars.splice(word.clone(), template.chars());
                                            text = chars.into_iter().collect();
                                            let idx = word.start + caret;
                                            snippet_cursor = Some(idx);
                                            let mut state = egui::TextEdit::load_state(ctx, editor_id).unwrap_or_default();
                                            state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(idx))));
                                            egui::TextEdit::store_state(ctx, editor_id, state);
                                    }
                                }
                                let mut layouter =
                                    |ui: &egui::Ui, string: &str, wrap_width: f32| {
                                        let mut job = syntax_highlight_layout(
                                            string,
                                            &lang,
                                            LayoutOptions {
                                                font_size,
                                                current_line: cursor_line,
                                                highlight_current,
                                                match_brackets,
                                                cursor_char: cursor_idx_for_layout,
                                            },
                                            &syntax_spans,
                                        );
                                        job.wrap.max_width = wrap_width;
                                        ui.fonts(|f| f.layout_job(job))
                                    };

                                let te_output = egui::TextEdit::multiline(&mut text)
                                    .id(editor_id)
                                    .margin(egui::Margin::ZERO)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(24)
                                    .frame(false)
                                    .lock_focus(true)
                                    .layouter(&mut layouter)
                                    .show(ui);
                                let output = &te_output.response;

                                // Indent guides (visual only, no buffer mutation)
                                if self.config.indent_guides && fold_view.is_none() {
                                    let galley = &te_output.galley;
                                    let origin = te_output.galley_pos;
                                    let tab = self.config.tab_size.max(1);
                                    // compute line starts in chars
                                    let mut line_starts: Vec<usize> = Vec::new();
                                    line_starts.push(0);
                                    let mut count = 0usize;
                                    for c in text.chars() {
                                        count += 1;
                                        if c == '\n' {
                                            line_starts.push(count);
                                        }
                                    }
                                    let chars_vec: Vec<char> = text.chars().collect();
                                    let guide_color = palette::BORDER;
                                    let char_w = ui.fonts(|f| {
                                        f.glyph_width(
                                            &egui::FontId::new(
                                                font_size,
                                                egui::FontFamily::Monospace,
                                            ),
                                            ' ',
                                        )
                                    });
                                    for (row_idx, row) in galley.rows.iter().enumerate() {
                                        let line_start = *line_starts.get(row_idx).unwrap_or(&0);
                                        let mut indent_cols = 0usize;
                                        let mut k = line_start;
                                        while k < chars_vec.len() {
                                            match chars_vec[k] {
                                                ' ' => {
                                                    indent_cols += 1;
                                                    k += 1;
                                                }
                                                '\t' => {
                                                    indent_cols += tab;
                                                    k += 1;
                                                }
                                                _ => break,
                                            }
                                        }
                                        let levels = indent_cols / tab;
                                        if levels == 0 {
                                            continue;
                                        }
                                        let x0 = origin.x + row.rect.min.x;
                                        let y_top = origin.y + row.rect.min.y;
                                        let y_bot = origin.y + row.rect.max.y;
                                        for level in 1..=levels {
                                            let x = x0 + (level * tab) as f32 * char_w;
                                            ui.painter().line_segment(
                                                [egui::pos2(x, y_top), egui::pos2(x, y_bot)],
                                                egui::Stroke::new(1.0_f32, guide_color),
                                            );
                                        }
                                    }
                                }

                                // Diagnostic indicators (inline squiggles + gutter markers)
                                if !diagnostics_for_file.is_empty() {
                                    let galley = &te_output.galley;
                                    let origin = te_output.galley_pos;
                                    let mut line_starts: Vec<usize> = vec![0];
                                    let mut count = 0usize;
                                    for c in text.chars() {
                                        count += 1;
                                        if c == '\n' {
                                            line_starts.push(count);
                                        }
                                    }
                                    let total_chars = count;
                                    for d in diagnostics_for_file.iter().filter(|_| fold_view.is_none()) {
                                        let line = d.line as usize;
                                        let col = d.col as usize;
                                        let line_start =
                                            *line_starts.get(line).unwrap_or(&total_chars);
                                        let line_end = *line_starts
                                            .get(line + 1)
                                            .unwrap_or(&(total_chars + 1));
                                        let line_end = line_end.saturating_sub(1).min(total_chars); // exclude newline
                                        let start = (line_start + col).min(line_end);
                                        let end = (start + 1).min(line_end).max(start);
                                        let color = match d.severity.as_str() {
                                            "error" => egui::Color32::from_rgb(235, 110, 110),
                                            "warning" => egui::Color32::from_rgb(230, 190, 100),
                                            _ => egui::Color32::from_rgb(130, 170, 230),
                                        };
                                        let cursor_start =
                                            galley.from_ccursor(egui::text::CCursor::new(start));
                                        let cursor_end =
                                            galley.from_ccursor(egui::text::CCursor::new(end));
                                        let r_start = galley.pos_from_cursor(&cursor_start);
                                        let r_end = galley.pos_from_cursor(&cursor_end);
                                        let y = origin.y + r_start.max.y - 2.0;
                                        let x1 = origin.x + r_start.min.x;
                                        let x2 = origin.x + r_end.min.x.max(r_start.min.x + 6.0);
                                        let mut x = x1;
                                        let mut up = true;
                                        while x < x2 {
                                            let nx = (x + 3.0).min(x2);
                                            let y1 = if up { y } else { y + 2.0 };
                                            let y2 = if up { y + 2.0 } else { y };
                                            ui.painter().line_segment(
                                                [egui::pos2(x, y1), egui::pos2(nx, y2)],
                                                egui::Stroke::new(1.0_f32, color),
                                            );
                                            x = nx;
                                            up = !up;
                                        }
                                        let gy = origin.y + r_start.center().y;
                                        ui.painter().circle_filled(
                                            egui::pos2(origin.x - 6.0, gy),
                                            2.5,
                                            color,
                                        );
                                    }
                                }

                                let saved_cursor_idx = self.open_files.get(active)
                                    .map(|f| f.buffer.pos_to_char(f.cursor))
                                    .unwrap_or(0);
                                let cursor_idx = if output.has_focus() {
                                    te_output.cursor_range
                                        .map(|r| r.primary.ccursor.index)
                                        .unwrap_or(saved_cursor_idx)
                                } else {
                                    saved_cursor_idx
                                };
                                if let Some(range) = te_output.cursor_range && output.has_focus() {
                                    self.editor_selection = Some((active, range.as_sorted_char_range()));
                                }
                                if output.changed() || snippet_cursor.is_some() {
                                    let mut final_text = text.clone();
                                    let mut final_cursor = snippet_cursor.unwrap_or(cursor_idx);
                                    if let Some(view) = &fold_view {
                                        if let Some(updated) = view.apply_edit(&source_text, &text) {
                                            let old: Vec<char> = view.text.chars().collect();
                                            let new: Vec<char> = text.chars().collect();
                                            let (edit, inserted) = editor_features::difference(&old, &new);
                                            final_cursor = view.source_index(edit.start) + inserted.chars().count();
                                            final_text = updated;
                                            self.open_files[active].folded.clear();
                                            self.pending_cursor = Some((active, final_cursor));
                                        } else {
                                            final_text = source_text.clone();
                                            final_cursor = source_cursor;
                                            self.status = "Desplegá el bloque para editar las líneas ocultas.".into();
                                            self.pending_cursor = Some((active, source_cursor));
                                        }
                                    } else if let Some((tab, ranges)) = &self.multi && *tab == active {
                                        if let Some((updated, cursors)) = editor_features::repeat_edit(&source_text, &text, ranges) {
                                            final_cursor = cursors[0].start;
                                            final_text = updated;
                                            self.multi = Some((active, cursors));
                                        } else {
                                            self.multi = None;
                                        }
                                    }
                                    editor_action = Some(EditorAction::SyncCursorAndText(final_text, final_cursor));
                                } else if output.has_focus() {
                                    if let Some((tab, ranges)) = &self.multi {
                                        let actual = te_output.cursor_range.map(|r| r.as_sorted_char_range());
                                        if *tab == active && actual.as_ref() != ranges.first() { self.multi = None; }
                                    }
                                    let source_index = if output.has_focus() {
                                        fold_view.as_ref().map_or(cursor_idx, |v| v.source_index(cursor_idx))
                                    } else { source_cursor };
                                    editor_action = Some(EditorAction::SyncCursorAndText(source_text.clone(), source_index));
                                }
                                if !output.changed() && let Some((tab, ranges)) = &self.multi && *tab == active {
                                            for range in ranges.iter().skip(1) {
                                                let galley = &te_output.galley;
                                                let a = galley.from_ccursor(egui::text::CCursor::new(range.start));
                                                let b = galley.from_ccursor(egui::text::CCursor::new(range.end));
                                                let ra = galley.pos_from_cursor(&a).translate(te_output.galley_pos.to_vec2());
                                                let rb = galley.pos_from_cursor(&b).translate(te_output.galley_pos.to_vec2());
                                                let rect = if range.is_empty() { egui::Rect::from_min_size(ra.min, egui::vec2(2.0, ra.height())) }
                                                    else { egui::Rect::from_min_max(ra.min, egui::pos2(rb.left(), ra.bottom())) };
                                                ui.painter().rect_filled(rect, 1, egui::Color32::from_rgba_unmultiplied(112, 181, 255, 85));
                                            }
                                }

                                if !self.lsp.last_completions.is_empty() {
                                    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                                        self.lsp.last_completions.clear();
                                    } else {
                                        let cursor = te_output.galley.from_ccursor(egui::text::CCursor::new(cursor_idx));
                                        let caret = te_output.galley.pos_from_cursor(&cursor).translate(te_output.galley_pos.to_vec2());
                                        let popup_pos = egui::pos2(caret.left().min((ctx.screen_rect().right() - 280.0).max(0.0)), caret.bottom() + 3.0);
                                        let choices = self.lsp.last_completions.clone();
                                        let mut chosen = if accept_completion {
                                            choices.get(self.completion_selected).map(|item| if item.insert_text.is_empty() {
                                                item.label.clone()
                                            } else { item.insert_text.clone() })
                                        } else { None };
                                        egui::Area::new(egui::Id::new("completion_popup"))
                                            .order(egui::Order::Foreground).movable(false).fixed_pos(popup_pos)
                                            .show(ctx, |ui| {
                                                egui::Frame::new().fill(palette::SURFACE).stroke(egui::Stroke::new(1.0_f32, palette::BORDER))
                                                    .inner_margin(6).show(ui, |ui| {
                                                        ui.set_min_width(240.0);
                                                        egui::ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                                                            for (index, item) in choices.iter().take(50).enumerate() {
                                                                let label = if item.detail.is_empty() { item.label.clone() }
                                                                    else { format!("{}  ·  {}", item.label, item.detail) };
                                                                if ui.selectable_label(index == self.completion_selected, label).clicked() {
                                                                    chosen = Some(if item.insert_text.is_empty() { item.label.clone() } else { item.insert_text.clone() });
                                                                }
                                                            }
                                                        });
                                                    });
                                            });
                                        if let Some(insert) = chosen {
                                            let mut chars: Vec<char> = text.chars().collect();
                                            let end = self.completion_anchor
                                                .filter(|(tab, _)| *tab == active)
                                                .map(|(_, index)| index)
                                                .unwrap_or(cursor_idx)
                                                .min(chars.len());
                                            let mut start = end;
                                            while start > 0 && (chars[start-1].is_alphanumeric() || chars[start-1] == '_') { start -= 1; }
                                            let mut replace_end = end;
                                            while replace_end < chars.len() && (chars[replace_end].is_alphanumeric() || chars[replace_end] == '_') {
                                                replace_end += 1;
                                            }
                                            chars.splice(start..replace_end, insert.chars());
                                            let next_cursor = start + insert.chars().count();
                                            self.pending_cursor = Some((active, next_cursor));
                                            editor_action = Some(EditorAction::SyncCursorAndText(chars.into_iter().collect(), next_cursor));
                                            self.lsp.last_completions.clear();
                                            self.completion_anchor = None;
                                        }
                                    }
                                }

                                if output.has_focus() {
                                    // handle Ctrl+Z/Y manually
                                    let (undo, redo) = ctx.input(|i| {
                                        let ctrl = i.modifiers.command || i.modifiers.ctrl;
                                        (
                                            ctrl && i.key_pressed(egui::Key::Z)
                                                && !i.modifiers.shift,
                                            (ctrl && i.key_pressed(egui::Key::Y))
                                                || (ctrl
                                                    && i.modifiers.shift
                                                    && i.key_pressed(egui::Key::Z)),
                                        )
                                    });
                                    if undo {
                                        editor_action = Some(EditorAction::Undo);
                                    }
                                    if redo {
                                        editor_action = Some(EditorAction::Redo);
                                    }
                                }
                            });
                        });

                    // apply editor action
                    if let Some(action) = editor_action {
                        let f = &mut self.open_files[active];
                        match action {
                            EditorAction::SyncCursorAndText(new_text, cursor_idx) => {
                                if new_text != f.buffer.text() {
                                    self.commit_text(active, new_text, cursor_idx);
                                } else {
                                    let idx = cursor_idx.min(f.buffer.len_chars());
                                    f.cursor = f.buffer.char_to_pos(idx);
                                    f.desired_col = f.cursor.col;
                                }
                            }
                            EditorAction::Undo => {
                                let before = f.buffer.text();
                                f.apply_undo();
                                if before != f.buffer.text() {
                                    let lang = f.language.clone();
                                    let path = f.path.clone();
                                    let text2 = f.buffer.text();
                                    if let (Some(root), Some(path)) =
                                        (self.workspace_root.clone(), path)
                                    {
                                        self.lsp.did_change(
                                            &lang,
                                            &root,
                                            &path,
                                            &text2,
                                            &self.config,
                                        );
                                    }
                                }
                            }
                            EditorAction::Redo => {
                                let before = f.buffer.text();
                                f.apply_redo();
                                if before != f.buffer.text() {
                                    let lang = f.language.clone();
                                    let path = f.path.clone();
                                    let text2 = f.buffer.text();
                                    if let (Some(root), Some(path)) =
                                        (self.workspace_root.clone(), path)
                                    {
                                        self.lsp.did_change(
                                            &lang,
                                            &root,
                                            &path,
                                            &text2,
                                            &self.config,
                                        );
                                    }
                                }
                            }
                        }
                    }
                });

                // handle pending scroll-to-line
                if let Some(line) = scroll_to {
                    // best-effort: just set cursor; scroll area can't be programmatically scrolled easily here
                    let f = &mut self.open_files[active];
                    f.cursor = f.buffer.clamp_pos(Position::new(line, 0));
                    self.pending_cursor = Some((active, f.buffer.pos_to_char(f.cursor)));
                    f.scroll_to_line = None;
                }
            });

            });
        if self.show_beta_notice {
            let mut dismiss = false;
            egui::Window::new("Lorkhan Codet · Beta")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.set_max_width(380.0);
                    ui.label(egui::RichText::new("Estás usando una versión beta").strong().size(20.0));
                    ui.add_space(8.0);
                    ui.label("Lorkhan Codet sigue en desarrollo. Algunas funciones pueden cambiar o presentar errores. Guardá una copia de tus proyectos importantes.");
                    ui.add_space(12.0);
                    if ui.button("Entendido").clicked() { dismiss = true; }
                });
            if dismiss {
                self.show_beta_notice = false;
            }
        }
        // settings window
        if self.show_settings {
            let mut close = false;
            let mut save = false;
            egui::Window::new("Configuración")
                .collapsible(false)
                .resizable(true)
                .default_width(560.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(
                        egui::RichText::new("Apariencia y comportamiento")
                            .size(UI_LABEL)
                            .strong()
                            .color(egui::Color32::from_rgb(220, 226, 234)),
                    );
                    ui.add_space(8.0);
                    egui::Grid::new("settings_grid")
                        .num_columns(2)
                        .spacing([20.0, 8.0])
                        .show(ui, |ui| {
                            ui.label("Fuente del editor");
                            ui.add(
                                egui::DragValue::new(&mut self.config.font_size)
                                    .range(12.0..=32.0)
                                    .speed(0.1),
                            );
                            ui.end_row();
                            ui.label("Escala de interfaz");
                            ui.add(
                                egui::DragValue::new(&mut self.config.ui_scale)
                                    .range(0.75..=1.5)
                                    .speed(0.01),
                            );
                            ui.end_row();
                            ui.label("Escala de pantalla");
                            ui.label(format!(
                                "{:.0}%",
                                ctx.native_pixels_per_point().unwrap_or(1.0) * 100.0
                            ));
                            ui.end_row();
                            ui.label("Escala efectiva");
                            ui.label(format!("{:.0}%", ctx.pixels_per_point() * 100.0));
                            ui.end_row();
                            ui.label("Minimapa");
                            ui.checkbox(&mut self.config.minimap, "Mostrar");
                            ui.end_row();
                            for (label, binding) in [
                                ("Dividir editor", &mut self.config.keybindings.split),
                                (
                                    "Siguiente coincidencia",
                                    &mut self.config.keybindings.next_occurrence,
                                ),
                                (
                                    "Todas las coincidencias",
                                    &mut self.config.keybindings.all_occurrences,
                                ),
                            ] {
                                ui.label(label);
                                ui.add(egui::TextEdit::singleline(binding).desired_width(160.0));
                                ui.end_row();
                            }
                            ui.label("Tamaño de tab");
                            ui.add(egui::DragValue::new(&mut self.config.tab_size).range(2..=8));
                            ui.end_row();
                            ui.label("Autosave (segundos)");
                            ui.add(
                                egui::DragValue::new(&mut self.config.autosave_seconds)
                                    .range(1..=120),
                            );
                            ui.end_row();
                            ui.label("Comando de ejecución");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.config.run_command)
                                    .desired_width(300.0)
                                    .hint_text("cargo check"),
                            );
                            ui.end_row();
                        });
                    ui.add_space(8.0);
                    ui.checkbox(&mut self.config.autosave, "Guardar automáticamente");
                    ui.checkbox(&mut self.config.line_numbers, "Mostrar números de línea");
                    ui.checkbox(
                        &mut self.config.highlight_current_line,
                        "Resaltar línea actual",
                    );
                    ui.checkbox(
                        &mut self.config.match_brackets,
                        "Resaltar paréntesis/llaves coincidentes",
                    );
                    ui.checkbox(&mut self.config.indent_guides, "Guías de indentación");
                    ui.checkbox(
                        &mut self.config.restore_session,
                        "Restaurar sesión al abrir",
                    );
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("LSP (comandos por lenguaje)")
                            .size(UI_LABEL)
                            .color(egui::Color32::from_rgb(180, 188, 198)),
                    );
                    ui.add_space(6.0);
                    egui::Grid::new("lsp_grid")
                        .num_columns(2)
                        .spacing([20.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Rust (rust-analyzer)");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.config.lsp.rust_analyzer)
                                    .desired_width(280.0),
                            );
                            ui.end_row();
                            ui.label("TS/JS");
                            ui.add(
                                egui::TextEdit::singleline(
                                    &mut self.config.lsp.typescript_language_server,
                                )
                                .desired_width(280.0),
                            );
                            ui.end_row();
                            ui.label("Python (pylsp)");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.config.lsp.pylsp)
                                    .desired_width(280.0),
                            );
                            ui.end_row();
                            ui.label("Go (gopls)");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.config.lsp.gopls)
                                    .desired_width(280.0),
                            );
                            ui.end_row();
                            ui.label("C/C++ (clangd)");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.config.lsp.clangd)
                                    .desired_width(280.0),
                            );
                            ui.end_row();
                            for (label, command) in [
                                ("HTML", &mut self.config.lsp.html_language_server),
                                ("CSS", &mut self.config.lsp.css_language_server),
                                ("JSON", &mut self.config.lsp.json_language_server),
                                ("YAML", &mut self.config.lsp.yaml_language_server),
                            ] {
                                ui.label(label);
                                ui.add(egui::TextEdit::singleline(command).desired_width(280.0));
                                ui.end_row();
                            }
                        });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Restablecer escala al 100%").clicked() {
                            self.config.ui_scale = 1.0;
                        }
                        if ui.button("Guardar configuración").clicked() {
                            save = true;
                            close = true;
                        }
                        if ui.button("Cerrar").clicked() {
                            close = true;
                        }
                        ui.label(
                            egui::RichText::new("Archivo: ~/.config/codet/config.toml")
                                .size(UI_LABEL)
                                .color(egui::Color32::from_rgb(120, 130, 142)),
                        );
                    });
                });
            if save
                && [
                    &self.config.keybindings.split,
                    &self.config.keybindings.next_occurrence,
                    &self.config.keybindings.all_occurrences,
                ]
                .iter()
                .any(|binding| editor_features::parse_binding(binding).is_none())
            {
                self.status = "Atajo inválido. Usá, por ejemplo, Ctrl+Shift+L.".into();
                self.show_settings = true;
            } else if save {
                apply_theme(ctx, &self.config);
                self.status = match self.config.save() {
                    Ok(()) => "Configuración guardada".into(),
                    Err(error) => format!("No se pudo guardar la configuración: {error}"),
                };
            }
            if close
                && (!save
                    || [
                        &self.config.keybindings.split,
                        &self.config.keybindings.next_occurrence,
                        &self.config.keybindings.all_occurrences,
                    ]
                    .iter()
                    .all(|binding| editor_features::parse_binding(binding).is_some()))
            {
                self.show_settings = false;
            }
        }

        // quick open modal
        if self.show_quick_open {
            let mut close = false;
            let mut open_path: Option<PathBuf> = None;
            egui::Window::new("Apertura rápida (Ctrl+P)")
                .collapsible(false)
                .resizable(true)
                .default_width(500.0)
                .anchor(egui::Align2::CENTER_TOP, [0.0, 80.0])
                .show(ctx, |ui| {
                    if ui.link("Abrir paleta de comandos · Ctrl+Shift+P").clicked() {
                        close = true;
                        self.palette_query.clear();
                        self.show_palette = true;
                    }
                    ui.add(
                        egui::TextEdit::singleline(&mut self.quick_open_query)
                            .hint_text("Nombre de archivo...")
                            .desired_width(f32::INFINITY),
                    );
                    let q = self.quick_open_query.to_lowercase();
                    let filtered: Vec<PathBuf> = self
                        .quick_open_files
                        .iter()
                        .filter(|p| {
                            q.is_empty() || p.display().to_string().to_lowercase().contains(&q)
                        })
                        .take(30)
                        .cloned()
                        .collect();
                    egui::ScrollArea::vertical()
                        .max_height(300.0)
                        .show(ui, |ui| {
                            for p in &filtered {
                                let label = if let Some(root) = &self.workspace_root {
                                    p.strip_prefix(root).unwrap_or(p).display().to_string()
                                } else {
                                    p.display().to_string()
                                };
                                if ui.selectable_label(false, label).clicked() {
                                    open_path = Some(p.clone());
                                    close = true;
                                }
                            }
                        });
                    if ui.button("Cerrar").clicked() {
                        close = true;
                    }
                });
            if let Some(p) = open_path {
                let _ = self.open_file(p);
            }
            if close {
                self.show_quick_open = false;
            }
        }

        // command palette
        if self.show_palette {
            let mut close = false;
            let mut action: Option<&str> = None;
            egui::Window::new("Paleta de comandos (Ctrl+Shift+P)")
                .collapsible(false)
                .resizable(true)
                .default_width(520.0)
                .anchor(egui::Align2::CENTER_TOP, [0.0, 80.0])
                .show(ctx, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.palette_query)
                            .hint_text("Comando...")
                            .desired_width(f32::INFINITY),
                    );
                    let commands = [
                        ("file.new", "Archivo: Nuevo"),
                        ("file.open", "Archivo: Abrir archivo"),
                        ("file.openFolder", "Archivo: Abrir carpeta"),
                        ("file.save", "Archivo: Guardar"),
                        ("file.saveAs", "Archivo: Guardar como"),
                        ("file.closeTab", "Archivo: Cerrar pestaña"),
                        ("edit.find", "Editar: Buscar/Reemplazar"),
                        ("edit.gotoLine", "Editar: Ir a línea"),
                        ("edit.format", "Editar: Formatear documento"),
                        ("view.quickOpen", "Ver: Apertura rápida"),
                        ("view.terminal", "Ver: Terminal"),
                        ("view.split", "Ver: Alternar editor dividido"),
                        ("view.minimap", "Ver: Alternar minimapa"),
                        ("edit.fold", "Editar: Plegar bloque actual"),
                        ("edit.unfold", "Editar: Desplegar todos los bloques"),
                        ("git.refresh", "Git: Actualizar estado"),
                        ("app.saveSession", "App: Guardar sesión"),
                    ];
                    let q = self.palette_query.to_lowercase();
                    egui::ScrollArea::vertical()
                        .max_height(300.0)
                        .show(ui, |ui| {
                            for (id, label) in commands.iter() {
                                if (q.is_empty() || label.to_lowercase().contains(&q))
                                    && ui.selectable_label(false, *label).clicked()
                                {
                                    action = Some(*id);
                                    close = true;
                                }
                            }
                        });
                    if ui.button("Cerrar").clicked() {
                        close = true;
                    }
                });
            if let Some(id) = action {
                match id {
                    "file.new" => {
                        self.create_file();
                    }
                    "file.open" => {
                        if let Some(p) = rfd::FileDialog::new().pick_file() {
                            let _ = self.open_file(p);
                        }
                    }
                    "file.openFolder" => {
                        if let Some(p) = rfd::FileDialog::new().pick_folder() {
                            self.open_workspace(p);
                        }
                    }
                    "file.save" => self.save_active(),
                    "file.saveAs" => self.save_active_as(),
                    "file.closeTab" => {
                        if let Some(t) = self.active_tab_checked() {
                            self.close_tab(t);
                        }
                    }
                    "edit.find" => self.show_search = true,
                    "edit.gotoLine" => self.show_goto_line = true,
                    "edit.format" => self.format_active(),
                    "view.quickOpen" => {
                        if let Some(root) = &self.workspace_root {
                            self.quick_open_files = list_files_recursive(root);
                        }
                        self.show_quick_open = true;
                        self.quick_open_query.clear();
                    }
                    "view.split" => {
                        self.split_tab = if self.split_tab.is_some() {
                            None
                        } else {
                            self.active_tab_checked()
                        };
                    }
                    "view.minimap" => {
                        self.config.minimap = !self.config.minimap;
                    }
                    "edit.fold" => {
                        if let Some(tab) = self.active_tab_checked() {
                            let file = &mut self.open_files[tab];
                            let regions = editor_features::fold_regions(&file.buffer.text());
                            let line = file.cursor.line;
                            if let Some(region) = regions
                                .iter()
                                .rev()
                                .find(|r| r.start_line <= line && line < r.end_line)
                            {
                                if !file.folded.remove(&region.start_line) {
                                    file.folded.insert(region.start_line);
                                }
                                self.pending_cursor =
                                    Some((tab, file.buffer.line_start_char(region.start_line)));
                            } else {
                                self.status = "No hay un bloque plegable en esta línea".into();
                            }
                        }
                    }
                    "edit.unfold" => {
                        if let Some(tab) = self.active_tab_checked() {
                            self.open_files[tab].folded.clear();
                        }
                    }
                    "view.terminal" => {
                        self.show_bottom_panel = true;
                        self.bottom_panel = PanelTab::Terminal;
                    }
                    "git.refresh" => {
                        self.refresh_git_status();
                        self.sidebar_mode = SidebarMode::Git;
                        self.show_sidebar = true;
                    }
                    "app.saveSession" => {
                        self.save_session();
                        self.status = "Sesión guardada".into();
                    }
                    _ => {}
                }
            }
            if close {
                self.show_palette = false;
            }
        }

        // rename dialog
        if self.show_rename {
            egui::Window::new("Renombrar símbolo (F2)").collapsible(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label("Nuevo nombre:");
                ui.add(egui::TextEdit::singleline(&mut self.rename_text).desired_width(260.0));
                ui.horizontal(|ui| {
                    if ui.button("Renombrar").clicked() { self.request_rename_at_cursor(); }
                    if ui.button("Cancelar").clicked() { self.show_rename = false; }
                });
                ui.label("Nota: la aplicación de edits de rename LSP depende del servidor; el estado se muestra en la barra inferior.");
            });
        }

        // hover panel
        if self.show_hover_panel
            && let Some(hover) = self.lsp.last_hover.clone()
        {
            egui::Window::new("Hover / Documentación")
                .collapsible(true)
                .resizable(true)
                .default_width(520.0)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(300.0)
                        .show(ui, |ui| {
                            ui.label(hover);
                        });
                    if ui.button("Cerrar").clicked() {
                        self.show_hover_panel = false;
                    }
                });
        }

        // confirm close dialog
        if let Some(idx) = self.confirm_close_tab {
            let name = self
                .open_files
                .get(idx)
                .map(|f| f.name.clone())
                .unwrap_or_default();
            egui::Window::new("Cambios sin guardar")
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(format!("'{name}' tiene cambios sin guardar."));
                    ui.horizontal(|ui| {
                        if ui.button("Guardar").clicked() {
                            let old = self.active_tab;
                            self.active_tab = idx;
                            self.save_active();
                            self.active_tab = old;
                            self.confirm_close_tab = None;
                            self.do_close_tab(idx);
                        }
                        if ui.button("Descartar").clicked() {
                            self.confirm_close_tab = None;
                            self.do_close_tab(idx);
                        }
                        if ui.button("Cancelar").clicked() {
                            self.confirm_close_tab = None;
                        }
                    });
                });
        }

        // periodic repaint for watcher/autosave
        ctx.request_repaint_after(Duration::from_millis(500));
    }
}

impl eframe::App for CodetApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_session();
    }
}

enum EditorAction {
    SyncCursorAndText(String, usize),
    Undo,
    Redo,
}

impl CodetApp {
    fn do_search(&mut self, jump_next: bool) {
        let Some(tab) = self.active_tab_checked() else {
            return;
        };
        let q = self.search_query.clone();
        if q.is_empty() {
            self.search_status = "Vacío".into();
            return;
        }
        let opts = SearchOptions {
            case_sensitive: self.search_case_sensitive,
        };
        let matches = find_in_buffer(&self.open_files[tab].buffer, &q, &opts);
        if matches.is_empty() {
            self.search_status = "Sin coincidencias".into();
            return;
        }
        self.search_status = format!("{} coincidencias", matches.len());
        if jump_next {
            let cur = self.open_files[tab]
                .buffer
                .pos_to_char(self.open_files[tab].cursor);
            let next = matches
                .iter()
                .find(|m| m.start_char > cur)
                .or_else(|| matches.first());
            if let Some(m) = next {
                let pos = self.open_files[tab].buffer.char_to_pos(m.start_char);
                self.open_files[tab].cursor = pos;
                self.open_files[tab].desired_col = pos.col;
                self.open_files[tab].scroll_to_line = Some(pos.line);
            }
        }
    }
}

fn matching_bracket(ch: char) -> Option<char> {
    match ch {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        ')' => Some('('),
        ']' => Some('['),
        '}' => Some('{'),
        _ => None,
    }
}

fn find_matching_bracket(chars: &[char], idx: usize, ch: char, target: char) -> Option<usize> {
    let forward = matches!(ch, '(' | '[' | '{');
    if forward {
        let mut depth = 0i32;
        let mut i = idx;
        while i < chars.len() {
            let c = chars[i];
            if c == ch {
                depth += 1;
            } else if c == target {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            i += 1;
        }
    } else {
        let mut depth = 0i32;
        let mut i: isize = idx as isize;
        while i >= 0 {
            let c = chars[i as usize];
            if c == ch {
                depth += 1;
            } else if c == target {
                depth -= 1;
                if depth == 0 {
                    return Some(i as usize);
                }
            }
            i -= 1;
        }
    }
    None
}

fn folded_highlights(
    source: &str,
    view: &editor_features::FoldView,
    spans: &[syntax::HighlightSpan],
) -> Vec<syntax::HighlightSpan> {
    let source_bytes: Vec<_> = source
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(source.len()))
        .collect();
    let display_bytes: Vec<_> = view
        .text
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(view.text.len()))
        .collect();
    spans
        .iter()
        .filter_map(|span| {
            let start = source_bytes.binary_search(&span.start_byte).ok()?;
            let end = source_bytes.binary_search(&span.end_byte).ok()?;
            let a = view.display_index(start);
            let b = view.display_index(end);
            if a >= b
                || view.source_index(a) != start
                || view.source_index(b) != end
                || view.protected.iter().any(|p| a < p.end && b > p.start)
            {
                return None;
            }
            Some(syntax::HighlightSpan {
                start_byte: *display_bytes.get(a)?,
                end_byte: *display_bytes.get(b)?,
                kind: span.kind,
            })
        })
        .collect()
}

struct LayoutOptions {
    font_size: f32,
    current_line: usize,
    highlight_current: bool,
    match_brackets: bool,
    cursor_char: usize,
}

fn syntax_highlight_layout(
    text: &str,
    lang: &str,
    options: LayoutOptions,
    syntax_spans: &[syntax::HighlightSpan],
) -> egui::text::LayoutJob {
    let LayoutOptions {
        font_size,
        current_line,
        highlight_current,
        match_brackets,
        cursor_char,
    } = options;
    let mut job = egui::text::LayoutJob::default();
    let font_id = egui::FontId::new(font_size, egui::FontFamily::Monospace);
    let default_color = egui::Color32::from_rgb(212, 212, 212);
    let comment_color = egui::Color32::from_rgb(128, 151, 140);
    let string_color = egui::Color32::from_rgb(165, 195, 159);
    let keyword_color = egui::Color32::from_rgb(123, 170, 222);
    let number_color = egui::Color32::from_rgb(201, 172, 139);
    let fn_color = egui::Color32::from_rgb(220, 195, 142);
    let type_color = egui::Color32::from_rgb(125, 192, 181);

    let keywords: &[&str] = match lang {
        "rust" => &[
            "fn", "let", "mut", "pub", "struct", "enum", "impl", "trait", "use", "mod", "if",
            "else", "match", "for", "while", "loop", "return", "self", "Self", "super", "crate",
            "where", "async", "await", "move", "ref", "in", "as", "const", "static", "type",
            "unsafe", "extern", "break", "continue", "true", "false",
        ],
        "javascript" | "typescript" | "tsx" => &[
            "function",
            "const",
            "let",
            "var",
            "return",
            "if",
            "else",
            "for",
            "while",
            "switch",
            "case",
            "break",
            "continue",
            "new",
            "class",
            "extends",
            "import",
            "from",
            "export",
            "default",
            "async",
            "await",
            "try",
            "catch",
            "throw",
            "true",
            "false",
            "null",
            "undefined",
            "this",
            "type",
            "interface",
            "implements",
            "public",
            "private",
            "readonly",
        ],
        "python" => &[
            "def", "class", "import", "from", "as", "if", "elif", "else", "for", "while", "return",
            "try", "except", "finally", "with", "lambda", "True", "False", "None", "and", "or",
            "not", "in", "is", "pass", "break", "continue", "yield", "async", "await", "raise",
        ],
        "c" | "cpp" => &[
            "int",
            "char",
            "float",
            "double",
            "void",
            "if",
            "else",
            "for",
            "while",
            "return",
            "struct",
            "class",
            "public",
            "private",
            "protected",
            "include",
            "define",
            "typedef",
            "const",
            "static",
            "switch",
            "case",
            "break",
            "continue",
            "new",
            "delete",
            "true",
            "false",
            "nullptr",
            "auto",
            "namespace",
            "using",
            "template",
            "typename",
        ],
        "go" => &[
            "func",
            "package",
            "import",
            "var",
            "const",
            "type",
            "struct",
            "interface",
            "if",
            "else",
            "for",
            "range",
            "return",
            "switch",
            "case",
            "default",
            "go",
            "defer",
            "chan",
            "map",
            "make",
            "nil",
            "true",
            "false",
        ],
        _ => &[],
    };

    let chars: Vec<char> = text.chars().collect();
    let mut byte_of_char: Vec<usize> = Vec::with_capacity(chars.len() + 1);
    let mut bacc = 0usize;
    for c in &chars {
        byte_of_char.push(bacc);
        bacc += c.len_utf8();
    }
    byte_of_char.push(bacc);

    let span_kind_at = |char_idx: usize| -> Option<syntax::HighlightKind> {
        let byte = *byte_of_char.get(char_idx).unwrap_or(&bacc);
        for sp in syntax_spans.iter() {
            if byte >= sp.start_byte && byte < sp.end_byte {
                return Some(sp.kind);
            }
            if sp.start_byte > byte {
                break;
            }
        }
        None
    };

    let mut bracket_match_idx: Option<usize> = None;
    if match_brackets {
        let at = cursor_char.min(chars.len());
        let candidates = if at < chars.len() {
            vec![at, at.saturating_sub(1)]
        } else {
            vec![at.saturating_sub(1)]
        };
        for ci in candidates {
            if let Some(chc) = chars.get(ci)
                && let Some(target) = matching_bracket(*chc)
                && let Some(found) = find_matching_bracket(&chars, ci, *chc, target)
            {
                bracket_match_idx = Some(found);
                break;
            }
        }
    }

    // Token/highlight rendering (tree-sitter spans when available, tokenizer fallback)
    let mut i = 0;
    let mut line_idx = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        let bg = if highlight_current && line_idx == current_line {
            Some(egui::Color32::from_rgb(42, 48, 58))
        } else {
            None
        };
        let is_bracket_match = bracket_match_idx == Some(i);
        let bracket_bg = if is_bracket_match {
            Some(egui::Color32::from_rgb(70, 78, 62))
        } else {
            None
        };

        if ch == '\n' {
            job.append(
                "\n",
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: default_color,
                    background: bg.unwrap_or_default(),
                    ..Default::default()
                },
            );
            i += 1;
            line_idx += 1;
            continue;
        }

        // Comments/strings/numbers via simple scan (works even without tree-sitter)
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            let start = i;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            job.append(
                &s,
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: comment_color,
                    background: bg.unwrap_or_default(),
                    ..Default::default()
                },
            );
            continue;
        }
        if ch == '#' && lang == "python" {
            let start = i;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            job.append(
                &s,
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: comment_color,
                    background: bg.unwrap_or_default(),
                    ..Default::default()
                },
            );
            continue;
        }
        if ch == '"' || ch == '\'' {
            let quote = ch;
            let start = i;
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' {
                    i = (i + 2).min(chars.len());
                    continue;
                }
                if chars[i] == quote {
                    i += 1;
                    break;
                }
                if chars[i] == '\n' {
                    break;
                }
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            job.append(
                &s,
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: string_color,
                    background: bg.unwrap_or_default(),
                    ..Default::default()
                },
            );
            continue;
        }
        if ch.is_ascii_digit() {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '.' || chars[i] == '_')
            {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            job.append(
                &s,
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: number_color,
                    background: bg.unwrap_or_default(),
                    ..Default::default()
                },
            );
            continue;
        }
        if ch.is_alphabetic() || ch == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            let ts_kind = span_kind_at(start);
            let color = match ts_kind {
                Some(syntax::HighlightKind::Keyword) => keyword_color,
                Some(syntax::HighlightKind::Function) => fn_color,
                Some(syntax::HighlightKind::Type) => type_color,
                Some(syntax::HighlightKind::Constant) => number_color,
                Some(syntax::HighlightKind::Property) => egui::Color32::from_rgb(156, 220, 254),
                Some(syntax::HighlightKind::Comment) => comment_color,
                Some(syntax::HighlightKind::String) => string_color,
                Some(syntax::HighlightKind::Number) => number_color,
                None => {
                    if keywords.contains(&s.as_str()) {
                        keyword_color
                    } else if s.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) {
                        type_color
                    } else if i < chars.len() && chars[i] == '(' {
                        fn_color
                    } else {
                        default_color
                    }
                }
            };
            job.append(
                &s,
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color,
                    background: bg.unwrap_or_default(),
                    ..Default::default()
                },
            );
            continue;
        }
        if ch == '(' || ch == ')' || ch == '{' || ch == '}' || ch == '[' || ch == ']' {
            let mut s = String::new();
            s.push(ch);
            let color = if match_brackets {
                egui::Color32::from_rgb(220, 190, 110)
            } else {
                default_color
            };
            job.append(
                &s,
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color,
                    background: bracket_bg.or(bg).unwrap_or_default(),
                    ..Default::default()
                },
            );
            i += 1;
            continue;
        }
        // whitespace / other
        let start = i;
        i += 1;
        let s: String = chars[start..i].iter().collect();
        // Use tree-sitter span for punctuation/operators when available
        let ts_kind = span_kind_at(start);
        let color = match ts_kind {
            Some(syntax::HighlightKind::Comment) => comment_color,
            Some(syntax::HighlightKind::String) => string_color,
            Some(syntax::HighlightKind::Number) => number_color,
            Some(syntax::HighlightKind::Keyword) => keyword_color,
            Some(syntax::HighlightKind::Function) => fn_color,
            Some(syntax::HighlightKind::Type) => type_color,
            Some(syntax::HighlightKind::Constant) => number_color,
            Some(syntax::HighlightKind::Property) => egui::Color32::from_rgb(156, 220, 254),
            None => default_color,
        };
        job.append(
            &s,
            0.0,
            egui::TextFormat {
                font_id: font_id.clone(),
                color,
                background: bg.unwrap_or_default(),
                ..Default::default()
            },
        );
    }
    job
}

fn lsp_pos_to_char(text: &str, line: usize, col_utf16: usize) -> usize {
    // Best-effort: treat col as character offset in line (common for ASCII). Good enough for v1.
    let mut char_idx = 0usize;
    for (i, l) in text.split_inclusive('\n').enumerate() {
        let line_text = l.to_string();
        let line_len_chars = line_text.chars().count();
        // remove line ending for col clamp but keep char count for next line start
        let mut trimmed = line_text;
        if trimmed.ends_with('\n') {
            trimmed.pop();
            if trimmed.ends_with('\r') {
                trimmed.pop();
            }
        }
        let trimmed_len = trimmed.chars().count();
        if i == line {
            let col = col_utf16.min(trimmed_len);
            return char_idx + col;
        }
        char_idx += line_len_chars;
        if !l.ends_with('\n') {
            // last line
        }
    }
    text.chars().count()
}

#[cfg(test)]
mod ui_tests {
    use super::*;

    #[test]
    fn interface_scale_is_independent_of_native_dpi() {
        let ctx = egui::Context::default();
        for native_scale in [1.0, 2.0, 1.5, 3.0, 1.0] {
            for requested_scale in [1.0, 1.25] {
                let mut effective_scale = 0.0;
                for _ in 0..3 {
                    let mut input = egui::RawInput::default();
                    input
                        .viewports
                        .get_mut(&egui::ViewportId::ROOT)
                        .unwrap()
                        .native_pixels_per_point = Some(native_scale);
                    let output = ctx.run(input, |ctx| sync_ui_scale(ctx, requested_scale));
                    effective_scale = output.pixels_per_point;
                }
                assert!(
                    (effective_scale - requested_scale).abs() < 0.001,
                    "native={native_scale}, requested={requested_scale}, effective={effective_scale}"
                );
            }
        }
    }

    fn frame(
        ctx: &egui::Context,
        app: &mut CodetApp,
        events: Vec<egui::Event>,
        modifiers: egui::Modifiers,
    ) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            events,
            modifiers,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| app.render(ctx));
    }

    #[test]
    fn new_file_accepts_typing_without_a_click() {
        let ctx = egui::Context::default();
        let mut app = CodetApp::empty(Config::default());
        app.open_files.push(OpenFile::untitled());
        frame(&ctx, &mut app, vec![], egui::Modifiers::NONE);
        let mods = egui::Modifiers::COMMAND;
        frame(
            &ctx,
            &mut app,
            vec![egui::Event::Key {
                key: egui::Key::N,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: mods,
            }],
            mods,
        );
        frame(&ctx, &mut app, vec![], egui::Modifiers::NONE);
        frame(
            &ctx,
            &mut app,
            vec![egui::Event::Text("hello".into())],
            egui::Modifiers::NONE,
        );
        assert_eq!(app.open_files[app.active_tab].buffer.text(), "hello");
    }

    #[test]
    fn multiple_selections_edit_together() {
        let ctx = egui::Context::default();
        let mut app = CodetApp::empty(Config::default());
        let mut file = OpenFile::untitled();
        file.buffer = TextBuffer::from_text("foo foo foo");
        file.cursor = Position::new(0, 1);
        app.open_files.push(file);
        app.pending_cursor = Some((0, 1));
        frame(&ctx, &mut app, vec![], egui::Modifiers::NONE);
        frame(&ctx, &mut app, vec![], egui::Modifiers::NONE);
        let mods = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
        frame(
            &ctx,
            &mut app,
            vec![egui::Event::Key {
                key: egui::Key::L,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: mods,
            }],
            mods,
        );
        assert_eq!(app.multi.as_ref().map(|(_, ranges)| ranges.len()), Some(3));
        frame(
            &ctx,
            &mut app,
            vec![egui::Event::Text("bar".into())],
            egui::Modifiers::NONE,
        );
        assert_eq!(app.open_files[0].buffer.text(), "bar bar bar");
        app.open_files[0].apply_undo();
        assert_eq!(app.open_files[0].buffer.text(), "foo foo foo");
    }

    #[test]
    fn folded_edit_preserves_hidden_lines() {
        let ctx = egui::Context::default();
        let mut app = CodetApp::empty(Config::default());
        let mut file = OpenFile::untitled();
        file.buffer = TextBuffer::from_text("fn f() {\n    hidden();\n}\nnext");
        file.folded.insert(0);
        app.open_files.push(file);
        app.pending_cursor = Some((0, 0));
        frame(&ctx, &mut app, vec![], egui::Modifiers::NONE);
        frame(&ctx, &mut app, vec![], egui::Modifiers::NONE);
        frame(
            &ctx,
            &mut app,
            vec![egui::Event::Text("// ".into())],
            egui::Modifiers::NONE,
        );
        assert_eq!(
            app.open_files[0].buffer.text(),
            "// fn f() {\n    hidden();\n}\nnext"
        );
        assert!(app.open_files[0].folded.is_empty());
    }

    #[test]
    fn split_editor_changes_shared_buffer() {
        let ctx = egui::Context::default();
        let mut app = CodetApp::empty(Config::default());
        let mut file = OpenFile::untitled();
        file.buffer = TextBuffer::from_text("hello");
        app.open_files.push(file);
        app.split_tab = Some(0);
        frame(&ctx, &mut app, vec![], egui::Modifiers::NONE);
        let id = egui::Id::new(("split_text", 0usize));
        let mut state = egui::TextEdit::load_state(&ctx, id).unwrap_or_default();
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::one(
                egui::text::CCursor::new(5),
            )));
        egui::TextEdit::store_state(&ctx, id, state);
        ctx.memory_mut(|m| m.request_focus(id));
        frame(&ctx, &mut app, vec![], egui::Modifiers::NONE);
        frame(
            &ctx,
            &mut app,
            vec![egui::Event::Text("!".into())],
            egui::Modifiers::NONE,
        );
        assert_eq!(app.open_files[0].buffer.text(), "hello!");
    }

    #[test]
    fn split_and_minimap_render_together() {
        let ctx = egui::Context::default();
        let mut app = CodetApp::empty(Config::default());
        let mut file = OpenFile::untitled();
        file.buffer = TextBuffer::from_text("hello");
        app.open_files.push(file);
        app.split_tab = Some(0);
        app.config.minimap = true;
        frame(&ctx, &mut app, vec![], egui::Modifiers::NONE);
        assert_eq!(app.split_tab, Some(0));
    }

    #[test]
    fn snippet_expands_in_editor() {
        let ctx = egui::Context::default();
        let mut app = CodetApp::empty(Config::default());
        let mut file = OpenFile::untitled();
        file.buffer = TextBuffer::from_text("div");
        file.language = "html".into();
        file.cursor = Position::new(0, 3);
        app.open_files.push(file);
        app.pending_cursor = Some((0, 3));
        frame(&ctx, &mut app, vec![], egui::Modifiers::NONE);
        frame(&ctx, &mut app, vec![], egui::Modifiers::NONE);
        frame(
            &ctx,
            &mut app,
            vec![egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            egui::Modifiers::NONE,
        );
        assert_eq!(app.open_files[0].buffer.text(), "<div></div>");
    }

    #[test]
    fn workspace_renders_at_desktop_sizes() {
        for size in [
            egui::vec2(800.0, 500.0),
            egui::vec2(1280.0, 800.0),
            egui::vec2(1920.0, 1080.0),
        ] {
            let ctx = egui::Context::default();
            let config = Config::default();
            apply_theme(&ctx, &config);
            let mut app = CodetApp::empty(config);
            app.open_files.push(OpenFile::untitled());
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                    ..Default::default()
                };
                let output = ctx.run(input, |ctx| app.render(ctx));
                assert!(!output.shapes.is_empty());
                assert!(app.show_sidebar && !app.show_bottom_panel);
                assert_eq!(app.open_files.len(), 1);
            }
        }
    }
}
