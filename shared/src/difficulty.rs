use serde::{Deserialize, Serialize};

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy, Deserialize, Serialize)]
pub enum Difficulty {
    Easy,
    #[default]
    Medium,
    Hard,
}
