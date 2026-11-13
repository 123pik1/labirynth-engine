use shared::{
    Creature, Item, ItemKind, RoleInTeam, SceneView, Tile,
};

pub const COLOR_RESET: &str = "\x1B[0m";
pub const COLOR_BOLD: &str = "\x1B[1m";
pub const COLOR_DIM: &str = "\x1B[2m";
pub const COLOR_RED: &str = "\x1B[31m";
pub const COLOR_GREEN: &str = "\x1B[32m";
pub const COLOR_YELLOW: &str = "\x1B[33m";
pub const COLOR_BLUE: &str = "\x1B[34m";
#[allow(dead_code)]
pub const COLOR_MAGENTA: &str = "\x1B[35m";
pub const COLOR_CYAN: &str = "\x1B[36m";
pub const COLOR_WHITE: &str = "\x1B[37m";

pub fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
}

pub fn render_header(title: &str, subtitle: &str) {
    println!("{COLOR_CYAN}╔══════════════════════════════════════════════════════════════════════════════════╗{COLOR_RESET}");
    println!(
        "{COLOR_CYAN}║{COLOR_BOLD}{COLOR_YELLOW} {:^76} {COLOR_RESET}{COLOR_CYAN}║{COLOR_RESET}",
        title
    );
    if !subtitle.is_empty() {
        println!(
            "{COLOR_CYAN}║{COLOR_DIM} {:^76} {COLOR_RESET}{COLOR_CYAN}║{COLOR_RESET}",
            subtitle
        );
    }
    println!("{COLOR_CYAN}╚══════════════════════════════════════════════════════════════════════════════════╝{COLOR_RESET}");
}

pub fn render_scene(scene: &SceneView) {
    match scene {
        SceneView::Town {} => render_town(),
        SceneView::Labirynth {
            tiles,
            width,
            height,
            player_pos,
        } => render_labirynth(tiles, *width, *height, *player_pos),
        SceneView::Fight {
            board_width,
            board_height,
            createures,
        } => render_fight(*board_width, *board_height, createures),
        SceneView::Trap {
            difficulty,
            trap_name,
        } => render_trap(*difficulty, trap_name),
    }
}

pub fn render_town() {
    render_header("TOWN SQUARE OF OAKHAVEN", "A peaceful haven before entering the perilous depths");
    println!();
    println!("  {COLOR_WHITE}The cobblestone square is surrounded by ancient stone buildings.{COLOR_RESET}");
    println!("  {COLOR_WHITE}Torches flicker against damp walls as adventurers gather near the gates.{COLOR_RESET}");
    println!();
    println!("  {COLOR_BOLD}Available Locations & Actions:{COLOR_RESET}");
    println!("    {COLOR_YELLOW}[1]{COLOR_RESET} {COLOR_BOLD}The Weary Dragon Inn{COLOR_RESET}  - Rest party, recuperate wounds, hear tavern rumors");
    println!("    {COLOR_YELLOW}[2]{COLOR_RESET} {COLOR_BOLD}Adventurers Guild{COLOR_RESET}     - Inspect party roster, train skills, manage roles");
    println!("    {COLOR_YELLOW}[3]{COLOR_RESET} {COLOR_BOLD}Ironforge Blacksmith{COLOR_RESET}  - Buy & sell weapons, armor, potions, and gear");
    println!("    {COLOR_YELLOW}[4]{COLOR_RESET} {COLOR_BOLD}Labyrinth Gate{COLOR_RESET}        - Embark into the dungeon depths ({COLOR_GREEN}enter 1{COLOR_RESET})");
    println!();
    println!("  {COLOR_DIM}Type {COLOR_CYAN}enter 1{COLOR_DIM} to descend into floor 1, {COLOR_CYAN}team{COLOR_DIM} to view party, or {COLOR_CYAN}inv{COLOR_DIM} to open inventory.{COLOR_RESET}");
}

