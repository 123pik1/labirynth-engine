use shared::Difficulty;

pub(crate) trait ProbabilityAffector {
    fn get_probability_of_encounter(&self) -> u32;
    fn get_probability_of_trap(&self) -> u32;
}

impl ProbabilityAffector for Difficulty {
    fn get_probability_of_trap(&self) -> u32 {
        match self {
            Self::Easy => 20,
            Self::Medium => 30,
            Self::Hard => 40,
        }
    }

    fn get_probability_of_encounter(&self) -> u32 {
        match self {
            Self::Easy => 40,
            Self::Medium => 60,
            Self::Hard => 70,
        }
    }
}
