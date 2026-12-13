use crate::CLUE_PERCENTAGE;
use crate::logic::grid::{Grid, get_cell};
use juquad::widgets::anchor::{Direction, Horizontal, Sense, Spot, Vertical};
use macroquad::math::vec2;
use macroquad::prelude::Vec2;
use macroquad::rand::rand;

#[derive(Clone, Debug)]
pub enum RailCoord {
    Horizontal {
        row: i32,
        column: i32,
        sense: Horizontal,
    },
    Vertical {
        row: i32,
        column: i32,
        sense: Vertical,
    },
}
#[derive(PartialEq, Copy, Clone)]
pub enum Constraint {
    Station(Sense),
    Blockade,
}
impl RailCoord {
    pub fn from_direction(row: i32, column: i32, spot: Spot, direction: Direction) -> Self {
        match direction {
            Direction::Horizontal => RailCoord::Horizontal {
                row,
                column,
                sense: spot.into(),
            },
            Direction::Vertical => RailCoord::Vertical {
                row,
                column,
                sense: spot.into(),
            },
        }
    }
    pub fn row_column(&self) -> (i32, i32) {
        match self {
            RailCoord::Horizontal { row, column, .. } => (*row, *column),
            RailCoord::Vertical { row, column, .. } => (*row, *column),
        }
    }
    pub fn vec2(&self) -> Vec2 {
        match self {
            RailCoord::Horizontal {
                sense: direction, ..
            } => match direction {
                Horizontal::Left => vec2(-1.0, 0.0),
                Horizontal::Center => vec2(1.0, 0.0),
                Horizontal::Right => vec2(1.0, 0.0),
            },
            RailCoord::Vertical {
                sense: direction, ..
            } => match direction {
                Vertical::Top => vec2(0.0, -1.0),
                Vertical::Center => vec2(0.0, 1.0),
                Vertical::Bottom => vec2(0.0, 1.0),
            },
        }
    }
    pub fn type_(&self) -> Constraint {
        match self {
            RailCoord::Horizontal {
                sense: direction, ..
            } => match direction {
                Horizontal::Left => Constraint::Station(Sense::Backwards),
                Horizontal::Center => Constraint::Blockade,
                Horizontal::Right => Constraint::Station(Sense::Forwards),
            },
            RailCoord::Vertical {
                sense: direction, ..
            } => match direction {
                Vertical::Top => Constraint::Station(Sense::Backwards),
                Vertical::Center => Constraint::Blockade,
                Vertical::Bottom => Constraint::Station(Sense::Forwards),
            },
        }
    }
}

#[derive(Clone, Debug)]
pub struct Constraints {
    pub rails: Vec<RailCoord>,
    pub cell_count: i32,
}

#[derive(Copy, Clone, Debug)]
pub enum Wording {
    Incorrect,
    Isolated,
    Missing,
}
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Goal {
    pub actual: i32,
    pub expected: i32,
}
impl Goal {
    pub fn new(actual: i32, expected: i32) -> Self {
        Self { actual, expected }
    }
    pub fn success(&self) -> bool {
        self.actual == self.expected
    }
    pub fn format(&self, wording: Wording) -> String {
        if self.actual == self.expected {
            "Satisfied".to_string()
        } else if self.actual < self.expected {
            match wording {
                Wording::Incorrect => {
                    format!("{} incorrect", (self.expected - self.actual).abs())
                }
                Wording::Missing => {
                    format!("{} missing", (self.expected - self.actual).abs())
                }
                Wording::Isolated => {
                    format!("{} isolated", (self.expected - self.actual).abs())
                }
            }
        } else {
            format!("{} too many", (self.expected - self.actual).abs())
        }
    }
    pub fn format_tooltip(&self, wording: Wording, name: &str) -> String {
        match wording {
            Wording::Incorrect => {
                format!("{} correct {} out of {}", self.actual, name, self.expected)
            }
            Wording::Missing => {
                format!(
                    "{} active {}, should be {}",
                    self.actual, name, self.expected
                )
            }
            Wording::Isolated => {
                if self.actual == self.expected {
                    format!("All {} reachable (currently {})", name, self.actual)
                } else {
                    format!(
                        "{} {} reachable out of {}",
                        self.actual, name, self.expected
                    )
                }
            }
        }
    }
}
#[derive(Eq, PartialEq, Debug, Copy, Clone)]
pub struct Satisfaction {
    pub stations: Goal,
    pub bridges: Goal,
    pub cell_count: Goal,
    pub reachable: Goal,
}
impl Satisfaction {
    pub fn success(&self) -> bool {
        self.stations.success()
            && self.bridges.success()
            && self.cell_count.success()
            && self.reachable.success()
    }
}

