//! Terminal integrada real basada en PTY (`portable-pty`) con emulación VT
//! (`vt100`). Reemplaza al antiguo ejecutor de comandos one-shot.

use crate::theme::palette;
use eframe::egui;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::io::{Read, Write};
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};

const SCROLLBACK_LINES: usize = 2000;
const TERMINAL_FONT_SIZE: f32 = 13.0;
const MAX_BYTES_PER_POLL: usize = 256 * 1024;

/// Shell efectiva: la configurada por el usuario o la del sistema.
pub fn default_shell(configured: &str) -> String {
    let configured = configured.trim();
    if !configured.is_empty() {
        return configured.to_string();
    }
    if cfg!(windows) {
        std::env::var("COMSPEC").unwrap_or_else(|_| "cmd.exe".into())
    } else {
        std::env::var("SHELL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "/bin/sh".into())
    }
}

pub struct TerminalSession {
    parser: vt100::Parser,
    writer: Box<dyn Write + Send>,
    master: Box<dyn MasterPty + Send>,
    child: Box<dyn Child + Send + Sync>,
    output_rx: Receiver<Vec<u8>>,
    rows: u16,
    cols: u16,
    scrollback: usize,
    exited: Option<String>,
    shell_name: String,
    cwd: PathBuf,
}

impl TerminalSession {
    pub fn spawn(
        cwd: Option<&Path>,
        configured_shell: &str,
        cols: u16,
        rows: u16,
    ) -> Result<Self, String> {
        let rows = rows.max(2);
        let cols = cols.max(10);
        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| format!("No se pudo crear la pseudo-terminal: {e}"))?;

        let shell = default_shell(configured_shell);
        let mut parts = shell.split_whitespace();
        let program = parts.next().unwrap_or("/bin/sh");
        let mut cmd = CommandBuilder::new(program);
        for arg in parts {
            cmd.arg(arg);
        }
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        let cwd = cwd
            .filter(|p| p.is_dir())
            .map(Path::to_path_buf)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        cmd.cwd(&cwd);

        let child = pair
            .slave
            .spawn_command(cmd)
            .map_err(|e| format!("No se pudo iniciar '{program}': {e}"))?;
        drop(pair.slave);
        let master = pair.master;
        let writer = master
            .take_writer()
            .map_err(|e| format!("No se pudo abrir la entrada de la terminal: {e}"))?;
        let mut reader = master
            .try_clone_reader()
            .map_err(|e| format!("No se pudo abrir la salida de la terminal: {e}"))?;
        let (tx, rx) = channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if tx.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                }
            }
        });

        let parser = vt100::Parser::new(
            NonZeroU16::new(rows).unwrap_or(NonZeroU16::MIN),
            NonZeroU16::new(cols).unwrap_or(NonZeroU16::MIN),
            SCROLLBACK_LINES,
        );
        Ok(Self {
            parser,
            writer,
            master,
            child,
            output_rx: rx,
            rows,
            cols,
            scrollback: 0,
            exited: None,
            shell_name: shell,
            cwd,
        })
    }

    pub fn shell_name(&self) -> &str {
        &self.shell_name
    }

    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    pub fn is_exited(&self) -> bool {
        self.exited.is_some()
    }

    pub fn exited_message(&self) -> Option<&str> {
        self.exited.as_deref()
    }

    /// Drena la salida pendiente del PTY y la procesa con el emulador.
    /// Devuelve true si llegó salida nueva.
    pub fn poll(&mut self) -> bool {
        let mut total = 0usize;
        let mut received = false;
        while let Ok(chunk) = self.output_rx.try_recv() {
            received = true;
            total += chunk.len();
            // Si el usuario estaba mirando scrollback, volver al final.
            self.scrollback = 0;
            self.parser.process(&chunk);
            if total >= MAX_BYTES_PER_POLL {
                break;
            }
        }
        if self.exited.is_none()
            && let Ok(Some(status)) = self.child.try_wait()
        {
            let code = status.exit_code();
            self.exited = Some(format!("proceso finalizado (código {code})"));
        }
        received
    }

    pub fn write_input(&mut self, bytes: &[u8]) {
        if self.exited.is_some() || bytes.is_empty() {
            return;
        }
        let _ = self.writer.write_all(bytes);
        let _ = self.writer.flush();
    }

    pub fn resize(&mut self, rows: u16, cols: u16) {
        let rows = rows.max(2);
        let cols = cols.max(10);
        if rows == self.rows && cols == self.cols {
            return;
        }
        self.rows = rows;
        self.cols = cols;
        if let (Some(rows), Some(cols)) = (NonZeroU16::new(rows), NonZeroU16::new(cols)) {
            self.parser.set_size(rows, cols);
        }
        let _ = self.master.resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        });
    }

    pub fn clear(&mut self) {
        self.parser.process(b"\x1b[2J\x1b[H\x1b[3J");
        self.scrollback = 0;
    }

    pub fn scroll_by(&mut self, delta: i32) {
        let max = self.parser.screen().scrollback_len();
        let next = self.scrollback as i64 - i64::from(delta);
        self.scrollback = next.clamp(0, max as i64) as usize;
    }

    pub fn screen(&mut self) -> &vt100::Screen {
        self.parser.screen_mut().set_scrollback(self.scrollback);
        self.parser.screen()
    }

    pub fn scrollback(&self) -> usize {
        self.scrollback
    }

    pub fn kill(&mut self) {
        if self.exited.is_none() {
            let _ = self.child.kill();
        }
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        self.kill();
    }
}

