use crate::logic::constraints::{Constraint, Satisfaction, matches_constraint_and_reachable};
use crate::logic::grid::{FixedRail, get_cell};
use crate::logic::intersection::{Crossing, Intersection};
use crate::logic::pixel_grid::{Coord, option_equals_cell};
use crate::scenes::play::panel::SatisfactionType;
use crate::theme::Theme;
use crate::*;
use juquad::draw::{draw_rect, draw_rect_lines, to_rect};
use juquad::lazy::add_contour;
use juquad::widgets::anchor::{Direction, Horizontal, Spot};
use juquad::{PositionInPixels2d, SizeInPixels2d};
use macroquad::miniquad::gl::{GLint, glGetIntegerv};
use macroquad::prelude::*;
use std::f64::consts::PI;

const RAIL_VARIATION: f32 = 2.0;
const CONSTRAINT_FAIL_VARIATION: f32 = 2.0;
const CONSTRAINT_SUCCESS_VARIATION: f32 = 1.0;

#[derive(PartialEq)]
pub struct RenderRail {
    pub reachable: bool,
    pub start: IVec2,
    pub end: IVec2,
    pub coord: IVec2,
}

pub struct Animations {
    start: f64,
    now: f64,

    rails: bool,
    stations: bool,
    bridges: bool,
    failed_rails: bool,
    failed_stations: bool,
    failed_bridges: bool,
}
impl Animations {
    pub fn new_disabled() -> Self {
        Self {
            start: 0.0,
            now: 0.0,
            rails: false,
            stations: false,
            bridges: false,
            failed_rails: false,
            failed_stations: false,
            failed_bridges: false,
        }
    }
    pub fn update(&mut self, now: f64) {
        self.now = now;
    }

    fn any_enabled(&mut self) -> bool {
        self.rails
            || self.stations
            || self.bridges
            || self.failed_rails
            || self.failed_stations
            || self.failed_bridges
    }

    pub fn update_render(
        &mut self,
        now: f64,
        satisfaction_opt: &Option<Satisfaction>,
        hovered_satisfaction: &Vec<SatisfactionType>,
        refresh_render: &mut bool,
    ) {
        self.update(now);
        if let Some(satisfaction) = satisfaction_opt
            && satisfaction.success()
        {
            if !self.any_enabled() {
                self.start = self.now;
            }
            self.rails = true;
            self.stations = true;
            self.bridges = true;
            *refresh_render = true;
            // render_grid_and_constraints(&theme, &state, &animation);
        } else {
            if hovered_satisfaction.len() > 0 {
                *refresh_render = true; // need to animate the unsatisfied constraints
                if !self.any_enabled() {
                    self.start = self.now;
                }
                for hovered in hovered_satisfaction {
                    match hovered {
                        SatisfactionType::Stations => {
                            self.failed_stations = true;
                        }
                        SatisfactionType::Bridges => {
                            self.failed_bridges = true;
                        }
                        SatisfactionType::Reachable => {
                            self.failed_rails = true;
                        }
                        SatisfactionType::CellCount => {}
                    }
                }
            } else {
                if self.any_enabled() {
                    *refresh_render = true; // render one last time at non-variation levels
                }
                self.rails = false;
                self.stations = false;
                self.bridges = false;
                self.failed_rails = false;
                self.failed_stations = false;
                self.failed_bridges = false;
            }
        }
    }

    pub fn get_rails(&self) -> Animation {
        self.get_from(self.rails)
    }
    pub fn get_stations(&self) -> Animation {
        self.get_from(self.stations)
    }
    pub fn get_bridges(&self) -> Animation {
        self.get_from(self.bridges)
    }
    pub fn get_failed_rails(&self) -> Animation {
        self.get_from(self.failed_rails)
    }
    pub fn get_failed_stations(&self) -> Animation {
        self.get_from(self.failed_stations)
    }
    pub fn get_failed_bridges(&self) -> Animation {
        self.get_from(self.failed_bridges)
    }

    fn get_from(&self, enabled: bool) -> Animation {
        Animation {
            enabled,
            start: self.start,
            now: self.now,
        }
    }
}
pub struct Animation {
    enabled: bool,
    start: f64,
    now: f64,
}
impl Animation {
    pub fn new_disabled() -> Self {
        Self {
            enabled: false,
            now: 0.0,
            start: 0.0,
        }
    }
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
    pub fn get_variation(&self) -> f32 {
        if self.enabled {
            let period = 0.75;
            let coef_0_to_1 = ((self.now - self.start) % period) / period;
            let coef_0_to_2pi = coef_0_to_1 * 2.0 * PI;
            let variation = (coef_0_to_2pi.sin() * 0.05) as f32;
            variation
        } else {
            0.0
        }
    }
}

pub fn is_horizontal_center(horizontal: Horizontal) -> bool {
    horizontal.opposite() == horizontal
}

