mod fight;
mod hud;
mod labirynth;
mod mock;
mod pause;
mod theme;
mod town;
mod trap;
mod widgets;

use macroquad::prelude::*;
use main_engine::MainEngine;
use shared::game_state::FightPhase;
use shared::{Command, SceneView, TrapPhase};

use crate::fight::FightUIState;
use crate::hud::HudUIState;
use crate::labirynth::LabirynthUIState;
use crate::pause::PauseUIState;
use crate::theme::*;
use crate::town::TownState;
use crate::trap::TrapUIState;
use crate::widgets::button;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum StateMode {
    EngineLive,
    TownPreview,
    LabirynthPreview,
    FightTargetPreview,
    FightBattlePreview,
    FightLootPreview,
    TrapChoosePreview,
    TrapCheckPreview,
    PausePreview,
}

#[macroquad::main("Labirynth v2")]
async fn main() {
    let mut engine = MainEngine::default();

    // Mock data for comprehensive state preview & testing
    let mock_team = mock::create_mock_team();
    let mock_enemies = mock::create_mock_enemies();
    let mock_inventory = mock::create_mock_inventory();
    let mock_tiles = mock::create_mock_tiles(18, 14);
    let mut mock_player_pos: (u32, u32) = (4, 4);
    let mut gold: u32 = 250;
    let mut log_messages: Vec<String> = vec![
        "Game initialized. Connected to MainEngine.".to_string(),
        "Welcome to Labirynth v2! Press [Tab] to cycle state preview.".to_string(),
    ];

    // UI States
    let mut active_mode = StateMode::EngineLive;
    let mut is_paused = false;

    let mut town_state = TownState::default();
    let mut labirynth_ui_state = LabirynthUIState::default();
    let mut fight_ui_state = FightUIState::default();
    let mut trap_ui_state = TrapUIState::default();
    let mut pause_ui_state = PauseUIState::default();
    let mut hud_ui_state = HudUIState::default();

    loop {
        clear_background(BG_DARK);

        // Global key: Tab cycles state modes for rapid inspection
        if is_key_pressed(KeyCode::Tab) {
            active_mode = match active_mode {
                StateMode::EngineLive => StateMode::TownPreview,
                StateMode::TownPreview => StateMode::LabirynthPreview,
                StateMode::LabirynthPreview => StateMode::FightTargetPreview,
                StateMode::FightTargetPreview => StateMode::FightBattlePreview,
                StateMode::FightBattlePreview => StateMode::FightLootPreview,
                StateMode::FightLootPreview => StateMode::TrapChoosePreview,
                StateMode::TrapChoosePreview => StateMode::TrapCheckPreview,
                StateMode::TrapCheckPreview => StateMode::PausePreview,
                StateMode::PausePreview => StateMode::EngineLive,
            };
        }

        // Global key: Pause toggle (P or Escape)
        if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
            is_paused = !is_paused;
            engine.process_command(Command::Pause);
            log_messages.push(if is_paused {
                "Game paused.".to_string()
            } else {
                "Game resumed.".to_string()
            });
        }

        let mut command_to_dispatch: Option<Command> = None;

        // Determine current scene view to render
        match active_mode {
            StateMode::EngineLive => {
                let live_scene = engine.get_scene_view();
                match live_scene {
                    SceneView::Town {} => {
                        command_to_dispatch = town::render_town(
                            &mut town_state,
                            gold,
                            mock_team.iter().filter(|c| c.is_alive()).count(),
                        );
                    }
                    SceneView::Labirynth {
                        tiles,
                        width,
                        height,
                        player_pos,
                    } => {
                        command_to_dispatch = labirynth::render_labirynth(
                            tiles,
                            width,
                            height,
                            player_pos,
                            &mut labirynth_ui_state,
                        );
                    }
                    SceneView::Fight {
                        board_width,
                        board_height,
                        createures,
                    } => {
                        command_to_dispatch = fight::render_fight(
                            board_width,
                            board_height,
                            createures,
                            &mock_team,
                            FightPhase::Fighting,
                            &mut fight_ui_state,
                            &mock_inventory,
                        );
                    }
                    SceneView::Trap {
                        difficulty,
                        trap_name,
                    } => {
                        command_to_dispatch = trap::render_trap(
                            difficulty,
                            trap_name,
                            &mock_team,
                            TrapPhase::ChooseTrap,
                            &mut trap_ui_state,
                        );
                    }
                }
            }
            StateMode::TownPreview => {
                command_to_dispatch = town::render_town(
                    &mut town_state,
                    gold,
                    mock_team.iter().filter(|c| c.is_alive()).count(),
                );
            }
            StateMode::LabirynthPreview => {
                command_to_dispatch = labirynth::render_labirynth(
                    &mock_tiles,
                    18,
                    14,
                    mock_player_pos,
                    &mut labirynth_ui_state,
                );
            }
            StateMode::FightTargetPreview => {
                let mut combined = mock_team.clone();
                combined.extend(mock_enemies.clone());
                command_to_dispatch = fight::render_fight(
                    8,
                    8,
                    &combined,
                    &mock_team,
                    FightPhase::ChooseEnemy,
                    &mut fight_ui_state,
                    &mock_inventory,
                );
            }
            StateMode::FightBattlePreview => {
                let mut combined = mock_team.clone();
                combined.extend(mock_enemies.clone());
                command_to_dispatch = fight::render_fight(
                    8,
                    8,
                    &combined,
                    &mock_team,
                    FightPhase::Fighting,
                    &mut fight_ui_state,
                    &mock_inventory,
                );
            }
            StateMode::FightLootPreview => {
                let mut combined = mock_team.clone();
                combined.extend(mock_enemies.clone());
                command_to_dispatch = fight::render_fight(
                    8,
                    8,
                    &combined,
                    &mock_team,
                    FightPhase::Looting,
                    &mut fight_ui_state,
                    &mock_inventory,
                );
            }
            StateMode::TrapChoosePreview => {
                command_to_dispatch = trap::render_trap(
                    5,
                    "Ancient Poison Dart Wall",
                    &mock_team,
                    TrapPhase::ChooseTrap,
                    &mut trap_ui_state,
                );
            }
            StateMode::TrapCheckPreview => {
                command_to_dispatch = trap::render_trap(
                    5,
                    "Ancient Poison Dart Wall",
                    &mock_team,
                    TrapPhase::CheckingTrap,
                    &mut trap_ui_state,
                );
            }
            StateMode::PausePreview => {
                let (pause_cmd, should_quit) = pause::render_pause(&mut pause_ui_state);
                if let Some(cmd) = pause_cmd {
                    command_to_dispatch = Some(cmd);
                }
                if should_quit {
                    break;
                }
            }
        }

        // Render Persistent Bottom HUD & Action Logs
        hud::render_bottom_hud(&mock_team, &log_messages);

        // Render Top Bar with State Badge, Gold, and Pause button
        let state_label = match active_mode {
            StateMode::EngineLive => "Engine (Live)",
            StateMode::TownPreview => "Town Square",
            StateMode::LabirynthPreview => "Labyrinth",
            StateMode::FightTargetPreview => "Fight: Target",
            StateMode::FightBattlePreview => "Fight: Arena",
            StateMode::FightLootPreview => "Fight: Loot",
            StateMode::TrapChoosePreview => "Trap: Choose",
            StateMode::TrapCheckPreview => "Trap: Check",
            StateMode::PausePreview => "Pause Screen",
        };

        if let Some(top_bar_cmd) =
            hud::render_top_bar(gold, state_label, is_paused, &mut hud_ui_state)
        {
            command_to_dispatch = Some(top_bar_cmd);
        }

        // State Switcher Bar (Quick Navigation bar below top bar)
        render_state_switcher(&mut active_mode);

        // Render Inventory Modal if open
        if hud_ui_state.show_inventory {
            if let Some(inv_cmd) = hud::render_inventory_modal(&mock_inventory, &mut hud_ui_state) {
                command_to_dispatch = Some(inv_cmd);
            }
        }

        // Render Pause Modal if game is paused
        if is_paused && active_mode != StateMode::PausePreview {
            let (pause_cmd, should_quit) = pause::render_pause(&mut pause_ui_state);
            if let Some(cmd) = pause_cmd {
                command_to_dispatch = Some(cmd.clone());
                if cmd == Command::Pause {
                    is_paused = false;
                }
            }
            if should_quit {
                break;
            }
        }

        // Route all triggered commands exclusively through MainEngine
        if let Some(cmd) = command_to_dispatch {
            log_messages.push(format!("Command sent to MainEngine: {:?}", cmd));
            engine.process_command(cmd.clone());

            // Handle local UI responsiveness in preview mode
            match cmd {
                Command::Move(dir) => match dir {
                    shared::Direction::Up if mock_player_pos.1 > 0 => mock_player_pos.1 -= 1,
                    shared::Direction::Down if mock_player_pos.1 < 13 => mock_player_pos.1 += 1,
                    shared::Direction::Left if mock_player_pos.0 > 0 => mock_player_pos.0 -= 1,
                    shared::Direction::Right if mock_player_pos.0 < 17 => mock_player_pos.0 += 1,
                    _ => {}
                },
                Command::Pause => {
                    is_paused = !is_paused;
                }
                Command::EnterLabirynth(level) => {
                    log_messages.push(format!("Entered Labyrinth floor {}", level));
                    active_mode = StateMode::LabirynthPreview;
                }
                Command::Confirm => {
                    if active_mode == StateMode::FightLootPreview {
                        gold += 75;
                        log_messages
                            .push("Loot claimed (+75 Gold). Returning to Labyrinth.".to_string());
                        active_mode = StateMode::LabirynthPreview;
                    }
                }
                Command::Cancel => {
                    if active_mode != StateMode::TownPreview {
                        log_messages.push("Retreated back to Town.".to_string());
                        active_mode = StateMode::TownPreview;
                    }
                }
                _ => {}
            }
        }

        next_frame().await
    }
}

