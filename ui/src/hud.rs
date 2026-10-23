use crate::theme::*;
use crate::widgets::{
    button, draw_centered_text, draw_modal_scrim, draw_panel, draw_progress_bar, stat_badge,
};
use macroquad::prelude::*;
use shared::{Command, Creature, Item, ItemKind};

pub struct HudUIState {
    pub show_inventory: bool,
    pub selected_item_idx: Option<usize>,
}

impl Default for HudUIState {
    fn default() -> Self {
        Self {
            show_inventory: false,
            selected_item_idx: None,
        }
    }
}

pub fn render_top_bar(
    gold: u32,
    current_state_label: &str,
    is_paused: bool,
    hud_state: &mut HudUIState,
) -> Option<Command> {
    let mut command: Option<Command> = None;
    let sw = screen_width();
    let bar_h = 42.0;

    // Header background
    draw_panel(0.0, 0.0, sw, bar_h, BG_HEADER, BORDER_DARK);

    // Title / Logo
    draw_text("LABIRYNTH II", 16.0, 26.0, 18.0, TEXT_GOLD);

    // State Badge
    stat_badge(
        145.0,
        8.0,
        150.0,
        26.0,
        "State",
        current_state_label,
        ACCENT_BLUE,
    );

    // Gold Counter
    let gold_str = format!("{} G", gold);
    stat_badge(sw - 330.0, 8.0, 95.0, 26.0, "Gold", &gold_str, TEXT_GOLD);

    // Inventory Button
    let inv_accent = if hud_state.show_inventory {
        Some(ACCENT_BLUE)
    } else {
        None
    };
    if button(sw - 225.0, 7.0, 105.0, 28.0, "Inventory [I]", inv_accent) {
        hud_state.show_inventory = !hud_state.show_inventory;
    }

    // Pause Button
    let pause_accent = if is_paused { Some(ACCENT_RED) } else { None };
    let pause_text = if is_paused { "Resume [P]" } else { "Pause [P]" };
    if button(sw - 110.0, 7.0, 95.0, 28.0, pause_text, pause_accent) {
        command = Some(Command::Pause);
    }

    if is_key_pressed(KeyCode::I) {
        hud_state.show_inventory = !hud_state.show_inventory;
    }

    command
}

