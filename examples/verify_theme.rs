use eframe::egui;
use codet::theme::{apply_theme, palette};
use codet::config::Config;

fn main() {
    let ctx = egui::Context::default();
    
    println!("=== DEFAULT EGUI THEME ===");
    let style = (*ctx.style()).clone();
    print_visuals(&style.visuals);
    
    println!("\n=== CUSTOM THEME (after apply_theme) ===");
    let config = Config::default();
    apply_theme(&ctx, &config);
    
    let style2 = (*ctx.style()).clone();
    print_visuals(&style2.visuals);
    
    println!("\n=== PALETTE CONSTANTS ===");
    println!("BG_PRIMARY:      {:?}  (expected #0D1015)", palette::BG_PRIMARY);
    println!("BG_SECONDARY:    {:?}  (expected #14181F)", palette::BG_SECONDARY);
    println!("BG_TERTIARY:     {:?}  (expected #1C212A)", palette::BG_TERTIARY);
    println!("BG_HOVER:        {:?}  (expected #232A36)", palette::BG_HOVER);
    println!("BG_ACTIVE:       {:?}  (expected #2A3240)", palette::BG_ACTIVE);
    println!("BORDER_SUBTLE:   {:?}  (expected #2A303A)", palette::BORDER_SUBTLE);
    println!("BORDER:          {:?}  (expected #333A48)", palette::BORDER);
    println!("TEXT_PRIMARY:    {:?}  (expected #E8EBF0)", palette::TEXT_PRIMARY);
    println!("TEXT_SECONDARY:  {:?}  (expected #A8B0BE)", palette::TEXT_SECONDARY);
    println!("TEXT_MUTED:      {:?}  (expected #6E7688)", palette::TEXT_MUTED);
    println!("ACCENT:          {:?}  (expected #4A9EFF)", palette::ACCENT);
    println!("SUCCESS:         {:?}  (expected #34D399)", palette::SUCCESS);
    println!("WARNING:         {:?}  (expected #FBBF24)", palette::WARNING);
    println!("ERROR:           {:?}  (expected #F87171)", palette::ERROR);
    println!("SYN_KEYWORD:     {:?}  (expected #C48CFF)", palette::SYN_KEYWORD);
    println!("SYN_FUNCTION:    {:?}  (expected #5FD7FF)", palette::SYN_FUNCTION);
    println!("SYN_TYPE:        {:?}  (expected #FFB86B)", palette::SYN_TYPE);
    println!("SYN_STRING:      {:?}  (expected #7EE787)", palette::SYN_STRING);
    println!("SYN_COMMENT:     {:?}  (expected #6E7688)", palette::SYN_COMMENT);
}

fn print_visuals(v: &egui::Visuals) {
    println!("  panel_fill:           {:?}", v.panel_fill);
    println!("  window_fill:          {:?}", v.window_fill);
    println!("  extreme_bg_color:     {:?}", v.extreme_bg_color);
    println!("  override_text_color:  {:?}", v.override_text_color);
    println!("  hyperlink_color:      {:?}", v.hyperlink_color);
    println!("  selection.bg_fill:    {:?}", v.selection.bg_fill);
    println!("  selection.stroke:     {:?}", v.selection.stroke);
    println!("  widgets.inactive.bg_fill: {:?}", v.widgets.inactive.bg_fill);
    println!("  widgets.inactive.fg_stroke: {:?}", v.widgets.inactive.fg_stroke);
    println!("  widgets.inactive.bg_stroke: {:?}", v.widgets.inactive.bg_stroke);
    println!("  widgets.hovered.bg_fill:    {:?}", v.widgets.hovered.bg_fill);
    println!("  widgets.hovered.fg_stroke:  {:?}", v.widgets.hovered.fg_stroke);
    println!("  widgets.hovered.bg_stroke:  {:?}", v.widgets.hovered.bg_stroke);
    println!("  widgets.active.bg_fill:     {:?}", v.widgets.active.bg_fill);
    println!("  widgets.active.fg_stroke:   {:?}", v.widgets.active.fg_stroke);
    println!("  widgets.active.bg_stroke:   {:?}", v.widgets.active.bg_stroke);
}
