use shared::{Command, Direction};

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum StateMode {
    EngineLive,
    TownPreview,
    LabirynthPreview,
    FightPreview,
    TrapPreview,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum UIAction {
    EngineCommand(Command),
    ShowTeam,
    ShowInventory,
    ShowHelp,
    SwitchMode(StateMode),
    Quit,
    None,
}

pub fn parse_user_input(input: &str) -> UIAction {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return UIAction::None;
    }

    let tokens: Vec<&str> = trimmed.split_whitespace().collect();
    let lower = tokens[0].to_lowercase();

    match lower.as_str() {
        // Movement
        "w" | "up" | "north" => UIAction::EngineCommand(Command::Move(Direction::Up)),
        "s" | "down" | "south" => UIAction::EngineCommand(Command::Move(Direction::Down)),
        "a" | "left" | "west" => UIAction::EngineCommand(Command::Move(Direction::Left)),
        "d" | "east" => UIAction::EngineCommand(Command::Move(Direction::Right)),
        "right" => {
            if tokens.len() >= 3 {
                if let (Ok(x), Ok(y)) = (tokens[1].parse::<u16>(), tokens[2].parse::<u16>()) {
                    return UIAction::EngineCommand(Command::RightClick(x, y));
                }
            }
            UIAction::EngineCommand(Command::Move(Direction::Right))
        }

        // Labyrinth Entry
        "enter" => {
            let floor = tokens
                .get(1)
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(1);
            UIAction::EngineCommand(Command::EnterLabirynth(floor))
        }

        // Combat Grid Actions
        "click" | "move" | "attack" => {
            if tokens.len() >= 3 {
                if let (Ok(x), Ok(y)) = (tokens[1].parse::<u16>(), tokens[2].parse::<u16>()) {
                    return UIAction::EngineCommand(Command::Click(x, y));
                }
            }
            println!("  Usage: click <x> <y> (e.g. click 3 2)");
            UIAction::None
        }
        "ranged" | "rclick" => {
            if tokens.len() >= 3 {
                if let (Ok(x), Ok(y)) = (tokens[1].parse::<u16>(), tokens[2].parse::<u16>()) {
                    return UIAction::EngineCommand(Command::RightClick(x, y));
                }
            }
            println!("  Usage: ranged <x> <y> (e.g. ranged 5 3)");
            UIAction::None
        }
        "wait" | "." => UIAction::EngineCommand(Command::Wait),
        "defend" => UIAction::EngineCommand(Command::Defend),
        "cast" => {
            let spell_id = tokens
                .get(1)
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(1);
            UIAction::EngineCommand(Command::CastSpell(spell_id))
        }
        "interact" | "e" => UIAction::EngineCommand(Command::Interact),
        "confirm" | "yes" | "c" | "y" => UIAction::EngineCommand(Command::Confirm),
        "cancel" | "no" | "back" | "n" => UIAction::EngineCommand(Command::Cancel),
        "pause" | "p" => UIAction::EngineCommand(Command::Pause),

        // Quick numbers (often used in dialogue / town)
        "1" => UIAction::None,
        "2" => UIAction::None,
        "3" => UIAction::None,
        "4" => UIAction::EngineCommand(Command::EnterLabirynth(1)),

        // UI Views
        "team" | "party" => UIAction::ShowTeam,
        "inv" | "inventory" | "items" => UIAction::ShowInventory,
        "help" | "?" => UIAction::ShowHelp,

        // Mode Switching (for rapid inspection of each engine phase)
        "mode" => {
            if let Some(target) = tokens.get(1) {
                match target.to_lowercase().as_str() {
                    "live" | "engine" => UIAction::SwitchMode(StateMode::EngineLive),
                    "town" => UIAction::SwitchMode(StateMode::TownPreview),
                    "lab" | "labirynth" => UIAction::SwitchMode(StateMode::LabirynthPreview),
                    "fight" | "combat" => UIAction::SwitchMode(StateMode::FightPreview),
                    "trap" => UIAction::SwitchMode(StateMode::TrapPreview),
                    _ => {
                        println!("  Unknown mode. Choices: live, town, lab, fight, trap");
                        UIAction::None
                    }
                }
            } else {
                println!("  Current modes: live, town, lab, fight, trap");
                UIAction::None
            }
        }

        // Exit
        "quit" | "q" | "exit" => UIAction::Quit,

        _ => {
            println!("  Unknown command: '{}'. Type 'help' for instructions.", trimmed);
            UIAction::None
        }
    }
}