pub fn choose_constraints(grid: &Grid) -> Constraints {
    let mut rails = Vec::new();
    {
        let row = grid.root.y;
        let column = grid.root.x;
        let direction = grid.rails.get_horiz(row, column);
        rails.push(RailCoord::Horizontal {
            row,
            column,
            sense: direction,
        });
    }
    for row in 1..grid.rails.horiz_rows() - 1 {
        for column in 1..grid.rails.horiz_columns() - 1 {
            let is_root = row == grid.root.y && column == grid.root.x; // avoid adding the root twice
            if rand() % 100 < CLUE_PERCENTAGE && !is_root {
                let direction = grid.rails.get_horiz(row, column);
                rails.push(RailCoord::Horizontal {
                    row,
                    column,
                    sense: direction,
                });
            }
        }
    }
    for row in 1..grid.rails.vert_rows() - 1 {
        for column in 1..grid.rails.vert_columns() - 1 {
            if rand() % 100 < CLUE_PERCENTAGE {
                let direction = grid.rails.get_vert(row, column);
                rails.push(RailCoord::Vertical {
                    row,
                    column,
                    sense: direction,
                });
            }
        }
    }
    let cell_count = count_cells(grid);
    Constraints { rails, cell_count }
}

fn count_cells(grid: &Grid) -> i32 {
    let mut cell_count = 0;
    for row in &grid.cells {
        for cell in row {
            if *cell {
                cell_count += 1;
            }
        }
    }
    cell_count
}

pub fn compute_satisfaction(grid: &Grid, constraints: &Constraints) -> Satisfaction {
    let RailFailures { stations, bridges } = compute_rail_failures(grid, &constraints.rails);
    let cell_count = Goal {
        actual: count_cells(grid),
        expected: constraints.cell_count,
    };
    // let unconnected_loops = (count_loops(grid) - 1).abs();
    let reachable = count_unreachable_rails(grid);
    Satisfaction {
        stations,
        bridges,
        cell_count,
        reachable,
    }
}

pub fn count_unreachable_rails(grid: &Grid) -> Goal {
    Goal {
        actual: grid.reachable_rails_count,
        expected: grid.total_rails,
    }
}
pub fn count_loops(grid: &Grid) -> i32 {
    let active = count_cells(grid);
    let mut adjacents = 0;
    for row in 0..grid.rows() {
        for column in 0..grid.columns() {
            let current = *get_cell(grid, row, column);
            if row > 0 {
                let above = *get_cell(grid, row - 1, column);
                adjacents += (current && above) as i32;
            }
            if column > 0 {
                let left = *get_cell(grid, row, column - 1);
                adjacents += (current && left) as i32;
            }
            if row > 0 && column > 0 {
                let left = *get_cell(grid, row, column - 1);
                let above = *get_cell(grid, row - 1, column);
                let above_left = *get_cell(grid, row - 1, column - 1);
                adjacents -= (current && left && above && above_left) as i32;
            }
        }
    }
    active - adjacents
}

pub struct RailFailures {
    stations: Goal,
    bridges: Goal,
}

fn compute_rail_failures(grid: &Grid, rail_constraints: &Vec<RailCoord>) -> RailFailures {
    let mut station_failures = 0;
    let mut bridge_failures = 0;
    let mut station_constraints = 0;
    let mut bridge_constraints = 0;
    for constraint in rail_constraints {
        let success = matches_constraint_and_reachable(grid, constraint).0;
        match constraint.type_() {
            Constraint::Station(_) => {
                station_constraints += 1;
                if !success {
                    station_failures += 1;
                }
            }
            Constraint::Blockade => {
                bridge_constraints += 1;
                if !success {
                    bridge_failures += 1;
                }
            }
        }
    }
    RailFailures {
        stations: Goal {
            actual: station_constraints - station_failures,
            expected: station_constraints,
        },
        bridges: Goal {
            actual: bridge_constraints - bridge_failures,
            expected: bridge_constraints,
        },
    }
}

pub fn matches_constraint(grid: &Grid, constraint: &RailCoord) -> bool {
    match *constraint {
        RailCoord::Horizontal {
            row,
            column,
            sense: direction,
        } => grid.rails.get_horiz(row, column) == direction,
        RailCoord::Vertical {
            row,
            column,
            sense: direction,
        } => grid.rails.get_vert(row, column) == direction,
    }
}

