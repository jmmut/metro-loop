use crate::level_history::GameTrack;
use crate::levels::Level;
use crate::logic::constraints::{Constraint, Constraints, Satisfaction, compute_satisfaction};
use crate::logic::grid::{
    FixedRail, Grid, count_neighbours, get_cell, get_cell_coord_mut, get_cell_mut, get_coord,
    get_coord_mut, in_expanded_range_inner, in_range,
};
use crate::logic::pixel_grid::{CellSpot, Coord, manhattan_distance};
use crate::logic::rails::Rails;
use crate::render::{
    Animations, cell_top_left_coord, draw_line_thickness, draw_triangles,
    draw_user_cell_constraint, draw_user_rail_constraints, grid_size_intersection,
    render_cells_pos_texture, render_constraints_params, render_grid, render_grid_pos,
    top_left_rail_intersection_pos,
};
use crate::scenes::level_selector::compute_play_layout;
use crate::scenes::main_menu::campaign_button::Campaign;
use crate::scenes::main_menu::main_menu::Transition;
use crate::scenes::play::panel::Panel;
use crate::shaders::{TIME_NAME, VALUE_NAME};
use crate::theme::{Theme, new_layout_v, new_text, render_text, render_tooltip};
use crate::{
    AnyError, BACKGROUND, BACKGROUND_2, BACKGROUND_TEXT_STYLE, CACHE_TEXTURE,
    DEFAULT_SHOW_SOLUTION, MAX_CELLS_COEF, NEGATIVE_TEXT_STYLE, NextStage, SHOW_FPS, SHOW_SLIDER,
    STEP_GENERATION, STYLE, TEXT_STYLE, TOOLTIP_DELAY, TRIANGLE,
};
use juquad::draw::{draw_rect, to_rect};
use juquad::input::input_macroquad::InputMacroquad;
use juquad::input::input_trait::InputTrait;
use juquad::lazy::text::mq_measure_text;
use juquad::lazy::{Interactable, Renderable, WidgetTrait, set_positions};
use juquad::widgets::anchor::{Anchor, Direction, Horizontal, Sense};
use juquad::widgets::text::{MeasureText, TextRect};
use juquad::widgets::{StateStyle, Widget};
use juquad::{PositionInPixels2d, SizeInPixels2d};
use macroquad::camera::{Camera2D, set_camera, set_default_camera};
use macroquad::color::{Color, WHITE};
use macroquad::input::{
    KeyCode, MouseButton, is_key_pressed, is_mouse_button_down, is_mouse_button_pressed,
    is_mouse_button_released, mouse_position,
};
use macroquad::material::Material;
use macroquad::math::{IVec2, Rect, Vec2, ivec2, vec2};
use macroquad::miniquad::FilterMode;
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Font, RenderTarget, clear_background, draw_texture, draw_triangle, get_fps,
    gl_use_default_material, gl_use_material, next_frame, screen_height, screen_width,
};
use macroquad::rand::rand;

pub struct State<'a> {
    game_track: &'a mut GameTrack,
    pub showing_solution: bool,
    pub cached_satisfaction: Option<Satisfaction>,
    success_sound_played: bool,
    ui: TooltipState,
}
pub type ShowingSinceSeconds = f64;
struct TooltipState {
    tooltip_showing: Option<(Tooltip, ShowingSinceSeconds)>,
}
impl TooltipState {
    pub fn update(&mut self, now: f64) {
        if let Some((_tooltip, showing_since)) = &self.tooltip_showing {
            if showing_since + TOOLTIP_DELAY < now {
                self.tooltip_showing = None;
            }
        }
    }
    pub fn render(&self, pos: Vec2, theme: &Theme) {
        if let Some((tooltip, _showing_since)) = &self.tooltip_showing {
            tooltip.render(pos, &theme);
        }
    }
}
enum Tooltip {
    FixedCell,
    UserFixedCell,
    EditSolution,
}

