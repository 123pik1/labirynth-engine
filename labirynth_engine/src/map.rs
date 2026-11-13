use std::collections::HashSet;

use rand::RngExt;
use shared::{
    Difficulty,
    Direction::{self},
    Outcome, Tile,
};

use crate::{
    difficulty_calculations::ProbabilityAffector, position::Position, tile_function::HasWalls,
};

pub(crate) struct Map {
    pub(crate) team_position: Position,
    pub(crate) tiles: Vec<Tile>,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) start_position: Position,
    pub(crate) difficulty: Difficulty,
}

impl Map {
    pub fn new(width: u32, height: u32, difficulty: Difficulty) -> Self {
        Self {
            team_position: Position::default(),
            tiles: Vec::with_capacity((width * height) as usize),
            width,
            height,
            start_position: Position::default(),
            difficulty,
        }
    }

    pub fn enter_labirynth(&mut self) -> Outcome {
        self.team_position = self.start_position;
        Outcome::EnteredLabirynth
    }

    pub fn move_team(&mut self, dir: Direction) -> Vec<Outcome> {
        if !self.is_move_possible(dir) {
            return vec![Outcome::IllegalMove];
        }
        match dir {
            Direction::Up => self.team_position.y -= 1,
            Direction::Down => self.team_position.y += 1,
            Direction::Right => self.team_position.x += 1,
            Direction::Left => self.team_position.x -= 1,
        };
        let is_enemy = self.is_enemy();
        let is_trap = self.is_trap();

        let mut outcomes: Vec<Outcome> =
            vec![Outcome::Moved(self.team_position.x, self.team_position.y)];

        if is_trap {
            outcomes.push(Outcome::Trap);
        }
        if is_enemy {
            outcomes.push(Outcome::Encounter);
        }

        outcomes
    }

    /// Calculates for current team position
    fn is_enemy(&self) -> bool {
        let mut rng = rand::rng();
        rng.random_range(0..=100) <= self.difficulty.get_probability_of_encounter()
    }

    /// Calculates for current team position
    fn is_trap(&self) -> bool {
        if self.tiles[self.calculate_index_with_postion(self.team_position)].visited {
            return false;
        }

        let mut rng = rand::rng();
        rng.random_range(0..=100) <= self.difficulty.get_probability_of_trap()
    }

    fn is_move_possible(&self, dir: Direction) -> bool {
        let curr_tile = &self.tiles[self.calculate_index_with_postion(self.team_position)];
        match dir {
            Direction::Down => curr_tile.down,
            Direction::Left => curr_tile.left,
            Direction::Right => curr_tile.right,
            Direction::Up => curr_tile.up,
        }
    }

    /// Generates map - it does not return anything
    pub fn generate_map(&mut self) {
        self.init_map();
        self.cut_labirynth();
        self.correct_labirynth();
    }

    /// Fills map iwth defaults Tiles
    fn init_map(&mut self) {
        for _ in 0..self.height * self.width {
            self.tiles.push(Tile::default());
        }
    }

    /// Removes some possible connections between tiles
    fn cut_labirynth(&mut self) {
        let probability_border: u8 = 50;
        let mut rng = rand::rng();

        let base_position: u32 = 0;

        for x in 0..self.width {
            self.tiles[(base_position + x) as usize].up = false;
            self.tiles[(base_position + (self.height - 1) * self.width + x) as usize].down = false;
        }

        for y in 0..self.height {
            self.tiles[(base_position + y * self.width + self.width - 1) as usize].right = false;
            self.tiles[(base_position + y * self.width) as usize].left = false;
        }

        // Randomly delete ways
        for y in 0..self.height {
            for x in 0..self.width {
                // This tile, right and down neighbour
                let main_index = self.calculate_index(x, y);
                let right_index = self.calculate_index(x + 1, y);
                let down_index = self.calculate_index(x, y + 1);

                // Random chance of changing it
                let right_change: u8 = rng.random_range(0..=100);
                let down_change: u8 = rng.random_range(0..=100);

                if right_change <= probability_border && x < self.width - 1 {
                    self.tiles[main_index].right = false;
                    self.tiles[right_index].left = false;
                }

                if down_change <= probability_border && y < self.height - 1 {
                    self.tiles[main_index].down = false;
                    self.tiles[down_index].up = false;
                }
            }
        }
    }