/// Estado de la terminal embebida en la app.
#[derive(Default)]
pub struct TerminalState {
    session: Option<TerminalSession>,
    error: Option<String>,
    /// True si el widget de la terminal tiene foco de teclado en el último frame.
    pub focused: bool,
    restart_requested: bool,
}

impl TerminalState {
    pub fn reset(&mut self) {
        if let Some(mut session) = self.session.take() {
            session.kill();
        }
        self.error = None;
        self.focused = false;
    }

    pub fn shutdown(&mut self) {
        self.reset();
    }

    pub fn blur(&mut self) {
        self.focused = false;
    }

    /// Procesa salida pendiente aunque la terminal no esté visible.
    pub fn poll(&mut self) {
        if let Some(session) = self.session.as_mut() {
            session.poll();
        }
    }

    fn ensure_session(&mut self, cwd: Option<&Path>, configured_shell: &str, rows: u16, cols: u16) {
        if self.restart_requested {
            self.reset();
            self.restart_requested = false;
        }
        if self.session.is_some() || self.error.is_some() {
            return;
        }
        match TerminalSession::spawn(cwd, configured_shell, cols, rows) {
            Ok(session) => self.session = Some(session),
            Err(error) => self.error = Some(error),
        }
    }
}

fn ansi_palette() -> [egui::Color32; 16] {
    use egui::Color32;
    [
        Color32::from_rgb(0x1e, 0x23, 0x2b),
        Color32::from_rgb(0xf0, 0x71, 0x78),
        Color32::from_rgb(0x7e, 0xe7, 0x87),
        Color32::from_rgb(0xf2, 0xcc, 0x60),
        Color32::from_rgb(0x4a, 0x9e, 0xff),
        Color32::from_rgb(0xc4, 0x8c, 0xff),
        Color32::from_rgb(0x5f, 0xd7, 0xff),
        Color32::from_rgb(0xe8, 0xeb, 0xf0),
        Color32::from_rgb(0x6e, 0x76, 0x88),
        Color32::from_rgb(0xff, 0x8b, 0x92),
        Color32::from_rgb(0x9b, 0xea, 0xa0),
        Color32::from_rgb(0xff, 0xe0, 0x8a),
        Color32::from_rgb(0x7a, 0xb8, 0xff),
        Color32::from_rgb(0xd7, 0xb0, 0xff),
        Color32::from_rgb(0x8f, 0xe7, 0xff),
        Color32::from_rgb(0xff, 0xff, 0xff),
    ]
}

fn indexed_color(idx: u8, palette: &[egui::Color32; 16]) -> egui::Color32 {
    use egui::Color32;
    match idx {
        0..=15 => palette[idx as usize],
        16..=231 => {
            let i = idx - 16;
            let levels = [0u8, 95, 135, 175, 215, 255];
            Color32::from_rgb(
                levels[(i / 36) as usize],
                levels[((i / 6) % 6) as usize],
                levels[(i % 6) as usize],
            )
        }
        232..=255 => {
            let v = 8 + (idx - 232) * 10;
            Color32::from_rgb(v, v, v)
        }
    }
}

fn resolve_color(
    color: vt100::Color,
    default: egui::Color32,
    palette: &[egui::Color32; 16],
) -> egui::Color32 {
    match color {
        vt100::Color::Default => default,
        vt100::Color::Idx(i) => indexed_color(i, palette),
        vt100::Color::Rgb(r, g, b) => egui::Color32::from_rgb(r, g, b),
    }
}

