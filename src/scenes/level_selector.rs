use crate::level_history::{GameTrack, Solved};
use crate::logic::pixel_grid::{Coord, option_equals_cell};
use crate::render::{
    Animation, Animations, RenderRail, cell_top_left, cell_top_left_pos, draw_rail_grid,
    grid_size_intersection_size, render_cells_pos_texture, render_rail,
};
use crate::scenes::main_menu::campaign_button::Campaign;
use crate::scenes::main_menu::main_menu::{Transition, compute_campaign_layout, interp_rect, tick};
use crate::scenes::play::{pixel_to_coord_pos, play, refresh_static_texture};
use crate::theme::{Theme, new_layout, new_text, new_text_internal, render_tooltip};
use crate::{
    AnyError, BACKGROUND, DISABLED_CELL, ENABLED_CELL, HOVERED_CELL, NextStage, RAIL, TEXT_STYLE,
    UNREACHABLE_RAIL,
};
use juquad::draw::draw_rect;
use juquad::input::input_macroquad::InputMacroquad;
use juquad::input::input_trait::InputTrait;
use juquad::interpolation::smoother;
use juquad::widgets::Widget;
use juquad::widgets::anchor::{Anchor, Horizontal};
use juquad::widgets::text::TextRect;
use macroquad::input::{KeyCode, is_key_pressed, is_mouse_button_pressed, mouse_position};
use macroquad::math::{IVec2, Rect, Vec2};
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    MouseButton, clear_background, draw_rectangle, next_frame, screen_height,
    screen_width, vec2,
};

pub async fn level_selector(
    campaign: Option<Campaign>,
    mut transition: Transition,
    theme: &mut Theme,
    game_track: &mut GameTrack,
) -> Result<NextStage, AnyError> {
    let input: Box<dyn InputTrait> = Box::new(InputMacroquad);
    let mut screen = vec2(screen_width(), screen_height());
    let mut previous_time = now();
    let mut campaign = campaign.unwrap_or_default();
    // let button_margin_v = Vec2::splat(theme.button_margin());
    let dimensions = get_levels_grid_dimension(theme);
    // let grid_sections = 8.max(theme.resources.levels.sections.len() + 1) as i32;
    theme
        .layout
        .resize_grid_mut(dimensions.row() + 1, dimensions.column());
    // let mut selected_level = game_track.get_next_unsolved_ids(theme).await;
    loop {
        let delta_time = tick(&mut previous_time);
        let new_screen = vec2(screen_width(), screen_height());
        if new_screen != screen {
            screen = new_screen;
            theme.layout = new_layout(screen.x, screen.y)
                .resize_grid(dimensions.row() + 1, dimensions.column());
        }
        theme
            .layout
            .resize_grid_mut(dimensions.row() + 1, dimensions.column());
        let (campaign_rect, campaign_font_coef, grid_rect) =
            compute_layout(&transition, screen, theme);
        Campaign::update_layout(campaign_rect, campaign_font_coef, &mut campaign);

        let mouse_pos = Vec2::from(mouse_position());
        let hovered_cell = pixel_to_coord_pos(mouse_pos, dimensions, grid_rect.point(), &theme);

        clear_background(BACKGROUND);
        draw_rail_grid(dimensions, theme, grid_rect.point());
        // draw_rect_lines(grid_rect, 2.0, macroquad::color::RED);
        render_solved(
            &game_track.levels_solved,
            &hovered_cell,
            grid_rect.point(),
            theme,
        );
        // selected_level = hovered_cell;

        if is_mouse_button_pressed(MouseButton::Left)
            && let Some(coord) = hovered_cell.clone()
        {
            if game_track
                .select(coord.row(), coord.column(), &theme.resources.levels, theme)
                .await
            {
                transition = Transition::FromCampaignToPlay(0.0);
            } else {
                panic!("logic error: selected a non-existent level");
            }
        }

        draw_play(screen, &transition, theme, game_track);

        // let anchor = Anchor::from_bottom(panel, Horizontal::Center, button_margin_v);
        let interaction = Campaign::interact(&input, theme, &mut campaign);
        Campaign::render(interaction, theme, &campaign);
        if is_key_pressed(KeyCode::Escape) || interaction.is_pressed()
        /*|| new_imm_button("MENU", anchor, theme).1.is_clicked()*/
        {
            return Ok(NextStage::MainMenu {
                options: None,
                campaign: Some(campaign),
                transition: Transition::FromCampaignToMainMenu(0.0),
            }); // TODO
        }
        Transition::update(delta_time, &mut transition);
        if let Transition::Play = transition {
            return Ok(NextStage::Play {
                campaign: Some(campaign),
                transition,
            });
        }
        next_frame().await;
    }
}