pub async fn play(
    campaign: Option<Campaign>,
    transition: Transition,
    theme: &mut Theme,
    game_track: &mut GameTrack,
) -> Result<NextStage, AnyError> {
    let input: Box<dyn InputTrait> = Box::new(InputMacroquad);
    let mut screen = vec2(screen_width(), screen_height());
    theme.layout = new_layout_v(screen);
    let (mut state, mut panel) = setup(theme, game_track);

    let mut render_target_scale = 1.0;
    let mut slider_value = render_target_scale;
    let render_target = reset_render_target_opt(screen, render_target_scale);
    let grid_size = grid_size_intersection(theme, &state.solution());
    let mut bands_texture = if theme.preferences.texture_animations {
        Some(reset_render_target(grid_size, render_target_scale))
    } else {
        None
    };
    let mut campaign = campaign.unwrap_or_default();
    let mut refresh_render = true;
    let mut resize = false;
    let mut debug_mouse = None;
    let mut animations = Animations::new_disabled();
    let mut elapsed_in_shader = 0.0;
    let mut previous_time = now();
    let top_left = vec2(0.0, 0.0);

    let mut right_click_pressed = None;
    loop {
        render_target_scale = slider_value;
        let current_time = now();
        let time_since_previous_frame = (current_time - previous_time) as f32;
        previous_time = current_time;
        let new_screen = vec2(screen_width(), screen_height());
        if new_screen != screen || resize {
            screen = new_screen;
            theme.layout = new_layout_v(screen);
            return Ok(NextStage::Play {
                campaign: Some(campaign),
                transition,
            });
        }
        let (campaign_rect, campaign_font_coef) = compute_play_layout(screen, theme);
        Campaign::update_layout(campaign_rect, campaign_font_coef, &mut campaign);

        let (pos, hovered_cell) = handle_events(
            current_time,
            &theme,
            &mut state,
            &mut refresh_render,
            &mut debug_mouse,
            &mut right_click_pressed,
        );
        state = handle_panel_ui(theme, state, &mut panel, &mut refresh_render).await;
        let campaign_interaction = Campaign::interact(&input, theme, &mut campaign);
        if refresh_render || !CACHE_TEXTURE {
            update_panel_if_solved(&theme, &mut state, &mut panel);
        }
        state.ui.update(current_time);
        let active_tooltips = panel.active_tooltips();
        animations.update_render(
            current_time,
            &state.cached_satisfaction,
            &active_tooltips,
            &mut refresh_render,
        );

        update_texture(
            &state,
            time_since_previous_frame,
            &mut bands_texture,
            &mut theme.resources.shaders.bands,
            &mut elapsed_in_shader,
        );

        clear_background(BACKGROUND);
        if refresh_render || !CACHE_TEXTURE {
            refresh_static_texture(
                screen,
                top_left,
                render_target_scale,
                theme,
                &state,
                &panel,
                &animations,
                &render_target,
                &mut refresh_render,
            );
        }
        let cells = if state.showing_solution {
            state.solution()
        } else {
            state.in_progress()
        };
        render_cells_pos_texture(
            cells,
            &hovered_cell,
            state.cached_satisfaction.map_or(false, |s| s.success()),
            theme,
            bands_texture.as_ref(),
            SizeInPixels2d::new(0.0, 0.0),
        );
        if let Some(render_target) = &render_target {
            draw_texture(&render_target.texture, 0., 0., WHITE);
        }
        render_interactive_user_constraints(
            &state.in_progress(),
            &theme,
            right_click_pressed,
            hovered_cell,
        );
        panel.render_interactive();
        state.ui.render(pos, &theme);

        Campaign::render(campaign_interaction, theme, &campaign);

        if SHOW_FPS {
            let text = format!("FPS: {}", get_fps());
            let text = new_text(&text, Anchor::top_left(0.0, 0.0), 1.0, &theme);
            render_text(&text, &TEXT_STYLE);
        }
        if SHOW_SLIDER {
            use_debug_slider(
                theme,
                &panel,
                &mut slider_value,
                &mut refresh_render,
                &mut resize,
            );
        }

        if is_key_pressed(KeyCode::Escape) || campaign_interaction.is_pressed() {
            return Ok(NextStage::LevelSelector {
                campaign: Some(campaign),
                transition: Transition::FromPlayToCampaign(0.0),
            });
        }
        if panel.help.interaction().is_clicked() {
            return Ok(NextStage::Help);
        }
        next_frame().await
    }
}

