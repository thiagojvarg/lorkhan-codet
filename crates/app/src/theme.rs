use eframe::egui;
use eframe::egui::Color32;
use std::path::Path;

/// Nueva paleta de colores - Identidad: Editorial Tecnológica / Minimalismo Profesional
#[allow(dead_code)]
pub mod palette {
    use eframe::egui::Color32;

    // Base backgrounds
    pub const BG_PRIMARY: Color32 = Color32::from_rgb(0x0D, 0x10, 0x15); // Grafito oscuro - editor
    pub const BG_SECONDARY: Color32 = Color32::from_rgb(0x14, 0x18, 0x1F); // Paneles, sidebar
    pub const BG_TERTIARY: Color32 = Color32::from_rgb(0x1C, 0x21, 0x2A); // Tarjetas, inputs, hover
    pub const BG_HOVER: Color32 = Color32::from_rgb(0x23, 0x2A, 0x36); // Hover states
    pub const BG_ACTIVE: Color32 = Color32::from_rgb(0x2A, 0x32, 0x40); // Active/pressed

    // Borders
    pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x2A, 0x30, 0x3A);
    pub const BORDER: Color32 = Color32::from_rgb(0x33, 0x3A, 0x48);
    pub const BORDER_FOCUS: Color32 = Color32::from_rgb(0x4A, 0x9E, 0xFF); // Focus ring

    // Text
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xE8, 0xEB, 0xF0);
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xA8, 0xB0, 0xBE);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x6E, 0x76, 0x88);
    pub const TEXT_INVERSE: Color32 = Color32::from_rgb(0x0D, 0x10, 0x15);

    // Accent & Semantic (usar funciones helper para alpha)
    pub const ACCENT: Color32 = Color32::from_rgb(0x4A, 0x9E, 0xFF);
    pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x3D, 0x8C, 0xE8);
    pub const SUCCESS: Color32 = Color32::from_rgb(0x34, 0xD3, 0x99);
    pub const WARNING: Color32 = Color32::from_rgb(0xFB, 0xBF, 0x24);
    pub const ERROR: Color32 = Color32::from_rgb(0xF8, 0x71, 0x71);

    // Syntax highlighting
    pub const SYN_KEYWORD: Color32 = Color32::from_rgb(0xC4, 0x8C, 0xFF); // Púrpura
    pub const SYN_FUNCTION: Color32 = Color32::from_rgb(0x5F, 0xD7, 0xFF); // Cian
    pub const SYN_TYPE: Color32 = Color32::from_rgb(0xFF, 0xB8, 0x6B); // Naranja suave
    pub const SYN_STRING: Color32 = Color32::from_rgb(0x7E, 0xE7, 0x87); // Verde menta
    pub const SYN_NUMBER: Color32 = Color32::from_rgb(0xFF, 0xB8, 0x6B); // Naranja
    pub const SYN_COMMENT: Color32 = Color32::from_rgb(0x6E, 0x76, 0x88); // Muted
    pub const SYN_CONSTANT: Color32 = Color32::from_rgb(0xFF, 0xD5, 0x80); // Amarillo suave
    pub const SYN_PROPERTY: Color32 = Color32::from_rgb(0x5F, 0xD7, 0xFF); // Cian
    pub const SYN_OPERATOR: Color32 = Color32::from_rgb(0xC4, 0x8C, 0xFF); // Púrpura
    pub const SYN_PUNCTUATION: Color32 = Color32::from_rgb(0xA8, 0xB0, 0xBE); // Secundario
    pub const SYN_REGEX: Color32 = Color32::from_rgb(0xFF, 0x9F, 0x7A); // Coral
    pub const SYN_TAG: Color32 = Color32::from_rgb(0xC4, 0x8C, 0xFF); // Púrpura
    pub const SYN_ATTR: Color32 = Color32::from_rgb(0x5F, 0xD7, 0xFF); // Cian

    // File type colors (para iconos en explorer)
    pub const FILE_RUST: Color32 = Color32::from_rgb(0xDE, 0x7B, 0x4A);
    pub const FILE_JS_TS: Color32 = Color32::from_rgb(0xE6, 0xC6, 0x5B);
    pub const FILE_PYTHON: Color32 = Color32::from_rgb(0x6F, 0xB7, 0xCF);
    pub const FILE_GO: Color32 = Color32::from_rgb(0x64, 0xC8, 0xCF);
    pub const FILE_C_CPP: Color32 = Color32::from_rgb(0x82, 0xA4, 0xDF);
    pub const FILE_WEB: Color32 = Color32::from_rgb(0xF2, 0x83, 0x5B); // HTML/CSS
    pub const FILE_JSON: Color32 = Color32::from_rgb(0xE0, 0xC0, 0x6F);
    pub const FILE_YAML: Color32 = Color32::from_rgb(0xC3, 0x90, 0xE5);
    pub const FILE_TOML: Color32 = Color32::from_rgb(0xDD, 0xA8, 0x70);
    pub const FILE_SHELL: Color32 = Color32::from_rgb(0x6E, 0xC5, 0x97);
    pub const FILE_MD: Color32 = Color32::from_rgb(0x88, 0xB8, 0xE5);
    pub const FILE_DEFAULT: Color32 = TEXT_MUTED;
}