pub fn render_cells(grid: &Grid, hovered_cell: &Option<Coord>, solved: bool, theme: &Theme) {
    render_cells_pos(
        grid,
        hovered_cell,
        solved,
        theme,
        PositionInPixels2d::new(0.0, 0.0),
    )
}
pub fn render_cells_pos(
    grid: &Grid,
    hovered_cell: &Option<Coord>,
    solved: bool,
    theme: &Theme,
    top_left: PositionInPixels2d,
) {
    render_cells_pos_texture(grid, hovered_cell, solved, theme, None, top_left)
}
pub fn render_cells_pos_texture(
    grid: &Grid,
    hovered_cell: &Option<Coord>,
    solved: bool,
    theme: &Theme,
    texture: Option<&RenderTarget>,
    top_left: PositionInPixels2d,
) {
    // if let Some(texture) = texture {
    //     let params = DrawTextureParams {
    //         dest_size: None,
    //         source:None,
    //         rotation: 0.0, // TODO rotate bands?
    //         pivot: None,
    //         ..DrawTextureParams::default()
    //     };
    //     draw_texture_ex(&texture.texture, 0.0, 0.0, MAGENTA, params);
    //     return;
    // }
    //
    for i_row in 0..grid.rows() {
        for i_column in 0..grid.columns() {
            let color = if option_equals_cell(hovered_cell, Coord::new_i(i_row, i_column))
                && !get(&grid.fixed_cells, i_row, i_column)
                && !get(&grid.user_fixed_cells, i_row, i_column)
            {
                HOVERED_CELL
            } else {
                let current_cell = *get_cell(grid, i_row, i_column);
                if current_cell {
                    if solved { SOLVED_CELL } else { ENABLED_CELL }
                } else {
                    DISABLED_CELL
                }
            };

            if let Some(texture) = texture {
                // println!("texture size: {}", texture.texture.size());
                // println!("screen size: {}", vec2(screen_width(), screen_height()));
                let grid_start = Vec2::splat(-theme.grid_pad() - theme.cell_pad() * 0.5);
                let source_pos = top_left_rail_intersection_pos(i_row, i_column, theme, grid_start);
                let source = Some(to_rect(source_pos, theme.cell_size()));
                let params = DrawTextureParams {
                    dest_size: None,
                    source,
                    rotation: 0.0, // TODO rotate bands?
                    pivot: None,
                    ..DrawTextureParams::default()
                };
                let cell_pos = cell_top_left_pos(i_row, i_column, theme, top_left);
                draw_texture_ex(&texture.texture, cell_pos.x, cell_pos.y, color, params)
            } else {
                let cell_pos = cell_top_left_pos(i_row, i_column, theme, top_left);
                draw_rectangle(
                    cell_pos.x,
                    cell_pos.y,
                    theme.cell_width(),
                    theme.cell_height(),
                    color,
                );
            }
        }
    }
}
pub fn render_grid(grid: &Grid, theme: &Theme, animations: &Animations) {
    render_grid_pos(grid, theme, animations, PositionInPixels2d::new(0.0, 0.0))
}
pub fn render_grid_pos(
    grid: &Grid,
    theme: &Theme,
    animations: &Animations,
    top_left: PositionInPixels2d,
) {
    // base rail grid
    draw_rail_grid(grid.dimensions(), theme, top_left);

    // fix markers
    for i_row in 0..grid.rows() {
        for i_column in 0..grid.columns() {
            if *get(&grid.fixed_cells, i_row, i_column) {
                draw_user_cell_constraint(theme, top_left, i_row, i_column, true);
            }
            if *get(&grid.user_fixed_cells, i_row, i_column) {
                draw_user_cell_constraint(theme, top_left, i_row, i_column, false);
            }
        }
    }
    // horizontal rails
    for i_row in 1..grid.rails.horiz_rows() - 1 {
        for i_column in 1..grid.rails.horiz_columns() - 1 {
            let direction = grid.rails.get_horiz(i_row, i_column);
            let is_center = direction == direction.opposite();
            if !is_center {
                let (start, end) = match direction {
                    Horizontal::Left => (ivec2(1, 0), ivec2(0, 0)),
                    Horizontal::Center | Horizontal::Right => (ivec2(0, 0), ivec2(1, 0)),
                };
                let reachable = grid.reachable_rails.get_horiz(i_row, i_column);
                let rail = RenderRail {
                    reachable,
                    start,
                    end,
                    coord: ivec2(i_column, i_row),
                };
                let animation = if rail.reachable {
                    animations.get_rails()
                } else {
                    animations.get_failed_rails()
                };
                render_rail_pos(rail, theme, &animation, top_left);
            }
        }
    }

    // vertical rails
    for i_row in 1..grid.rails.vert_rows() - 1 {
        for i_column in 1..grid.rails.vert_columns() - 1 {
            let direction = grid.rails.get_vert(i_row, i_column);
            let is_center = direction == direction.opposite();
            if !is_center {
                let (start, end) = match direction {
                    Vertical::Top => (ivec2(0, 1), ivec2(0, 0)),
                    Vertical::Center | Vertical::Bottom => (ivec2(0, 0), ivec2(0, 1)),
                };
                let reachable = grid.reachable_rails.get_vert(i_row, i_column);
                let rail = RenderRail {
                    reachable,
                    start,
                    end,
                    coord: ivec2(i_column, i_row),
                };
                let animation = if rail.reachable {
                    animations.get_rails()
                } else {
                    animations.get_failed_rails()
                };
                render_rail_pos(rail, theme, &animation, top_left);
            }
        }
    }
    for i_row in 1..grid.intersections.rows() - 1 {
        for i_column in 1..grid.intersections.columns() - 1 {
            draw_intersection(grid, theme, animations, top_left, i_row, i_column);
        }
    }
}

