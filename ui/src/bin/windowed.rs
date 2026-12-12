use macroquad::prelude::*;
use main_engine::MainEngine;
use shared::{Command, Direction, Outcome, SceneView, TileKind};

const BOARD_X: f32 = 32.0;
const BOARD_Y: f32 = 96.0;
const CELL_SIZE: f32 = 52.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Labirynth v2 MVP - Macroquad".to_string(),
        window_width: 1280,
        window_height: 800,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut engine = MainEngine::init();
    let mut log_messages = vec!["Labirynth v2 MVP - Macroquad UI".to_string()];

    loop {
        clear_background(Color::from_rgba(20, 27, 38, 255));
        draw_text("LABIRYNTH V2 MVP  |  MACROQUAD", 28.0, 40.0, 30.0, SKYBLUE);

        let scene = engine.get_scene_view();
        draw_scene(&scene);
        draw_footer(&log_messages);

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        if let Some(command) = read_command(&scene) {
            dispatch_command(&mut engine, command, &mut log_messages);
        }

        next_frame().await;
    }
}

fn draw_scene(scene: &SceneView<'_>) {
    match scene {
        SceneView::Town {} => {
            draw_text("TOWN", 32.0, 90.0, 28.0, GOLD);
            draw_text(
                "Press ENTER to enter the labyrinth.",
                32.0,
                130.0,
                22.0,
                WHITE,
            );
        }
        SceneView::Labirynth {
            tiles,
            width,
            height,
            player_pos,
        } => draw_labyrinth(tiles, *width, *height, *player_pos),
        SceneView::Fight { view } => draw_fight(*view),
        SceneView::Trap {
            difficulty,
            trap_name,
        } => {
            draw_text("TRAP", 32.0, 90.0, 28.0, ORANGE);
            draw_text(
                &format!("{trap_name}  |  Difficulty: {difficulty}"),
                32.0,
                130.0,
                22.0,
                WHITE,
            );
        }
        SceneView::Defeat => {
            draw_text("DEFEAT", 32.0, 100.0, 42.0, RED);
            draw_text("The party has fallen.", 32.0, 145.0, 24.0, WHITE);
        }
    }
}

fn draw_labyrinth(tiles: &[shared::Tile], width: u32, height: u32, player_pos: (u32, u32)) {
    draw_text(
        &format!("LABYRINTH  |  {width} x {height}"),
        32.0,
        82.0,
        24.0,
        GOLD,
    );
    let size = (CELL_SIZE * 0.65).min(42.0);
    for y in 0..height {
        for x in 0..width {
            let px = BOARD_X + x as f32 * size;
            let py = BOARD_Y + y as f32 * size;
            let index = (y * width + x) as usize;
            let tile_color = match tiles.get(index) {
                Some(tile) if tile.visited => match &tile.kind {
                    TileKind::Chamber(_) => Color::from_rgba(75, 96, 122, 255),
                    TileKind::Corridor(_) => Color::from_rgba(53, 69, 89, 255),
                    TileKind::Undiscovered => Color::from_rgba(33, 42, 56, 255),
                },
                _ => Color::from_rgba(28, 36, 48, 255),
            };
            draw_rectangle(px, py, size - 2.0, size - 2.0, tile_color);
            if (x, y) == player_pos {
                draw_text("P", px + size * 0.28, py + size * 0.72, 22.0, LIME);
            }
        }
    }
    draw_text(
        "Move: W/A/S/D or arrow keys",
        BOARD_X,
        BOARD_Y + height as f32 * size + 28.0,
        18.0,
        LIGHTGRAY,
    );
}

fn draw_fight(view: &dyn shared::FightSceneView) {
    let (width, height) = view.board_size();
    draw_text(
        &format!("BATTLEFIELD  |  {width} x {height}"),
        BOARD_X,
        82.0,
        24.0,
        GOLD,
    );

    for y in 0..height {
        for x in 0..width {
            let px = BOARD_X + x as f32 * CELL_SIZE;
            let py = BOARD_Y + y as f32 * CELL_SIZE;
            draw_rectangle(
                px,
                py,
                CELL_SIZE - 2.0,
                CELL_SIZE - 2.0,
                Color::from_rgba(39, 50, 65, 255),
            );
            draw_rectangle_lines(px, py, CELL_SIZE - 2.0, CELL_SIZE - 2.0, 1.0, GRAY);
            draw_text(
                &format!("{x},{y}"),
                px + 4.0,
                py + 16.0,
                11.0,
                Color::from_rgba(145, 158, 175, 255),
            );
        }
    }

    for index in 0..view.combatant_count() {
        let Some(combatant) = view.combatant(index) else {
            continue;
        };
        if combatant.creature.combat.hp <= 0 {
            continue;
        }
        let (x, y) = combatant.position;
        let px = BOARD_X + x as f32 * CELL_SIZE;
        let py = BOARD_Y + y as f32 * CELL_SIZE;
        let color = if combatant.is_player { LIME } else { RED };
        let name = combatant.creature.name.as_str();
        let marker = if combatant.is_active { ">" } else { "" };
        draw_text(
            &format!("{marker}{}", short_name(name)),
            px + 5.0,
            py + 37.0,
            18.0,
            color,
        );
    }

    let panel_x = BOARD_X + width as f32 * CELL_SIZE + 26.0;
    draw_text("COMBATANTS", panel_x, BOARD_Y + 12.0, 22.0, SKYBLUE);
    let mut visible_index = 0;
    for index in 0..view.combatant_count() {
        let Some(combatant) = view.combatant(index) else {
            continue;
        };
        let creature = combatant.creature;
        if creature.combat.hp <= 0 {
            continue;
        }
        let marker = if combatant.is_active { "> " } else { "  " };
        let ranged = creature
            .equipped_ranged_weapon
            .as_ref()
            .map(|weapon| weapon.name.as_str())
            .unwrap_or("None");
        let color = if combatant.is_player { LIME } else { RED };
        let y = BOARD_Y + 42.0 + visible_index as f32 * 46.0;
        visible_index += 1;
        draw_text(
            &format!("{marker}{}", creature.name),
            panel_x,
            y,
            18.0,
            color,
        );
        draw_text(
            &format!(
                "HP {}/{}  Melee: {}  Ranged: {}",
                creature.combat.hp,
                creature.combat.max_hp,
                creature
                    .equipped_weapon
                    .as_ref()
                    .map(|weapon| weapon.name.as_str())
                    .unwrap_or("Fists"),
                ranged
            ),
            panel_x + 8.0,
            y + 20.0,
            14.0,
            LIGHTGRAY,
        );
    }
    draw_text(
        "Left click: move/melee   Right click: ranged",
        BOARD_X,
        BOARD_Y + height as f32 * CELL_SIZE + 28.0,
        18.0,
        LIGHTGRAY,
    );
}

