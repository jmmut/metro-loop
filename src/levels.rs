use crate::logic::constraints::{Constraints, RailCoord};
use crate::logic::grid::{Grid, get, get_cell};
use crate::logic::pixel_grid::Coord;
use crate::{AnyError, AnyResult, generate_nested_vec};
use juquad::widgets::anchor::{Horizontal, Vertical};
use macroquad::math::{IVec2, ivec2};
use std::fmt::{Display, Formatter};

// pub const raw_levels() -> Result<Levels, AnyError> {
pub const RAW_LEVELS: RawLevels = RawLevels {
    sections: &[
        RawSection {
            levels: &[
                //                 (
                //                     "If it seems obvious it's because it is",
                //                 r#". . . . .
                //
                // . x x x .
                //
                // . x . x .
                //     > >
                // . x^% *v.
                //     < <
                // . x x x .
                //
                // . x x x .
                //
                // . . . . .
                // "#),
                (
                    "Don't overthink it",
                    r#". . . . .
         
. x . x .
    >    
. x % x .
         
. x * x .
    <    
. . . . .
"#,
                ),
                (
                    "Your first diagonal",
                    r#". . . . .
         
. *^. x .
  > >    
. x^% x .
         
. x x x .
         
. . . . .
"#,
                ),
                (
                    "Three little blocks",
                    r#". . . . .
         
. x . x .
    >    
. x % x .
         
. x * *. 
      <  
. . . . .
"#,
                ),
                (
                    "Notice the reversal",
                    r#". . . . .
         
. x . x .
    >    
. x % x .
         
. x ? O. 
      >  
. . . . .
"#,
                ),
            ],
        },
        RawSection {
            levels: &[
                (
                    "Your first cut",
                    r#".-.-.-.-.
---------
.-x-.-x-.
---->----
.-x-%-x-.
----"----
.-x-*-x-.
---------
.-.-.-.-.
"#,
                ),
                (
                    "Cuts are fine inside or outside, but not in the purple path",
                    r#".-.-.-.-.
---------
.-x-.-x-.
---->----
.-*-%-x-.
--"---"--
.-*-*-x-.
---------
.-.-.-.-.
"#,
                ),
                (
                    "Make the purple path avoid all cuts",
                    r#".-.-.-.-.
---------
.-*-.=x-.
--"->-"--
.-*=%-x-.
--"------
.-*-x=x=.
---------
.-.-.-.-.
"#,
                ),
                (
                    "Cuts in the periphery are always between two disabled cells",
                    r#".-.-.-.-.
----"----
.=x-.-x=.
---->----
.=x-%-x=.
---------
.=x-*-x=.
---------
.-.-.-.-.
"#,
                ),
            ],
        },
        RawSection {
            levels: &[
                (
                    "You can use right click to mark your chained deductions",
                    r#".-.-.-.-.-.-.
.-----------.
.-*=*vx=x-x-.
.-"-----"---.
.-*-x-.-x-x-.
.-"--->-"---.
.-*-x-%-x-x-.
.-"-----"---.
.-*=*=*-x=x-.
.-<-------"-.
.-x=x-x-x-!-.
.---------"-.
.-.-.-.-.-.-.
"#,
                ),
                (
                    "Keep chaining deductions and mark them with right click",
                    r#".-.-.-.-.-.-.
.----->-----.
.-x-x-*-x-x-.
.-----<-<---.
.=x=x-.-*-x-.
.----->->---.
.-x-x-%vx-x-.
.-----<-----.
.-x-*-x-x=x=.
.----->-----.
.-x-x-*-x-x-.
.-----<-----.
.-.-.-.-.-.-.
"#,
                ),
                (
                    "Use diagonal crossings",
                    r#".-.-.-.-.-.-.
.-----------.
.-x-x-*-*-*v.
.-----------.
.-*-*-.-xv*v.
.----->-----.
.-*-x-%-xv*v.
.-----------.
.-*-x-x-xv*v.
.---<-<-<---.
.-*-*-*-*-*v.
.-<-<-<-<-<-.
.-.-.-.-.-.-.
"#,
                ),
                (
                    "Some patterns yield extra information",
                    r#".-.-.-.-.-.-.
.-------"---.
.-*-*-x-x-x-.
.->---<--->-.
.=x-*-*-x-*-.
.---------"-.
.=x-x=.-*=*-.
.----->---"-.
.-*=*-%^x-*-.
.-"---------.
.-*^x-x=x-*-.
.-<-<---<---.
.-x^*=*-*vx-.
.-"-------"-.
.-.-.-.-.-.-.
"#,
                ),
            ],
        },
        RawSection {
            levels: &[
                (
                    "Your first real puzzle",
                    r#".-.-.-.-.-.-.
-------------
.=xv*-x-x-x-.
----------"--
.v*=*-.-x-x-.
---->->-"----
.-x-x^%-x-x-.
-------------
.-x-x-*=*-x-.
----"--------
.-x-x-*-*-x-.
------<-<----
.-.-.-.-.-.-.

"#,
                ),
                (
                    "Let's add some constraints",
                    r#".-.-.-.-.-.-.
----<--------
.=xvO-x-x-x-.
----------"--
.vO=O-.-*-x-.
---->->-"----
.v*^x^%-*vx-.
------>------
.-x-*-?=?-*-.
----"--------
.-x-*-O-O=*-.
----<-<-<----
.-.-.-.-.-.-.
"#,
                ),
                (
                    "Only two blocks away",
                    r#".-.-.-.-.-.-.
----<--------
.=xvO-*-*-x-.
----------"--
.vO=O-.-O-x-.
---->->-"----
.vO^xv%-O^x-.
------>------
.-x-O-x=x-O-.
----"--------
.-x-O-O-O=O-.
----<-<-<----
.-.-.-.-.-.-.
"#,
                ),
                (
                    "Inside out",
                    r#"@-@-@-@-@-@-@
----"--------
@-x-*=*-*-*-@
--<----------
@-*vx-*=*=*=@
-------------
@-x-x-.-x=x-@
----"->------
@-Ov?-%-x^*-@
-->----------
@^x-*-x-*^x-@
------"->----
@-x-*-x-x-x-@
-------------
@-@-@-@-@-@-@
"#,
                ),
            ],
        },
        RawSection {
            levels: &[
                (
                    "This is getting serious",
                    r#".-.-.-.-.-.-.-.-.
--"------->------
.-x-x-x-x-*-*-*-.
----"------->----
.-x-x-*-*-x=x-*-.
--------<-<-<----
.-x-*=*-.-*-*=*-.
-->---"->---"----
.-*-x-*-%=*-*-x-.
--<-<-----<------
.=x^*-x^*-x^*-x-.
--"-<---<--------
.-x-x-x-x=x=xv*-.
----"------------
.-.-.-.-.-.-.-.-.
"#,
                ),
                (
                    "Some puzzles have several solutions",
                    r#".-.-.-.-.-.-.-.-.
-----------------
.-x-x-x-*-*-x-x=.
-----------------
.v*-*-*-x-*=*-*-.
-----------------
.-xv*-x-.-*^xv*-.
-------->----->--
.-xv*vx-%-x^*-x-.
---------->------
.-x-x-*-x-*-*-x-.
--------<-<------
.-x-x-*-*-x-x-x-.
-----------------
.-.-.-.-.-.-.-.-.
"#,
                ),
                (
                    "Many solutions.",
                    r#"
.-.-.-.-.-.-.-.-.
------"-"-<-<----
.=x-x-x-x-*-*-x-.
-----------------
.-*-*^x=xv*vx-*-.
------"-------"--
.-*-x=x-.-*-x-*^.
-------->->------
.-x-*=*-%-xv*-*-.
--<--------------
.-*-x=x=xv*=*=*-.
------"-----"----
.-x-x-x-x-x-*-x-.
----"---------"--
.-.-.-.-.-.-.-.-.
"#,
                ),
                (
                    "Mark the blocks you are sure about. You might need to backtrack.",
                    r#".-.-.-.-.-.-.-.-.
--------"--------
.v*=*-*-xv*=*-*^.
------>----------
.-*-*^x-*-x-*-*^.
------"-----<----
.-x=x-x-.v*-x-*-.
-------->--->----
.-x=x-x^%-x-*-*-.
------"-----<-"--
.-x-x=x=x-*vx-*-.
----"---------"--
.-x-x-x-x-xv*=*^.
----"--------->--
.-.-.-.-.-.-.-.-.
"#,
                ),
            ],
        },
        RawSection {
            levels: &[
                //                 r#".-.-.-.-.-.-.-.-.
                // -----------------
                // .-x-x-x-x-x-x-x-.
                // -----------------
                // .-x-x-x-x-x-x-x-.
                // -----------------
                // .-x-x-x-.-x-x-x-.
                // -------->--------
                // .-x-x-x-%-x-x-x-.
                // -----------------
                // .-x-x-x-x-x-x-x-.
                // -----------------
                // .-x-x-x-x-x-x-x-.
                // -----------------
                // .-.-.-.-.-.-.-.-.
                // "#,
                (
                    "Such a big map yet tight on space for active blocks",
                    r#".-.-.-.-.-.-.-.-.-.-.
----"->----->----->--
.-*-x-*-*-*-*vx^*-*v.
------"---------"-<--
.-*-*-*-*-*-x-*=*-x-.
--------<-"-<---"----
.=x-x-*-x^*-*-x^*-x=.
--"-<--------->------
.-x-*-x-*-.^*=*=*vx=.
---------->-------"--
.-x-x-*vx^%^x-*-*-x-.
------<-------"---<--
.-x-*^x=x-x-*-*-xv*-.
--------------<------
.-*-x-x-*-*-x=x-*-*-.
------------>----->--
.-*-*vx=x=x^*=*-x=x=.
----------------"----
.-.-.-.-.-.-.-.-.-.-.
"#,
                ),
                (
                    "Interesting corners",
                    r#".-.-.-.-.-.-.-.-.-.-.
--"--------------->--
.-xv*-x=x^*=*vx-*=*-.
---->->--------------
.=x=x-*-*-*=*=*-x-*-.
--"-----------"------
.-x=x^*-x-x-*-*=*-*-.
--"------------------
.-x-*-x=x=.-*-x^*-*v.
---------->--->---"--
.^*-x-x-x-%-x-*-x-*v.
----------<-----<----
.-*-xv*-x=x-*-*=*-x=.
--------<------------
.-x-*-x-*^x-*vx^*=*-.
--"-<-"-----<--------
.-x-x-x-x-*vx-x-x^*-.
----------------"----
.-.-.-.-.-.-.-.-.-.-.
"#,
                ),
                (
                    "At least two big solutions",
                    r#".-.-.-.-.-.-.-.-.-.-.
--<--------->->------
.v*-xv*-*-x-*-*-*-x=.
----------<-<-----"--
.-*-*-*-*-*-x-x-*vx-.
------"-"---------"--
.-*-*-*=*-*^x-*^x-x-.
--"-<----->----------
.-*vx-*-x-.-*vx-x=x-.
-->----->->-----"-"--
.-x-*-x^*=%=*-*-x-x-.
----<---------"---"--
.-*vx-*-x-*-*=*vx-x-.
--------------"------
.=x-*=*^x-x^*=*vx-x=.
---->-----"-<--------
.=x=x-x=x=x=x-xv*-x=.
--"-"-"---"-"-"->----
.-.-.-.-.-.-.-.-.-.-.
"#,
                ),
                (
                    "You can deduce more than you think. No need to backtrack.",
                    r#".-.-.-.-.-.-.-.-.-.-.
----"-------------<--
.-*-x-*=*-*=*^x-*=*-.
------"---<----------
.-*-*=*-*vx^*-*-*-x=.
--"------------------
.-*^xv*-*-*-xv*-*-*-.
------<--->-----"----
.-*-*vx-*^.-x-xv*-x=.
--"--->--->----------
.-*=*-*-x^%-x-*-x^*^.
-->-----<-<----------
.-x-*vx-*^x=x-*-*-x-.
----"->-------"---<--
.-*-*=*^x-x=x-*-*-*-.
------------"---"----
.-*-*-*-*-x=x=x-*=*-.
------------"-"------
.-.-.-.-.-.-.-.-.-.-.
"#,
                ),
            ],
        },
    ],
};
#[derive(Debug)]
pub struct Levels {
    pub sections: Vec<Section>,
}
pub struct RawLevels<'a> {
    pub sections: &'a [RawSection<'a>],
}