pub fn draw_rail_grid(grid_size: Coord, theme: &Theme, top_left: PositionInPixels2d) {
    let rows = grid_size.row();
    let columns = grid_size.column();

    for i_row in 0..=rows {
        let left = top_left_rail_intersection_pos(i_row, 0, theme, top_left);
        let right = top_left_rail_intersection_pos(i_row, columns, theme, top_left);
        draw_line_thickness(left, right, theme.rail_width(), STATIC_RAIL);
    }
    for i_column in 0..=columns {
        let left = top_left_rail_intersection_pos(0, i_column, theme, top_left);
        let right = top_left_rail_intersection_pos(rows, i_column, theme, top_left);
        draw_line_thickness(left, right, theme.rail_width(), STATIC_RAIL);
    }
    let center = top_left_rail_intersection_pos(0, 0, theme, top_left);
    draw_diamond(center, theme.rail_width());
    let center = top_left_rail_intersection_pos(0, columns, theme, top_left);
    draw_diamond(center, theme.rail_width());
    let center = top_left_rail_intersection_pos(rows, 0, theme, top_left);
    draw_diamond(center, theme.rail_width());
    let center = top_left_rail_intersection_pos(rows, columns, theme, top_left);
    draw_diamond(center, theme.rail_width());
}

fn draw_diamond(center: Vec2, diameter: f32) {
    let rect = add_contour(
        to_rect(center, Vec2::default()),
        Vec2::splat(diameter * 0.5),
    );
    let top = vec2(center.x, rect.top());
    let bottom = vec2(center.x, rect.bottom());
    draw_triangle(top, bottom, vec2(rect.right(), center.y), STATIC_RAIL);
    draw_triangle(top, bottom, vec2(rect.left(), center.y), STATIC_RAIL);
}

fn draw_intersection(
    grid: &Grid,
    theme: &Theme,
    animations: &Animations,
    top_left: PositionInPixels2d,
    i_row: i32,
    i_column: i32,
) {
    let Intersection {
        // right,
        // left,
        // below,
        // above,
        crossing,
    } = grid.intersections.get(i_row, i_column);
    let reachable = grid.reachable_rails.get_horiz(i_row, i_column)
        || grid.reachable_rails.get_vert(i_row, i_column)
        || grid.reachable_rails.get_vert(i_row - 1, i_column)
        || grid.reachable_rails.get_horiz(i_row, i_column - 1);
    let mut color = if reachable { RAIL } else { UNREACHABLE_RAIL };
    let bottom_right = cell_top_left(i_row, i_column, theme) + top_left;
    let top_left = bottom_right - theme.cell_pad();
    let center = (bottom_right + top_left) * 0.5;
    let center_rect = to_rect(center, Vec2::default());
    let intersection_rect = add_contour(center_rect, Vec2::splat(theme.rail_width() * 0.5));
    let gap_rect = add_contour(
        center_rect,
        Vec2::splat((theme.rail_width() + theme.rail_gap()) * 0.5),
    );

    let gap_top_left = vec2(gap_rect.left(), gap_rect.top());
    let gap_top_right = vec2(gap_rect.right(), gap_rect.top());
    let gap_bottom_left = vec2(gap_rect.left(), gap_rect.bottom());
    let gap_bottom_right = vec2(gap_rect.right(), gap_rect.bottom());

    // let intersection_rect =
    //     Rect::new(top_left.x, top_left.y, theme.cell_pad(), theme.cell_pad());
    let mut color_border = RAIL_BORDER;
    let animation = if reachable {
        animations.get_rails()
    } else {
        animations.get_failed_rails()
    };
    if animation.is_enabled() {
        let variation = animation.get_variation() * RAIL_VARIATION;
        color = tweak_color(color, variation);
        color_border = tweak_color(color_border, variation);
    }
    let rail_gap = theme.rail_gap();
    let cover = |from, to| {
        draw_line_thickness(from, to, theme.rail_gap(), color_border);
    };
    match crossing {
        Crossing::None => {}
        Crossing::Single => {
            if !grid.reachable_rails.get_horiz(i_row, i_column) {
                cover(gap_top_right, gap_bottom_right);
            }
            if !grid.reachable_rails.get_horiz(i_row, i_column - 1) {
                cover(gap_top_left, gap_bottom_left);
            }
            if !grid.reachable_rails.get_vert(i_row, i_column) {
                cover(gap_bottom_right, gap_bottom_left);
            }
            if !grid.reachable_rails.get_vert(i_row - 1, i_column) {
                cover(gap_top_right, gap_top_left);
            }
            draw_rect(intersection_rect, color)
        }
        Crossing::TopLeftToBottomRight | Crossing::TopRightToBottomLeft => {
            cover(gap_top_right, gap_bottom_right);
            cover(gap_top_left, gap_bottom_left);
            cover(gap_bottom_right, gap_bottom_left);
            cover(gap_top_right, gap_top_left);
            draw_rect(intersection_rect, color);
        }
        Crossing::VerticalOnTop => {
            draw_rect(intersection_rect, color);
            draw_line_thickness(gap_top_right, gap_bottom_right, rail_gap, color_border);
            draw_line_thickness(gap_top_left, gap_bottom_left, rail_gap, color_border);
        }
        Crossing::HorizontalOnTop => {
            draw_rect(intersection_rect, color);
            draw_line_thickness(gap_top_right, gap_top_left, rail_gap, color_border);
            draw_line_thickness(gap_bottom_right, gap_bottom_left, rail_gap, color_border);
        }
    }
}