fn render_state_switcher(active_mode: &mut StateMode) {
    let sw = screen_width();
    let bar_y = 42.0;
    let bar_h = 24.0;

    draw_rectangle(0.0, bar_y, sw, bar_h, Color::new(0.09, 0.10, 0.13, 0.95));
    draw_line(0.0, bar_y + bar_h, sw, bar_y + bar_h, 1.0, BORDER_DARK);

    draw_text(
        "UI State Preview [Tab to cycle]:",
        10.0,
        bar_y + 16.0,
        12.0,
        TEXT_MUTED,
    );

    let modes = [
        (StateMode::EngineLive, "1:Live Engine"),
        (StateMode::TownPreview, "2:Town"),
        (StateMode::LabirynthPreview, "3:Labyrinth"),
        (StateMode::FightTargetPreview, "4:Fight(Target)"),
        (StateMode::FightBattlePreview, "5:Fight(Battle)"),
        (StateMode::FightLootPreview, "6:Fight(Loot)"),
        (StateMode::TrapChoosePreview, "7:Trap(Choose)"),
        (StateMode::TrapCheckPreview, "8:Trap(Check)"),
        (StateMode::PausePreview, "9:Pause"),
    ];

    let start_x = 215.0;
    let btn_w = (sw - start_x - 10.0) / modes.len() as f32;

    for (i, (mode, label)) in modes.iter().enumerate() {
        let x = start_x + i as f32 * btn_w;
        let is_current = *active_mode == *mode;
        let accent = if is_current {
            Some(ACCENT_GOLD)
        } else {
            Some(Color::new(0.14, 0.16, 0.20, 0.8))
        };
        if button(
            x + 2.0,
            bar_y + 2.0,
            btn_w - 4.0,
            bar_h - 4.0,
            label,
            accent,
        ) {
            *active_mode = *mode;
        }
    }
}
