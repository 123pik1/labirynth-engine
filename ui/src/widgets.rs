use macroquad::prelude::*;
pub use crate::theme::*;

/// A reusable interactive button that returns true when clicked.
pub fn button(x: f32, y: f32, w: f32, h: f32, text: &str, accent: Option<Color>) -> bool {
    let (mx, my) = mouse_position();
    let is_hovered = mx >= x && mx <= x + w && my >= y && my <= y + h;
    let is_clicked = is_hovered && is_mouse_button_pressed(MouseButton::Left);

    let base_color = accent.unwrap_or(BG_PANEL_ALT);
    let fill_color = if is_hovered {
        Color::new(
            (base_color.r * 1.3).min(1.0),
            (base_color.g * 1.3).min(1.0),
            (base_color.b * 1.3).min(1.0),
            1.0,
        )
    } else {
        base_color
    };

    let border_color = if is_hovered { BORDER_GOLD } else { BORDER_LIGHT };

    draw_rectangle(x, y, w, h, fill_color);
    draw_rectangle_lines(x, y, w, h, 2.0, border_color);

    let text_color = if is_hovered { TEXT_GOLD } else { TEXT_PRIMARY };
    draw_centered_text(text, x + w / 2.0, y + h / 2.0, (h * 0.45).clamp(13.0, 18.0), text_color);

    is_clicked
}

/// A compact icon/action button
#[allow(dead_code)]
pub fn icon_button(x: f32, y: f32, size: f32, icon: &str, is_active: bool) -> bool {
    let (mx, my) = mouse_position();
    let is_hovered = mx >= x && mx <= x + size && my >= y && my <= y + size;
    let is_clicked = is_hovered && is_mouse_button_pressed(MouseButton::Left);

    let fill_color = if is_active {
        Color::new(0.3, 0.4, 0.6, 1.0)
    } else if is_hovered {
        BG_PANEL_ALT
    } else {
        BG_PANEL
    };

    let border_color = if is_active {
        BORDER_GOLD
    } else if is_hovered {
        BORDER_LIGHT
    } else {
        BORDER_DARK
    };

    draw_rectangle(x, y, size, size, fill_color);
    draw_rectangle_lines(x, y, size, size, 1.5, border_color);

    let text_color = if is_active || is_hovered { TEXT_GOLD } else { TEXT_PRIMARY };
    draw_centered_text(icon, x + size / 2.0, y + size / 2.0, size * 0.5, text_color);

    is_clicked
}

/// A stat pill / badge: e.g. "ATK: 12"
pub fn stat_badge(x: f32, y: f32, w: f32, h: f32, label: &str, value: &str, color: Color) {
    draw_rectangle(x, y, w, h, Color::new(0.1, 0.12, 0.15, 0.9));
    draw_rectangle_lines(x, y, w, h, 1.0, BORDER_DARK);
    
    let text = format!("{}: {}", label, value);
    draw_centered_text(&text, x + w / 2.0, y + h / 2.0, h * 0.65, color);
}

/// Modal background dim overlay
pub fn draw_modal_scrim() {
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.0, 0.0, 0.0, 0.75),
    );
}