pub fn render_bottom_hud(party_members: &[Creature], log_messages: &[String]) {
    let sw = screen_width();
    let sh = screen_height();
    let hud_h = 135.0;
    let hud_y = sh - hud_h;

    draw_panel(0.0, hud_y, sw, hud_h, BG_PANEL, BORDER_DARK);

    // Left Section: Action Log (width ~ 35%)
    let log_w = (sw * 0.36).max(280.0);
    draw_panel(
        8.0,
        hud_y + 8.0,
        log_w,
        hud_h - 16.0,
        BG_PANEL_ALT,
        BORDER_DARK,
    );
    draw_text("CHRONICLE LOG", 16.0, hud_y + 24.0, 13.0, TEXT_GOLD);

    let max_lines = 4;
    let start_idx = log_messages.len().saturating_sub(max_lines);
    for (line_idx, msg) in log_messages[start_idx..].iter().enumerate() {
        let ly = hud_y + 44.0 + line_idx as f32 * 20.0;
        let mut truncated = msg.clone();
        if truncated.len() > 38 {
            truncated.truncate(35);
            truncated.push_str("...");
        }
        draw_text(&format!("> {}", truncated), 18.0, ly, 13.0, TEXT_SECONDARY);
    }

    // Right Section: Party Member Cards
    let roster_x = log_w + 16.0;
    let roster_w = sw - roster_x - 8.0;
    let card_count = party_members.len().max(1);
    let card_w = (roster_w / card_count as f32) - 6.0;

    for (i, hero) in party_members.iter().enumerate() {
        let cx = roster_x + i as f32 * (card_w + 6.0);
        let cy = hud_y + 8.0;
        let ch = hud_h - 16.0;

        let card_bg = if hero.is_alive() {
            BG_PANEL_ALT
        } else {
            Color::new(0.18, 0.1, 0.1, 0.9)
        };
        let card_border = if hero.is_alive() {
            BORDER_LIGHT
        } else {
            ACCENT_RED
        };
        draw_panel(cx, cy, card_w, ch, card_bg, card_border);

        // Hero Name & Level
        draw_text(&hero.name, cx + 8.0, cy + 20.0, 14.0, TEXT_PRIMARY);
        stat_badge(
            cx + card_w - 55.0,
            cy + 6.0,
            48.0,
            18.0,
            "Lv",
            &hero.level.to_string(),
            ACCENT_GOLD,
        );

        // HP Bar
        draw_progress_bar(
            cx + 8.0,
            cy + 30.0,
            card_w - 16.0,
            16.0,
            hero.combat.hp as f32,
            hero.combat.max_hp as f32,
            HP_RED,
            HP_BG,
            Some("HP"),
        );

        // Stats: ATK / DEF / Initiative
        let stat_text = format!(
            "ATK:{} DEF:{} SPD:{}",
            hero.combat.base_attack, hero.combat.base_defense, hero.combat.speed
        );
        draw_text(&stat_text, cx + 8.0, cy + 65.0, 12.0, TEXT_SECONDARY);

        // Equipped Gear
        let wep_name = hero
            .equipped_weapon
            .as_ref()
            .map(|w| w.name.as_str())
            .unwrap_or("None");
        let arm_name = hero
            .equipped_armor
            .as_ref()
            .map(|a| a.name.as_str())
            .unwrap_or("None");
        draw_text(
            &format!("W: {}", wep_name),
            cx + 8.0,
            cy + 85.0,
            11.0,
            TEXT_MUTED,
        );
        draw_text(
            &format!("A: {}", arm_name),
            cx + 8.0,
            cy + 102.0,
            11.0,
            TEXT_MUTED,
        );
    }
}