/// Traduce una tecla de egui a la secuencia de bytes que espera la terminal.
/// Devuelve `None` para teclas imprimibles sin modificador (se envían por `Event::Text`).
pub fn encode_key(key: egui::Key, modifiers: &egui::Modifiers) -> Option<Vec<u8>> {
    use egui::Key;
    if modifiers.ctrl {
        let ctrl = match key {
            Key::A => Some(0x01),
            Key::B => Some(0x02),
            Key::C => Some(0x03),
            Key::D => Some(0x04),
            Key::E => Some(0x05),
            Key::F => Some(0x06),
            Key::G => Some(0x07),
            Key::H => Some(0x08),
            Key::I => Some(0x09),
            Key::J => Some(0x0a),
            Key::K => Some(0x0b),
            Key::L => Some(0x0c),
            Key::M => Some(0x0d),
            Key::N => Some(0x0e),
            Key::O => Some(0x0f),
            Key::P => Some(0x10),
            Key::Q => Some(0x11),
            Key::R => Some(0x12),
            Key::S => Some(0x13),
            Key::T => Some(0x14),
            Key::U => Some(0x15),
            Key::V => Some(0x16),
            Key::W => Some(0x17),
            Key::X => Some(0x18),
            Key::Y => Some(0x19),
            Key::Z => Some(0x1a),
            Key::Space => Some(0x00),
            Key::OpenBracket => Some(0x1b),
            Key::Backslash => Some(0x1c),
            Key::CloseBracket => Some(0x1d),
            Key::Backtick => Some(0x1e),
            Key::Slash if modifiers.shift => Some(0x1f),
            _ => None,
        };
        if let Some(code) = ctrl {
            return Some(vec![code]);
        }
    }

    let alt = modifiers.alt;
    let seq: &[u8] = match key {
        Key::Enter => b"\r",
        Key::Tab if modifiers.shift => b"\x1b[Z",
        Key::Tab => b"\t",
        Key::Backspace => {
            if alt {
                b"\x1b\x7f"
            } else {
                b"\x7f"
            }
        }
        Key::Escape => b"\x1b",
        Key::Delete => b"\x1b[3~",
        Key::Insert => b"\x1b[2~",
        Key::ArrowUp => {
            if alt {
                b"\x1b\x1b[A"
            } else {
                b"\x1b[A"
            }
        }
        Key::ArrowDown => {
            if alt {
                b"\x1b\x1b[B"
            } else {
                b"\x1b[B"
            }
        }
        Key::ArrowRight => {
            if alt {
                b"\x1b\x1b[C"
            } else {
                b"\x1b[C"
            }
        }
        Key::ArrowLeft => {
            if alt {
                b"\x1b\x1b[D"
            } else {
                b"\x1b[D"
            }
        }
        Key::Home => b"\x1b[H",
        Key::End => b"\x1b[F",
        Key::PageUp => b"\x1b[5~",
        Key::PageDown => b"\x1b[6~",
        Key::F1 => b"\x1bOP",
        Key::F2 => b"\x1bOQ",
        Key::F3 => b"\x1bOR",
        Key::F4 => b"\x1bOS",
        Key::F5 => b"\x1b[15~",
        Key::F6 => b"\x1b[17~",
        Key::F7 => b"\x1b[18~",
        Key::F8 => b"\x1b[19~",
        Key::F9 => b"\x1b[20~",
        Key::F10 => b"\x1b[21~",
        Key::F11 => b"\x1b[23~",
        Key::F12 => b"\x1b[24~",
        _ => return None,
    };
    Some(seq.to_vec())
}

struct RowStyle {
    fg: egui::Color32,
    bg: egui::Color32,
    underline: bool,
}