fn short_name(name: &str) -> &str {
    let end = name
        .char_indices()
        .nth(3)
        .map_or(name.len(), |(index, _)| index);
    &name[..end]
}

fn draw_footer(log_messages: &[String]) {
    let y = screen_height() - 72.0;
    draw_line(
        24.0,
        y - 16.0,
        screen_width() - 24.0,
        y - 16.0,
        1.0,
        DARKGRAY,
    );
    for (index, message) in log_messages.iter().rev().take(3).rev().enumerate() {
        draw_text(message, 28.0, y + index as f32 * 20.0, 16.0, LIGHTGRAY);
    }
    draw_text("ESC: quit", screen_width() - 110.0, 30.0, 16.0, GRAY);
}

fn read_command(scene: &SceneView<'_>) -> Option<Command> {
    match scene {
        SceneView::Town {} if is_key_pressed(KeyCode::Enter) => Some(Command::EnterLabirynth(1)),
        SceneView::Labirynth { .. } => {
            if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                Some(Command::Move(Direction::Up))
            } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                Some(Command::Move(Direction::Down))
            } else if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                Some(Command::Move(Direction::Left))
            } else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                Some(Command::Move(Direction::Right))
            } else {
                None
            }
        }
        SceneView::Fight { view } => {
            if is_mouse_button_pressed(MouseButton::Left)
                || is_mouse_button_pressed(MouseButton::Right)
            {
                let (mouse_x, mouse_y) = mouse_position();
                let (width, height) = view.board_size();
                if mouse_x < BOARD_X || mouse_y < BOARD_Y {
                    return None;
                }
                let x = ((mouse_x - BOARD_X) / CELL_SIZE) as u32;
                let y = ((mouse_y - BOARD_Y) / CELL_SIZE) as u32;
                if x >= width || y >= height {
                    return None;
                }
                let x = x as u16;
                let y = y as u16;
                return if is_mouse_button_pressed(MouseButton::Right) {
                    Some(Command::RightClick(x, y))
                } else {
                    Some(Command::Click(x, y))
                };
            }
            if is_key_pressed(KeyCode::Space) {
                Some(Command::Wait)
            } else if is_key_pressed(KeyCode::D) {
                Some(Command::Defend)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn dispatch_command(engine: &mut MainEngine, command: Command, logs: &mut Vec<String>) {
    let was_fight = matches!(engine.get_scene_view(), SceneView::Fight { .. });
    let outcomes = engine.process_command(command.clone());
    record_outcomes(logs, &command, &outcomes);

    let should_run_enemies = was_fight
        && matches!(command, Command::Click(_, _) | Command::RightClick(_, _))
        && outcomes.iter().any(|outcome| {
            matches!(
                outcome,
                Outcome::Moved(_, _)
                    | Outcome::AttackedWithMelee(_)
                    | Outcome::AttackedWithRanged(_)
            )
        });
    if !should_run_enemies {
        return;
    }

    let count = match engine.get_scene_view() {
        SceneView::Fight { view } => view.combatant_count(),
        _ => 0,
    };
    for _ in 0..count {
        let outcomes = engine.process_command(Command::EnemyMove);
        if outcomes.contains(&Outcome::IllegalMove) {
            break;
        }
        record_outcomes(logs, &Command::EnemyMove, &outcomes);
        if outcomes.iter().any(|outcome| {
            matches!(
                outcome,
                Outcome::BattleWon | Outcome::LeaderDied | Outcome::AllTeamDied
            )
        }) {
            break;
        }
    }
}

fn record_outcomes(logs: &mut Vec<String>, command: &Command, outcomes: &[Outcome]) {
    logs.push(format!("{command:?}: {outcomes:?}"));
    if logs.len() > 20 {
        logs.drain(..logs.len() - 20);
    }
}