pub fn draw_user_cell_constraint(
    theme: &Theme,
    top_left: PositionInPixels2d,
    i_row: i32,
    i_column: i32,
    system_fixed: bool,
) {
    let color = if system_fixed {
        STATIC_RAIL
    } else {
        USER_FIX_MARKER
    };
    let mut intersection = top_left_rail_intersection(i_row, i_column, theme);
    intersection += vec2(theme.cell_width(), theme.cell_height()) * 0.5;
    let rect = Rect::new(
        top_left.x + intersection.x,
        top_left.y + intersection.y,
        theme.cell_pad(),
        theme.cell_pad(),
    );
    draw_rect(rect, color);
    let thickness = 2.0;
    let border_rect = add_contour(rect, Vec2::splat(thickness * 0.5));
    let color_bg = if system_fixed {
        STATIC_RAIL_BORDER
    } else {
        USER_FIX_MARKER_BORDER
    };
    draw_rect_lines(border_rect, thickness, color_bg);
}

pub fn render_rail(render_rail: RenderRail, theme: &Theme, animation: &Animation) {
    render_rail_pos(
        render_rail,
        theme,
        animation,
        PositionInPixels2d::new(0.0, 0.0),
    )
}
pub fn render_rail_pos(
    render_rail: RenderRail,
    theme: &Theme,
    animation: &Animation,
    top_left: PositionInPixels2d,
) {
    let RenderRail {
        reachable,
        start,
        end,
        coord,
    } = render_rail;
    let start = coord + start;
    let end = coord + end;
    let start = top_left_rail_intersection(start.y, start.x, theme) + top_left;
    let end = top_left_rail_intersection(end.y, end.x, theme) + top_left;
    draw_rail(start, end, theme, reachable, animation);
}

pub fn draw_rail(start: Vec2, end: Vec2, theme: &Theme, reachable: bool, animation: &Animation) {
    draw_rail_color(
        start,
        end,
        theme,
        if reachable { RAIL } else { UNREACHABLE_RAIL },
        animation,
    )
}

pub fn draw_rail_color(
    start: Vec2,
    end: Vec2,
    theme: &Theme,
    mut color: Color,
    animation: &Animation,
) {
    // let mut color_border = RAIL_BORDER;
    if animation.is_enabled() {
        let variation = animation.get_variation() * RAIL_VARIATION;
        color = tweak_color(color, variation);
        // color_border = tweak_color(color_border, variation);
    }
    draw_line(start.x, start.y, end.x, end.y, theme.rail_width(), color);
    // let direction = (end - start).normalize();
    // let border_start = start + direction * theme.cell_pad() * 0.5;
    // let leftwards = vec2(direction.y, -direction.x);
    // let left_border_start = border_start + leftwards * (theme.cell_pad() * 0.5 + 0.5);
    // let right_border_start = border_start - leftwards * (theme.cell_pad() * 0.5 + 0.5);
    // let border_end = end - direction * theme.cell_pad() * 0.5;
    // let left_border_end = border_end + leftwards * (theme.cell_pad() * 0.5 + 0.5);
    // let right_border_end = border_end - leftwards * (theme.cell_pad() * 0.5 + 0.5);
    // draw_line_thickness(left_border_start, left_border_end, theme.rail_gap() * 0.5, color_border);
    // draw_line_thickness(right_border_start, right_border_end, theme.rail_gap() * 0.5, color_border);

    // if reachable {
    //     calculate_and_draw_triangle(
    //         theme,
    //         color,
    //         color_border,
    //         start,
    //         end - start,
    //         direction,
    //         leftwards,
    //     );
    // }
}