fn update_texture(
    state: &State,
    time_since_last_frame: f32,
    texture: &mut Option<RenderTarget>,
    shader: &mut Material,
    elapsed_in_shader: &mut f32,
) {
    if let Some(texture) = texture {
        if let Some(satisfaction) = state.cached_satisfaction
            && satisfaction.success()
        {
            *elapsed_in_shader += time_since_last_frame;
        }
        set_camera(&Camera2D {
            target: texture.texture.size() * 0.5,
            zoom: vec2(2.0, -2.0) / texture.texture.size(),
            render_target: Some(texture.clone()),
            ..Default::default()
        });
        clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
        gl_use_material(&shader);
        shader.set_uniform(VALUE_NAME, 1.0_f32);
        shader.set_uniform(TIME_NAME, *elapsed_in_shader * 0.5);
        draw_rect(to_rect(vec2(0.0, 0.0), texture.texture.size()), WHITE);
        gl_use_default_material();
        set_default_camera();
    }
}

async fn handle_panel_ui<'a>(
    theme: &mut Theme,
    mut state: State<'a>,
    panel: &mut Panel,
    refresh_render: &mut bool,
) -> State<'a> {
    panel.interact(theme);
    if is_key_pressed(KeyCode::N) || panel.next_game.interaction().is_clicked() {
        state.game_track.next(theme).await;
        (state, *panel) = reset(theme, state).await;
        *refresh_render = true;
    }
    if let Some(show) = panel.show_solution.as_mut() {
        if show.interaction().is_clicked() {
            state.showing_solution = !state.showing_solution;
            *refresh_render = true;
        }
    }
    if panel.restart_game.interaction().is_clicked() {
        *refresh_render = true;
        (state, *panel) = reset(theme, state).await;
    }
    state
}

fn render_interactive_user_constraints(
    grid: &Grid,
    theme: &Theme,
    right_click_pressed: Option<Coord>,
    hovered_cell: Option<Coord>,
) {
    if is_mouse_button_down(MouseButton::Right) {
        if let (Some(hovered), Some(clicked)) = (hovered_cell, right_click_pressed) {
            let constraint = deduce_user_constraint(clicked, hovered);
            match &constraint {
                UserFixType::Rail {
                    coord,
                    direction,
                    constraint,
                } => {
                    let user_fix = match constraint {
                        Constraint::Station(Sense::Forwards) => FixedRail::new_forwards(),
                        Constraint::Station(Sense::Backwards) => FixedRail::new_backwards(),
                        Constraint::Blockade => FixedRail::new_blockade(),
                    };
                    let row = coord.row();
                    let column = coord.column();
                    draw_user_rail_constraints(grid, theme, row, column, user_fix, *direction);
                }
                UserFixType::Cell { coord } => {
                    let top_left = PositionInPixels2d::new(0.0, 0.0);
                    draw_user_cell_constraint(theme, top_left, coord.row(), coord.column(), false);
                }
                UserFixType::None => {}
            }
            let start = cell_top_left_coord(clicked, theme);
            let end = cell_top_left_coord(hovered, theme);
            draw_line_thickness(start, end, 2.0, TRIANGLE);
        }
    }
}

fn render_grid_and_constraints(
    theme: &Theme,
    state: &State,
    animations: &Animations,
    top_left: Vec2,
) {
    let grid = if state.showing_solution {
        state.solution()
    } else {
        state.in_progress()
    };
    render_grid_pos(grid, theme, animations, top_left);
    render_constraints_params(&state.constraints(), grid, theme, animations, top_left);
}

fn handle_events(
    now: f64,
    theme: &Theme,
    mut state: &mut State,
    mut refresh_render: &mut bool,
    mut debug_mouse: &mut Option<Vec2>,
    mut right_click_pressed: &mut Option<Coord>,
) -> (Vec2, Option<Coord>) {
    if is_key_pressed(KeyCode::P) {
        print_level(&state);
    }

    let mut pos = Vec2::from(mouse_position());
    if is_key_pressed(KeyCode::M) {
        update_mouse_debugging(&mut debug_mouse, &mut pos);
    }
    let hovered_cell = pixel_to_coord(pos, state.in_progress(), &theme);

    // draw_text(&format!("pos clicked: {:?}", grid_indexes), 0.0, 16.0, 16.0, BLACK);
    if is_mouse_button_pressed(MouseButton::Right) {
        state.ui.tooltip_showing = None;
        if !state.showing_solution {
            *right_click_pressed = hovered_cell.clone();
        }
    }

    if is_mouse_button_released(MouseButton::Right) {
        handle_constraints_clicked(
            hovered_cell,
            now,
            &mut state,
            &mut refresh_render,
            &mut right_click_pressed,
        );
    }
    if is_mouse_button_pressed(MouseButton::Left) {
        handle_cells_clicked(now, hovered_cell, &mut state, &mut refresh_render);
    }
    (pos, hovered_cell)
}