pub fn get_levels_grid_dimension(theme: &Theme) -> Coord {
    let longest_section = theme
        .resources
        .levels
        .sections
        .iter()
        .max_by(|a, b| a.levels.len().cmp(&b.levels.len()))
        .unwrap()
        .levels
        .len() as i32;
    let uniform_rows = theme.resources.levels.sections.len() as i32;
    Coord::new_i(uniform_rows, longest_section)
}

pub fn new_tooltip(text: &str, mouse_pos: Vec2, theme: &Theme) -> TextRect {
    let anchor = Anchor::bottom_right_v(mouse_pos);
    let tooltip = new_text(text, anchor, 1.0, theme);
    tooltip
}

pub fn new_rendered_tooltip_at(text: &str, triggering_rect: Rect, mouse_pos: Vec2, theme: &Theme) {
    if triggering_rect.contains(mouse_pos) {
        let tooltip = new_tooltip(text, mouse_pos, theme);
        render_tooltip(&tooltip, &TEXT_STYLE);
    }
}

fn render_rails_on_selected_level(coord: Coord, is_solved: bool, theme: &Theme) {
    let i_row = coord.row();
    let i_column = coord.column();
    let points = [(0, 0), (1, 0), (1, 1), (0, 1), (0, 0)];
    for i in 1..points.len() {
        let level_solved = is_solved;
        render_rail(
            RenderRail {
                reachable: level_solved,
                start: IVec2::from(points[i - 1]),
                end: IVec2::from(points[i]),
                coord: IVec2::new(i_column, i_row),
            },
            theme,
            &Animation::new_disabled(),
        );
        let color = if level_solved { RAIL } else { UNREACHABLE_RAIL };

        let bottom_right = cell_top_left(i_row + points[i].1, i_column + points[i].0, theme);
        let top_left = bottom_right - theme.cell_pad();
        let intersection_rect =
            Rect::new(top_left.x, top_left.y, theme.cell_pad(), theme.cell_pad());
        draw_rect(intersection_rect, color);
    }
}

pub fn render_solved(solved: &Solved, hovered_cell: &Option<Coord>, pos: Vec2, theme: &Theme) {
    for (i_row, section) in solved.iter().enumerate() {
        for (i_column, level) in section.iter().enumerate() {
            render_solved_at(hovered_cell, pos, theme, i_row, i_column, level);
        }
    }
    render_solved_at(hovered_cell, pos, theme, solved.len(), 0, &false);
}

fn render_solved_at(
    hovered_cell: &Option<Coord>,
    pos: Vec2,
    theme: &Theme,
    i_row: usize,
    i_column: usize,
    level: &bool,
) {
    let i_row = i_row as i32;
    let i_column = i_column as i32;
    let color = if option_equals_cell(hovered_cell, Coord::new_i(i_row, i_column)) {
        HOVERED_CELL
    } else {
        if *level { ENABLED_CELL } else { DISABLED_CELL }
    };
    let cell_pos = cell_top_left_pos(i_row, i_column, theme, pos);
    draw_rectangle(
        cell_pos.x,
        cell_pos.y,
        theme.cell_width(),
        theme.cell_height(),
        color,
    );
}

fn compute_layout(transition: &Transition, screen: Vec2, theme: &Theme) -> (Rect, f32, Rect) {
    let p_campaign = compute_play_layout(screen, theme);
    let c_campaign = compute_campaign_layout(screen, theme);
    let smooth_func = smoother;
    let (campaign_rect, campaign_font_coef) = match transition {
        Transition::FromPlayToCampaign(t) => {
            (interp_rect(p_campaign, c_campaign, smooth_func, *t), 2.0)
        }
        Transition::FromCampaignToPlay(t) => (
            interp_rect(p_campaign, c_campaign, smooth_func, 1.0 - *t),
            1.0,
        ),
        Transition::Campaign => (c_campaign, 2.0),
        _ => {
            panic!(
                "logic error: computing campaign layout on a transition '{:?}'",
                transition
            );
        }
    };

    let grid_rect = compute_levels_grid_layout(transition, screen, campaign_rect, theme);
    (campaign_rect, campaign_font_coef, grid_rect.unwrap())
}