/// Helpers para colores con alpha (no son const)
#[allow(dead_code)]
pub mod alpha {
    use eframe::egui::Color32;

    pub fn accent_muted() -> Color32 {
        Color32::from_rgba_unmultiplied(0x4A, 0x9E, 0xFF, 0x33)
    }
    pub fn success_muted() -> Color32 {
        Color32::from_rgba_unmultiplied(0x34, 0xD3, 0x99, 0x33)
    }
    pub fn warning_muted() -> Color32 {
        Color32::from_rgba_unmultiplied(0xFB, 0xBF, 0x24, 0x33)
    }
    pub fn error_muted() -> Color32 {
        Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 0x33)
    }
}

/// Espaciado y radios consistentes
#[allow(dead_code)]
pub mod spacing {
    pub const SPACE_1: f32 = 4.0;
    pub const SPACE_2: f32 = 8.0;
    pub const SPACE_3: f32 = 12.0;
    pub const SPACE_4: f32 = 16.0;
    pub const SPACE_5: f32 = 24.0;
    pub const SPACE_6: f32 = 32.0;

    pub const RADIUS_SM: f32 = 4.0;
    pub const RADIUS_MD: f32 = 6.0;
    pub const RADIUS_LG: f32 = 8.0;
    pub const RADIUS_XL: f32 = 12.0;

    pub const PANEL_PADDING: f32 = 12.0;
    pub const ITEM_SPACING_X: f32 = 8.0;
    pub const ITEM_SPACING_Y: f32 = 5.0;
    pub const BUTTON_PADDING_X: f32 = 10.0;
    pub const BUTTON_PADDING_Y: f32 = 6.0;
}

/// Tipografía
pub mod typography {
    use eframe::egui::FontFamily;

    pub const UI_FONT: FontFamily = FontFamily::Proportional;
    pub const MONO_FONT: FontFamily = FontFamily::Monospace;

    pub const SIZE_CAPTION: f32 = 13.0;
    pub const SIZE_SMALL: f32 = 14.0;
    pub const SIZE_BODY: f32 = 15.0;
    pub const SIZE_LABEL: f32 = 15.0;
    pub const SIZE_EMPHASIS: f32 = 16.0;
    pub const SIZE_SUBTITLE: f32 = 17.0;
    pub const SIZE_HEADING: f32 = 20.0;
    pub const SIZE_BRAND: f32 = 32.0;

    pub fn mono(size: f32) -> egui::FontId {
        egui::FontId::new(size, MONO_FONT)
    }
    pub fn proportional(size: f32) -> egui::FontId {
        egui::FontId::new(size, UI_FONT)
    }
}

