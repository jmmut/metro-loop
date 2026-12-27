use crate::levels::{Level, Levels};
use crate::logic::constraints::{choose_constraints, count_unreachable_rails};
use crate::logic::grid::{Grid, get};
use crate::logic::pixel_grid::Coord;
use crate::scenes::play::generate_grid;
use crate::theme::Theme;
use crate::{AnyError, VISUALIZE};
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub struct LevelHistory {
    pub levels: Levels,
}

pub type Solved = Vec<Vec<bool>>;

#[derive(Debug)]
pub struct GameTrack {
    pub levels_solved: Solved,
    pub current: CurrentGame,
    in_progress: Grid,
    cached_level: Level,
}

#[derive(Debug, PartialEq)]
pub enum CurrentGame {
    Campaign { section: i32, level: i32 },
    Procedural,
}

impl GameTrack {
    pub fn new(section: i32, level: i32, levels: &Levels) -> Result<Self, AnyError> {
        let mut solved = Vec::new();
        for section in &levels.sections {
            let solved_in_section = vec![false; section.levels.len()];
            solved.push(solved_in_section);
        }
        let current = CurrentGame::Campaign { section, level };

        let cached_level = levels.get_level(section as usize, level as usize).clone();
        let in_progress = cached_level.initial_grid.clone();
        Ok(Self {
            current,
            levels_solved: solved,
            in_progress,
            cached_level,
        })
    }
    pub fn get_current_ids(&self) -> (i32, i32) {
        match self.current {
            CurrentGame::Campaign { section, level } => (section, level),
            CurrentGame::Procedural => (self.levels_solved.len() as i32, 0),
        }
    }
    pub async fn get_next_unsolved_ids(&mut self, theme: &Theme) -> Coord {
        loop {
            let (section, level) = self.get_current_ids();
            if self.is_solved(section, level) {
                self.next(theme).await;
            } else {
                return Coord::new_i(section, level);
            }
        }
    }
    pub fn get_current(&self) -> &Level {
        &self.cached_level
    }
    pub async fn next(&mut self, theme: &Theme) -> &Self {
        match &mut self.current {
            CurrentGame::Campaign { section, level } => {
                *level += 1;
                for i_section in (*section as usize)..theme.resources.levels.sections.len() {
                    for i_level in
                        *level as usize..theme.resources.levels.sections[i_section].levels.len()
                    {
                        if !self.levels_solved[i_section][i_level] {
                            self.current = CurrentGame::Campaign {
                                section: i_section as i32,
                                level: i_level as i32,
                            };
                            self.cached_level =
                                theme.resources.levels.get_level(i_section, i_level).clone();
                            self.in_progress = self.cached_level.initial_grid.clone();
                            return self;
                        }
                    }
                    *level = 0;
                }
                self.cached_level = generate_procedural(VISUALIZE, theme).await;
                self.in_progress = self.cached_level.initial_grid.clone();
                self.current = CurrentGame::Procedural;
            }
            CurrentGame::Procedural => {
                self.cached_level = generate_procedural(VISUALIZE, theme).await;
                self.in_progress = self.cached_level.initial_grid.clone();
            }
        }
        self
    }
    pub async fn previous(&mut self, theme: &Theme) -> &Self {
        match &mut self.current {
            CurrentGame::Campaign { section, level } => {
                assert!(*section >= 0);
                assert!(*level >= 0);
                if *section == 0 && *level == 0 { // stay in current level
                } else if *level == 0 {
                    *section -= 1;
                    *level = theme.resources.levels.sections[*section as usize]
                        .levels
                        .len() as i32
                        - 1;
                } else {
                    *level -= 1;
                }
                self.cached_level = theme
                    .resources
                    .levels
                    .get_level(*section as usize, *level as usize)
                    .clone();
                self.in_progress = self.cached_level.initial_grid.clone();
            }
            CurrentGame::Procedural => {
                let section = theme.resources.levels.sections.len() as i32 - 1;
                let level = theme.resources.levels.sections[section as usize]
                    .levels
                    .len() as i32
                    - 1;
                self.current = CurrentGame::Campaign { section, level };
                self.cached_level = theme
                    .resources
                    .levels
                    .get_level(section as usize, level as usize)
                    .clone();
                self.in_progress = self.cached_level.initial_grid.clone();
            }
        }
        self
    }
    pub fn is_solved(&self, section: i32, level: i32) -> bool {
        if self.is_random_index(section, level) {
            false
        } else {
            *get(&self.levels_solved, section, level)
        }
    }
    pub fn is_current_solved(&self) -> bool {
        let (section, level) = self.get_current_ids();
        self.is_solved(section, level)
    }
    pub fn is_random_index(&self, section: i32, level: i32) -> bool {
        section == self.levels_solved.len() as i32 && level == 0
    }
    pub fn solved(&mut self) {
        match self.current {
            CurrentGame::Campaign { section, level } => {
                self.levels_solved[section as usize][level as usize] = true;
            }
            CurrentGame::Procedural => {}
        }
    }
    pub async fn select(
        &mut self,
        section: i32,
        level: i32,
        levels: &Levels,
        theme: &Theme,
    ) -> bool {
        if let Some(level_copy) = levels.maybe_get_level(section, level).cloned() {
            let new_current = CurrentGame::Campaign { section, level };
            if new_current != self.current {
                self.current = new_current;
                self.cached_level = level_copy;
                self.in_progress = self.cached_level.initial_grid.clone();
            }
            true
        } else if self.is_random_index(section, level) {
            if let CurrentGame::Procedural = self.current {
            } else {
                self.current = CurrentGame::Procedural;
                self.cached_level = generate_procedural(VISUALIZE, theme).await;
                self.in_progress = self.cached_level.initial_grid.clone();
            }
            true
        } else {
            false
        }
    }
    pub fn reset(&mut self) {
        self.in_progress = self.get_current().initial_grid.clone();
    }
    pub fn in_progress(&self) -> &Grid {
        &self.in_progress
    }
    pub fn in_progress_mut(&mut self) -> &mut Grid {
        &mut self.in_progress
    }
    pub fn get_title(&self) -> String {
        self.current.to_string()
    }
    pub fn get_subtitle(&self) -> String {
        self.get_current().subtitle.clone()
    }
}

