use macroquad::prelude::*;
use shared::Command;
use crate::theme::*;
use crate::widgets::{button, stat_badge};

#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub enum TownDistrict {
    #[default]
    TownSquare,
    Guild,
    Blacksmith,
    Alchemist,
    DungeonGate,
}

pub struct TownState {
    pub district: TownDistrict,
    pub selected_labirynth_id: u16,
    pub town_log: Vec<String>,
}

impl Default for TownState {
    fn default() -> Self {
        Self {
            district: TownDistrict::TownSquare,
            selected_labirynth_id: 1,
            town_log: vec![
                "Welcome to Oakhaven, the border outpost near the Ancient Labyrinth.".to_string(),
                "Prepare your team, buy supplies, and enter the depths when ready.".to_string(),
            ],
        }
    }
}

pub fn render_town(
    state: &mut TownState,
    gold: u32,
    team_alive_count: usize,
) -> Option<Command> {
    let mut command_to_send: Option<Command> = None;
    let sw = screen_width();
    let sh = screen_height();

    // Background town art/gradient simulation
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.08, 0.09, 0.12, 1.0));
    draw_rectangle(0.0, 0.0, sw, 180.0, Color::new(0.12, 0.14, 0.20, 0.6));

    // Town Header Banner
    draw_panel(20.0, 48.0, sw - 40.0, 52.0, BG_HEADER, BORDER_GOLD);
    draw_text("TOWN OF OAKHAVEN", 35.0, 80.0, 26.0, TEXT_GOLD);
    let subtitle = match state.district {
        TownDistrict::TownSquare => "Central Square - Gather your party and decide where to go",
        TownDistrict::Guild => "Adventurer's Guild - Rest party and recruit champions",
        TownDistrict::Blacksmith => "Ironclad Forge - Forge weapons and reinforce armor",
        TownDistrict::Alchemist => "Apothecary & Herbalist - Concoctions and restorative draughts",
        TownDistrict::DungeonGate => "The Labyrinth Gate - Descent into the unknown darkness",
    };
    draw_text(subtitle, 35.0, 95.0, 14.0, TEXT_SECONDARY);

    // District navigation bar
    let nav_y = 106.0;
    let nav_w = (sw - 40.0) / 5.0 - 6.0;
    let nav_h = 32.0;

    let districts = [
        (TownDistrict::TownSquare, "Town Square"),
        (TownDistrict::Guild, "Guild Hall"),
        (TownDistrict::Blacksmith, "Blacksmith"),
        (TownDistrict::Alchemist, "Alchemist"),
        (TownDistrict::DungeonGate, "Dungeon Gate"),
    ];

    for (i, (d, name)) in districts.iter().enumerate() {
        let x = 20.0 + i as f32 * (nav_w + 6.0);
        let is_current = state.district == *d;
        let accent = if is_current { Some(Color::new(0.25, 0.35, 0.5, 1.0)) } else { None };
        if button(x, nav_y, nav_w, nav_h, name, accent) {
            state.district = *d;
        }
    }

    // Main Content Area based on District
    let content_y = 145.0;
    let content_h = sh - content_y - 145.0;
    let content_w = sw - 40.0;
    draw_panel(20.0, content_y, content_w, content_h, BG_PANEL, BORDER_DARK);

    match state.district {
        TownDistrict::TownSquare => {
            draw_text("Local Rumors & Notice Board", 40.0, content_y + 35.0, 20.0, TEXT_PRIMARY);
            let notices = [
                "• Goblins and cave trolls have been sighted deep on Floor 1.",
                "• Pressure plates and swinging blade traps block the chamber vaults.",
                "• Rest at the Guild Hall before venturing into the Labyrinth.",
                "• Blacksmith sells reinforced plate armor to protect against physical strikes.",
            ];
            for (idx, notice) in notices.iter().enumerate() {
                draw_text(notice, 45.0, content_y + 70.0 + idx as f32 * 28.0, 16.0, TEXT_SECONDARY);
            }

            // Quick actions
            let btn_y = content_y + 190.0;
            if button(45.0, btn_y, 220.0, 36.0, "Visit Guild Hall", None) {
                state.district = TownDistrict::Guild;
            }
            if button(280.0, btn_y, 220.0, 36.0, "Prepare at Forge", None) {
                state.district = TownDistrict::Blacksmith;
            }
            if button(515.0, btn_y, 220.0, 36.0, "Enter Labyrinth Gate", Some(ACCENT_RED)) {
                state.district = TownDistrict::DungeonGate;
            }
        }
        TownDistrict::Guild => {
            draw_text("Adventurer's Guild Hall", 40.0, content_y + 35.0, 20.0, TEXT_GOLD);
            draw_text(
                &format!("Active Party: {} heroes ready for battle.", team_alive_count),
                40.0,
                content_y + 65.0,
                16.0,
                TEXT_PRIMARY,
            );

            // Rest button
            if button(40.0, content_y + 100.0, 200.0, 40.0, "Rest Party (Free)", Some(ACCENT_GREEN)) {
                state.town_log.push("The party rested at the Guild tavern. Vitality restored!".to_string());
                command_to_send = Some(Command::Interact);
            }

            // Recruit button
            if button(260.0, content_y + 100.0, 220.0, 40.0, "Recruit Member (100g)", None) {
                if gold >= 100 {
                    state.town_log.push("Recruited a seasoned adventurer into the ranks!".to_string());
                    command_to_send = Some(Command::Interact);
                } else {
                    state.town_log.push("Not enough gold to recruit new members.".to_string());
                }
            }
        }
        TownDistrict::Blacksmith => {
            draw_text("Ironclad Forge & Armory", 40.0, content_y + 35.0, 20.0, TEXT_PRIMARY);
            draw_text("The sound of hammering steel rings through the air.", 40.0, content_y + 60.0, 15.0, TEXT_MUTED);

            let wares = [
                ("Steel Broadsword (+15 ATK)", 120, "w1"),
                ("Knight Plate Armor (+10 DEF)", 200, "a1"),
                ("Reinforced Buckler (+6 DEF)", 90, "s1"),
            ];

            for (idx, (item_name, cost, _id)) in wares.iter().enumerate() {
                let iy = content_y + 90.0 + idx as f32 * 45.0;
                draw_panel(40.0, iy, 420.0, 38.0, BG_PANEL_ALT, BORDER_DARK);
                draw_text(item_name, 55.0, iy + 24.0, 16.0, TEXT_PRIMARY);
                stat_badge(310.0, iy + 6.0, 70.0, 26.0, "Cost", &format!("{}g", cost), TEXT_GOLD);

                if button(390.0, iy + 6.0, 60.0, 26.0, "Buy", Some(ACCENT_BLUE)) {
                    if gold >= *cost {
                        state.town_log.push(format!("Purchased {}!", item_name));
                        command_to_send = Some(Command::Interact);
                    } else {
                        state.town_log.push(format!("Cannot afford {}! Need {}g.", item_name, cost));
                    }
                }
            }
        }
        TownDistrict::Alchemist => {
            draw_text("Apothecary & Mystical Brews", 40.0, content_y + 35.0, 20.0, TEXT_PRIMARY);
            draw_text("Aromatic herbs and glowing vials line the shelves.", 40.0, content_y + 60.0, 15.0, TEXT_MUTED);

            let potions = [
                ("Potion of Healing (Restores 35 HP)", 25),
                ("Mana Elixir (Restores 25 Mana)", 30),
                ("Antidote Vial (Cures Poison)", 15),
            ];

            for (idx, (pname, cost)) in potions.iter().enumerate() {
                let iy = content_y + 90.0 + idx as f32 * 45.0;
                draw_panel(40.0, iy, 420.0, 38.0, BG_PANEL_ALT, BORDER_DARK);
                draw_text(pname, 55.0, iy + 24.0, 16.0, TEXT_PRIMARY);
                stat_badge(310.0, iy + 6.0, 70.0, 26.0, "Cost", &format!("{}g", cost), TEXT_GOLD);

                if button(390.0, iy + 6.0, 60.0, 26.0, "Buy", Some(ACCENT_GREEN)) {
                    if gold >= *cost {
                        state.town_log.push(format!("Bought {}!", pname));
                        command_to_send = Some(Command::Interact);
                    } else {
                        state.town_log.push("Not enough gold!".to_string());
                    }
                }
            }
        }
        TownDistrict::DungeonGate => {
            draw_text("Entrance to the Ancient Labyrinth", 40.0, content_y + 35.0, 22.0, ACCENT_RED);
            draw_text(
                "A massive stone portal sealed with arcane runes. Choose your descent floor:",
                40.0,
                content_y + 62.0,
                16.0,
                TEXT_PRIMARY,
            );

            // Floor selector
            let fl_y = content_y + 90.0;
            draw_text("Dungeon Floor:", 40.0, fl_y + 24.0, 16.0, TEXT_SECONDARY);
            if button(160.0, fl_y, 40.0, 32.0, "-", None) && state.selected_labirynth_id > 0 {
                state.selected_labirynth_id -= 1;
            }
            draw_centered_text(
                &format!("Floor {}", state.selected_labirynth_id),
                245.0,
                fl_y + 16.0,
                18.0,
                TEXT_GOLD,
            );
            if button(290.0, fl_y, 40.0, 32.0, "+", None) {
                state.selected_labirynth_id += 1;
            }

            // Descent Action Button
            let enter_btn_y = content_y + 145.0;
            if button(
                40.0,
                enter_btn_y,
                290.0,
                46.0,
                "DESCENT INTO LABYRINTH",
                Some(ACCENT_RED),
            ) {
                state.town_log.push(format!("Departing into Labyrinth Floor {}...", state.selected_labirynth_id));
                command_to_send = Some(Command::EnterLabirynth(state.selected_labirynth_id));
            }

            draw_text(
                "Warning: Ensure your team has sufficient health and supplies before entering.",
                40.0,
                enter_btn_y + 68.0,
                14.0,
                ACCENT_ORANGE,
            );
        }
    }

    command_to_send
}
