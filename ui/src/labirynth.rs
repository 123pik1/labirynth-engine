use crate::theme::*;
use crate::widgets::{button, draw_panel};
use macroquad::prelude::*;
use shared::{Command, Direction, Tile, TileKind};

pub struct LabirynthUIState {
    pub zoom: f32,
    pub camera_x: f32,
    pub camera_y: f32,
}

impl Default for LabirynthUIState {
    fn default() -> Self {
        Self {
            zoom: 42.0,
            camera_x: 0.0,
            camera_y: 0.0,
        }
    }
}

pub fn render_labirynth(
    tiles: &[Tile],
    width: u32,
    height: u32,
    player_pos: (u32, u32),
    ui_state: &mut LabirynthUIState,
) -> Option<Command> {
    let mut command_to_send: Option<Command> = None;
    let sw = screen_width();
    let sh = screen_height();

    // Map viewport area (leave space for top status bar and bottom HUD)
    let view_top = 46.0;
    let view_bottom = sh - 145.0;
    let view_h = view_bottom - view_top;
    let view_w = sw;

    // Smoothly track player position with camera
    let target_cx = player_pos.0 as f32 * ui_state.zoom + ui_state.zoom / 2.0;
    let target_cy = player_pos.1 as f32 * ui_state.zoom + ui_state.zoom / 2.0;
    ui_state.camera_x += (target_cx - ui_state.camera_x) * 0.15;
    ui_state.camera_y += (target_cy - ui_state.camera_y) * 0.15;

    let offset_x = view_w / 2.0 - ui_state.camera_x;
    let offset_y = view_top + view_h / 2.0 - ui_state.camera_y;

    // Background dungeon darkness
    draw_rectangle(0.0, view_top, view_w, view_h, BG_DARK);

    // Render Tiles
    let tile_size = ui_state.zoom;
    for y in 0..height {
        for x in 0..width {
            let idx = (y * width + x) as usize;
            if idx >= tiles.len() {
                continue;
            }

            let tile = &tiles[idx];
            let px = offset_x + x as f32 * tile_size;
            let py = offset_y + y as f32 * tile_size;

            // Cull tiles outside viewport
            if px + tile_size < 0.0 || px > view_w || py + tile_size < view_top || py > view_bottom
            {
                continue;
            }

            // Floor rendering
            match tile.kind {
                TileKind::Undiscovered => {
                    draw_rectangle(
                        px,
                        py,
                        tile_size,
                        tile_size,
                        Color::new(0.04, 0.04, 0.05, 1.0),
                    );
                }
                TileKind::Corridor(_) => {
                    let floor_col = if tile.visited {
                        Color::new(0.20, 0.22, 0.27, 1.0)
                    } else {
                        Color::new(0.12, 0.13, 0.16, 1.0)
                    };
                    draw_rectangle(px, py, tile_size, tile_size, floor_col);
                    draw_rectangle_lines(
                        px,
                        py,
                        tile_size,
                        tile_size,
                        1.0,
                        Color::new(0.15, 0.16, 0.20, 0.6),
                    );
                }
                TileKind::Chamber(_) => {
                    let chamber_col = if tile.visited {
                        Color::new(0.26, 0.28, 0.35, 1.0)
                    } else {
                        Color::new(0.15, 0.16, 0.20, 1.0)
                    };
                    draw_rectangle(px, py, tile_size, tile_size, chamber_col);
                    // Chamber stone tile pattern
                    draw_rectangle_lines(
                        px + 4.0,
                        py + 4.0,
                        tile_size - 8.0,
                        tile_size - 8.0,
                        1.0,
                        Color::new(0.32, 0.35, 0.42, 0.7),
                    );
                }
            }

            // Draw Walls (where passage flag is false)
            let wall_color = Color::new(0.70, 0.75, 0.85, 1.0);
            let wall_thickness = 3.5;

            if !tile.up {
                draw_line(px, py, px + tile_size, py, wall_thickness, wall_color);
            }
            if !tile.down {
                draw_line(
                    px,
                    py + tile_size,
                    px + tile_size,
                    py + tile_size,
                    wall_thickness,
                    wall_color,
                );
            }
            if !tile.left {
                draw_line(px, py, px, py + tile_size, wall_thickness, wall_color);
            }
            if !tile.right {
                draw_line(
                    px + tile_size,
                    py,
                    px + tile_size,
                    py + tile_size,
                    wall_thickness,
                    wall_color,
                );
            }
        }
    }

    // Draw Player Token with animated pulse
    let p_center_x = offset_x + player_pos.0 as f32 * tile_size + tile_size / 2.0;
    let p_center_y = offset_y + player_pos.1 as f32 * tile_size + tile_size / 2.0;
    let pulse = (get_time() as f32 * 4.0).sin() * 2.0;

    // Glowing aura
    draw_circle(
        p_center_x,
        p_center_y,
        tile_size / 2.8 + pulse,
        Color::new(0.2, 0.6, 0.9, 0.3),
    );
    // Core token
    draw_circle(p_center_x, p_center_y, tile_size / 3.2, ACCENT_BLUE);
    draw_circle_lines(p_center_x, p_center_y, tile_size / 3.2, 2.0, WHITE);
    // Inner emblem
    draw_circle(p_center_x, p_center_y, tile_size / 7.0, ACCENT_GOLD);

    // Handle Keyboard Movement
    if is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up) {
        command_to_send = Some(Command::Move(Direction::Up));
    } else if is_key_pressed(KeyCode::S) || is_key_pressed(KeyCode::Down) {
        command_to_send = Some(Command::Move(Direction::Down));
    } else if is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::Left) {
        command_to_send = Some(Command::Move(Direction::Left));
    } else if is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::Right) {
        command_to_send = Some(Command::Move(Direction::Right));
    } else if is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Space) {
        command_to_send = Some(Command::Interact);
    }

    // On-Screen Minimap (Top-right corner)
    let mm_size = 130.0;
    let mm_x = sw - mm_size - 18.0;
    let mm_y = view_top + 14.0;
    draw_panel(
        mm_x,
        mm_y,
        mm_size,
        mm_size,
        Color::new(0.08, 0.09, 0.12, 0.88),
        BORDER_GOLD,
    );
    draw_text("MINIMAP", mm_x + 8.0, mm_y + 16.0, 13.0, TEXT_GOLD);

    if width > 0 && height > 0 {
        let mm_tile_w = (mm_size - 16.0) / width as f32;
        let mm_tile_h = (mm_size - 28.0) / height as f32;
        for y in 0..height {
            for x in 0..width {
                let idx = (y * width + x) as usize;
                if idx < tiles.len() && tiles[idx].visited {
                    let mx = mm_x + 8.0 + x as f32 * mm_tile_w;
                    let my = mm_y + 22.0 + y as f32 * mm_tile_h;
                    draw_rectangle(mx, my, mm_tile_w.max(1.5), mm_tile_h.max(1.5), TEXT_MUTED);
                }
            }
        }
        // Player on minimap
        let pmx = mm_x + 8.0 + player_pos.0 as f32 * mm_tile_w;
        let pmy = mm_y + 22.0 + player_pos.1 as f32 * mm_tile_h;
        draw_circle(pmx, pmy, 3.0, ACCENT_RED);
    }

    // Coordinates and Info Overlay Panel (Top-left)
    draw_panel(
        18.0,
        view_top + 14.0,
        190.0,
        48.0,
        Color::new(0.08, 0.09, 0.12, 0.88),
        BORDER_DARK,
    );
    draw_text(
        &format!("Pos: ({}, {})", player_pos.0, player_pos.1),
        28.0,
        view_top + 34.0,
        15.0,
        TEXT_PRIMARY,
    );
    draw_text(
        "Mode: Exploration",
        28.0,
        view_top + 52.0,
        13.0,
        TEXT_SECONDARY,
    );

    // On-screen Virtual D-Pad (Bottom-right)
    let dpad_cx = sw - 80.0;
    let dpad_cy = view_bottom - 75.0;
    let dpad_btn_size = 36.0;

    if button(
        dpad_cx - dpad_btn_size / 2.0,
        dpad_cy - dpad_btn_size * 1.3,
        dpad_btn_size,
        dpad_btn_size,
        "▲",
        None,
    ) {
        command_to_send = Some(Command::Move(Direction::Up));
    }
    if button(
        dpad_cx - dpad_btn_size / 2.0,
        dpad_cy + dpad_btn_size * 0.3,
        dpad_btn_size,
        dpad_btn_size,
        "▼",
        None,
    ) {
        command_to_send = Some(Command::Move(Direction::Down));
    }
    if button(
        dpad_cx - dpad_btn_size * 1.3,
        dpad_cy - dpad_btn_size / 2.0,
        dpad_btn_size,
        dpad_btn_size,
        "◄",
        None,
    ) {
        command_to_send = Some(Command::Move(Direction::Left));
    }
    if button(
        dpad_cx + dpad_btn_size * 0.3,
        dpad_cy - dpad_btn_size / 2.0,
        dpad_btn_size,
        dpad_btn_size,
        "►",
        None,
    ) {
        command_to_send = Some(Command::Move(Direction::Right));
    }

    // Click on canvas to trigger Command::Click
    if is_mouse_button_pressed(MouseButton::Left) {
        let (mx, my) = mouse_position();
        if mx >= 0.0 && mx <= view_w && my >= view_top && my <= view_bottom && mx < sw - 160.0 {
            let gx = ((mx - offset_x) / tile_size).floor() as i32;
            let gy = ((my - offset_y) / tile_size).floor() as i32;
            if gx >= 0 && gx < width as i32 && gy >= 0 && gy < height as i32 {
                command_to_send = Some(Command::Click(gx as u16, gy as u16));
            }
        }
    }

    command_to_send
}