pub fn render_inventory_modal(items: &[Item], hud_state: &mut HudUIState) -> Option<Command> {
    let mut command: Option<Command> = None;
    draw_modal_scrim();

    let sw = screen_width();
    let sh = screen_height();
    let modal_w = 640.0_f32.min(sw - 40.0);
    let modal_h = 440.0_f32.min(sh - 60.0);
    let modal_x = (sw - modal_w) / 2.0;
    let modal_y = (sh - modal_h) / 2.0;

    draw_panel(modal_x, modal_y, modal_w, modal_h, BG_PANEL, BORDER_GOLD);
    draw_centered_text(
        "PARTY INVENTORY & SUPPLIES",
        modal_x + modal_w / 2.0,
        modal_y + 30.0,
        20.0,
        TEXT_GOLD,
    );

    // Close button
    if button(
        modal_x + modal_w - 40.0,
        modal_y + 10.0,
        30.0,
        30.0,
        "X",
        Some(ACCENT_RED),
    ) {
        hud_state.show_inventory = false;
    }

    // Item List (Left side of modal)
    let list_w = modal_w * 0.55;
    let list_x = modal_x + 18.0;
    let list_y = modal_y + 55.0;

    for (idx, item) in items.iter().enumerate() {
        let iy = list_y + idx as f32 * 42.0;
        if iy + 38.0 > modal_y + modal_h - 20.0 {
            break;
        }

        let is_selected = hud_state.selected_item_idx == Some(idx);
        let border_c = if is_selected {
            BORDER_GOLD
        } else {
            BORDER_DARK
        };
        draw_panel(list_x, iy, list_w, 36.0, BG_PANEL_ALT, border_c);

        draw_text(&item.name, list_x + 12.0, iy + 22.0, 15.0, TEXT_PRIMARY);
        stat_badge(
            list_x + list_w - 75.0,
            iy + 6.0,
            65.0,
            24.0,
            "Val",
            &format!("{}g", item.gold_value),
            TEXT_GOLD,
        );

        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if mx >= list_x && mx <= list_x + list_w && my >= iy && my <= iy + 36.0 {
                hud_state.selected_item_idx = Some(idx);
            }
        }
    }

    // Details Panel (Right side of modal)
    let det_x = list_x + list_w + 14.0;
    let det_w = modal_w - (det_x - modal_x) - 18.0;
    let det_y = list_y;
    let det_h = modal_h - 80.0;
    draw_panel(det_x, det_y, det_w, det_h, BG_PANEL_ALT, BORDER_DARK);

    if let Some(idx) = hud_state.selected_item_idx {
        if let Some(item) = items.get(idx) {
            draw_text(&item.name, det_x + 14.0, det_y + 28.0, 18.0, TEXT_GOLD);
            draw_text(
                &format!("Weight: {} lbs", item.weight),
                det_x + 14.0,
                det_y + 52.0,
                14.0,
                TEXT_SECONDARY,
            );
            draw_text(
                &format!("Gold Value: {} coins", item.gold_value),
                det_x + 14.0,
                det_y + 72.0,
                14.0,
                TEXT_SECONDARY,
            );

            match &item.kind {
                ItemKind::Weapon(w) => {
                    draw_text(
                        "Type: Weapon",
                        det_x + 14.0,
                        det_y + 105.0,
                        15.0,
                        ACCENT_ORANGE,
                    );
                    draw_text(
                        &format!("Damage: +{}", w.damage),
                        det_x + 14.0,
                        det_y + 128.0,
                        14.0,
                        TEXT_PRIMARY,
                    );
                    draw_text(
                        &format!("Range: {} tiles", w.range),
                        det_x + 14.0,
                        det_y + 148.0,
                        14.0,
                        TEXT_PRIMARY,
                    );
                }
                ItemKind::Armor(a) => {
                    draw_text(
                        "Type: Armor",
                        det_x + 14.0,
                        det_y + 105.0,
                        15.0,
                        ACCENT_BLUE,
                    );
                    draw_text(
                        &format!("Defense: +{}", a.defense),
                        det_x + 14.0,
                        det_y + 128.0,
                        14.0,
                        TEXT_PRIMARY,
                    );
                }
                ItemKind::Consumable(c) => {
                    draw_text(
                        "Type: Consumable",
                        det_x + 14.0,
                        det_y + 105.0,
                        15.0,
                        ACCENT_GREEN,
                    );
                    let effect_str = match c {
                        shared::ConsumableEffect::HealHp(amt) => format!("Restores {} HP", amt),
                        shared::ConsumableEffect::RestoreMana(amt) => {
                            format!("Restores {} Mana", amt)
                        }
                    };
                    draw_text(&effect_str, det_x + 14.0, det_y + 128.0, 14.0, TEXT_PRIMARY);
                }
                ItemKind::Quest => {
                    draw_text(
                        "Type: Quest Item",
                        det_x + 14.0,
                        det_y + 105.0,
                        15.0,
                        ACCENT_PURPLE,
                    );
                }
                ItemKind::Other => {
                    draw_text(
                        "Type: Miscellaneous",
                        det_x + 14.0,
                        det_y + 105.0,
                        15.0,
                        TEXT_MUTED,
                    );
                }
            }

            // Action: Equip / Use
            let action_label = match item.kind {
                ItemKind::Consumable(_) => "Use Potion",
                ItemKind::Weapon(_) | ItemKind::Armor(_) => "Equip Gear",
                _ => "Inspect",
            };

            if button(
                det_x + 14.0,
                det_y + det_h - 48.0,
                det_w - 28.0,
                36.0,
                action_label,
                Some(ACCENT_GREEN),
            ) {
                command = Some(Command::Interact);
            }
        }
    } else {
        draw_centered_text(
            "Select an item to inspect",
            det_x + det_w / 2.0,
            det_y + det_h / 2.0,
            15.0,
            TEXT_MUTED,
        );
    }

    command
}