/// Dibuja la terminal y procesa la entrada de teclado.
pub fn render_terminal(
    ui: &mut egui::Ui,
    state: &mut TerminalState,
    cwd: Option<&Path>,
    configured_shell: &str,
) {
    use egui::Color32;

    let font_id = egui::FontId::new(TERMINAL_FONT_SIZE, egui::FontFamily::Monospace);
    let (char_w, row_h) = ui.fonts(|f| {
        (
            f.glyph_width(&font_id, 'M').max(1.0),
            f.row_height(&font_id).max(1.0),
        )
    });

    let mut restart = false;
    let mut clear = false;
    ui.horizontal(|ui| {
        let info = match state.session.as_ref() {
            Some(session) => format!("{}  ·  {}", session.shell_name(), session.cwd().display()),
            None => "Terminal integrada".to_string(),
        };
        ui.label(
            egui::RichText::new(info)
                .size(11.0)
                .color(palette::TEXT_MUTED),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Reiniciar").clicked() {
                restart = true;
            }
            if ui.small_button("Limpiar").clicked() {
                clear = true;
            }
            if state.focused {
                ui.label(
                    egui::RichText::new("Escribiendo en la terminal")
                        .size(11.0)
                        .color(palette::ACCENT),
                );
            } else {
                ui.label(
                    egui::RichText::new("Clic para escribir")
                        .size(11.0)
                        .color(palette::TEXT_MUTED),
                );
            }
        });
    });
    if restart {
        state.reset();
    } else if clear && let Some(session) = state.session.as_mut() {
        session.clear();
    }

    ui.add_space(4.0);
    let avail = ui.available_size_before_wrap();
    let (rect, _) = ui.allocate_exact_size(avail, egui::Sense::hover());
    let response = ui.interact(
        rect,
        ui.make_persistent_id("pty_terminal_surface"),
        egui::Sense::click(),
    );
    if response.clicked() {
        response.request_focus();
    }
    let focused = response.has_focus();
    state.focused = focused;
    if focused {
        ui.ctx().request_repaint();
    }

    let inner = rect.shrink2(egui::vec2(12.0, 8.0));
    let cols = ((inner.width() / char_w).floor() as i64).clamp(10, 500) as u16;
    let rows = ((inner.height() / row_h).floor() as i64).clamp(2, 200) as u16;

    state.ensure_session(cwd, configured_shell, rows, cols);

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6, palette::BG_PRIMARY);
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(6),
        egui::Stroke::new(
            1.0_f32,
            if focused {
                palette::ACCENT
            } else {
                palette::BORDER_SUBTLE
            },
        ),
        egui::StrokeKind::Inside,
    );

    if let Some(error) = &state.error {
        painter.text(
            inner.min,
            egui::Align2::LEFT_TOP,
            format!("No se pudo iniciar la terminal:\n{error}\n\nRevisá la configuración del shell o pulsá Reiniciar."),
            egui::FontId::new(13.0, egui::FontFamily::Monospace),
            palette::ERROR,
        );
        return;
    }

    let palette16 = ansi_palette();
    let Some(session) = state.session.as_mut() else {
        return;
    };
    session.poll();
    session.resize(rows, cols);

    // Scroll con la rueda del mouse sobre el historial.
    if response.hovered() {
        let delta = ui.input(|i| i.smooth_scroll_delta.y);
        if delta.abs() > 0.5 {
            let lines = (delta / row_h).round() as i32;
            if lines != 0 {
                session.scroll_by(lines);
            }
        }
    }

    // Entrada de teclado.
    if focused && !session.is_exited() {
        let events = ui.input(|i| i.events.clone());
        let ctrl_only = ui.input(|i| i.modifiers.ctrl && !i.modifiers.alt);
        for event in events {
            match event {
                egui::Event::Text(text) => {
                    if !text.is_empty() && !ctrl_only {
                        session.write_input(text.as_bytes());
                    }
                }
                egui::Event::Paste(text) => {
                    if !text.is_empty() {
                        session.write_input(text.as_bytes());
                    }
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if let Some(bytes) = encode_key(key, &modifiers) {
                        session.write_input(&bytes);
                    }
                }
                _ => {}
            }
        }
    }

    let inner_clip = inner;
    let painter = ui.painter_at(inner_clip);
    let default_fg = palette::TEXT_PRIMARY;
    let default_bg = palette::BG_PRIMARY;

    let scrollback = session.scrollback();
    let screen = session.screen();
    let cursor = screen.cursor_position();
    let hide_cursor = screen.hide_cursor();

    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    for row in 0..rows {
        let mut run_text = String::new();
        let mut run_style: Option<RowStyle> = None;
        for col in 0..cols {
            let Some(cell) = screen.cell(row, col) else {
                continue;
            };
            let mut fg = resolve_color(cell.fgcolor(), default_fg, &palette16);
            let mut bg = resolve_color(cell.bgcolor(), default_bg, &palette16);
            if cell.bold()
                && let vt100::Color::Idx(i) = cell.fgcolor()
                && i < 8
            {
                fg = palette16[(i + 8) as usize];
            }
            if cell.inverse() {
                std::mem::swap(&mut fg, &mut bg);
            }
            let style = RowStyle {
                fg,
                bg,
                underline: cell.underline(),
            };
            let same = matches!(
                &run_style,
                Some(prev) if prev.fg == style.fg && prev.bg == style.bg && prev.underline == style.underline
            );
            if !same {
                flush_run(&mut job, &mut run_text, run_style.take(), &font_id);
                run_style = Some(style);
            }
            let contents = cell.contents();
            if contents.is_empty() {
                run_text.push(' ');
            } else {
                run_text.push_str(contents);
            }
        }
        flush_run(&mut job, &mut run_text, run_style.take(), &font_id);
        if row + 1 < rows {
            job.append(
                "\n",
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: default_fg,
                    background: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );
        }
    }

    let galley = ui.fonts(|f| f.layout_job(job));
    painter.galley(inner.min, galley, default_fg);

    // Cursor
    if scrollback == 0 && !hide_cursor && !session.is_exited() {
        let (crow, ccol) = cursor;
        if crow < rows && ccol < cols {
            let pos = inner.min + egui::vec2(f32::from(ccol) * char_w, f32::from(crow) * row_h);
            let cursor_rect = egui::Rect::from_min_size(pos, egui::vec2(char_w, row_h));
            if focused {
                painter.rect_filled(cursor_rect, 1.0, palette::ACCENT.gamma_multiply(0.55));
            } else {
                painter.rect_stroke(
                    cursor_rect,
                    1.0,
                    egui::Stroke::new(1.0_f32, palette::TEXT_SECONDARY),
                    egui::StrokeKind::Inside,
                );
            }
        }
    }

    if let Some(message) = session.exited_message() {
        painter.text(
            inner.left_bottom(),
            egui::Align2::LEFT_BOTTOM,
            format!("[{message}] — pulsá Reiniciar para abrir una nueva sesión"),
            egui::FontId::new(12.0, egui::FontFamily::Monospace),
            palette::WARNING,
        );
    }
}