fn update_panel_if_solved(theme: &Theme, state: &mut State, panel: &mut Panel) {
    let satisfaction = compute_satisfaction(&state.game_track.in_progress, state.constraints());
    if satisfaction.success() {
        state.game_track.solved();
        panel.allow_next();
    }
    if satisfaction.success() {
        if !state.success_sound_played {
            state.success_sound_played = true;
            theme.resources.sounds.play_correct();
        }
    }
    panel.add_satisfaction(&satisfaction, &theme, state.showing_solution);
    state.cached_satisfaction = Some(satisfaction);
}

pub fn refresh_static_texture(
    screen: Vec2,
    top_left: Vec2,
    render_target_scale: f32,
    theme: &Theme,
    state: &State,
    panel: &Panel,
    animations: &Animations,
    render_target: &Option<RenderTarget>,
    refresh_render: &mut bool,
) {
    if let Some(render_target) = render_target {
        *refresh_render = false;
        set_camera(&Camera2D {
            //     target: vec2(sw * 0.5, sh * 0.5),
            target: screen * Vec2::splat(0.5 * render_target_scale),
            zoom: 1.0 / screen / render_target_scale * 2.0,
            render_target: Some(render_target.clone()),
            ..Default::default()
        });
        clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    }
    panel.render_static(theme);
    render_title(
        theme,
        top_left,
        state.game_track,
        1.25,
        true,
        &BACKGROUND_TEXT_STYLE,
    );
    render_grid_and_constraints(&theme, &state, animations, top_left);
    if render_target.is_some() {
        set_default_camera();
    }
}

pub fn render_title(
    theme: &Theme,
    top_left: Vec2,
    game_track: &GameTrack,
    font_scale: f32,
    subtitle: bool,
    subtitle_state_style: &StateStyle,
) {
    let grid_top_left = top_left_rail_intersection_pos(0, 0, theme, top_left);
    let tab_start = grid_top_left + vec2(theme.rail_width() * 2.0, 0.0);
    let anchor = Anchor::bottom_left_v(tab_start);
    let text_rect = new_text_pad(
        &game_track.get_title(),
        anchor,
        theme.font_size() * font_scale,
        Some(&theme.resources.title_font()),
        vec2(0.0, 0.5),
        mq_measure_text,
    );
    render_text(&text_rect, &NEGATIVE_TEXT_STYLE);
    let rect = text_rect.rect();
    let corner_size = theme.rail_width();

    draw_triangles(
        &[
            rect.point(),
            rect.point() + vec2(-corner_size, corner_size),
            rect.point() + vec2(0.0, rect.h),
            rect.point() + vec2(0.0, rect.h) - vec2(corner_size, 0.0),
        ],
        NEGATIVE_TEXT_STYLE.bg_color,
    );
    let right_corner = vec2(rect.right(), rect.bottom());
    let right_corner_end = right_corner + vec2(rect.h * 2.5 / 4.0, 0.0);
    draw_triangle(
        right_corner,
        right_corner - vec2(0.0, rect.h),
        right_corner_end,
        NEGATIVE_TEXT_STYLE.bg_color,
    );

    if subtitle {
        // subtitle
        // let grid = &state.game_track.get_current().initial_grid;
        // let grid_bottom_right = top_left_rail_intersection(grid.rows(), grid.columns(), theme);
        let anchor = Anchor::bottom_left_v(right_corner_end);
        let text_rect = new_text_pad(
            &game_track.get_subtitle(),
            anchor,
            theme.font_size() * 1.0,
            Some(&theme.resources.text_font()),
            vec2(0.5, 0.5),
            mq_measure_text,
        );
        render_text(&text_rect, &subtitle_state_style);
    }
}

/// pad will be multiplied by the reference height, e.g. pad can be (1, 0.75)
pub fn new_text_pad(
    text: &str,
    position_pixels: Anchor,
    font_size: f32,
    font: Option<&Font>,
    pad: Vec2,
    measure_text: MeasureText,
) -> TextRect {
    // font_size doesn't seem to be in pixels across fonts
    let reference_size = measure_text("Odp", font, font_size as u16, 1.0);
    let reference_height = reference_size.height;
    let pad = reference_height * pad;
    let text_dimensions = measure_text(text, font, font_size as u16, 1.0);

    let size = Vec2::new(
        (text_dimensions.width + pad.x * 2.0).round(),
        (reference_height + pad.y * 2.0).round(),
    );
    let top_left = position_pixels.get_top_left_pixel(size);

    let rect = Rect::new(top_left.x, top_left.y, size.x, size.y);
    TextRect {
        text: text.to_string(),
        rect,
        font_size,
        font: if let Some(font) = font {
            Some(font.clone())
        } else {
            None
        },
        pad,
        offset_y: text_dimensions.offset_y,
        text_width: text_dimensions.width,
        text_height: text_dimensions.height,
        reference_height,
        reference_offset_y: reference_size.offset_y,
    }
}