#[derive(PartialEq)]
pub enum Reverse {
    Reverse,
    None,
    Regular,
}
impl Reverse {
    pub fn is_reverse(&self) -> bool {
        *self == Reverse::Reverse
    }
}
impl From<Horizontal> for Reverse {
    fn from(value: Horizontal) -> Self {
        match value {
            Horizontal::Left => Reverse::Reverse,
            Horizontal::Center => Reverse::None,
            Horizontal::Right => Reverse::Regular,
        }
    }
}
impl From<Vertical> for Reverse {
    fn from(value: Vertical) -> Self {
        match value {
            Vertical::Top => Reverse::Reverse,
            Vertical::Center => Reverse::None,
            Vertical::Bottom => Reverse::Regular,
        }
    }
}
pub fn matches_constraint_and_reachable(
    grid: &Grid,
    constraint: &RailCoord,
) -> (bool, Reverse, bool) {
    match *constraint {
        RailCoord::Horizontal {
            row,
            column,
            sense: direction,
        } => {
            let rail = grid.rails.get_horiz(row, column);
            let reachable = grid.reachable_rails.get_horiz(row, column);
            (
                rail == direction && (direction == Horizontal::Center || reachable),
                rail.into(),
                reachable,
            )
        }
        RailCoord::Vertical {
            row,
            column,
            sense: direction,
        } => {
            let rail = grid.rails.get_vert(row, column);
            let reachable = grid.reachable_rails.get_vert(row, column);
            (
                rail == direction && (direction == Vertical::Center || reachable),
                rail.into(),
                reachable,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::grid::{Cell, FixedRail};
    use crate::logic::intersection::Intersections;
    use crate::logic::rails::Rails;
    use macroquad::prelude::IVec2;

    fn mock_grid(cells: Vec<Vec<Cell>>) -> Grid {
        let rails = Rails::new(0, 0, Horizontal::Center, Vertical::Center);
        let reachable_rails = Rails::new(0, 0, false, false);
        let fixed_rails = Rails::new(0, 0, FixedRail::default(), FixedRail::default());
        let root = IVec2::default();
        let intersections = Intersections::new(0, 0);
        let fixed_cells = cells.clone();
        let user_fixed_cells = cells.clone();
        Grid {
            num_rows: cells.len() as i32,
            num_columns: cells.first().unwrap().len() as i32,
            cells,
            fixed_cells,
            user_fixed_cells,
            rails,
            reachable_rails,
            fixed_rails,
            root,
            intersections,
            total_rails: 0,
            reachable_rails_count: 0,
        }
    }
    const CLICK: bool = true;

    #[test]
    fn test_count_loops_none() {
        let grid = mock_grid(vec![
            vec![false, false, false],
            vec![false, false, false],
            vec![false, false, false],
        ]);
        let loops = count_loops(&grid);
        assert_eq!(loops, 0);
    }

    #[test]
    fn test_count_loops_one() {
        let grid = mock_grid(vec![
            vec![false, false, false],
            vec![false, CLICK, false],
            vec![false, false, false],
        ]);
        let loops = count_loops(&grid);
        assert_eq!(loops, 1);
    }
    #[test]
    fn test_count_loops_two() {
        let grid = mock_grid(vec![
            vec![false, false, false, false, false],
            vec![false, CLICK, false, CLICK, false],
            vec![false, false, false, false, false],
        ]);
        let loops = count_loops(&grid);
        assert_eq!(loops, 2);
    }
    #[test]
    fn test_count_loops_border() {
        #[rustfmt::skip]
        let grid = mock_grid(vec![
            vec![false, CLICK],
            vec![false, false],
        ]);
        let loops = count_loops(&grid);
        assert_eq!(loops, 1);
    }
    #[test]
    fn test_count_loops_border_big() {
        #[rustfmt::skip]
        let grid = mock_grid(vec![
            vec![false, CLICK, CLICK],
            vec![false, false, false],
        ]);
        let loops = count_loops(&grid);
        assert_eq!(loops, 1);
    }
    #[test]
    fn test_count_loops_top_left() {
        #[rustfmt::skip]
        let grid = mock_grid(vec![
            vec![CLICK, false],
            vec![false, false],
        ]);
        let loops = count_loops(&grid);
        assert_eq!(loops, 1);
    }
    #[test]
    fn test_count_loops_one_big() {
        let grid = mock_grid(vec![
            vec![false, false, CLICK, false, false],
            vec![false, CLICK, CLICK, CLICK, false],
            vec![false, CLICK, false, false, false],
        ]);
        let loops = count_loops(&grid);
        assert_eq!(loops, 1);
    }
    #[test]
    fn test_count_loops_two_big() {
        let grid = mock_grid(vec![
            vec![false, false, CLICK, false, false],
            vec![false, CLICK, CLICK, CLICK, false],
            vec![CLICK, false, false, false, false],
        ]);
        let loops = count_loops(&grid);
        assert_eq!(loops, 2);
    }
    #[test]
    fn test_count_loops_one_square() {
        let grid = mock_grid(vec![
            vec![false, false, false, false, false],
            vec![false, CLICK, CLICK, CLICK, false],
            vec![false, CLICK, CLICK, CLICK, false],
        ]);
        let loops = count_loops(&grid);
        assert_eq!(loops, 1);
    }
    #[test]
    fn test_count_loops_one_donut() {
        let grid = mock_grid(vec![
            vec![false, false, false, false, false],
            vec![false, CLICK, CLICK, CLICK, false],
            vec![false, CLICK, false, CLICK, false],
            vec![false, CLICK, CLICK, CLICK, false],
        ]);
        let loops = count_loops(&grid);
        assert_eq!(loops, 0); // arguably, the inner circuit is a separate loop, counted as negative
    }
}