/// Aplica el tema global a la aplicación
pub fn apply_theme(ctx: &egui::Context, config: &crate::config::Config) {
    use crate::theme::alpha::*;
    use crate::theme::palette::*;
    use crate::theme::spacing::*;
    use crate::theme::typography::*;

    ctx.options_mut(|options| {
        options.zoom_with_keyboard = false;
    });

    // Sync UI scale
    sync_ui_scale(ctx, config.ui_scale);

    let mut style = (*ctx.style()).clone();

    // Tipografía
    style
        .text_styles
        .insert(egui::TextStyle::Monospace, mono(config.font_size));
    style
        .text_styles
        .insert(egui::TextStyle::Body, proportional(SIZE_BODY));
    style
        .text_styles
        .insert(egui::TextStyle::Button, proportional(SIZE_LABEL));
    style
        .text_styles
        .insert(egui::TextStyle::Small, proportional(SIZE_SMALL));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, proportional(SIZE_HEADING));

    // Espaciado global
    style.spacing.item_spacing = egui::vec2(ITEM_SPACING_X, ITEM_SPACING_Y);
    style.spacing.button_padding = egui::vec2(BUTTON_PADDING_X, BUTTON_PADDING_Y);
    style.spacing.indent = 16.0;
    style.spacing.interact_size = egui::vec2(28.0, 28.0);
    style.spacing.slider_width = 120.0;
    style.spacing.text_edit_width = 280.0;
    style.spacing.combo_width = 200.0;

    // Redondeos globales
    let radius = egui::CornerRadius::same(RADIUS_MD as u8);
    style.visuals.widgets.noninteractive.corner_radius = radius;
    style.visuals.widgets.inactive.corner_radius = radius;
    style.visuals.widgets.hovered.corner_radius = radius;
    style.visuals.widgets.active.corner_radius = radius;
    style.visuals.widgets.open.corner_radius = radius;

    ctx.set_style(style);

    // Visuals - Colores
    let mut v = egui::Visuals::dark();

    // Colores base
    v.override_text_color = Some(TEXT_PRIMARY);
    v.panel_fill = BG_PRIMARY;
    v.window_fill = BG_SECONDARY;
    v.extreme_bg_color = BG_PRIMARY;
    v.faint_bg_color = BG_TERTIARY;
    v.code_bg_color = BG_PRIMARY;
    v.hyperlink_color = ACCENT;

    // Selection
    v.selection.bg_fill = accent_muted();
    v.selection.stroke = egui::Stroke::new(1.0_f32, ACCENT);

    // Shadows
    let shadow = egui::epaint::Shadow {
        offset: [0, 2],
        blur: 8,
        spread: 0,
        color: Color32::from_rgba_premultiplied(0, 0, 0, 180),
    };
    v.popup_shadow = shadow;
    v.window_shadow = shadow;

    // Non-interactive (labels, etc)
    v.widgets.noninteractive.bg_fill = BG_SECONDARY;
    v.widgets.noninteractive.weak_bg_fill = BG_SECONDARY;
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT_PRIMARY);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, BORDER_SUBTLE);
    v.widgets.noninteractive.expansion = 0.0;

    // Inactive (botones, inputs sin foco)
    v.widgets.inactive.bg_fill = BG_TERTIARY;
    v.widgets.inactive.weak_bg_fill = BG_TERTIARY;
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT_SECONDARY);
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.expansion = 0.0;

    // Hover
    v.widgets.hovered.bg_fill = BG_HOVER;
    v.widgets.hovered.weak_bg_fill = BG_HOVER;
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, TEXT_PRIMARY);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, ACCENT);
    v.widgets.hovered.expansion = 1.0;

    // Active (pressed)
    v.widgets.active.bg_fill = BG_ACTIVE;
    v.widgets.active.weak_bg_fill = BG_ACTIVE;
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, TEXT_PRIMARY);
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.expansion = 1.0;

    // Open (combos, menus abiertos)
    v.widgets.open.bg_fill = BG_TERTIARY;
    v.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, TEXT_PRIMARY);
    v.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, BORDER);

    ctx.set_visuals(v);
}

/// Sincroniza la escala de UI con el DPI nativo
pub fn sync_ui_scale(ctx: &egui::Context, requested_scale: f32) {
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

/// Iconos UI
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub enum UiIcon {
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
    ChevronRight,
    ChevronDown,
    Close,
    Check,
    Dot,
    Warning,
    Error,
    Info,
}

pub fn draw_icon(ui: &egui::Ui, rect: egui::Rect, icon: UiIcon, color: egui::Color32) {
    let painter = ui.painter();
    let stroke = egui::Stroke::new(1.5_f32, color);
    let point = |x: f32, y: f32| {
        egui::pos2(
            rect.left() + x * rect.width(),
            rect.top() + y * rect.height(),
        )
    };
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
                typography::mono(rect.width() * 0.7),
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
        UiIcon::ChevronRight => {
            line(&[(0.3, 0.2), (0.7, 0.5), (0.3, 0.8)]);
        }
        UiIcon::ChevronDown => {
            line(&[(0.2, 0.3), (0.5, 0.7), (0.8, 0.3)]);
        }
        UiIcon::Close => {
            line(&[(0.25, 0.25), (0.75, 0.75)]);
            line(&[(0.75, 0.25), (0.25, 0.75)]);
        }
        UiIcon::Check => {
            line(&[(0.2, 0.5), (0.45, 0.75), (0.8, 0.25)]);
        }
        UiIcon::Dot => {
            painter.circle_filled(rect.center(), rect.width() * 0.18, color);
        }
        UiIcon::Warning => {
            line(&[(0.5, 0.1), (0.9, 0.9), (0.1, 0.9), (0.5, 0.1)]);
            line(&[(0.5, 0.45), (0.5, 0.7)]);
            painter.circle_filled(point(0.5, 0.85), rect.width() * 0.05, color);
        }
        UiIcon::Error => {
            circle(0.5, 0.5, 0.35);
            line(&[(0.4, 0.4), (0.6, 0.6)]);
            line(&[(0.6, 0.4), (0.4, 0.6)]);
        }
        UiIcon::Info => {
            circle(0.5, 0.5, 0.35);
            line(&[(0.5, 0.3), (0.5, 0.55)]);
            painter.circle_filled(point(0.5, 0.75), rect.width() * 0.05, color);
        }
    }
}