pub fn render_constraints(
    constraints: &Constraints,
    grid: &Grid,
    theme: &Theme,
    animations: &Animations,
) {
    render_constraints_params(
        constraints,
        grid,
        theme,
        animations,
        PositionInPixels2d::new(0.0, 0.0),
    )
}
pub fn render_constraints_params(
    constraints: &Constraints,
    grid: &Grid,
    theme: &Theme,
    animations: &Animations,
    top_left: PositionInPixels2d,
) {
    for constraint in &constraints.rails {
        let (success, reversed_rail, reachable) =
            matches_constraint_and_reachable(grid, constraint);
        let constraint_render = constraint.type_();
        let (mut color, mut color_border) =
            get_success_color(constraint_render, success, reachable);
        let animation = match (&constraint_render, success) {
            (Constraint::Blockade, true) => animations.get_bridges(),
            (Constraint::Blockade, false) => animations.get_failed_bridges(),
            (Constraint::Station(_), true) => animations.get_stations(),
            (Constraint::Station(_), false) => animations.get_failed_stations(),
        };

        // tooltips.contains(&SatisfactionType::Bridges)
        //     && constraint_render == Constraint::Blockade
        // {
        //     !success
        // } else if tooltips.contains(&SatisfactionType::Stations)
        //     && let Constraint::Station(_) = constraint_render
        // {
        //     !success
        // } else {
        //     tooltips.len() == 0 && animation.is_enabled()
        // };
        if animation.is_enabled() {
            let variation_coef = if success {
                CONSTRAINT_SUCCESS_VARIATION
            } else {
                CONSTRAINT_FAIL_VARIATION
            };
            let variation = animation.get_variation() * variation_coef;
            color = tweak_color(color, variation);
            color_border = tweak_color(color_border, variation);
        }

        let (row, column) = constraint.row_column();
        let direction = constraint.vec2();

        let corner = top_left_rail_intersection(row, column, theme) + top_left;
        let reverse = direction.x + direction.y < 0.0;
        let length = direction * (theme.cell_width() + theme.cell_pad());
        let start = corner - reverse as i32 as f32 * length;
        let is_root = if let RailCoord::Horizontal { .. } = constraint
            && grid.root == Coord::new_i(row, column).into()
        {
            true
        } else {
            false
        };

        match constraint_render {
            Constraint::Station(_) => {
                draw_station(
                    theme,
                    success,
                    color,
                    color_border,
                    start,
                    length,
                    reachable,
                    is_root,
                );
            }
            Constraint::Blockade => {
                let enabled = *get(&grid.cells, row, column);

                draw_blockade(
                    theme,
                    success,
                    color,
                    color_border,
                    start,
                    length,
                    reversed_rail.is_reverse(),
                    enabled,
                    reachable,
                );
            }
        }
    }
    for row in 1..grid.fixed_rails.horiz_rows() {
        for column in 1..grid.fixed_rails.horiz_columns() {
            let user_constraint = grid.fixed_rails.get_horiz(row, column);
            draw_user_rail_constraints(
                grid,
                theme,
                row,
                column,
                user_constraint,
                Direction::Horizontal,
            );
        }
    }
    for row in 1..grid.fixed_rails.vert_rows() {
        for column in 1..grid.fixed_rails.vert_columns() {
            let user_constraint = grid.fixed_rails.get_vert(row, column);
            draw_user_rail_constraints(
                grid,
                theme,
                row,
                column,
                user_constraint,
                Direction::Vertical,
            );
        }
    }
}

fn tweak_color(color: Color, variation: f32) -> Color {
    Color::new(
        (color.r + variation).clamp(0.0, 1.0),
        (color.g + variation).clamp(0.0, 1.0),
        (color.b + variation).clamp(0.0, 1.0),
        color.a,
    )
}

pub fn get_success_color(
    constraint_render: Constraint,
    success: bool,
    reachable: bool,
) -> (Color, Color) {
    match constraint_render {
        Constraint::Station(_) => {
            if success {
                (SUCCESS, SUCCESS_DARK)
            } else {
                (FAILING, FAILING_DARK)
            }
        }
        Constraint::Blockade => {
            if success {
                (STATIC_RAIL, RAIL_BORDER)
            } else if reachable {
                (SUCCESS, SUCCESS_DARK)
            } else {
                (FAILING, FAILING_DARK)
            }
        }
    }
}

pub fn draw_user_rail_constraints(
    grid: &Grid,
    theme: &Theme,
    row: i32,
    column: i32,
    user_constraint: FixedRail,
    direction: Direction,
) {
    let direction_v = match direction {
        Direction::Horizontal => vec2(1.0, 0.0),
        Direction::Vertical => vec2(0.0, 1.0),
    };
    if user_constraint.blockade {
        let constraint = RailCoord::from_direction(row, column, Spot::Center, direction);
        render_user_rail_blockade(row, column, direction_v, constraint, grid, theme);
    }
    let length = direction_v * (theme.cell_width() + theme.cell_pad());
    draw_user_station(theme, row, column, user_constraint, length);
}

fn draw_user_station(
    theme: &Theme,
    row: i32,
    column: i32,
    user_constraint: FixedRail,
    length: Vec2,
) {
    let start = top_left_rail_intersection(row, column, theme);
    if user_constraint.station_forward {
        draw_station(
            theme,
            false,
            USER_FIX_MARKER,
            USER_FIX_MARKER_BORDER,
            start,
            length,
            false,
            false,
        );
    }
    if user_constraint.station_backwards {
        draw_station(
            theme,
            false,
            USER_FIX_MARKER,
            USER_FIX_MARKER_BORDER,
            start + length,
            -length,
            false,
            false,
        );
    }
}