pub fn render_labirynth(tiles: &[Tile], width: u32, height: u32, player_pos: (u32, u32)) {
    render_header(
        "LABYRINTH EXPLORATION",
        &format!("Floor Map Dimensions: {}x{} | Current Depth: Level 1", width, height),
    );

    let curr_idx = (player_pos.1 * width + player_pos.0) as usize;
    let curr_tile = tiles.get(curr_idx);

    println!(
        "  {COLOR_BOLD}Position:{COLOR_RESET} ({}, {}) | {COLOR_BOLD}Passages:{COLOR_RESET} North: {} | South: {} | West: {} | East: {}",
        player_pos.0,
        player_pos.1,
        if curr_tile.map_or(false, |t| t.up) {
            format!("{COLOR_GREEN}OPEN{COLOR_RESET}")
        } else {
            format!("{COLOR_RED}WALL{COLOR_RESET}")
        },
        if curr_tile.map_or(false, |t| t.down) {
            format!("{COLOR_GREEN}OPEN{COLOR_RESET}")
        } else {
            format!("{COLOR_RED}WALL{COLOR_RESET}")
        },
        if curr_tile.map_or(false, |t| t.left) {
            format!("{COLOR_GREEN}OPEN{COLOR_RESET}")
        } else {
            format!("{COLOR_RED}WALL{COLOR_RESET}")
        },
        if curr_tile.map_or(false, |t| t.right) {
            format!("{COLOR_GREEN}OPEN{COLOR_RESET}")
        } else {
            format!("{COLOR_RED}WALL{COLOR_RESET}")
        },
    );
    println!();

    // Determine view window (e.g. 15x11 view around player, or full if fits)
    let view_w = width.min(24);
    let view_h = height.min(14);

    let start_x = if width <= view_w {
        0
    } else {
        player_pos.0.saturating_sub(view_w / 2).min(width - view_w)
    };
    let start_y = if height <= view_h {
        0
    } else {
        player_pos.1.saturating_sub(view_h / 2).min(height - view_h)
    };

    let end_x = start_x + view_w;
    let end_y = start_y + view_h;

    // Print column coordinates
    print!("     ");
    for x in start_x..end_x {
        print!("{:^3}", x);
    }
    println!();

    print!("    ┌");
    for _ in start_x..end_x {
        print!("───");
    }
    println!("┐");

    for y in start_y..end_y {
        print!(" {:2} │", y);
        for x in start_x..end_x {
            let idx = (y * width + x) as usize;
            if x == player_pos.0 && y == player_pos.1 {
                print!("{COLOR_BOLD}{COLOR_GREEN} @ {COLOR_RESET}");
            } else if let Some(t) = tiles.get(idx) {
                if t.visited {
                    match &t.kind {
                        shared::TileKind::Chamber(_) => print!("{COLOR_BLUE} ▢ {COLOR_RESET}"),
                        shared::TileKind::Corridor(_) => print!("{COLOR_DIM} · {COLOR_RESET}"),
                        shared::TileKind::Undiscovered => print!("{COLOR_DIM} ? {COLOR_RESET}"),
                    }
                } else {
                    print!("{COLOR_DIM} ? {COLOR_RESET}");
                }
            } else {
                print!("   ");
            }
        }
        println!("│");
    }

    print!("    └");
    for _ in start_x..end_x {
        print!("───");
    }
    println!("┘");

    println!();
    println!("  {COLOR_BOLD}Map Legend:{COLOR_RESET} {COLOR_GREEN}@{COLOR_RESET}=Player Party  {COLOR_BLUE}▢{COLOR_RESET}=Chamber  {COLOR_DIM}·{COLOR_RESET}=Corridor  {COLOR_DIM}?{COLOR_RESET}=Unexplored");
    println!("  {COLOR_BOLD}Controls:{COLOR_RESET}   {COLOR_CYAN}w{COLOR_RESET}=North  {COLOR_CYAN}s{COLOR_RESET}=South  {COLOR_CYAN}a{COLOR_RESET}=West  {COLOR_CYAN}d{COLOR_RESET}=East  {COLOR_CYAN}wait{COLOR_RESET}=Rest turn");
}