/// Helper para crear botones de icono consistentes
pub fn icon_button(ui: &mut egui::Ui, icon: UiIcon, tooltip: &str, size: f32) -> egui::Response {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_SM;

    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    if response.hovered() || response.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, RADIUS_SM, BG_HOVER);
    }
    draw_icon(ui, rect.shrink(6.0), icon, TEXT_SECONDARY);
    response.on_hover_text(tooltip)
}

/// Helper para botones de acción con icono + texto (reemplaza icon_action)
pub fn action_button(
    ui: &mut egui::Ui,
    icon: UiIcon,
    label: &str,
    color: egui::Color32,
) -> egui::Response {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_MD;

    let font = typography::proportional(14.0);
    let text_size = ui.fonts(|fonts| {
        fonts
            .layout_no_wrap(label.to_owned(), font.clone(), color)
            .size()
    });
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(text_size.x + 36.0, 32.0), egui::Sense::click());
    if response.hovered() || response.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, RADIUS_MD, BG_HOVER);
    }
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 14.0, rect.center().y),
        egui::vec2(18.0, 18.0),
    );
    draw_icon(ui, icon_rect, icon, color);
    ui.painter().text(
        egui::pos2(rect.left() + 28.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        color,
    );
    response
}

/// Alias para compatibilidad - botón de icono simple (activity bar, etc)
pub fn icon_tool(ui: &mut egui::Ui, icon: UiIcon, label: &str) -> egui::Response {
    icon_button(ui, icon, label, 32.0)
}

/// Alias para compatibilidad - botón de acción con icono + texto
pub fn icon_action(
    ui: &mut egui::Ui,
    icon: UiIcon,
    label: &str,
    color: egui::Color32,
) -> egui::Response {
    action_button(ui, icon, label, color)
}

/// Color para icono de archivo según extensión
pub fn file_icon_color(path: &Path) -> egui::Color32 {
    use crate::theme::palette::*;
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "rs" => FILE_RUST,
        "js" | "mjs" | "cjs" | "jsx" | "ts" | "mts" | "cts" | "tsx" => FILE_JS_TS,
        "py" => FILE_PYTHON,
        "go" => FILE_GO,
        "c" | "h" | "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" => FILE_C_CPP,
        "html" | "htm" | "css" | "scss" | "sass" | "vue" | "svelte" => FILE_WEB,
        "json" | "jsonc" => FILE_JSON,
        "yaml" | "yml" => FILE_YAML,
        "toml" => FILE_TOML,
        "sh" | "bash" | "zsh" | "fish" => FILE_SHELL,
        "md" | "mdx" => FILE_MD,
        _ => FILE_DEFAULT,
    }
}

/// Icono para archivo según extensión
pub fn file_icon(path: &Path) -> (UiIcon, egui::Color32) {
    let color = file_icon_color(path);
    let icon = match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "html" | "htm" => UiIcon::Html,
        "css" | "scss" | "sass" => UiIcon::Css,
        "json" | "jsonc" => UiIcon::Braces,
        "yaml" | "yml" => UiIcon::FileMark("Y"),
        "toml" => UiIcon::FileMark("T"),
        "sh" | "bash" | "zsh" | "fish" => UiIcon::Terminal,
        "rs" => UiIcon::FileMark("R"),
        "js" | "mjs" | "cjs" | "jsx" => UiIcon::FileMark("JS"),
        "ts" | "mts" | "cts" | "tsx" => UiIcon::FileMark("TS"),
        "py" => UiIcon::FileMark("Py"),
        "go" => UiIcon::FileMark("Go"),
        "c" | "h" => UiIcon::FileMark("C"),
        "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" => UiIcon::FileMark("C++"),
        "md" | "mdx" => UiIcon::FileMark("M"),
        _ => UiIcon::File,
    };
    (icon, color)
}