#[derive(Debug)]
pub struct Section {
    pub levels: Vec<Level>,
}
pub struct RawSection<'a> {
    pub levels: &'a [(&'a str, &'a str)],
}

#[derive(Clone, Debug)]
pub struct Level {
    pub initial_grid: Grid,
    pub constraints: Constraints,
    pub solution: Grid,
    pub subtitle: String,
}
impl Levels {
    pub fn build() -> Result<Levels, AnyError> {
        Levels::build_from(RAW_LEVELS)
    }
    pub fn build_from(raw_levels: RawLevels) -> Result<Levels, AnyError> {
        let mut sections = Vec::new();
        for raw_section in raw_levels.sections {
            let mut levels = Vec::new();
            for (subtitle, raw_level) in raw_section.levels {
                let level = Level::from_str_and_subtitle(raw_level, subtitle)?;
                levels.push(level);
            }
            sections.push(Section { levels });
        }
        Ok(Levels { sections })
    }
    pub fn get_level(&self, section: usize, level: usize) -> &Level {
        self.sections
            .get(section)
            .unwrap()
            .levels
            .get(level)
            .unwrap()
    }
    pub fn maybe_get_level(&self, section: i32, level: i32) -> Option<&Level> {
        self.sections
            .get(section as usize)?
            .levels
            .get(level as usize)
    }
}
#[derive(Copy, Clone, PartialEq, Debug)]
enum FixedCell {
    None,
    System,
    User,
}
impl Level {
    pub fn from_str(s: &str) -> Result<Level, AnyError> {
        Level::from_str_and_subtitle(s, "")
    }
    pub fn from_str_and_subtitle(s: &str, subtitle: &str) -> Result<Level, AnyError> {
        let mut max_columns = 0;
        let mut cells = Vec::new();
        let mut fixed_cells = Vec::new();
        let mut user_fixed_cells = Vec::new();
        let mut solution_cells = Vec::new();
        let mut rails: Vec<RailCoord> = Vec::new();
        let mut cell_count = 0;
        let mut line_count = 0;
        let lines = s.lines();
        let mut root = None;
        enum Code {
            Cell {
                is_root: bool,
                cell: bool,
                fixed_cell: FixedCell,
                solution: bool,
            },
            Constraint(RailCoord),
            NoRailConstraint,
        }
        for line in lines {
            if line.is_empty() {
                continue;
            }
            line_count += 1;
            let mut cell_row = Vec::new();
            let mut fixed_cell_row = Vec::new();
            let mut user_fixed_cell_row = Vec::new();
            let mut solution_cell_row = Vec::new();
            let mut letter_count = 0;
            for letter in line.chars() {
                letter_count += 1;
                #[rustfmt::skip]
                let code = match letter {
                    '%' => Code::Cell{is_root: true, cell: true, fixed_cell: FixedCell::System, solution: true},
                    '@' => Code::Cell{is_root: false, cell: true, fixed_cell: FixedCell::System, solution: true},
                    '*' => Code::Cell{is_root: false, cell: false, fixed_cell: FixedCell::None, solution: true},
                    'O' => Code::Cell{is_root: false, cell: true, fixed_cell: FixedCell::None, solution: true},
                    'x' => Code::Cell{is_root: false, cell: false, fixed_cell: FixedCell::None, solution: false},
                    '?' => Code::Cell{is_root: false, cell: true, fixed_cell: FixedCell::None, solution: false},
                    '.' => Code::Cell{is_root: false, cell: false, fixed_cell: FixedCell::System, solution: false},
                    '!' => Code::Cell{is_root: false, cell: false, fixed_cell: FixedCell::User, solution: false},
                    ' ' | '-' => Code::NoRailConstraint,
                    'v' => Code::Constraint(RailCoord::Vertical {row: (line_count-1)/2, column: (letter_count+1)/2, sense: Vertical::Bottom}),
                    '=' => Code::Constraint(RailCoord::Vertical {row: (line_count-1)/2, column: (letter_count+1)/2, sense: Vertical::Center}),
                    '^' => Code::Constraint(RailCoord::Vertical {row: (line_count-1)/2, column: (letter_count+1)/2, sense: Vertical::Top}),
                    '>' => Code::Constraint(RailCoord::Horizontal {row: (line_count+1)/2, column: (letter_count-1)/2, sense: Horizontal::Right}),
                    '"' => Code::Constraint(RailCoord::Horizontal {row: (line_count+1)/2, column: (letter_count-1)/2, sense: Horizontal::Center}),
                    '<' => Code::Constraint(RailCoord::Horizontal {row: (line_count+1)/2, column: (letter_count-1)/2, sense: Horizontal::Left}),
                    _ => {
                        return Err(format!(
                            "Wrong format for grid at (1-based) line {}, letter {}",
                            line_count, letter_count
                        )
                            .into())
                    }
                };
                match code {
                    Code::Cell {
                        is_root,
                        cell,
                        fixed_cell,
                        solution,
                    } => {
                        if is_root {
                            root = Some(ivec2((letter_count - 1) / 2, (line_count - 1) / 2));
                        }
                        if solution {
                            cell_count += 1;
                        }
                        cell_row.push(cell);
                        solution_cell_row.push(solution);
                        match fixed_cell {
                            FixedCell::None => {
                                user_fixed_cell_row.push(false);
                                fixed_cell_row.push(false);
                            }
                            FixedCell::System => {
                                user_fixed_cell_row.push(false);
                                fixed_cell_row.push(true);
                            }
                            FixedCell::User => {
                                user_fixed_cell_row.push(true);
                                fixed_cell_row.push(false);
                            }
                        }
                    }
                    Code::Constraint(rail_coord) => rails.push(rail_coord),
                    Code::NoRailConstraint => {}
                }
            }
            if cell_row.len() > max_columns {
                max_columns = cell_row.len();
            }
            if line_count % 2 == 1 {
                cells.push(cell_row);
                fixed_cells.push(fixed_cell_row);
                user_fixed_cells.push(user_fixed_cell_row);
                solution_cells.push(solution_cell_row);
            }
        }
        let root = if let Some(root) = root {
            root
        } else {
            first_active_cell(&mut cells)?
        };
        for row in &mut cells {
            row.resize(max_columns, false);
        }
        for row in &mut solution_cells {
            row.resize(max_columns, false);
        }
        for row in &mut fixed_cells {
            row.resize(max_columns, false);
        }
        for row in &mut user_fixed_cells {
            row.resize(max_columns, false);
        }
        let num_rows = cells.len();
        let mut initial_grid = Grid::new_from_cells(
            num_rows as i32,
            max_columns as i32,
            root,
            cells,
            fixed_cells.clone(),
            user_fixed_cells,
        );
        initial_grid.recalculate_rails();
        let mut solution = Grid::new_from_cells(
            solution_cells.len() as i32,
            max_columns as i32,
            root,
            solution_cells,
            fixed_cells,
            vec![vec![false; max_columns]; num_rows],
        );
        solution.recalculate_rails();
        let constraints = Constraints { rails, cell_count };
        Ok(Level {
            initial_grid,
            constraints,
            solution,
            subtitle: subtitle.to_string(),
        })
    }
}
fn first_active_cell(cells: &mut Vec<Vec<bool>>) -> AnyResult<IVec2> {
    for i_row in 0..cells.len() {
        for i_column in 0..cells[i_row].len() {
            if cells[i_row][i_column] {
                return Ok(Coord::new_i(i_row as i32, i_column as i32).into::<IVec2>());
            }
        }
    }
    Err("all levels need at least 1 active block".into())
}
impl Display for Level {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let columns = self.initial_grid.columns();
        let rows = self.initial_grid.rows();
        let mut lines = generate_nested_vec(rows as usize * 2 - 1, columns as usize * 2 - 1, '-');
        for row in 0..rows {
            for column in 0..columns {
                let letter = if self.initial_grid.root == ivec2(column, row) {
                    '%'
                } else {
                    let cell = get_cell(&self.initial_grid, row, column);
                    let solution_cell = get_cell(&self.solution, row, column);
                    let fixed_cell = if *get(&self.solution.fixed_cells, row, column) {
                        FixedCell::System
                    } else if *get(&self.solution.user_fixed_cells, row, column) {
                        FixedCell::User
                    } else {
                        FixedCell::None
                    };
                    match (cell, fixed_cell, solution_cell) {
                        (true, FixedCell::System, true) => '@',
                        (true, FixedCell::User, true) => 'G',
                        (true, FixedCell::None, true) => 'O',
                        (true, FixedCell::None, false) => '?',
                        (false, FixedCell::System, false) => '.',
                        (false, FixedCell::User, false) => '!',
                        (false, FixedCell::None, false) => 'x',
                        (false, FixedCell::None, true) => '*',
                        _ => panic!(
                            "logic error, should not reach here ({}, {:?}, {})",
                            cell, fixed_cell, solution_cell
                        ),
                    }
                };
                lines[row as usize * 2][column as usize * 2] = letter;
            }
        }
        for constraint in &self.constraints.rails {
            match *constraint {
                RailCoord::Horizontal {
                    row,
                    column,
                    sense: direction,
                } => {
                    lines[row as usize * 2 - 1][column as usize * 2] = match direction {
                        Horizontal::Left => '<',
                        Horizontal::Center => '"',
                        Horizontal::Right => '>',
                    };
                }
                RailCoord::Vertical {
                    row,
                    column,
                    sense: direction,
                } => {
                    lines[row as usize * 2][column as usize * 2 - 1] = match direction {
                        Vertical::Top => '^',
                        Vertical::Center => '=',
                        Vertical::Bottom => 'v',
                    };
                }
            }
        }
        write!(
            f,
            "{}",
            lines
                .into_iter()
                .map(|mut chars| {
                    chars.push('\n');
                    chars.into_iter().collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("")
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::constraints::{Goal, Satisfaction, compute_satisfaction};

    const RAW_LEVEL: &str = r#".-.-.-.-.-.
-----------
.-x-x-x-x-.
-----------
.-x-.-x-x-.
--"->->----
.=?^%=*vx-.
--"-<-<----
.-x-x-x-x-.
-----------
.-.-.-.-.-.
"#;

    #[test]
    fn basic_level() {
        let level = Level::from_str(RAW_LEVEL).unwrap();
        assert_eq!(
            level.initial_grid.to_string(),
            r#"......
.    .
. .  .
.O%  .
.    .
......
"#
        );
        assert_eq!(
            level.solution.to_string(),
            r#"......
.    .
. .  .
. %O .
.    .
......
"#
        );
        assert_eq!(
            compute_satisfaction(&level.solution, &level.constraints).success(),
            true
        );
        assert_eq!(
            compute_satisfaction(&level.initial_grid, &level.constraints),
            Satisfaction {
                stations: Goal::new(2, 6),
                bridges: Goal::new(0, 4),
                cell_count: Goal::new(2, 2),
                reachable: Goal::new(6, 6),
            }
        );
    }

    #[test]
    fn roundtrip() {
        let level = Level::from_str(RAW_LEVEL).unwrap();
        let serialized = level.to_string();
        assert_eq!(serialized, RAW_LEVEL);
    }

    #[test]
    fn first_line_empty() {
        let level = Level::from_str(
            r#".-.-.-.
-------
.-x-.-.
--"->--
.=?^%-.
--"-<--
.-.-.-.
"#,
        )
        .unwrap();
        let serialized_a = level.to_string();
        let level = Level::from_str(
            r#"
.-.-.-.
-------
.-x-.-.
--"->--
.=?^%-.
--"-<--
.-.-.-.
"#,
        )
        .unwrap();
        let serialized_b = level.to_string();
        assert_eq!(serialized_a, serialized_b);
    }
}