pub fn draw_station(
    theme: &Theme,
    success: bool,
    color: Color,
    color_border: Color,
    start: Vec2,
    length: Vec2,
    reachable: bool,
    is_root: bool,
) {
    // let arrow_smaller_than_cell_pad = 0.8;
    let half_width: f32 = theme.cell_pad() * 0.5 - 1.0;
    let forward_1 = half_width * 0.6; // 1 = 45 degrees, 0.5 = 67.5
    let forward_2 = half_width * 0.4; // horizontal thick of arrows
    let forward_3 = half_width * 0.6; // horizontal thick of gaps
    let end = start + length;
    let mid = (start + end) * 0.5;
    let mut diff = (end - start).normalize();
    let to_left = vec2(diff.y, -diff.x);
    let left = mid + to_left * half_width;
    let right = mid - to_left * half_width;
    let outer_left = left + diff * forward_2;
    let outer_right = right + diff * forward_2;
    let tip = mid + diff * forward_1;
    let outer_tip = mid + diff * (forward_1 + forward_2);
    let how_many = if is_root { 2.0 } else { 1.0 };
    let total_forward = (forward_1 + forward_2 + (how_many - 1.0) * (forward_3 + forward_2)) * diff; // f1 + f2 o f1 + f2 + f3 +f2
    let total_backward = how_many * (forward_2 + forward_3) * diff;
    let corner_left_back = left - total_backward;
    let corner_left_front = left + total_forward;
    let corner_right_back = right - total_backward;
    let corner_right_front = right + total_forward;
    let no_size = Vec2::default();
    let rect = to_rect(corner_left_back, no_size)
        .combine_with(to_rect(corner_left_front, no_size))
        .combine_with(to_rect(corner_right_back, no_size))
        .combine_with(to_rect(corner_right_front, no_size));
    let rect = add_contour(rect, vec2(1.0, 1.0));
    draw_rect(rect, BACKGROUND);
    // let daltonic_distinction = if success { color } else { color_border };

    let points_for_triangles = [outer_left, left, outer_tip, tip, outer_right, right];
    let points_for_lines = [tip, left, outer_left, outer_tip, outer_right, right, tip];

    let offset_point = |point: Vec2| -> Vec2 { point + diff * (forward_3 + forward_2) };
    let de_offset_point = |point: Vec2| -> Vec2 { point - diff * (forward_3 + forward_2) };

    draw_lines(&points_for_lines, color_border);
    draw_triangles(&points_for_triangles, color);

    let offset_points_lines = points_for_lines.clone().map(de_offset_point);
    draw_lines_thickness(&offset_points_lines, 1.0, color_border);
    let offset_points_triangles = points_for_triangles.clone().map(de_offset_point);
    draw_triangles(&offset_points_triangles, color);

    if is_root {
        let offset_points_lines = offset_points_lines.clone().map(de_offset_point);
        draw_lines_thickness(&offset_points_lines, 1.0, color_border);
        let offset_points_triangles = offset_points_triangles.clone().map(de_offset_point);
        draw_triangles(&offset_points_triangles, color);
        let offset_points_lines = points_for_lines.clone().map(offset_point);
        draw_lines_thickness(&offset_points_lines, 1.0, color_border);
        let offset_points_triangles = points_for_triangles.clone().map(offset_point);
        draw_triangles(&offset_points_triangles, color);
    }

    if !success && reachable {
        diff *= -1.0;
        // calculate_and_draw_triangle(theme, color, color_border, start, length, diff, to_left);
    }
}

pub fn draw_blockade(
    theme: &Theme,
    success: bool,
    color: Color,
    _color_border: Color,
    start: Vec2,
    length: Vec2,
    reverse: bool,
    _enabled: bool,
    reachable: bool,
) {
    let mid = start + length * 0.5;
    let length_scalar = length.length();
    let mut direction = length.normalize();
    let to_left = vec2(direction.y, -direction.x);
    let half_width: f32 = theme.cell_pad() * 0.5 - 1.0;
    let trail = half_width * 0.75;
    let forward_peak = direction * (length_scalar * 0.5 - theme.cell_pad() * 0.5);
    let forward_long = forward_peak - direction * trail;
    let forward = forward_long - direction * (length_scalar * 0.1);
    let almost_forward = forward - forward.normalize() * theme.rail_gap();
    let leftward = to_left * half_width;
    // let leftward_gap = to_left * (theme.cell_pad() * 0.5);
    let leftward_gap = to_left * half_width;

    // let mid = start + length * 0.5;
    // let mut direction = length.normalize();
    // let to_left = vec2(direction.y, -direction.x);
    // let small_triangle_half_width: f32 = theme.cell_pad() * 0.5;
    // let forward = direction * small_triangle_half_width * 1.5;
    // let forward_long = forward + direction * small_triangle_half_width * 0.5;
    // let forward_peak = forward_long + direction * small_triangle_half_width * 0.5;
    // let leftward = to_left * small_triangle_half_width * 0.5;
    // let leftward_gap = to_left * (small_triangle_half_width * 0.5 - 1.0);
    // let leftward_gap = to_left * theme.cell_pad() * 0.5;
    let al = mid + forward_long + leftward;
    let a = mid + forward + leftward;
    let bl = mid + forward_long - leftward;
    let b = mid + forward - leftward;
    let cl = mid - forward_long + leftward;
    let c = mid - forward + leftward;
    let dl = mid - forward_long - leftward;
    let d = mid - forward - leftward;
    let peak = mid + forward_peak;
    let under_peak = mid - forward_peak;
    // let (blockade_color, blockade_color_border) = if success {
    //     (color, color_border)
    // } else {
    //     (color_border, color)
    // };
    // if success {
    let center_color = if success { BACKGROUND } else { FAILING };
    draw_triangles(
        &[
            mid + forward + leftward_gap,
            mid + forward - leftward_gap,
            mid - forward + leftward_gap,
            mid - forward - leftward_gap,
        ],
        BACKGROUND,
    );
    draw_triangles(
        &[
            mid + almost_forward + leftward_gap,
            mid + almost_forward - leftward_gap,
            mid - almost_forward + leftward_gap,
            mid - almost_forward - leftward_gap,
        ],
        center_color,
    );
    draw_triangles(&[a, b, al, bl, peak], color);
    // draw_lines(&[al, a, b, bl, al], color_border);
    draw_triangles(&[c, d, cl, dl, under_peak], color);
    // draw_lines(&[cl, c, d, dl, cl], color_border);

    // draw_triangle(a, c, b, blockade_color);
    // draw_triangle(b, c, d, blockade_color);
    // }
    // draw_lines(&[a, b, d, c, a], color_border);
    // draw_lines(&[d, c], blockade_color_border);
    // draw_lines(&[a, b], blockade_color_border);
    // draw_lines(&[d, c], color_border);
    // draw_lines(&[a, b], color_border);

    if !success && reachable {
        if reverse {
            direction *= -1.0;
        }
        // calculate_and_draw_triangle(theme, color, start, end, direction, to_left, color_border);
        // calculate_and_draw_triangle(
        //     theme,
        //     color,
        //     color_border,
        //     start,
        //     length,
        //     direction,
        //     to_left,
        // );
        // calculate_and_draw_triangle(theme, RAIL, start, end, direction, to_left, TRIANGLE_BORDER);

        //     let forward = diff * thickness * 0.5;
        //     let leftward = to_left * theme.cell_pad() * 0.75;
        //     let a = mid + forward + leftward;
        //     let b = mid + forward - leftward;
        //     let c = mid - forward + leftward;
        //     let d = mid - forward - leftward;
        //     draw_triangle(a, c, b, color_border);
        //     draw_triangle(b, c, d, color_border);
    }
}