/// Frame estilo panel consistente
#[allow(dead_code)]
pub fn panel_frame() -> egui::Frame {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_LG;
    egui::Frame::new()
        .fill(BG_SECONDARY)
        .corner_radius(RADIUS_LG)
        .inner_margin(spacing::PANEL_PADDING)
        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
}

/// Frame estilo tarjeta
#[allow(dead_code)]
pub fn card_frame() -> egui::Frame {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_MD;
    egui::Frame::new()
        .fill(BG_TERTIARY)
        .corner_radius(RADIUS_MD)
        .inner_margin(spacing::SPACE_3)
        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
}

/// Frame para editor
#[allow(dead_code)]
pub fn editor_frame() -> egui::Frame {
    use crate::theme::palette::*;
    egui::Frame::new()
        .fill(BG_PRIMARY)
        .inner_margin(egui::Margin::ZERO)
}

/// Frame para pestañas (tabs bar)
#[allow(dead_code)]
pub fn tabs_bar_frame() -> egui::Frame {
    use crate::theme::palette::*;
    egui::Frame::new()
        .fill(BG_SECONDARY)
        .inner_margin(egui::Margin {
            left: 6,
            right: 6,
            top: 4,
            bottom: 0,
        })
}

/// Frame para status bar
#[allow(dead_code)]
pub fn status_bar_frame() -> egui::Frame {
    use crate::theme::palette::*;
    egui::Frame::new()
        .fill(BG_PRIMARY)
        .inner_margin(egui::Margin::symmetric(14, 4))
        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
}

/// Frame para header/menu bar
#[allow(dead_code)]
pub fn header_frame() -> egui::Frame {
    use crate::theme::palette::*;
    egui::Frame::new()
        .fill(BG_PRIMARY)
        .inner_margin(egui::Margin::symmetric(16, 8))
        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
}

/// Frame para workspace bar
#[allow(dead_code)]
pub fn workspace_bar_frame() -> egui::Frame {
    use crate::theme::palette::*;
    egui::Frame::new()
        .fill(BG_PRIMARY)
        .inner_margin(egui::Margin::symmetric(16, 6))
        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
}

/// Frame para bottom panel
#[allow(dead_code)]
pub fn bottom_panel_frame() -> egui::Frame {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_LG;
    egui::Frame::new()
        .fill(BG_SECONDARY)
        .corner_radius(RADIUS_LG)
        .outer_margin(egui::Margin {
            left: 0,
            right: 0,
            top: 10,
            bottom: 0,
        })
        .inner_margin(egui::Margin::symmetric(14, 8))
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
}

/// Frame para activity bar
#[allow(dead_code)]
pub fn activity_bar_frame() -> egui::Frame {
    use crate::theme::palette::*;
    egui::Frame::new()
        .fill(BG_PRIMARY)
        .inner_margin(egui::Margin::same(4))
}

/// Frame para modal/ventana settings
#[allow(dead_code)]
pub fn modal_frame() -> egui::Frame {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_XL;
    egui::Frame::new()
        .fill(BG_SECONDARY)
        .corner_radius(RADIUS_XL)
        .inner_margin(spacing::SPACE_5)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .shadow(egui::epaint::Shadow {
            offset: [0, 4],
            blur: 16,
            spread: 0,
            color: Color32::from_rgba_premultiplied(0, 0, 0, 200),
        })
}

/// Frame para completion popup
#[allow(dead_code)]
pub fn completion_frame() -> egui::Frame {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_MD;
    egui::Frame::new()
        .fill(BG_SECONDARY)
        .corner_radius(RADIUS_MD)
        .inner_margin(6)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .shadow(egui::epaint::Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: Color32::from_rgba_premultiplied(0, 0, 0, 180),
        })
}

/// Estilo para tab activo (línea superior accent)
#[allow(dead_code)]
pub fn active_tab_indicator(ui: &mut egui::Ui, rect: egui::Rect) {
    use crate::theme::palette::*;
    ui.painter().line_segment(
        [rect.left_top(), rect.right_top()],
        egui::Stroke::new(2.0_f32, ACCENT),
    );
}