fn handle_cells_clicked(
    now: f64,
    hovered_cell: Option<Coord>,
    state: &mut State,
    refresh_render: &mut bool,
) {
    state.ui.tooltip_showing = None;
    if let Some(coord) = hovered_cell.clone() {
        if state.showing_solution {
            state.ui.tooltip_showing = Some((Tooltip::EditSolution, now));
        } else {
            if *get_coord(&state.in_progress().fixed_cells, coord) {
                state.ui.tooltip_showing = Some((Tooltip::FixedCell, now));
            } else {
                if *get_coord(&state.in_progress().user_fixed_cells, coord) {
                    state.ui.tooltip_showing = Some((Tooltip::UserFixedCell, now));
                } else {
                    let cell = get_cell_coord_mut(&mut state.game_track.in_progress, coord);
                    *cell = !*cell;
                    state.game_track.in_progress.recalculate_rails();
                    *refresh_render = true;
                }
            }
        }
    }
}

fn handle_constraints_clicked(
    hovered_cell: Option<Coord>,
    now: f64,
    state: &mut State,
    refresh_render: &mut bool,
    right_click_pressed: &mut Option<Coord>,
) {
    if let (Some(released_coord), Some(right_clicked_coord)) =
        (hovered_cell.clone(), *right_click_pressed)
    {
        *right_click_pressed = None;
        if state.showing_solution {
            state.ui.tooltip_showing = Some((Tooltip::EditSolution, now));
        } else {
            let user_fix_type = deduce_user_constraint(right_clicked_coord, released_coord);
            if let UserFixType::Cell { .. } = user_fix_type
                && *get_coord(&state.in_progress().fixed_cells, released_coord)
            {
                state.ui.tooltip_showing = Some((Tooltip::FixedCell, now));
            } else {
                add_user_constraint(user_fix_type, state, refresh_render);
            }
        }
    }
}

fn update_mouse_debugging(debug_mouse: &mut Option<Vec2>, pos: &mut Vec2) {
    if let Some(debug_pos) = debug_mouse {
        println!("using mouse pos: {}", debug_pos);
        *pos = *debug_pos;
        *debug_mouse = None;
    } else {
        println!("storing mouse pos: {}", pos);
        *debug_mouse = Some(*pos);
    }
}

fn print_level(state: &State) {
    let level = Level {
        initial_grid: state.in_progress().clone(),
        constraints: state.constraints().clone(),
        solution: state.solution().clone(),
        subtitle: "".to_string(),
    };
    println!("{}", level);
}

#[allow(unused)]
fn to_i_pair(p: (f32, f32)) -> (i32, i32) {
    (p.0.floor() as i32, p.1.floor() as i32)
}
fn use_debug_slider(
    theme: &mut Theme,
    panel: &Panel,
    slider_value: &mut f32,
    refresh_render: &mut bool,
    resize: &mut bool,
) {
    let mut slider = juquad::lazy::slider::Slider::new(
        juquad::lazy::Style {
            coloring: STYLE.clone(),
            ..Default::default()
        },
        0.1,
        5.0,
        *slider_value,
    );
    set_positions(
        &mut slider,
        Anchor::from_top(
            panel.rect,
            Horizontal::Center,
            Vec2::splat(theme.cell_pad()),
        ),
    );
    slider.interact();
    if *slider_value != slider.custom.current {
        *refresh_render = true;
        *resize = true;
    }
    *slider_value = slider.custom.current;
    slider.render();
    render_text(
        &new_text(
            &format!("slider value: {}", slider_value),
            Anchor::above(slider.rect(), Horizontal::Center, theme.cell_pad()),
            1.0,
            theme,
        ),
        &TEXT_STYLE,
    );
}

