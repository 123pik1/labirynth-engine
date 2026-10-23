use macroquad::prelude::*;

// Color Palette for Dark Fantasy / Dungeon Crawler
pub const BG_DARK: Color = Color::new(0.06, 0.07, 0.09, 1.0);
pub const BG_PANEL: Color = Color::new(0.12, 0.14, 0.18, 0.95);
pub const BG_PANEL_ALT: Color = Color::new(0.16, 0.18, 0.23, 0.95);
pub const BG_HEADER: Color = Color::new(0.10, 0.11, 0.15, 1.0);

pub const BORDER_DARK: Color = Color::new(0.20, 0.22, 0.28, 1.0);
pub const BORDER_LIGHT: Color = Color::new(0.35, 0.38, 0.48, 1.0);
pub const BORDER_GOLD: Color = Color::new(0.85, 0.68, 0.22, 1.0);

pub const TEXT_PRIMARY: Color = Color::new(0.95, 0.95, 0.96, 1.0);
pub const TEXT_SECONDARY: Color = Color::new(0.65, 0.68, 0.75, 1.0);
pub const TEXT_MUTED: Color = Color::new(0.45, 0.48, 0.55, 1.0);
pub const TEXT_GOLD: Color = Color::new(0.96, 0.78, 0.25, 1.0);

pub const ACCENT_GOLD: Color = Color::new(0.92, 0.72, 0.20, 1.0);
pub const ACCENT_RED: Color = Color::new(0.85, 0.24, 0.24, 1.0);
pub const ACCENT_GREEN: Color = Color::new(0.24, 0.78, 0.42, 1.0);
pub const ACCENT_BLUE: Color = Color::new(0.25, 0.58, 0.92, 1.0);
pub const ACCENT_PURPLE: Color = Color::new(0.65, 0.35, 0.88, 1.0);
pub const ACCENT_ORANGE: Color = Color::new(0.95, 0.55, 0.18, 1.0);

pub const HP_RED: Color = Color::new(0.85, 0.20, 0.20, 1.0);
pub const HP_BG: Color = Color::new(0.25, 0.08, 0.08, 1.0);
#[allow(dead_code)]
pub const EXP_BLUE: Color = Color::new(0.20, 0.50, 0.90, 1.0);

/// Draws a styled panel with background and border
pub fn draw_panel(x: f32, y: f32, w: f32, h: f32, bg: Color, border: Color) {
    draw_rectangle(x, y, w, h, bg);
    draw_rectangle_lines(x, y, w, h, 2.0, border);
}

/// Draws a centered text within a bounding box
pub fn draw_centered_text(text: &str, cx: f32, cy: f32, font_size: f32, color: Color) {
    let dims = measure_text(text, None, font_size as u16, 1.0);
    draw_text(
        text,
        cx - dims.width / 2.0,
        cy + dims.height / 3.0,
        font_size,
        color,
    );
}

/// Draws an HP / progress bar with current and max values
pub fn draw_progress_bar(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    current: f32,
    max: f32,
    fill_color: Color,
    bg_color: Color,
    label: Option<&str>,
) {
    let clamped_ratio = (current / max.max(1.0)).clamp(0.0, 1.0);
    draw_rectangle(x, y, w, h, bg_color);
    if clamped_ratio > 0.0 {
        draw_rectangle(x, y, w * clamped_ratio, h, fill_color);
    }
    draw_rectangle_lines(x, y, w, h, 1.5, BORDER_DARK);

    let text = match label {
        Some(lbl) => format!("{}: {}/{}", lbl, current as i32, max as i32),
        None => format!("{}/{}", current as i32, max as i32),
    };
    draw_centered_text(&text, x + w / 2.0, y + h / 2.0, (h * 0.7).max(12.0), TEXT_PRIMARY);
}
