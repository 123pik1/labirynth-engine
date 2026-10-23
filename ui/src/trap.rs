use macroquad::prelude::*;
use shared::{Command, Creature, TrapPhase};
use crate::theme::*;
use crate::widgets::{button, draw_centered_text, draw_panel, draw_progress_bar, stat_badge};

pub struct TrapUIState {
    pub selected_hero_idx: usize,
    pub check_timer: f32,
    pub check_result: Option<bool>,
    pub phase_override: Option<TrapPhase>,
}

impl Default for TrapUIState {
    fn default() -> Self {
        Self {
            selected_hero_idx: 1, // Default to rogue
            check_timer: 0.0,
            check_result: None,
            phase_override: None,
        }
    }
}

pub fn render_trap(
    difficulty: u8,
    trap_name: &str,
    party_members: &[Creature],
    phase: TrapPhase,
    ui_state: &mut TrapUIState,
) -> Option<Command> {
    let mut command_to_send: Option<Command> = None;
    let sw = screen_width();
    let sh = screen_height();

    let current_phase = ui_state.phase_override.unwrap_or(phase);

    // Hazard dark background
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.08, 0.07, 0.06, 1.0));
    draw_rectangle(0.0, 46.0, sw, sh - 190.0, Color::new(0.12, 0.10, 0.08, 0.7));

    // Top Warning Banner
    draw_panel(20.0, 48.0, sw - 40.0, 42.0, BG_HEADER, ACCENT_ORANGE);
    let title_text = match current_phase {
        TrapPhase::ChooseTrap => "TRAP DETECTED: ASSESS THREAT & SELECT HERO",
        TrapPhase::CheckingTrap => "TRAP RESOLUTION: SKILL CHECK IN PROGRESS",
    };
    draw_text(title_text, 35.0, 75.0, 19.0, ACCENT_ORANGE);

    // Phase toggle for testing both phases
    let p1_col = if current_phase == TrapPhase::ChooseTrap { Some(ACCENT_ORANGE) } else { None };
    let p2_col = if current_phase == TrapPhase::CheckingTrap { Some(ACCENT_ORANGE) } else { None };
    if button(sw - 270.0, 52.0, 115.0, 32.0, "Choose Trap", p1_col) {
        ui_state.phase_override = Some(TrapPhase::ChooseTrap);
    }
    if button(sw - 145.0, 52.0, 125.0, 32.0, "Checking Trap", p2_col) {
        ui_state.phase_override = Some(TrapPhase::CheckingTrap);
    }

    let modal_y = 98.0;
    let modal_h = sh - modal_y - 150.0;
    let modal_w = (sw - 40.0).min(780.0);
    let modal_x = (sw - modal_w) / 2.0;

    draw_panel(modal_x, modal_y, modal_w, modal_h, BG_PANEL, BORDER_GOLD);

    // Trap Dossier Header
    let display_name = if trap_name.is_empty() { "Ancient Pressure Plate & Dart Array" } else { trap_name };
    draw_text(display_name, modal_x + 30.0, modal_y + 36.0, 22.0, TEXT_PRIMARY);

    // Danger / Difficulty Meter
    let diff_val = difficulty.max(1);
    draw_text("Danger Level:", modal_x + 30.0, modal_y + 65.0, 16.0, TEXT_SECONDARY);
    for i in 0..10 {
        let pip_x = modal_x + 135.0 + i as f32 * 20.0;
        let pip_col = if (i + 1) <= diff_val { ACCENT_ORANGE } else { BG_PANEL_ALT };
        draw_rectangle(pip_x, modal_y + 53.0, 16.0, 14.0, pip_col);
        draw_rectangle_lines(pip_x, modal_y + 53.0, 16.0, 14.0, 1.0, BORDER_DARK);
    }
    stat_badge(modal_x + 350.0, modal_y + 50.0, 110.0, 20.0, "Difficulty", &format!("Rank {}", diff_val), ACCENT_ORANGE);

    match current_phase {
        TrapPhase::ChooseTrap => {
            draw_text("Assign Specialist to Disarm:", modal_x + 30.0, modal_y + 105.0, 18.0, TEXT_GOLD);

            // Party roster with Trap Skills
            let roster_top = modal_y + 120.0;
            for (idx, hero) in party_members.iter().enumerate() {
                let hy = roster_top + idx as f32 * 54.0;
                if hy + 48.0 > modal_y + modal_h - 75.0 {
                    break;
                }

                let is_selected = idx == ui_state.selected_hero_idx;
                let bg = if is_selected { BG_PANEL_ALT } else { BG_PANEL };
                let border = if is_selected { BORDER_GOLD } else { BORDER_DARK };
                draw_panel(modal_x + 30.0, hy, modal_w - 60.0, 48.0, bg, border);

                draw_text(&format!("{} (Lv.{})", hero.name, hero.level), modal_x + 45.0, hy + 28.0, 16.0, TEXT_PRIMARY);
                stat_badge(modal_x + modal_w - 340.0, hy + 12.0, 120.0, 24.0, "Disarm", &format!("{}%", hero.trap_skills.disarm_trap), ACCENT_GREEN);
                stat_badge(modal_x + modal_w - 200.0, hy + 12.0, 130.0, 24.0, "Perception", &hero.trap_skills.perception.to_string(), ACCENT_BLUE);

                if is_mouse_button_pressed(MouseButton::Left) {
                    let (mx, my) = mouse_position();
                    if mx >= modal_x + 30.0 && mx <= modal_x + modal_w - 30.0 && my >= hy && my <= hy + 48.0 {
                        ui_state.selected_hero_idx = idx;
                    }
                }
            }

            // Action Buttons
            let btn_y = modal_y + modal_h - 60.0;
            if button(modal_x + 30.0, btn_y, 220.0, 42.0, "Attempt Disarm", Some(ACCENT_ORANGE)) {
                ui_state.phase_override = Some(TrapPhase::CheckingTrap);
                ui_state.check_timer = 0.0;
                let assigned = &party_members.get(ui_state.selected_hero_idx);
                let skill = assigned.map(|h| h.trap_skills.disarm_trap).unwrap_or(50);
                ui_state.check_result = Some(skill >= diff_val * 8);
                command_to_send = Some(Command::Interact);
            }
            if button(modal_x + 270.0, btn_y, 180.0, 42.0, "Bypass Carefully", None) {
                command_to_send = Some(Command::Cancel);
            }
            if button(modal_x + 470.0, btn_y, 170.0, 42.0, "Brute Force", Some(ACCENT_RED)) {
                ui_state.phase_override = Some(TrapPhase::CheckingTrap);
                ui_state.check_result = Some(false);
                command_to_send = Some(Command::Confirm);
            }
        }
        TrapPhase::CheckingTrap => {
            ui_state.check_timer += get_frame_time();

            draw_centered_text("DISARMING MECHANISM...", modal_x + modal_w / 2.0, modal_y + 130.0, 22.0, TEXT_PRIMARY);

            // Animated skill check roll bar
            let progress = (ui_state.check_timer / 1.5).min(1.0);
            draw_progress_bar(
                modal_x + 50.0,
                modal_y + 160.0,
                modal_w - 100.0,
                24.0,
                progress * 100.0,
                100.0,
                ACCENT_ORANGE,
                BG_PANEL_ALT,
                Some("Skill Check"),
            );

            if progress >= 1.0 {
                let is_success = ui_state.check_result.unwrap_or(true);
                let (res_text, res_col, sub_text) = if is_success {
                    ("SUCCESS! Trap Disabled!", ACCENT_GREEN, "The mechanism clicked softly and deactivated. Safe to pass!")
                } else {
                    ("FAILURE! Trap Sprung!", ACCENT_RED, "Darts fired from hidden slots! The party sustained damage!")
                };

                draw_centered_text(res_text, modal_x + modal_w / 2.0, modal_y + 220.0, 26.0, res_col);
                draw_centered_text(sub_text, modal_x + modal_w / 2.0, modal_y + 250.0, 16.0, TEXT_SECONDARY);

                if button(modal_x + modal_w / 2.0 - 100.0, modal_y + modal_h - 60.0, 200.0, 42.0, "Continue", Some(res_col)) {
                    ui_state.phase_override = None;
                    command_to_send = Some(Command::Confirm);
                }
            }
        }
    }

    command_to_send
}