/// Frame para tab item
#[allow(dead_code)]
pub fn tab_item_frame(active: bool) -> egui::Frame {
    use crate::theme::palette::*;
    egui::Frame::new()
        .fill(if active { BG_PRIMARY } else { BG_SECONDARY })
        .corner_radius(0)
        .inner_margin(egui::Margin::symmetric(10, 4))
}

/// Botón primario moderno (acciones principales: Guardar, Ejecutar, etc.)
#[allow(dead_code)]
pub fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_MD;

    let font = typography::proportional(14.0);
    let padding = egui::vec2(16.0, 10.0);
    let text_size = ui.fonts(|fonts| {
        fonts
            .layout_no_wrap(label.to_owned(), font.clone(), TEXT_INVERSE)
            .size()
    });
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(text_size.x + padding.x * 2.0, text_size.y + padding.y * 2.0),
        egui::Sense::click(),
    );

    let (bg, fg) = if response.is_pointer_button_down_on() || response.hovered() {
        (ACCENT_HOVER, TEXT_INVERSE)
    } else {
        (ACCENT, TEXT_INVERSE)
    };

    ui.painter().rect_filled(rect, RADIUS_MD, bg);
    ui.painter()
        .text(rect.center(), egui::Align2::CENTER_CENTER, label, font, fg);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Botón secundario moderno (acciones secundarias: Cancelar, Limpiar, etc.)
#[allow(dead_code)]
pub fn secondary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_MD;

    let font = typography::proportional(14.0);
    let padding = egui::vec2(16.0, 10.0);
    let text_size = ui.fonts(|fonts| {
        fonts
            .layout_no_wrap(label.to_owned(), font.clone(), TEXT_PRIMARY)
            .size()
    });
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(text_size.x + padding.x * 2.0, text_size.y + padding.y * 2.0),
        egui::Sense::click(),
    );

    let (bg, fg, border_color) = if response.is_pointer_button_down_on() {
        (BG_ACTIVE, TEXT_PRIMARY, ACCENT)
    } else if response.hovered() {
        (BG_HOVER, TEXT_PRIMARY, ACCENT)
    } else {
        (BG_TERTIARY, TEXT_SECONDARY, BORDER)
    };

    ui.painter().rect_filled(rect, RADIUS_MD, bg);
    ui.painter().rect_stroke(
        rect,
        RADIUS_MD,
        egui::Stroke::new(1.0_f32, border_color),
        egui::StrokeKind::Inside,
    );
    ui.painter()
        .text(rect.center(), egui::Align2::CENTER_CENTER, label, font, fg);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Botón ghost (solo texto, para acciones sutiles)
pub fn ghost_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_SM;

    let font = typography::proportional(13.0);
    let padding = egui::vec2(12.0, 6.0);
    let text_size = ui.fonts(|fonts| {
        fonts
            .layout_no_wrap(label.to_owned(), font.clone(), TEXT_SECONDARY)
            .size()
    });
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(text_size.x + padding.x * 2.0, text_size.y + padding.y * 2.0),
        egui::Sense::click(),
    );

    let (bg, fg) = if response.is_pointer_button_down_on() || response.hovered() {
        (BG_HOVER, TEXT_PRIMARY)
    } else {
        (Color32::TRANSPARENT, TEXT_SECONDARY)
    };

    if bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, RADIUS_SM, bg);
    }
    ui.painter()
        .text(rect.center(), egui::Align2::CENTER_CENTER, label, font, fg);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Botón de icono en toolbar (activity bar, tab close, etc.)
