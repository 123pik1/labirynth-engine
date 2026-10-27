use crate::theme::*;
use crate::widgets::{button, draw_panel, draw_progress_bar, stat_badge};
use macroquad::prelude::*;
use shared::{Command, Creature, Item, game_state::FightPhase};

pub struct FightUIState {
    pub selected_target_idx: usize,
    pub active_party_idx: usize,
    pub combat_log: Vec<String>,
    pub phase_override: Option<FightPhase>,
}

impl Default for FightUIState {
    fn default() -> Self {
        Self {
            selected_target_idx: 0,
            active_party_idx: 0,
            combat_log: vec![
                "Encounter! Hostile creatures bar the path!".to_string(),
                "Choose an enemy target or prepare your formation.".to_string(),
            ],
            phase_override: None,
        }
    }
}

pub fn render_fight(
    board_width: u8,
    board_height: u8,
    all_creatures: &[Creature],
    party_members: &[Creature],
    phase: FightPhase,
    ui_state: &mut FightUIState,
    loot_items: &[Item],
) -> Option<Command> {
    let mut command_to_send: Option<Command> = None;
    let sw = screen_width();
    let sh = screen_height();

    // Use current or overridden phase
    let current_phase = ui_state.phase_override.unwrap_or(phase);

    // Arena background
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.07, 0.08, 0.10, 1.0));
    draw_rectangle(0.0, 46.0, sw, sh - 190.0, Color::new(0.10, 0.11, 0.15, 0.7));

    // Top Fight Banner & Phase Indicator
    draw_panel(20.0, 48.0, sw - 40.0, 42.0, BG_HEADER, ACCENT_RED);
    let phase_title = match current_phase {
        FightPhase::ChooseEnemy => "COMBAT: TARGET SELECTION",
        FightPhase::Fighting => "COMBAT: ENGAGEMENT IN PROGRESS",
        FightPhase::Looting => "VICTORY: BATTLE SPOILS & LOOT",
    };
    draw_text(phase_title, 35.0, 75.0, 20.0, ACCENT_RED);

    // Phase Switcher (for previewing all 3 fight phases)
    let p1_col = if current_phase == FightPhase::ChooseEnemy {
        Some(ACCENT_RED)
    } else {
        None
    };
    let p2_col = if current_phase == FightPhase::Fighting {
        Some(ACCENT_RED)
    } else {
        None
    };
    let p3_col = if current_phase == FightPhase::Looting {
        Some(ACCENT_GOLD)
    } else {
        None
    };

    if button(sw - 380.0, 52.0, 110.0, 32.0, "Choose Enemy", p1_col) {
        ui_state.phase_override = Some(FightPhase::ChooseEnemy);
    }
    if button(sw - 260.0, 52.0, 100.0, 32.0, "Fighting", p2_col) {
        ui_state.phase_override = Some(FightPhase::Fighting);
    }
    if button(sw - 150.0, 52.0, 100.0, 32.0, "Looting", p3_col) {
        ui_state.phase_override = Some(FightPhase::Looting);
    }

    // Main Content
    let arena_top = 96.0;
    let arena_h = sh - arena_top - 150.0;

    match current_phase {
        FightPhase::ChooseEnemy | FightPhase::Fighting => {
            // Left Half: Hero Party formation
            let party_w = (sw - 60.0) * 0.45;
            draw_panel(20.0, arena_top, party_w, arena_h, BG_PANEL, BORDER_DARK);
            draw_text("PARTY SQUAD", 35.0, arena_top + 28.0, 17.0, ACCENT_BLUE);

            for (idx, member) in party_members.iter().enumerate() {
                let card_y = arena_top + 40.0 + idx as f32 * 68.0;
                if card_y + 60.0 > arena_top + arena_h {
                    break;
                }

                let is_active = idx == ui_state.active_party_idx;
                let border_col = if is_active { BORDER_GOLD } else { BORDER_LIGHT };
                draw_panel(30.0, card_y, party_w - 20.0, 60.0, BG_PANEL_ALT, border_col);

                // Name and status
                draw_text(
                    &format!("{} (Lv.{})", member.name, member.level),
                    42.0,
                    card_y + 20.0,
                    15.0,
                    TEXT_PRIMARY,
                );
                if is_active {
                    stat_badge(
                        party_w - 95.0,
                        card_y + 6.0,
                        80.0,
                        20.0,
                        "Turn",
                        "ACTIVE",
                        ACCENT_GOLD,
                    );
                }

                // HP Bar
                draw_progress_bar(
                    42.0,
                    card_y + 30.0,
                    party_w - 45.0,
                    16.0,
                    member.combat.hp as f32,
                    member.combat.max_hp as f32,
                    HP_RED,
                    HP_BG,
                    Some("HP"),
                );
            }

            // Right Half: Combat Board / Enemies
            let enemy_x = 35.0 + party_w;
            let enemy_w = sw - enemy_x - 20.0;
            draw_panel(enemy_x, arena_top, enemy_w, arena_h, BG_PANEL, BORDER_DARK);
            draw_text(
                "HOSTILE FOES",
                enemy_x + 15.0,
                arena_top + 28.0,
                17.0,
                ACCENT_RED,
            );

            // Separate enemies from all_creatures or mock enemies
            let enemies: Vec<&Creature> = all_creatures
                .iter()
                .filter(|c| !party_members.iter().any(|p| p.id == c.id))
                .collect();

            let target_list: &[&Creature] = if enemies.is_empty() {
                // If engine hasn't populated enemies yet, show sample roster
                &[]
            } else {
                &enemies
            };

            for (idx, enemy) in target_list.iter().enumerate() {
                let e_card_y = arena_top + 40.0 + idx as f32 * 72.0;
                if e_card_y + 64.0 > arena_top + arena_h {
                    break;
                }

                let is_targeted = idx == ui_state.selected_target_idx;
                let e_border = if is_targeted {
                    ACCENT_RED
                } else {
                    BORDER_LIGHT
                };
                draw_panel(
                    enemy_x + 15.0,
                    e_card_y,
                    enemy_w - 30.0,
                    64.0,
                    BG_PANEL_ALT,
                    e_border,
                );

                draw_text(
                    &format!("{} (Lv.{})", enemy.name, enemy.level),
                    enemy_x + 28.0,
                    e_card_y + 22.0,
                    15.0,
                    TEXT_PRIMARY,
                );

                // Stats badges
                stat_badge(
                    enemy_x + enemy_w - 200.0,
                    e_card_y + 8.0,
                    75.0,
                    20.0,
                    "ATK",
                    &enemy.combat.base_attack.to_string(),
                    ACCENT_ORANGE,
                );
                stat_badge(
                    enemy_x + enemy_w - 115.0,
                    e_card_y + 8.0,
                    75.0,
                    20.0,
                    "DEF",
                    &enemy.combat.base_defense.to_string(),
                    ACCENT_BLUE,
                );

                // HP Bar
                draw_progress_bar(
                    enemy_x + 28.0,
                    e_card_y + 34.0,
                    enemy_w - 56.0,
                    16.0,
                    enemy.combat.hp as f32,
                    enemy.combat.max_hp as f32,
                    HP_RED,
                    HP_BG,
                    Some("HP"),
                );

                // Click to select target
                if is_mouse_button_pressed(MouseButton::Left) {
                    let (mx, my) = mouse_position();
                    if mx >= enemy_x + 15.0
                        && mx <= enemy_x + enemy_w - 15.0
                        && my >= e_card_y
                        && my <= e_card_y + 64.0
                    {
                        ui_state.selected_target_idx = idx;
                        command_to_send = Some(Command::Click(idx as u16, 0));
                    }
                }
            }

            // Grid info line
            draw_text(
                &format!(
                    "Arena Grid Size: {}x{} | Target Index: #{}",
                    board_width.max(1),
                    board_height.max(1),
                    ui_state.selected_target_idx + 1
                ),
                enemy_x + 15.0,
                arena_top + arena_h - 60.0,
                13.0,
                TEXT_MUTED,
            );

            // Action Command Bar at bottom of Arena
            let cmd_y = arena_top + arena_h - 45.0;
            let btn_w = 110.0;
            let btn_h = 34.0;

            if button(
                enemy_x + 15.0,
                cmd_y,
                btn_w,
                btn_h,
                "Strike [E]",
                Some(ACCENT_RED),
            ) {
                ui_state.combat_log.push(format!(
                    "Active hero attacks Target #{}!",
                    ui_state.selected_target_idx + 1
                ));
                command_to_send = Some(Command::Confirm);
            }
            if button(
                enemy_x + 135.0,
                cmd_y,
                btn_w,
                btn_h,
                "Defend [D]",
                Some(ACCENT_BLUE),
            ) {
                ui_state
                    .combat_log
                    .push("Hero takes a defensive stance, boosting guard!".to_string());
                command_to_send = Some(Command::Defend);
            }
            if button(
                enemy_x + 255.0,
                cmd_y,
                btn_w,
                btn_h,
                "Cast Spell",
                Some(ACCENT_PURPLE),
            ) {
                ui_state
                    .combat_log
                    .push("Arcane spell incantation unleashed!".to_string());
                command_to_send = Some(Command::CastSpell(1));
            }
            if button(enemy_x + 375.0, cmd_y, 90.0, btn_h, "Wait", None) {
                ui_state
                    .combat_log
                    .push("Hero delays their turn.".to_string());
                command_to_send = Some(Command::Wait);
            }
        }
        FightPhase::Looting => {
            // Victory Loot Screen
            draw_panel(20.0, arena_top, sw - 40.0, arena_h, BG_PANEL, BORDER_GOLD);
            draw_centered_text(
                "VICTORY ACHIEVED!",
                sw / 2.0,
                arena_top + 35.0,
                26.0,
                TEXT_GOLD,
            );
            draw_centered_text(
                "The monsters have fallen. Inspect your hard-won spoils:",
                sw / 2.0,
                arena_top + 65.0,
                16.0,
                TEXT_SECONDARY,
            );

            // Spoils list
            let loot_top = arena_top + 95.0;
            for (idx, item) in loot_items.iter().enumerate() {
                let ly = loot_top + idx as f32 * 42.0;
                draw_panel(sw / 2.0 - 200.0, ly, 400.0, 36.0, BG_PANEL_ALT, BORDER_DARK);
                draw_text(&item.name, sw / 2.0 - 185.0, ly + 22.0, 16.0, TEXT_PRIMARY);
                stat_badge(
                    sw / 2.0 + 80.0,
                    ly + 6.0,
                    95.0,
                    24.0,
                    "Value",
                    &format!("{}g", item.gold_value),
                    TEXT_GOLD,
                );
            }

            // Claim spoils button
            if button(
                sw / 2.0 - 130.0,
                arena_top + arena_h - 60.0,
                260.0,
                42.0,
                "Claim Loot & Continue",
                Some(ACCENT_GREEN),
            ) {
                ui_state
                    .combat_log
                    .push("Loot collected into party inventory!".to_string());
                command_to_send = Some(Command::Confirm);
            }
        }
    }

    command_to_send
}