pub fn render_fight(board_width: u8, board_height: u8, creatures: &[Creature]) {
    render_header(
        "COMBAT ARENA - TACTICAL ENGAGEMENT",
        &format!("Battlefield Grid: {}x{} | Active Combatants: {}", board_width, board_height, creatures.len()),
    );

    println!("  {COLOR_BOLD}Tactical Combat Grid:{COLOR_RESET}");
    print!("     ");
    for x in 0..board_width {
        print!("{:^3}", x);
    }
    println!();

    print!("    ┌");
    for _ in 0..board_width {
        print!("───");
    }
    println!("┐");

    for y in 0..board_height {
        print!(" {:2} │", y);
        for x in 0..board_width {
            // Find creature at position (dummy placement / simulation)
            let mut found_char = None;
            for (idx, _c) in creatures.iter().enumerate() {
                // Approximate positions based on role/order
                let (cx, cy) = if idx < 4 {
                    (1, idx as u8 * 2)
                } else {
                    (board_width - 2, (idx - 4) as u8 * 2 + 1)
                };
                if cx == x && cy == y {
                    if idx < 4 {
                        found_char = Some((format!("P{}", idx + 1), COLOR_GREEN));
                    } else {
                        found_char = Some((format!("E{}", idx - 3), COLOR_RED));
                    }
                    break;
                }
            }

            if let Some((label, color)) = found_char {
                print!("{color}{COLOR_BOLD}{label:^3}{COLOR_RESET}");
            } else {
                print!("{COLOR_DIM} · {COLOR_RESET}");
            }
        }
        println!("│");
    }

    print!("    └");
    for _ in 0..board_width {
        print!("───");
    }
    println!("┘");

    println!();
    println!("  {COLOR_BOLD}Combatants Status:{COLOR_RESET}");
    for (i, c) in creatures.iter().enumerate() {
        let tag = if i < 4 {
            format!("{COLOR_GREEN}[P{}]{COLOR_RESET}", i + 1)
        } else {
            format!("{COLOR_RED}[E{}]{COLOR_RESET}", i - 3)
        };
        let hp_bar = format_hp_bar(c.combat.hp, c.combat.max_hp, 10);
        let weapon_info = c
            .equipped_weapon
            .as_ref()
            .map(|w| w.name.as_str())
            .unwrap_or("Fists");
        println!(
            "   {} {:<18} Lvl {:<2} {} {:>3}/{:<3} HP | Atk: {:<2} Def: {:<2} Spd: {:<2} Init: {:<2} | Wpn: {}",
            tag,
            c.name,
            c.level,
            hp_bar,
            c.combat.hp,
            c.combat.max_hp,
            c.combat.base_attack,
            c.combat.base_defense,
            c.combat.speed,
            c.combat.initiative,
            weapon_info,
        );
    }

    println!();
    println!("  {COLOR_BOLD}Commands:{COLOR_RESET} {COLOR_CYAN}click <x> <y>{COLOR_RESET} (Move/Melee) | {COLOR_CYAN}right <x> <y>{COLOR_RESET} (Ranged) | {COLOR_CYAN}wait{COLOR_RESET} | {COLOR_CYAN}defend{COLOR_RESET}");
}

pub fn render_trap(difficulty: u8, trap_name: &str) {
    render_header(
        "⚠️  HAZARD DETECTED: TRAP CHAMBER",
        &format!("Encountered Hazard: {} | Threat Level: Difficulty {}", trap_name, difficulty),
    );

    println!("  {COLOR_YELLOW}{COLOR_BOLD}A lethal contraption blocks your path!{COLOR_RESET}");
    println!("  {COLOR_WHITE}Mechanism: {}{COLOR_RESET}", trap_name);
    println!("  {COLOR_WHITE}Difficulty Rating: {COLOR_RED}{}{COLOR_RESET} / 10", difficulty);
    println!();
    println!("  {COLOR_BOLD}Action Options:{COLOR_RESET}");
    println!("    {COLOR_YELLOW}[1]{COLOR_RESET} {COLOR_BOLD}Careful Disarm{COLOR_RESET}  - Nominate your rogue/expert to disable the mechanism");
    println!("    {COLOR_YELLOW}[2]{COLOR_RESET} {COLOR_BOLD}Perceptive Bypass{COLOR_RESET} - Search for a safe path around the triggers");
    println!("    {COLOR_YELLOW}[3]{COLOR_RESET} {COLOR_BOLD}Brace & Trigger{COLOR_RESET}   - Shield party and endure whatever happens");
    println!();
    println!("  {COLOR_DIM}Commands: {COLOR_CYAN}confirm{COLOR_DIM} to attempt disarm, {COLOR_CYAN}cancel{COLOR_DIM} to retreat.{COLOR_RESET}");
}