pub async fn generate_procedural(visualize: bool, theme: &Theme) -> Level {
    let mut solution = generate_grid(visualize, theme).await;
    solution.recalculate_rails();
    while !count_unreachable_rails(&solution).success() {
        solution = generate_grid(visualize, theme).await;
        solution.recalculate_rails();
    }
    // println!("tried {} iterations", i);
    let mut grid = Grid::new(solution.rows(), solution.columns(), solution.root);
    grid.recalculate_rails();
    let constraints = choose_constraints(&solution);
    Level {
        initial_grid: grid,
        constraints,
        solution,
        subtitle: "Good luck!".to_string(),
    }
}

impl CurrentGame {
    pub fn is_procedural(&self) -> bool {
        match self {
            CurrentGame::Campaign { .. } => false,
            CurrentGame::Procedural => true,
        }
    }
}

impl Display for CurrentGame {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            CurrentGame::Campaign { section, level } => {
                write!(
                    f,
                    "LVL {} // {}",
                    to_letter_number(*section),
                    to_letter_number(*level)
                )
            }
            CurrentGame::Procedural => {
                write!(f, "RANDOMLY GENERATED")
            }
        }
    }
}

fn to_letter_number(n: i32) -> String {
    match n {
        0 => "ZERO".to_string(),
        1 => "ONE".to_string(),
        2 => "TWO".to_string(),
        3 => "THREE".to_string(),
        4 => "FOUR".to_string(),
        5 => "FIVE".to_string(),
        6 => "SIX".to_string(),
        7 => "SEVEN".to_string(),
        8 => "EIGHT".to_string(),
        9 => "NINE".to_string(),
        _ => {
            panic!("this function only supports single digits, not {}", n)
        }
    }
}