pub fn compute_levels_grid_layout(
    transition: &Transition,
    screen: Vec2,
    campaign_rect: Rect,
    theme: &Theme,
) -> Option<Rect> {
    let smooth_func = smoother;
    let fake_top_left = match transition {
        Transition::FromCampaignToPlay(t) => Some(vec2(0.0, smooth_func(*t) * screen.y)),
        Transition::FromPlayToCampaign(t) => Some(vec2(0.0, smooth_func(1.0 - *t) * screen.y)),
        Transition::Campaign => Some(vec2(0.0, 0.0)),
        Transition::FromMainMenuToCampaign(t) => Some(vec2(-screen.x * smooth_func(1.0 - *t), 0.0)),
        Transition::FromCampaignToMainMenu(t) => Some(vec2(-screen.x * smooth_func(*t), 0.0)),
        _ => None,
        // _ => {
        //     panic!(
        //         "logic error: computing campaign layout on a transition '{:?}'",
        //         transition
        //     );
        // }
    };

    if let Some(top_left) = fake_top_left {
        let grid_dimensions = get_levels_grid_dimension(theme);
        let available_width = screen.x - campaign_rect.w - 2.0 * theme.menu_button_margin();
        let screen_rect = Rect::new(top_left.x, top_left.y, available_width, screen.y);
        let big_margin = Vec2::splat(theme.grid_pad_intersection());
        let anchor = Anchor::from_top(screen_rect, Horizontal::Center, vec2(0.0, 0.0));
        let grid_size =
            grid_size_intersection_size(theme, grid_dimensions.row(), grid_dimensions.column());
        let grid_size = grid_size + 2.0 * big_margin;
        let grid_rect = anchor.get_rect(grid_size);
        Some(grid_rect)
    } else {
        None
    }
}

pub fn compute_play_layout(screen: Vec2, theme: &Theme) -> Rect {
    let text_rect = get_campaign_text_rect(screen, theme);
    let c_campaign_rect = text_rect.rect();
    c_campaign_rect
}

pub fn get_campaign_text_rect(screen: Vec2, theme: &Theme) -> TextRect {
    let button_margin = theme.menu_button_margin();
    // let panel_size = get_panel_size(screen, button_margin);

    let anchor = Anchor::bottom_right_v(screen - Vec2::splat(button_margin));
    let campaign_text = new_text_internal(
        "CAMPAIGN",
        anchor,
        1.0,
        &theme.layout,
        Some(&theme.resources.title_font),
    );
    campaign_text
}

pub fn draw_play(
    screen: Vec2,
    transition: &Transition,
    theme: &mut Theme,
    game_track: &mut GameTrack,
) {
    let smooth_func = smoother;
    let fake_top_left = match transition {
        Transition::FromCampaignToPlay(t) => Some(vec2(0.0, smooth_func(1.0 - *t) * -screen.y)),
        Transition::FromPlayToCampaign(t) => Some(vec2(0.0, smooth_func(*t) * -screen.y)),
        _ => None,
        // _ => {
        //     panic!(
        //         "logic error: computing campaign layout on a transition '{:?}'",
        //         transition
        //     );
        // }
    };
    if let Some(top_left) = fake_top_left {
        // let top_left = SizeInPixels2d::new(0.0, 0.0);
        let mut refresh_render = true;
        let (state, panel) = play::setup(theme, game_track);
        render_cells_pos_texture(
            state.in_progress(),
            &None,
            state.cached_satisfaction.map_or(false, |s| s.success()),
            theme,
            None,
            top_left,
        );
        refresh_static_texture(
            screen,
            top_left,
            1.0,
            theme,
            &state,
            &panel,
            &Animations::new_disabled(),
            &None,
            &mut refresh_render,
        );
    }
}