pub fn render_hud(team: &[Creature], gold: u32, log_messages: &[String]) {
    println!("{COLOR_CYAN}──────────────────────────────────────────────────────────────────────────────────{COLOR_RESET}");
    print!("  {COLOR_BOLD}PARTY STATUS:{COLOR_RESET} ");
    for (i, c) in team.iter().enumerate() {
        let is_leader = c.team_role.iter().any(|r| matches!(r, RoleInTeam::Leader));
        let leader_star = if is_leader { "★ " } else { "" };
        let hp_color = if c.combat.hp <= c.combat.max_hp / 4 {
            COLOR_RED
        } else if c.combat.hp <= c.combat.max_hp / 2 {
            COLOR_YELLOW
        } else {
            COLOR_GREEN
        };
        print!(
            "[{}{}{}: {}{}/{}HP{COLOR_RESET}] ",
            leader_star,
            c.name.split_whitespace().next().unwrap_or(&c.name),
            if !c.is_alive() { " (DEAD)" } else { "" },
            hp_color,
            c.combat.hp,
            c.combat.max_hp
        );
        if i == 1 {
            print!("\n                ");
        }
    }
    println!();
    println!(
        "  {COLOR_YELLOW}{COLOR_BOLD}GOLD:{COLOR_RESET} {} 🪙   {COLOR_DIM}│  Type {COLOR_CYAN}help{COLOR_DIM} for command reference{COLOR_RESET}",
        gold
    );

    if !log_messages.is_empty() {
        println!("  {COLOR_BOLD}EVENT LOG:{COLOR_RESET}");
        let recent_logs = if log_messages.len() > 3 {
            &log_messages[log_messages.len() - 3..]
        } else {
            log_messages
        };
        for log in recent_logs {
            println!("   {COLOR_DIM}›{COLOR_RESET} {}", log);
        }
    }
    println!("{COLOR_CYAN}──────────────────────────────────────────────────────────────────────────────────{COLOR_RESET}");
}

pub fn render_team_details(team: &[Creature]) {
    render_header("ADVENTURING PARTY ROSTER", "Inspect party members attributes, skills and gear");
    for (i, c) in team.iter().enumerate() {
        let is_leader = c.team_role.iter().any(|r| matches!(r, RoleInTeam::Leader));
        let role_str = if is_leader { "Party Leader" } else { "Companion" };
        println!(
            "  {COLOR_BOLD}{COLOR_YELLOW}#{}: {} (Lvl {} {}){COLOR_RESET}",
            i + 1,
            c.name,
            c.level,
            role_str
        );
        println!(
            "     HP: {}/{} | Atk: {} | Def: {} | Init: {} | Spd: {}",
            c.combat.hp,
            c.combat.max_hp,
            c.combat.base_attack,
            c.combat.base_defense,
            c.combat.initiative,
            c.combat.speed
        );
        println!(
            "     Trap Skills: Disarm Trap: {}% | Perception: {}%",
            c.trap_skills.disarm_trap, c.trap_skills.perception
        );
        println!(
            "     Weapon: {} | Armor: {}",
            c.equipped_weapon.as_ref().map(|w| w.name.as_str()).unwrap_or("None"),
            c.equipped_armor.as_ref().map(|a| a.name.as_str()).unwrap_or("None")
        );
        println!();
    }
}

pub fn render_inventory_view(items: &[Item], gold: u32) {
    render_header("PARTY INVENTORY & SATCHEL", &format!("Current Wealth: {} Gold Coins", gold));
    if items.is_empty() {
        println!("  {COLOR_DIM}The party inventory is currently empty.{COLOR_RESET}");
    } else {
        println!("  {COLOR_BOLD}{:<4} {:<24} {:<15} {:<10} {:<8}{COLOR_RESET}", "ID", "Name", "Category", "Value", "Weight");
        println!("  ─────────────────────────────────────────────────────────────────");
        for item in items {
            let cat = match &item.kind {
                ItemKind::Weapon(w) => format!("Weapon (Dmg {})", w.damage),
                ItemKind::Armor(a) => format!("Armor (Def {})", a.defense),
                ItemKind::Consumable(c) => match c {
                    shared::ConsumableEffect::HealHp(h) => format!("Potion (+{}HP)", h),
                    shared::ConsumableEffect::RestoreMana(m) => format!("Mana (+{}MP)", m),
                },
                ItemKind::Quest => "Quest Item".to_string(),
                ItemKind::Other => "Misc Item".to_string(),
            };
            println!(
                "  {:<4} {:<24} {:<15} {:<10} {:<8}",
                item.id,
                item.name,
                cat,
                format!("{}g", item.gold_value),
                format!("{}kg", item.weight)
            );
        }
    }
    println!();
}

