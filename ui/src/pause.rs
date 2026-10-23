use macroquad::prelude::*;
use shared::Command;
use crate::theme::*;
use crate::widgets::{button, draw_centered_text, draw_modal_scrim, draw_panel};

#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub enum PauseTab {
    #[default]
    Menu,
    Controls,
    #[allow(dead_code)]
    PartyStatus,
}

pub struct PauseUIState {
    pub tab: PauseTab,
}

impl Default for PauseUIState {
    fn default() -> Self {
        Self {
            tab: PauseTab::Menu,
        }
    }
}

pub fn render_pause(ui_state: &mut PauseUIState) -> (Option<Command>, bool) {
    let mut command_to_send: Option<Command> = None;
    let mut should_quit = false;

    // Dark scrim behind pause menu
    draw_modal_scrim();

    let sw = screen_width();
    let sh = screen_height();
    let modal_w = 460.0_f32.min(sw - 40.0);
    let modal_h = 380.0_f32.min(sh - 60.0);
    let modal_x = (sw - modal_w) / 2.0;
    let modal_y = (sh - modal_h) / 2.0;

    draw_panel(modal_x, modal_y, modal_w, modal_h, BG_PANEL, BORDER_GOLD);

    // Title
    draw_centered_text("GAME PAUSED", modal_x + modal_w / 2.0, modal_y + 36.0, 24.0, TEXT_GOLD);
    draw_line(
        modal_x + 20.0,
        modal_y + 55.0,
        modal_x + modal_w - 20.0,
        modal_y + 55.0,
        1.5,
        BORDER_DARK,
    );

    match ui_state.tab {
        PauseTab::Menu => {
            let btn_w = 260.0;
            let btn_h = 42.0;
            let btn_x = modal_x + (modal_w - btn_w) / 2.0;
            let start_y = modal_y + 75.0;
            let spacing = 52.0;

            if button(btn_x, start_y, btn_w, btn_h, "Resume Game [P]", Some(ACCENT_GREEN)) {
                command_to_send = Some(Command::Pause);
            }
            if button(btn_x, start_y + spacing, btn_w, btn_h, "Controls & Help", None) {
                ui_state.tab = PauseTab::Controls;
            }
            if button(btn_x, start_y + spacing * 2.0, btn_w, btn_h, "Return to Town", None) {
                command_to_send = Some(Command::Cancel);
            }
            if button(btn_x, start_y + spacing * 3.0, btn_w, btn_h, "Quit Game", Some(ACCENT_RED)) {
                should_quit = true;
            }
        }
        PauseTab::Controls => {
            draw_text("Controls & Shortcuts:", modal_x + 30.0, modal_y + 85.0, 18.0, TEXT_PRIMARY);
            let shortcuts = [
                ("Movement:", "W/A/S/D or Arrow Keys"),
                ("Interact / Confirm:", "E or Space"),
                ("Pause / Menu:", "P key or Esc"),
                ("Inventory Bag:", "I key or Bag Button"),
                ("Dungeon Click:", "Left Mouse Click"),
                ("State Switcher (Debug):", "Top bar tabs or F1-F7"),
            ];

            for (idx, (action, key)) in shortcuts.iter().enumerate() {
                let sy = modal_y + 115.0 + idx as f32 * 26.0;
                draw_text(action, modal_x + 30.0, sy, 14.0, TEXT_SECONDARY);
                draw_text(key, modal_x + 210.0, sy, 14.0, TEXT_GOLD);
            }

            if button(modal_x + (modal_w - 160.0) / 2.0, modal_y + modal_h - 52.0, 160.0, 36.0, "Back", None) {
                ui_state.tab = PauseTab::Menu;
            }
        }
        PauseTab::PartyStatus => {
            if button(modal_x + (modal_w - 160.0) / 2.0, modal_y + modal_h - 52.0, 160.0, 36.0, "Back", None) {
                ui_state.tab = PauseTab::Menu;
            }
        }
    }

    (command_to_send, should_quit)
}
