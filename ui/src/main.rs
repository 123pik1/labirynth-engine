mod input;
mod mock;
mod render;

use main_engine::MainEngine;
use shared::{Command, Direction, HudView, Outcome, SceneView};
use std::io::{self, Write};

use crate::input::{StateMode, UIAction};
use crate::render::*;

fn main() {
    let mut engine = MainEngine::init();

    // Mock data for preview, testing and fallback exploration
    let mock_team = mock::create_mock_team();
    let mock_enemies = mock::create_mock_enemies();
    let mock_inventory = mock::create_mock_inventory();
    let mock_tiles = mock::create_mock_tiles(18, 14);
    let mut mock_player_pos: (u32, u32) = (4, 4);
    let gold: u32 = 250;
    let mut log_messages: Vec<String> = vec![
        "Game initialized. Mediator connection established with MainEngine.".to_string(),
        "Welcome to Labirynth v2 MVP CLI! Type 'help' for commands or 'mode' to switch scenes."
            .to_string(),
    ];

    let mut active_mode = StateMode::EngineLive;
    let mut is_paused = false;

    loop {
        clear_screen();

        if is_paused {
            render_pause_menu();
        } else {
            match active_mode {
                StateMode::EngineLive => {
                    let live_scene = engine.get_scene_view();
                    render_scene(&live_scene);
                }
                StateMode::TownPreview => {
                    render_town();
                }
                StateMode::LabirynthPreview => {
                    render_labirynth(&mock_tiles, 18, 14, mock_player_pos);
                }
                StateMode::FightPreview => {
                    let preview = mock::MockFightView::new(8, 8, &mock_team, &mock_enemies);
                    render_fight(&preview);
                }
                StateMode::TrapPreview => {
                    render_trap(5, "Ancient Poison Dart Wall");
                }
            }
        }

        if active_mode == StateMode::EngineLive {
            let hud_view = engine.get_hud_view(&log_messages);
            render_hud(&hud_view);
        } else {
            let hud_view = HudView {
                team_members: &mock_team,
                gold,
                log_messages: &log_messages,
            };
            render_hud(&hud_view);
        }

        // Interactive Prompt
        let mode_tag = match active_mode {
            StateMode::EngineLive => "Live Engine",
            StateMode::TownPreview => "Town",
            StateMode::LabirynthPreview => "Labyrinth",
            StateMode::FightPreview => "Fight",
            StateMode::TrapPreview => "Trap",
        };

        print!(
            "\n{COLOR_BOLD}{COLOR_CYAN}[Labirynth v2 MVP CLI :: {}]{COLOR_RESET} > ",
            mode_tag
        );
        io::stdout().flush().unwrap();

        let mut user_input = String::new();
        if io::stdin().read_line(&mut user_input).is_err() {
            break;
        }

        let action = input::parse_user_input(&user_input);

        match action {
            UIAction::Quit => {
                println!("\n  Exiting Labirynth v2. Safe travels, adventurer!\n");
                break;
            }
            UIAction::ShowHelp => {
                clear_screen();
                render_help();
                print!("  {COLOR_DIM}Press [Enter] to return...{COLOR_RESET}");
                io::stdout().flush().unwrap();
                let mut pause_buf = String::new();
                let _ = io::stdin().read_line(&mut pause_buf);
            }
            UIAction::ShowTeam => {
                clear_screen();
                render_team_details(&mock_team);
                print!("  {COLOR_DIM}Press [Enter] to return...{COLOR_RESET}");
                io::stdout().flush().unwrap();
                let mut pause_buf = String::new();
                let _ = io::stdin().read_line(&mut pause_buf);
            }
            UIAction::ShowInventory => {
                clear_screen();
                render_inventory_view(&mock_inventory, gold);
                print!("  {COLOR_DIM}Press [Enter] to return...{COLOR_RESET}");
                io::stdout().flush().unwrap();
                let mut pause_buf = String::new();
                let _ = io::stdin().read_line(&mut pause_buf);
            }
            UIAction::SwitchMode(new_mode) => {
                log_messages.push(format!("UI Mode switched to: {:?}", new_mode));
                active_mode = new_mode;
            }
            UIAction::EngineCommand(cmd) => {
                log_messages.push(format!("Command sent to MainEngine: {:?}", cmd));
                let was_fight_scene = matches!(engine.get_scene_view(), SceneView::Fight { .. });

                // Mediated dispatch to MainEngine
                let outcomes = engine.process_command(cmd.clone());
                for outcome in &outcomes {
                    log_messages.push(format!("Engine outcome: {:?}", outcome));
                }

                let should_run_enemy_turns = was_fight_scene
                    && matches!(
                        &cmd,
                        Command::Click(_, _) | Command::RightClick(_, _)
                    )
                    && outcomes.iter().any(|outcome| {
                        matches!(
                            outcome,
                            Outcome::Moved(_, _)
                                | Outcome::AttackedWithMelee(_)
                                | Outcome::AttackedWithRanged(_)
                        )
                    });
                if should_run_enemy_turns {
                    let combatant_count = match engine.get_scene_view() {
                        SceneView::Fight { view } => view.combatant_count(),
                        _ => 0,
                    };

                    for _ in 0..combatant_count {
                        let enemy_outcomes = engine.process_command(Command::EnemyMove);
                        if enemy_outcomes.contains(&Outcome::IllegalMove) {
                            break;
                        }

                        let fight_ended = enemy_outcomes.iter().any(|outcome| {
                            matches!(
                                outcome,
                                Outcome::BattleWon
                                    | Outcome::LeaderDied
                                    | Outcome::AllTeamDied
                            )
                        });
                        for outcome in enemy_outcomes {
                            log_messages.push(format!("Engine outcome: {:?}", outcome));
                        }
                        if fight_ended {
                            break;
                        }
                    }
                }

                // Local responsiveness for previews & state tracking
                match cmd {
                    Command::Pause => {
                        is_paused = !is_paused;
                        log_messages.push(if is_paused {
                            "Game paused.".to_string()
                        } else {
                            "Game resumed.".to_string()
                        });
                    }
                    Command::Move(dir) => {
                        if active_mode == StateMode::LabirynthPreview {
                            let curr_idx = (mock_player_pos.1 * 18 + mock_player_pos.0) as usize;
                            if let Some(t) = mock_tiles.get(curr_idx) {
                                match dir {
                                    Direction::Up if t.up && mock_player_pos.1 > 0 => {
                                        mock_player_pos.1 -= 1;
                                        log_messages.push(format!(
                                            "Moved North to ({}, {})",
                                            mock_player_pos.0, mock_player_pos.1
                                        ));
                                    }
                                    Direction::Down if t.down && mock_player_pos.1 < 13 => {
                                        mock_player_pos.1 += 1;
                                        log_messages.push(format!(
                                            "Moved South to ({}, {})",
                                            mock_player_pos.0, mock_player_pos.1
                                        ));
                                    }
                                    Direction::Left if t.left && mock_player_pos.0 > 0 => {
                                        mock_player_pos.0 -= 1;
                                        log_messages.push(format!(
                                            "Moved West to ({}, {})",
                                            mock_player_pos.0, mock_player_pos.1
                                        ));
                                    }
                                    Direction::Right if t.right && mock_player_pos.0 < 17 => {
                                        mock_player_pos.0 += 1;
                                        log_messages.push(format!(
                                            "Moved East to ({}, {})",
                                            mock_player_pos.0, mock_player_pos.1
                                        ));
                                    }
                                    _ => {
                                        log_messages.push(
                                            "Path blocked by a solid dungeon wall!".to_string(),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    Command::EnterLabirynth(floor) => {
                        log_messages.push(format!("Party enters Labyrinth Floor {}.", floor));
                        if active_mode == StateMode::TownPreview {
                            active_mode = StateMode::LabirynthPreview;
                        }
                    }
                    Command::Confirm => {
                        log_messages.push("Action confirmed.".to_string());
                    }
                    Command::Cancel => {
                        log_messages.push("Action cancelled / Party retreats.".to_string());
                    }
                    _ => {}
                }
            }
            UIAction::None => {}
        }
    }
}