enum UserFixType {
    Rail {
        coord: Coord,
        direction: Direction,
        constraint: Constraint,
    },
    Cell {
        coord: Coord,
    },
    None,
}
impl PartialEq for UserFixType {
    fn eq(&self, other: &Self) -> bool {
        if let UserFixType::None = self
            && let UserFixType::None = other
        {
            true
        } else {
            match (self, other) {
                (
                    UserFixType::Rail {
                        direction,
                        constraint,
                        coord,
                    },
                    UserFixType::Rail {
                        direction: dir_b,
                        constraint: c_b,
                        coord: coord_b,
                    },
                ) => direction == dir_b && constraint == c_b && coord.equals_cell(*coord_b),
                (UserFixType::Cell { coord }, UserFixType::Cell { coord: coord_b }) => {
                    coord.equals_cell(*coord_b)
                }
                (_, _) => false,
            }
        }
    }
}
fn deduce_user_constraint(pressed: Coord, released: Coord) -> UserFixType {
    let pressed_spot = CellSpot::new(pressed);
    let released_spot = CellSpot::new(released);

    let diff_rounded = released_spot.diff_rounded(pressed_spot);
    let diff_rounded_abs = diff_rounded.abs();
    let dist_rounded = manhattan_distance(diff_rounded_abs.into());
    let _diff_floored = manhattan_distance(
        released_spot
            .diff_floored(pressed_spot)
            .into::<IVec2>()
            .abs(),
    );
    let is_station = pressed_spot.is_corner() && released_spot.is_corner() && dist_rounded == 1;
    if is_station {
        let coord: Coord = released_spot
            .rounded()
            .into::<IVec2>()
            .min(pressed_spot.rounded().into())
            .into();
        let direction = if diff_rounded_abs.equals_cell(Coord::new_i(0, 1)) {
            Direction::Horizontal
        } else if diff_rounded_abs.equals_cell(Coord::new_i(1, 0)) {
            Direction::Vertical
        } else {
            panic!("logic error with diff rounded: {:?}", diff_rounded);
        };
        let reversed = manhattan_distance(diff_rounded.into()) < 0;
        let constraint = if reversed {
            Constraint::Station(Sense::Backwards)
        } else {
            Constraint::Station(Sense::Forwards)
        };
        UserFixType::Rail {
            coord,
            direction,
            constraint,
        }
    } else {
        let diff_vec = pressed_spot.diff_floored(released_spot).abs();
        let diff = manhattan_distance(diff_vec.into());
        if diff == 1 {
            let coord: Coord = pressed.into::<IVec2>().max(released.into()).into();
            let direction = if diff_vec.equals_cell(Coord::new_i(1, 0)) {
                Direction::Horizontal
            } else if diff_vec.equals_cell(Coord::new_i(0, 1)) {
                Direction::Vertical
            } else {
                panic!("logic error with diff_vec: {:?}", diff_vec);
            };
            let constraint = Constraint::Blockade;
            UserFixType::Rail {
                coord,
                direction,
                constraint,
            }
        } else {
            if pressed.equals_cell(released) {
                UserFixType::Cell { coord: released }
            } else {
                UserFixType::None
            }
        }
    }
}
fn add_user_constraint(user_fix_type: UserFixType, state: &mut State, refresh_render: &mut bool) {
    match user_fix_type {
        UserFixType::Rail {
            coord,
            direction,
            constraint,
        } => {
            let horiz_or_vert = match direction {
                Direction::Horizontal => Rails::get_horiz_mut,
                Direction::Vertical => Rails::get_vert_mut,
            };
            let fixed_rails = &mut state.in_progress_mut().fixed_rails;
            let user_fix = &mut horiz_or_vert(fixed_rails, coord.row(), coord.column());
            match constraint {
                Constraint::Station(Sense::Forwards) => {
                    user_fix.station_forward = !user_fix.station_forward;
                }
                Constraint::Station(Sense::Backwards) => {
                    user_fix.station_backwards = !user_fix.station_backwards
                }
                Constraint::Blockade => user_fix.blockade = !user_fix.blockade,
            }
        }
        UserFixType::Cell { coord } => {
            let cell = get_coord_mut(&mut state.in_progress_mut().user_fixed_cells, coord);
            *cell = !*cell;
        }
        UserFixType::None => {}
    }
    *refresh_render = true;
    // TODO: diff = 2, diagonal constraints
}