fn render_user_rail_blockade(
    row: i32,
    column: i32,
    direction: Vec2,
    constraint: RailCoord,
    grid: &Grid,
    theme: &Theme,
) {
    let start = top_left_rail_intersection(row, column, theme);
    let length = direction * (theme.cell_width() + theme.cell_pad());
    let (success, reverse, reachable) = matches_constraint_and_reachable(grid, &constraint);
    draw_blockade(
        theme,
        success,
        USER_FIX_MARKER,
        BACKGROUND,
        start,
        length,
        reverse.is_reverse(),
        *get(&grid.cells, row, column),
        reachable,
    );
}

pub fn top_left_rail_intersection(i_row: i32, i_column: i32, theme: &Theme) -> Vec2 {
    top_left_rail_intersection_pos(i_row, i_column, theme, vec2(0.0, 0.0))
}

pub fn top_left_rail_intersection_pos(
    i_row: i32,
    i_column: i32,
    theme: &Theme,
    top_left: Vec2,
) -> Vec2 {
    cell_top_left(i_row, i_column, theme) - theme.cell_pad() * 0.5 + top_left
}

pub fn cell_top_left_coord(coord: Coord, theme: &Theme) -> Vec2 {
    let pos: Vec2 = coord.into();
    let cell_size = vec2(theme.cell_width(), theme.cell_height());
    theme.grid_pad() + theme.cell_pad() + pos * (cell_size + theme.cell_pad())
}
pub fn cell_top_left(i_row: i32, i_column: i32, theme: &Theme) -> Vec2 {
    cell_top_left_coord(Coord::new_i(i_row, i_column), theme)
}
pub fn cell_top_left_pos(i_row: i32, i_column: i32, theme: &Theme, pos: Vec2) -> Vec2 {
    cell_top_left_coord(Coord::new_i(i_row, i_column), theme) + pos
}
pub fn grid_size_intersection(theme: &Theme, grid: &Grid) -> SizeInPixels2d {
    grid_size_intersection_size(theme, grid.rows(), grid.columns())
}

pub fn grid_size_intersection_size(theme: &Theme, rows: i32, columns: i32) -> Vec2 {
    (vec2(theme.cell_width(), theme.cell_height()) + theme.cell_pad())
        * vec2(columns as f32, rows as f32)
}
pub fn grid_size_cells(theme: &Theme, grid: &Grid) -> SizeInPixels2d {
    grid_size_cells_size(theme, grid.rows(), grid.columns())
}

pub fn grid_size_cells_size(theme: &Theme, rows: i32, columns: i32) -> SizeInPixels2d {
    grid_size_intersection_size(theme, rows, columns) - theme.cell_pad()
}

pub fn cell_center_coord(coord: Coord, theme: &Theme) -> Vec2 {
    let top_left = cell_top_left_coord(coord, theme);
    top_left + vec2(theme.cell_width(), theme.cell_height()) * 0.5
}

pub fn draw_bordered_triangle(p_1: Vec2, p_2: Vec2, p_3: Vec2, color: Color, border: Color) {
    draw_triangle(p_1, p_2, p_3, color);
    draw_triangle_lines(p_1, p_2, p_3, 1.0, border);
}