fn flush_run(
    job: &mut egui::text::LayoutJob,
    text: &mut String,
    style: Option<RowStyle>,
    font_id: &egui::FontId,
) {
    if text.is_empty() {
        return;
    }
    let Some(style) = style else {
        text.clear();
        return;
    };
    let underline = if style.underline {
        egui::Stroke::new(1.0_f32, style.fg)
    } else {
        egui::Stroke::NONE
    };
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: font_id.clone(),
            color: style.fg,
            background: style.bg,
            underline,
            ..Default::default()
        },
    );
    text.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_shell_overrides_automatic() {
        assert_eq!(default_shell("  /bin/zsh -l  "), "/bin/zsh -l");
        assert!(!default_shell("").is_empty());
    }

    #[test]
    fn encode_key_maps_control_and_special_keys() {
        use egui::{Key, Modifiers};
        assert_eq!(
            encode_key(Key::C, &Modifiers::CTRL),
            Some(vec![0x03]),
            "Ctrl+C debe enviar SIGINT"
        );
        assert_eq!(encode_key(Key::D, &Modifiers::CTRL), Some(vec![0x04]));
        assert_eq!(encode_key(Key::Enter, &Modifiers::NONE), Some(vec![b'\r']));
        assert_eq!(
            encode_key(Key::ArrowUp, &Modifiers::NONE),
            Some(b"\x1b[A".to_vec())
        );
        assert_eq!(
            encode_key(Key::Tab, &Modifiers::SHIFT),
            Some(b"\x1b[Z".to_vec())
        );
        assert_eq!(encode_key(Key::A, &Modifiers::NONE), None);
    }

    #[test]
    fn indexed_colors_cover_cube_and_grayscale() {
        let palette16 = ansi_palette();
        assert_eq!(indexed_color(1, &palette16), palette16[1]);
        assert_eq!(
            indexed_color(16, &palette16),
            egui::Color32::from_rgb(0, 0, 0)
        );
        assert_eq!(
            indexed_color(231, &palette16),
            egui::Color32::from_rgb(255, 255, 255)
        );
        assert_eq!(
            indexed_color(232, &palette16),
            egui::Color32::from_rgb(8, 8, 8)
        );
    }

    #[cfg(unix)]
    #[test]
    fn pty_runs_interactive_shell_and_emulates_output() {
        let mut session = TerminalSession::spawn(None, "/bin/sh", 80, 24)
            .expect("debería iniciar /bin/sh en un PTY");
        session.write_input(b"printf 'codet_pty_ok\\n'\r");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut found = false;
        while std::time::Instant::now() < deadline {
            session.poll();
            if session.screen().contents().contains("codet_pty_ok") {
                found = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(found, "la salida del shell debería aparecer en el emulador");
        session.resize(30, 100);
        let (rows, cols) = session.screen().size();
        assert_eq!((rows.get(), cols.get()), (30, 100));
        session.kill();
    }
}