pub fn toolbar_icon_button(
    ui: &mut egui::Ui,
    icon: UiIcon,
    tooltip: &str,
    size: f32,
) -> egui::Response {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_SM;

    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    let (bg, fg) = if response.is_pointer_button_down_on() {
        (BG_ACTIVE, TEXT_PRIMARY)
    } else if response.hovered() {
        (BG_HOVER, TEXT_PRIMARY)
    } else {
        (Color32::TRANSPARENT, TEXT_SECONDARY)
    };

    if bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, RADIUS_SM, bg);
    }
    draw_icon(ui, rect.shrink(8.0), icon, fg);
    response
        .on_hover_text(tooltip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Botón de pestaña inferior (bottom panel tabs)
pub fn bottom_tab_button(
    ui: &mut egui::Ui,
    label: &str,
    active: bool,
    count: Option<usize>,
) -> egui::Response {
    use crate::theme::palette::*;

    let font = typography::proportional(13.0);
    let display_label = if let Some(n) = count {
        format!("{} ({})", label, n)
    } else {
        label.to_string()
    };
    let text_size = ui.fonts(|fonts| {
        fonts
            .layout_no_wrap(
                display_label.clone(),
                font.clone(),
                if active { TEXT_PRIMARY } else { TEXT_SECONDARY },
            )
            .size()
    });
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(text_size.x + 24.0, 32.0), egui::Sense::click());

    if active {
        ui.painter().rect_filled(rect, 0.0, BG_SECONDARY);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            egui::Stroke::new(2.0_f32, ACCENT),
        );
    } else if response.hovered() {
        ui.painter().rect_filled(rect, 0.0, BG_HOVER);
    }

    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        display_label,
        font,
        if active { TEXT_PRIMARY } else { TEXT_SECONDARY },
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Renderiza la terminal moderna. Retorna true si se envió un comando.
pub fn render_terminal(ui: &mut egui::Ui, output: &mut String, input: &mut String) -> bool {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_MD;

    let avail = ui.available_height();
    let mut submitted = false;

    // Output area
    egui::Frame::new()
        .fill(BG_PRIMARY)
        .corner_radius(RADIUS_MD)
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_min_height((avail - 60.0).clamp(100.0, 300.0));
            egui::ScrollArea::vertical()
                .id_salt("term_output")
                .stick_to_bottom(true)
                .max_height((avail - 60.0).clamp(100.0, 300.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        egui::TextEdit::multiline(output)
                            .font(egui::FontId::new(13.0, egui::FontFamily::Monospace))
                            .desired_width(f32::INFINITY)
                            .desired_rows(1)
                            .frame(false)
                            .interactive(false)
                            .text_color(TEXT_PRIMARY),
                    );
                });
        });

    ui.add_space(8.0);

    // Input line with prompt
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        // Prompt
        ui.label(
            egui::RichText::new("❯")
                .font(egui::FontId::new(14.0, egui::FontFamily::Monospace))
                .color(ACCENT),
        );
        ui.add_space(8.0);

        // Input field
        let resp = ui.add(
            egui::TextEdit::singleline(input)
                .font(egui::FontId::new(14.0, egui::FontFamily::Monospace))
                .desired_width(f32::INFINITY)
                .hint_text("Ejecutar comando...")
                .frame(true),
        );

        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            let cmd = input.trim().to_string();
            if !cmd.is_empty() {
                submitted = true;
                input.clear();
            }
        }

        // Focus the input on first render
        if !ui.memory(|m| m.has_focus(resp.id)) {
            resp.request_focus();
        }
    });

    submitted
}

/// Renderiza un panel de output (compilación, etc.)
pub fn render_output_panel(ui: &mut egui::Ui, text: &mut String, title: &str, clear_label: &str) {
    use crate::theme::palette::*;
    use crate::theme::spacing::RADIUS_MD;

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(title)
                .size(typography::SIZE_LABEL)
                .color(TEXT_SECONDARY),
        );
        if ghost_button(ui, clear_label).clicked() {
            text.clear();
        }
    });

    ui.add_space(4.0);

    egui::Frame::new()
        .fill(BG_PRIMARY)
        .corner_radius(RADIUS_MD)
        .inner_margin(12.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("output_scroll")
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        egui::TextEdit::multiline(text)
                            .font(egui::FontId::new(13.0, egui::FontFamily::Monospace))
                            .desired_width(f32::INFINITY)
                            .desired_rows(10)
                            .frame(false)
                            .text_color(TEXT_PRIMARY),
                    );
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_colors_are_distinct() {
        assert_ne!(palette::BG_PRIMARY, palette::BG_SECONDARY);
        assert_ne!(palette::BG_SECONDARY, palette::BG_TERTIARY);
        assert_ne!(palette::ACCENT, palette::SUCCESS);
        assert_ne!(palette::WARNING, palette::ERROR);
    }

    #[test]
    fn file_icon_returns_valid_tuple() {
        use std::path::Path;
        let (icon, color) = file_icon(Path::new("test.rs"));
        assert!(matches!(icon, UiIcon::FileMark("R")));
        assert_eq!(color, palette::FILE_RUST);
    }
}