pub fn render_pause_menu() {
    render_header("GAME PAUSED", "Adventure suspended - take a breather");
    println!("  {COLOR_BOLD}Options:{COLOR_RESET}");
    println!("    {COLOR_YELLOW}[1]{COLOR_RESET} {COLOR_BOLD}Resume Adventure{COLOR_RESET}  ({COLOR_CYAN}p{COLOR_RESET} or {COLOR_CYAN}resume{COLOR_RESET})");
    println!("    {COLOR_YELLOW}[2]{COLOR_RESET} {COLOR_BOLD}Command Guide{COLOR_RESET}     ({COLOR_CYAN}help{COLOR_RESET})");
    println!("    {COLOR_YELLOW}[3]{COLOR_RESET} {COLOR_BOLD}Quit to Desktop{COLOR_RESET}   ({COLOR_CYAN}quit{COLOR_RESET})");
    println!();
}

pub fn render_help() {
    render_header("LABIRYNTH V2 - CLI COMMAND REFERENCE", "Complete list of available player inputs");
    println!("  {COLOR_BOLD}Exploration & Navigation:{COLOR_RESET}");
    println!("    {COLOR_CYAN}w{COLOR_RESET} / {COLOR_CYAN}up{COLOR_RESET}     - Move North in Labyrinth");
    println!("    {COLOR_CYAN}s{COLOR_RESET} / {COLOR_CYAN}down{COLOR_RESET}   - Move South in Labyrinth");
    println!("    {COLOR_CYAN}a{COLOR_RESET} / {COLOR_CYAN}left{COLOR_RESET}   - Move West in Labyrinth");
    println!("    {COLOR_CYAN}d{COLOR_RESET} / {COLOR_CYAN}right{COLOR_RESET}  - Move East in Labyrinth");
    println!("    {COLOR_CYAN}enter <lvl>{COLOR_RESET}- Enter Labyrinth floor (e.g. {COLOR_CYAN}enter 1{COLOR_RESET})");
    println!();
    println!("  {COLOR_BOLD}Combat Arena:{COLOR_RESET}");
    println!("    {COLOR_CYAN}click <x> <y>{COLOR_RESET}  - Move to tile or initiate melee attack");
    println!("    {COLOR_CYAN}right <x> <y>{COLOR_RESET}  - Initiate ranged weapon attack");
    println!("    {COLOR_CYAN}wait{COLOR_RESET}           - Skip current turn");
    println!("    {COLOR_CYAN}defend{COLOR_RESET}         - Take defensive stance");
    println!();
    println!("  {COLOR_BOLD}Management & Interface:{COLOR_RESET}");
    println!("    {COLOR_CYAN}team{COLOR_RESET}           - Inspect full character sheet & skills");
    println!("    {COLOR_CYAN}inv{COLOR_RESET}            - Open inventory and items list");
    println!("    {COLOR_CYAN}p{COLOR_RESET} / {COLOR_CYAN}pause{COLOR_RESET}      - Toggle pause state");
    println!("    {COLOR_CYAN}mode <name>{COLOR_RESET}    - Switch UI preview mode ({COLOR_YELLOW}live{COLOR_RESET}, {COLOR_YELLOW}town{COLOR_RESET}, {COLOR_YELLOW}lab{COLOR_RESET}, {COLOR_YELLOW}fight{COLOR_RESET}, {COLOR_YELLOW}trap{COLOR_RESET})");
    println!("    {COLOR_CYAN}q{COLOR_RESET} / {COLOR_CYAN}quit{COLOR_RESET}       - Exit the game");
    println!();
}

fn format_hp_bar(current: i32, max: i32, bar_len: usize) -> String {
    let ratio = (current as f32 / max.max(1) as f32).clamp(0.0, 1.0);
    let filled = (ratio * bar_len as f32).round() as usize;
    let empty = bar_len.saturating_sub(filled);

    let color = if ratio > 0.5 {
        COLOR_GREEN
    } else if ratio > 0.25 {
        COLOR_YELLOW
    } else {
        COLOR_RED
    };

    format!("[{}{}{}{}]", color, "█".repeat(filled), "░".repeat(empty), COLOR_RESET)
}
