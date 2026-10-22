use macroquad::prelude::*;
use main_engine::MainEngine;
use shared::{SceneView, TileKind};

#[macroquad::main("Labirynth v2")]
async fn main() {
    let mut engine = MainEngine::default();

    loop {
        clear_background(BLACK);

        let scene = engine.get_scene_view();

        match scene {
            SceneView::Labirynth {
                tiles,
                width,
                height,
                player_pos,
            } => {
                draw_labirynth(tiles, width, height, player_pos);
            }
            SceneView::Town {} => {
                draw_text("Town Square", 20.0, 30.0, 30.0, WHITE);
                draw_text("Press P to Pause", 20.0, 60.0, 20.0, GRAY);
            }
            SceneView::Fight { .. } => {
                draw_text("Combat Mode", 20.0, 30.0, 30.0, RED);
            }
            SceneView::Trap { trap_name, .. } => {
                draw_text(&format!("Trap: {}", trap_name), 20.0, 30.0, 30.0, YELLOW);
            }
        }

        draw_hud();

        if is_key_pressed(KeyCode::P) {
            engine.process_command(shared::Command::Pause);
        }

        next_frame().await
    }
}

fn draw_labirynth(tiles: &[shared::Tile], width: u32, height: u32, player_pos: (u32, u32)) {
    let tile_size = 32.0;
    let offset_x = 50.0;
    let offset_y = 50.0;

    for y in 0..height {
        for x in 0..width {
            let idx = (y * width + x) as usize;
            if idx >= tiles.len() {
                continue;
            }

            let tile = &tiles[idx];
            let pos_x = offset_x + x as f32 * tile_size;
            let pos_y = offset_y + y as f32 * tile_size;

            let color = match tile.kind {
                TileKind::Corridor(_) => DARKGRAY,
                TileKind::Chamber(_) => GRAY,
                TileKind::Undiscovered => BLACK,
            };

            draw_rectangle(pos_x, pos_y, tile_size, tile_size, color);

            // Draw walls (if walls are represented by the bool flags in shared::Tile)
            // Based on shared/src/labirynth_tiles.rs:
            // pub struct Tile { pub up: bool, pub down: bool, pub left: bool, pub right: bool, ... }
            // If bool is true, it might mean there is a passage, or a wall.
            // Usually true means "is there a connection/passage".
            if !tile.up {
                draw_line(pos_x, pos_y, pos_x + tile_size, pos_y, 2.0, WHITE);
            }
            if !tile.down {
                draw_line(
                    pos_x,
                    pos_y + tile_size,
                    pos_x + tile_size,
                    pos_y + tile_size,
                    2.0,
                    WHITE,
                );
            }
            if !tile.left {
                draw_line(pos_x, pos_y, pos_x, pos_y + tile_size, 2.0, WHITE);
            }
            if !tile.right {
                draw_line(
                    pos_x + tile_size,
                    pos_y,
                    pos_x + tile_size,
                    pos_y + tile_size,
                    2.0,
                    WHITE,
                );
            }
        }
    }

    // Draw player
    draw_circle(
        offset_x + player_pos.0 as f32 * tile_size + tile_size / 2.0,
        offset_y + player_pos.1 as f32 * tile_size + tile_size / 2.0,
        tile_size / 3.0,
        BLUE,
    );
}

fn draw_hud() {
    draw_rectangle(
        0.0,
        screen_height() - 100.0,
        screen_width(),
        100.0,
        Color::new(0.1, 0.1, 0.1, 1.0),
    );
    draw_text(
        "Health: 100/100 | Gold: 0",
        20.0,
        screen_height() - 40.0,
        20.0,
        WHITE,
    );
}