impl Tooltip {
    pub fn render(&self, pos: Vec2, theme: &Theme) {
        let anchor = Anchor::bottom_left_v(Vec2::from(pos));
        let text = match self {
            Tooltip::FixedCell => "Can't change locked blocks",
            Tooltip::UserFixedCell => "Can't change locked blocks, use right click to unlock",
            Tooltip::EditSolution => "Can't change blocks from solution, click 'HIDE SOLUTION'",
        };
        let text_rect = new_text(text, anchor, 1.0, &theme);
        render_tooltip(&text_rect, &TEXT_STYLE);
    }
}

async fn reset<'a>(theme: &mut Theme, state: State<'a>) -> (State<'a>, Panel) {
    let State { game_track, .. } = state;
    game_track.in_progress = game_track.get_current().initial_grid.clone();
    setup(theme, game_track)
}

pub fn setup<'a>(theme: &mut Theme, game_track: &'a mut GameTrack) -> (State<'a>, Panel) {
    theme.layout.resize_grid_mut(
        game_track.in_progress.rows(),
        game_track.in_progress.columns(),
    );
    let show_solution = DEFAULT_SHOW_SOLUTION;
    let success_sound_played = false;
    let satisfaction = compute_satisfaction(
        &game_track.in_progress,
        &game_track.get_current().constraints,
    );
    let state = State {
        game_track,
        showing_solution: show_solution,
        cached_satisfaction: Some(satisfaction),
        success_sound_played,
        ui: TooltipState {
            tooltip_showing: None,
        },
    };
    let panel = Panel::new(
        theme.button_panel_rect(&state.game_track.in_progress),
        satisfaction,
        theme,
        &state.game_track,
        state.game_track.is_current_solved(),
    );
    (state, panel)
}

pub fn reset_render_target_opt(
    size: SizeInPixels2d,
    render_target_scale: f32,
) -> Option<RenderTarget> {
    if CACHE_TEXTURE {
        Some(reset_render_target(size, render_target_scale))
    } else {
        None
    }
}

pub fn reset_render_target(size: SizeInPixels2d, render_target_scale: f32) -> RenderTarget {
    let render_target = macroquad::prelude::render_target(
        (size.x * render_target_scale) as u32,
        (size.y * render_target_scale) as u32,
    );
    render_target.texture.set_filter(FilterMode::Nearest);
    render_target
}

pub async fn generate_grid(visualize: bool, theme: &Theme) -> Grid {
    let rows = theme.preferred_rows();
    let columns = theme.preferred_columns();
    let mut solution = Grid::new(rows, columns, ivec2(columns / 2, rows / 2));
    let mut enabled = Vec::new();

    enabled.push((solution.root.y, solution.root.x));
    let mut i = 0;
    let max_cells = ((rows - 2) as f32 * (columns - 2) as f32 * MAX_CELLS_COEF) as usize;
    while enabled.len() < max_cells {
        if visualize && is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::Space) || !STEP_GENERATION {
            i += 1;
            if i > 1000 {
                break;
            }
            // TODO: simplify and allow diagonal cells

            // let index = rand() % enabled.len();
            let mut index = enabled.len() - 1;
            let mut low_neighbours_attempts = 0;
            let (new_row, new_column) = loop {
                let (row, column) = enabled[index];
                let candidate = rand() % 8;
                // println!(
                //     "index: {} ({}, {}), neighbour {}",
                //     index, row, column, neighbour
                // );
                let (new_row, new_column) = match candidate {
                    0 => (row - 1, column),
                    1 => (row, column + 1),
                    2 => (row + 1, column),
                    3 => (row, column - 1),
                    4 => (row - 1, column - 1),
                    5 => (row - 1, column + 1),
                    6 => (row + 1, column + 1),
                    7 => (row + 1, column - 1),
                    _ => panic!(),
                };
                low_neighbours_attempts += 1;
                if in_range(&solution, new_row, new_column) {
                    let neighbours = count_neighbours(&solution, new_row, new_column);
                    let already_enabled = get_cell(&solution, new_row, new_column);
                    if !already_enabled && neighbours <= 2 || low_neighbours_attempts > 50 {
                        break (new_row, new_column);
                    }
                }
                // println!("rejected: ({}, {}), neighbours {}", row, column, neighbours);
                if low_neighbours_attempts % 10 == 0 {
                    index = rand() as usize % enabled.len();
                    // println!("trying another endpoint {}, {}", enabled[index].0, enabled[index].1);
                }
                if low_neighbours_attempts > 100 {
                    panic!();
                }
            };
            let above_root = (solution.root.y - 1, solution.root.x);
            // if the chosen neighbour is already enabled, choose another neighbour
            if in_range(&solution, new_row, new_column) && (new_row, new_column) != above_root {
                *get_cell_mut(&mut solution, new_row, new_column) = true;
                enabled.push((new_row, new_column));
            }
            // for i_row in 0..SIZE {
            //     for i_column in 0..SIZE {
            //         let clicked = *get_mut(&mut grid, i_row, i_column);
            //         let char = if clicked { "0" } else { "-" };
            //         print!("{}", char)
            //     }
            //     println!()
            // }
            // println!()
        }
        if visualize {
            clear_background(BACKGROUND_2);
            render_grid(&solution, theme, &Animations::new_disabled());
            next_frame().await;
        }
    }
    solution
}