pub fn render_tick(rect: Rect, theme: &Theme) -> Rect {
    render_tick_style(
        rect,
        theme,
        &StateStyle {
            bg_color: TEXT_STYLE.bg_color,
            text_color: SUCCESS,
            border_color: SUCCESS_DARK,
        },
    )
}

pub fn render_tick_style(rect: Rect, theme: &Theme, state_style: &StateStyle) -> Rect {
    // draw_rect(rect, SUCCESS_DARK);
    // draw_rect_lines(rect, 2.0, TEXT_STYLE.bg_color);
    draw_rect(rect, state_style.bg_color);
    draw_rect_lines(rect, 2.0, state_style.border_color);
    let start = rect.point() + rect.size() * 0.25;
    let mid = rect.point() + rect.size() * 0.5;
    let end = rect.point() + rect.size() * 0.75;
    draw_line(
        start.x,
        mid.y,
        mid.x,
        end.y,
        theme.small_margin(),
        state_style.text_color,
    );
    draw_line(
        mid.x - theme.small_margin() * 0.5,
        end.y,
        end.x,
        start.y,
        theme.small_margin(),
        state_style.text_color,
    );
    rect
}

pub fn render_cross(rect: Rect, theme: &Theme) -> Rect {
    render_cross_style(
        rect,
        theme,
        &StateStyle {
            bg_color: TEXT_STYLE.bg_color,
            text_color: SUCCESS,
            border_color: SUCCESS_DARK,
        },
    )
}

pub fn render_cross_style(rect: Rect, theme: &Theme, state_style: &StateStyle) -> Rect {
    // draw_rect(rect, FAILING_DARK);
    // draw_rect_lines(rect, 2.0, TEXT_STYLE.bg_color);
    draw_rect(rect, state_style.bg_color);
    draw_rect_lines(rect, 2.0, state_style.border_color);
    let start = rect.point() + rect.size() * 0.25;
    let end = rect.point() + rect.size() * 0.75;
    draw_line(
        start.x,
        start.y,
        end.x + 0.5,
        end.y + 0.5,
        theme.small_margin(),
        state_style.text_color,
    );
    draw_line(
        end.x + 0.5,
        start.y - 0.5,
        start.x,
        end.y,
        theme.small_margin(),
        state_style.text_color,
    );
    rect
}

pub fn draw_line_v(start: Vec2, end: Vec2, color: Color) {
    draw_line_thickness(start, end, 1.0, color)
}

pub fn draw_line_thickness(start: Vec2, end: Vec2, thickness: f32, color: Color) {
    draw_line(start.x, start.y, end.x, end.y, thickness, color)
}

pub fn draw_lines(points: &[Vec2], color: Color) {
    draw_lines_thickness(points, 1.0, color)
}
pub fn draw_lines_thickness(points: &[Vec2], thickness: f32, color: Color) {
    assert!(points.len() >= 2);
    for i in 1..points.len() {
        draw_line_thickness(points[i - 1], points[i], thickness, color);
    }
}
pub fn draw_triangles(vertices: &[Vec2], color: Color) {
    assert!(vertices.len() >= 3);
    for i in 2..vertices.len() {
        let (prev_prev, prev) = if i % 2 == 0 {
            (i - 2, i - 1)
        } else {
            (i - 1, i - 2)
        };
        draw_triangle(vertices[prev_prev], vertices[prev], vertices[i], color);
    }
}

/// When creating a render target with sample_count > 0, each GPU supports a maximum value.
/// https://registry.khronos.org/OpenGL-Refpages/gl4/html/glRenderbufferStorageMultisample.xhtml:
/// > samples specifies the number of samples to be used for the renderbuffer object's image,
/// > and must be less than or equal to the value of GL_MAX_SAMPLES.
/// > If internalformat is a signed or unsigned integer format
/// > then samples must be less than or equal to the value of GL_MAX_INTEGER_SAMPLES.
///
/// I think macroquad will use RGBAu8 by default, so the real max will come from GL_MAX_INTEGER_SAMPLES,
/// but in webgl this doesn't exist, only GL_MAX_SAMPLES. See https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/Constants.
pub fn get_safe_sample_count(desired_sample_count: i32) -> i32 {
    let mut max_samples: GLint = 0;
    let mut max_integer_samples: GLint = 0;
    const GL_MAX_INTEGER_SAMPLES: u32 = 0x9110;
    const GL_MAX_SAMPLES: u32 = 0x8D57;

    #[cfg(not(target_arch = "wasm32"))] // max integer samples is not defined in webgl.
    unsafe {
        glGetIntegerv(GL_MAX_INTEGER_SAMPLES, &mut max_integer_samples)
    }
    // dbg!(max_integer_samples);

    unsafe { glGetIntegerv(GL_MAX_SAMPLES, &mut max_samples) }

    // dbg!(max_samples);
    let sample_count = desired_sample_count
        .min(max_integer_samples)
        .min(max_samples);
    // macroquad::logging::debug!("sample count: chosen={}, desired={}, max int samples = {}, max samples = {}",
    //     sample_count, desired_sample_count, max_integer_samples, max_samples);

    sample_count
}