    fn calculate_index_with_postion(&self, pos: Position) -> usize {
        self.calculate_index(pos.x, pos.y)
    }

    /// Calculates index in one layer vector based on 2 values
    fn calculate_index(&self, x: u32, y: u32) -> usize {
        (x + y * self.width) as usize
    }

    /// Translates index to cords
    fn index_to_cords(&self, index: usize) -> (u32, u32) {
        let y = index as u32 / self.width;
        let x = index as u32 % self.width;
        (x, y)
    }

    fn correct_labirynth(&mut self) {
        let (mut connected, mut visited) =
            self.is_connected(0, (self.width as usize - 1) * (self.height as usize - 1));
        let mut rng = rand::rng();
        let mut visited_and_edited: HashSet<usize> = HashSet::new();
        // TODO: maybe add some max iterations
        while !connected {
            let mut valid_visited: Vec<usize> = visited
                .iter()
                .copied()
                .filter(|id| !visited_and_edited.contains(id))
                .collect();

            if valid_visited.is_empty() {
                visited_and_edited.clear();
                valid_visited = visited.iter().copied().collect();
            }

            let random_index = rng.random_range(0..valid_visited.len());
            let index_of_visited = valid_visited[random_index];

            let (x, y) = self.index_to_cords(index_of_visited);

            let tile = &mut self.tiles[index_of_visited];
            let direction_to_break = tile.choose_wall_to_break();

            if direction_to_break != None {
                self.delete_wall(x, y, direction_to_break.unwrap());
                visited_and_edited.insert(index_of_visited);
            }

            (connected, visited) =
                self.is_connected(0, (self.width as usize - 1) * (self.height as usize - 1));
        }
    }

    fn delete_wall(&mut self, x: u32, y: u32, dir: Direction) {
        let index_of_visited = self.calculate_index(x, y);
        match dir {
            Direction::Up => {
                if y > 0 {
                    let sec_tile_id = self.calculate_index(x, y - 1);
                    self.tiles[sec_tile_id].down = true;
                    self.tiles[index_of_visited].up = true;
                }
            }
            Direction::Down => {
                if y < self.height - 1 {
                    let sec_tile_id = self.calculate_index(x, y + 1);
                    self.tiles[index_of_visited].down = true;
                    self.tiles[sec_tile_id].up = true;
                }
            }
            Direction::Left => {
                if x > 0 {
                    let sec_tile_id = self.calculate_index(x - 1, y);
                    self.tiles[index_of_visited].left = true;
                    self.tiles[sec_tile_id].right = true;
                }
            }
            Direction::Right => {
                if x < self.width - 1 {
                    let sec_tile_id = self.calculate_index(x + 1, y);
                    self.tiles[index_of_visited].right = true;
                    self.tiles[sec_tile_id].left = true;
                }
            }
        };
    }

    /// Checks if specific indexes are connected by dfs
    fn is_connected(&mut self, starting_point: usize, end_point: usize) -> (bool, HashSet<usize>) {
        let mut stack = Vec::new();

        let mut visited = HashSet::new();

        stack.push(starting_point);

        while let Some(current_node) = stack.pop() {
            if current_node == end_point {
                return (true, visited);
            }
            if visited.contains(&current_node) {
                continue;
            }
            visited.insert(current_node);

            let tile = &self.tiles[current_node];

            let (x, y) = self.index_to_cords(current_node);

            // Checks all directions

            if tile.up && y > 0 {
                stack.push(self.calculate_index(x, y - 1));
            }

            if tile.down && y < self.height - 1 {
                stack.push(self.calculate_index(x, y + 1));
            }

            if tile.left && x > 0 {
                stack.push(self.calculate_index(x - 1, y));
            }

            if tile.right && x < self.width - 1 {
                stack.push(self.calculate_index(x + 1, y));
            }
        }
        (false, visited)
    }
}