pub fn pixel_to_coord(pixel_pos: Vec2, grid: &Grid, theme: &Theme) -> Option<Coord> {
    pixel_to_coord_inner(
        pixel_pos,
        vec2(0.0, 0.0),
        grid.rows(),
        grid.columns(),
        theme.grid_pad(),
        theme.cell_pad(),
        theme.cell_width(),
        theme.cell_height(),
    )
}
pub fn pixel_to_coord_pos(
    pixel_pos: Vec2,
    dimensions: Coord,
    grid_pos: Vec2,
    theme: &Theme,
) -> Option<Coord> {
    pixel_to_coord_inner(
        pixel_pos,
        grid_pos,
        dimensions.row(),
        dimensions.column(),
        theme.grid_pad(),
        theme.cell_pad(),
        theme.cell_width(),
        theme.cell_height(),
    )
}
pub fn default_pixel_to_coord(pixel_pos: Vec2, theme: &Theme) -> Option<Coord> {
    pixel_to_coord_inner(
        pixel_pos,
        vec2(0.0, 0.0),
        theme.default_rows(),
        theme.default_columns(),
        theme.grid_pad(),
        theme.cell_pad(),
        theme.cell_width(),
        theme.cell_height(),
    )
}
fn pixel_to_coord_inner(
    pixel_pos: Vec2,
    grid_pos: Vec2,
    rows: i32,
    columns: i32,
    grid_pad: f32,
    cell_pad: f32,
    cell_width: f32,
    cell_height: f32,
) -> Option<Coord> {
    let grid_indexes = (pixel_pos - grid_pos - grid_pad - cell_pad * 0.5)
        / (vec2(cell_width, cell_height) + cell_pad);
    let coord: Coord = grid_indexes.into();
    if in_expanded_range_inner(coord.row(), coord.column(), rows, columns) {
        Some(coord)
    } else {
        None
    }
}

impl State<'_> {
    pub fn solution(&self) -> &Grid {
        &self.game_track.get_current().solution
    }
    pub fn in_progress(&self) -> &Grid {
        &self.game_track.in_progress
    }
    pub fn in_progress_mut(&mut self) -> &mut Grid {
        &mut self.game_track.in_progress
    }
    pub fn constraints(&self) -> &Constraints {
        &self.game_track.get_current().constraints
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::pixel_grid::assert_option_coord_eq;

    #[test]
    fn test_pixel_to_row_column_out_top_left() {
        let pixel = vec2(1.0, 5.0);
        let pos = vec2(0.0, 0.0);
        let cell_coords = pixel_to_coord_inner(pixel, pos, 5, 5, 10.0, 2.0, 8.0, 8.0);
        assert_option_coord_eq(cell_coords, None, Coord::into);
    }
    #[test]
    fn test_pixel_to_row_column() {
        let pixel = vec2(25.0, 12.0);
        let pos = vec2(0.0, 0.0);
        let cell_coords = pixel_to_coord_inner(pixel, pos, 5, 5, 10.0, 2.0, 8.0, 8.0);
        assert_option_coord_eq(cell_coords, Some(Coord::new_i(0, 1)), |c| c.floor().into());
    }
    #[test]
    fn test_pixel_to_row_column_in_cell_border() {
        let pixel = vec2(28.0, 11.0);
        let pos = vec2(0.0, 0.0);
        let cell_coords = pixel_to_coord_inner(pixel, pos, 5, 5, 10.0, 2.0, 8.0, 8.0);
        assert_option_coord_eq(cell_coords, Some(Coord::new_i(0, 1)), |c| c.floor().into());
    }
}
