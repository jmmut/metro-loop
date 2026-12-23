use crate::level_history::{GameTrack, Solved};
use crate::logic::pixel_grid::{Coord, option_equals_cell};
use crate::render::{
    Animations, cell_top_left_pos, draw_line_thickness, draw_lines_thickness, draw_rail_grid,
    draw_triangles, grid_size_cells, grid_size_cells_size, grid_size_intersection,
    grid_size_intersection_size, render_cells_pos_texture, top_left_rail_intersection_pos,
};
use crate::scenes::help::rect_from_to;
use crate::scenes::main_menu::campaign_button::Campaign;
use crate::scenes::main_menu::main_menu::{
    Transition, compute_campaign_layout, interp_rect, round_rect, tick,
};
use crate::scenes::play::{
    new_text_pad, pixel_to_coord_pos, play, refresh_static_texture, render_title,
};
use crate::shaders::{DOT_SIZE_NAME, VALUE_NAME};
use crate::theme::{Theme, new_layout, new_text, new_text_internal, render_text, render_tooltip};
use crate::{
    AnyError, BACKGROUND, BACKGROUND_TEXT_STYLE, DISABLED_CELL, ENABLED_CELL, HOVERED_CELL,
    NextStage, SUCCESS, TEXT_STYLE, TRANSPARENT, USER_FIX_MARKER,
};
use juquad::draw::{draw_rect, to_rect};
use juquad::input::input_macroquad::InputMacroquad;
use juquad::input::input_trait::InputTrait;
use juquad::interpolation::smoother;
use juquad::lazy::add_contour;
use juquad::lazy::text::mq_measure_text;
use juquad::widgets::anchor::{Anchor, Horizontal};
use juquad::widgets::text::TextRect;
use juquad::widgets::{StateStyle, Widget};
use macroquad::camera::{Camera2D, set_camera, set_default_camera};
use macroquad::color::{Color, WHITE};
use macroquad::input::{KeyCode, is_key_pressed, is_mouse_button_pressed, mouse_position};
use macroquad::material::{Material, gl_use_default_material, gl_use_material};
use macroquad::math::{Rect, Vec2};
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    DrawTextureParams, MouseButton, RenderTarget, TextParams, clear_background, draw_rectangle,
    draw_text_ex, draw_texture, draw_texture_ex, next_frame, render_target, screen_height,
    screen_width, vec2,
};
use std::f32::consts::PI;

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
    let mut selected_level = game_track.get_next_unsolved_ids(theme).await;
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
        draw_levels(
            theme,
            game_track,
            dimensions,
            grid_rect,
            screen,
            &transition,
        );
        // draw_rect_lines(grid_rect, 2.0, macroquad::color::RED);
        render_solved(
            &game_track.levels_solved,
            &hovered_cell,
            grid_rect.point(),
            dimensions,
            theme,
        );
        draw_cursor(selected_level, theme, grid_rect.point());

        if let Some(coord) = hovered_cell.clone()
            && let Transition::Campaign = transition
        {
            selected_level = coord;
            if game_track
                .select(coord.row(), coord.column(), &theme.resources.levels, theme)
                .await
            {
                if is_mouse_button_pressed(MouseButton::Left) {
                    transition = Transition::FromCampaignToPlay(0.0);
                }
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

pub fn draw_levels(
    theme: &mut Theme,
    game_track: &mut GameTrack,
    dimensions: Coord,
    grid_rect: Rect,
    screen: Vec2,
    transition: &Transition,
) {
    let top_left = levels_grid_top_left(&transition, screen).unwrap();
    let screen_rect = to_rect(top_left, screen);
    draw_back_panel(grid_rect, screen_rect, theme);

    let grid_contents = rect_from_to(
        top_left_rail_intersection_pos(0, 0, theme, grid_rect.point()),
        top_left_rail_intersection_pos(
            dimensions.row(),
            dimensions.column(),
            theme,
            grid_rect.point(),
        ),
    );
    draw_rect(grid_contents, BACKGROUND);

    render_title(
        theme,
        grid_rect.point(),
        game_track,
        1.0,
        true,
        &StateStyle {
            bg_color: TRANSPARENT,
            text_color: BACKGROUND,
            border_color: TRANSPARENT,
        },
    );
    draw_rail_grid(dimensions, theme, grid_rect.point());
}

fn draw_back_panel(grid_rect: Rect, screen_rect: Rect, theme: &Theme) {
    let tight_grid_rect = round_rect(add_contour(
        grid_rect,
        -vec2(theme.grid_pad_intersection(), theme.grid_pad_intersection()),
    ));
    let panel_1 = Rect::new(
        screen_rect.x,
        screen_rect.y,
        tight_grid_rect.right() - theme.cell_pad() * 2.0,
        screen_rect.h * 2.0,
    );
    draw_rect(panel_1, SUCCESS);

    let panel_2 = Rect::new(
        screen_rect.x,
        screen_rect.y,
        screen_rect.w * 2.0,
        tight_grid_rect.y + tight_grid_rect.h * 0.0 + theme.cell_pad(),
    );
    draw_rect(panel_2, SUCCESS);

    draw_line_pattern(&theme, &tight_grid_rect, &panel_1, &panel_2);

    let (bg_text, aux_texture) = prepare_background_text(&theme);
    draw_background_text(
        &theme.resources.shaders.trama,
        &bg_text,
        &aux_texture,
        panel_1,
    );
}

fn draw_line_pattern(theme: &&Theme, tight_grid_rect: &Rect, panel_1: &Rect, panel_2: &Rect) {
    let thickness = 2.0;
    let points = &[
        vec2(
            tight_grid_rect.right(),
            panel_2.bottom() + theme.menu_button_margin(),
        ),
        vec2(
            tight_grid_rect.right() + theme.cell_pad(),
            panel_2.bottom() + theme.menu_button_margin() + theme.cell_pad(),
        ),
        vec2(
            tight_grid_rect.right() + theme.cell_pad(),
            tight_grid_rect.bottom() + theme.small_margin(),
        ),
        vec2(
            tight_grid_rect.right() + theme.small_margin(),
            tight_grid_rect.bottom() + theme.cell_pad(),
        ),
        vec2(panel_1.right(), tight_grid_rect.bottom() + theme.cell_pad()),
    ];
    draw_lines_thickness(points, thickness, SUCCESS);
    let start = points[1] + vec2(theme.small_margin() * 2.0, theme.cell_pad());
    let end = start + vec2(theme.cell_pad(), -theme.cell_pad());
    for i in 0..5 {
        let down = vec2(0.0, theme.cell_pad());
        draw_line_thickness(
            start + down * i as f32,
            end + down * i as f32,
            thickness,
            SUCCESS,
        );
    }

    draw_lines_thickness(points, thickness, SUCCESS);
    let end = vec2(
        tight_grid_rect.center().x,
        tight_grid_rect.bottom() + theme.cell_height() + theme.cell_pad(),
    )
    .round();
    let prev_end = vec2(
        end.x + end.y - tight_grid_rect.bottom() - theme.cell_pad(),
        tight_grid_rect.bottom() + theme.cell_pad(),
    )
    .round();
    let points = &[
        vec2(panel_1.right(), tight_grid_rect.bottom() + theme.cell_pad()),
        prev_end,
    ];
    draw_lines_thickness(points, thickness, BACKGROUND);
    let slits_gap = (theme.small_margin() * 2.0).round();
    let times = ((end.y - prev_end.y) / slits_gap).ceil() as i32;
    for i in 0..times {
        draw_line_thickness(
            end - vec2(0.0, slits_gap) * i as f32,
            prev_end - vec2(slits_gap, 0.0) * i as f32,
            thickness,
            BACKGROUND,
        );
    }
}

fn draw_cursor(cursor: Coord, theme: &Theme, top_left: Vec2) {
    let top_left_inters =
        top_left_rail_intersection_pos(cursor.row(), cursor.column(), theme, top_left);
    let bottom_right_inters =
        top_left_rail_intersection_pos(cursor.row() + 1, cursor.column() + 1, theme, top_left);
    let bottom_left_inters =
        top_left_rail_intersection_pos(cursor.row() + 1, cursor.column(), theme, top_left);
    let top_right_inters =
        top_left_rail_intersection_pos(cursor.row(), cursor.column() + 1, theme, top_left);
    // let cell_size = theme.cell_size();
    // let rect = to_rect(top_left_inters, cell_size);
    let rect = rect_from_to(top_left_inters, bottom_right_inters);
    // draw_rect_lines(rect, 2.0, USER_FIX_MARKER);
    for center_corner in [
        bottom_right_inters - rect.center(),
        top_left_inters - rect.center(),
        bottom_left_inters - rect.center(),
        top_right_inters - rect.center(),
    ] {
        let left = vec2(center_corner.y, -center_corner.x);
        let left_back = (center_corner + left) * 0.5;
        let right = -left;
        let right_back = (center_corner + right) * 0.5;
        let right_thickness_back = right_back.normalize() * (theme.cell_pad() * 0.5 + 1.0);
        let left_thickness_back = left_back.normalize() * (theme.cell_pad() * 0.5 + 1.0);

        // 1/tan((45+90)/2) : height diff between outer corner and inner corner so that the thickness is the same
        let corner_cut = 1.5;
        let sideways_thickness = corner_cut + 0.414;

        let half_gap = 0.7;
        let points_triangles = [
            right_back + left_thickness_back * half_gap,
            right_back + left_thickness_back * half_gap - right_thickness_back,
            center_corner - left_thickness_back * corner_cut,
            center_corner - right_thickness_back - left_thickness_back * sideways_thickness,
            center_corner - right_thickness_back * corner_cut,
            center_corner - right_thickness_back * sideways_thickness - left_thickness_back,
            left_back + right_thickness_back * half_gap,
            left_back + right_thickness_back * half_gap - left_thickness_back,
        ];
        let points_triangles = points_triangles.map(|p| rect.center() + p);
        draw_triangles(&points_triangles, USER_FIX_MARKER);

        let points = [
            center_corner - left_thickness_back * corner_cut,
            right_back + left_thickness_back * half_gap,
            right_back + left_thickness_back * half_gap - right_thickness_back,
            center_corner - right_thickness_back - left_thickness_back * sideways_thickness,
            center_corner - right_thickness_back * sideways_thickness - left_thickness_back,
            left_back + right_thickness_back * half_gap - left_thickness_back,
            left_back + right_thickness_back * half_gap,
            center_corner - right_thickness_back * corner_cut,
            center_corner - left_thickness_back * corner_cut,
        ];
        let points = points.map(|p| rect.center() + p);
        draw_lines_thickness(&points, 1.0, BACKGROUND);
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

pub fn render_solved(
    solved: &Solved,
    hovered_cell: &Option<Coord>,
    pos: Vec2,
    dimensions: Coord,
    theme: &Theme,
) {
    for (i_row, section) in solved.iter().enumerate() {
        for (i_column, level) in section.iter().enumerate() {
            // render_solved_at(hovered_cell, pos, theme, i_row, i_column, level, dimensions);
            render_solved_at(hovered_cell, pos, theme, i_row, i_column, &true, dimensions);
        }
    }
    render_solved_at(
        hovered_cell,
        pos,
        theme,
        solved.len(),
        0,
        &false,
        dimensions,
    );
}

fn render_solved_at(
    hovered_cell: &Option<Coord>,
    pos: Vec2,
    theme: &Theme,
    i_row: usize,
    i_column: usize,
    solved: &bool,
    dimensions: Coord,
) {
    let i_row = i_row as i32;
    let i_column = i_column as i32;
    let color = if option_equals_cell(hovered_cell, Coord::new_i(i_row, i_column)) {
        HOVERED_CELL
    } else {
        if *solved { ENABLED_CELL } else { DISABLED_CELL }
    };
    let cell_pos = cell_top_left_pos(i_row, i_column, theme, pos);
    let mut rect = to_rect(cell_pos, theme.cell_size());
    let paint_gaps = true;
    if paint_gaps {
        rect = add_contour(rect, Vec2::splat(theme.rail_gap()));
    }
    if *solved {
        let mut grid_size = grid_size_cells_size(theme, dimensions.row(), dimensions.column());
        if paint_gaps {
            grid_size += 2.0 * theme.rail_gap();
        }
        let dest_size = rect.size();
        let texture = &theme.resources.textures.proserpina;
        let texture_size = texture.size();
        let x_texture_to_y_texture = grid_size.y / grid_size.x;
        let crop_size = vec2(texture_size.x, texture_size.x * x_texture_to_y_texture);
        let grid_intersection_size =
            grid_size_intersection_size(theme, dimensions.row(), dimensions.column());
        let gaps_coef = grid_intersection_size / grid_size;
        let index_coef = vec2(i_column as f32, i_row as f32) / dimensions.into::<Vec2>();
        let source_pos = index_coef * gaps_coef * crop_size;
        let mut cell_size = theme.cell_size();
        if paint_gaps {
            cell_size += 2.0 * theme.rail_gap();
        }
        let source_size = cell_size * crop_size / grid_size;
        let source = to_rect(source_pos, source_size);
        let material = &theme.resources.shaders.dithering;
        gl_use_material(&material);
        material.set_uniform(
            DOT_SIZE_NAME,
            1.0 / theme.resources.textures.proserpina.size(),
        );
        material.set_uniform(VALUE_NAME, now().fract() as f32);
        draw_texture_ex(
            &texture,
            rect.x,
            rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(dest_size),
                source: Some(source),
                ..Default::default()
            },
        );
        gl_use_default_material();
    } else {
        draw_rect(rect, color);
    }
}

fn compute_layout(transition: &Transition, screen: Vec2, theme: &Theme) -> (Rect, f32, Rect) {
    let (p_campaign, _play_campaign_font_coef) = compute_play_layout(screen, theme);
    let c_campaign = compute_campaign_layout(screen, theme);
    let smooth_func = smoother;
    let (campaign_rect, campaign_font_coef) = match transition {
        Transition::FromPlayToCampaign(t) => {
            (interp_rect(p_campaign, c_campaign, smooth_func, *t), 2.0)
        }
        Transition::FromCampaignToPlay(t) => (
            interp_rect(p_campaign, c_campaign, smooth_func, 1.0 - *t),
            2.0,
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
    let fake_top_left = levels_grid_top_left(transition, screen);

    if let Some(top_left) = fake_top_left {
        let grid_dimensions = get_levels_grid_dimension(theme);
        let available_width = screen.x - campaign_rect.w - 2.0 * theme.menu_button_margin();
        let screen_rect = Rect::new(top_left.x, top_left.y, available_width, screen.y);
        let big_margin = Vec2::splat(theme.grid_pad_intersection());
        let anchor = Anchor::from_top(screen_rect, Horizontal::Center, vec2(0.0, 0.0));
        let grid_size =
            grid_size_intersection_size(theme, grid_dimensions.row(), grid_dimensions.column());
        let grid_size = grid_size + 2.0 * big_margin;
        let grid_rect = round_rect(anchor.get_rect(grid_size));
        Some(grid_rect)
    } else {
        None
    }
}

fn levels_grid_top_left(transition: &Transition, screen: Vec2) -> Option<Vec2> {
    let smooth_func = smoother;
    let fake_top_left = match transition {
        Transition::FromCampaignToPlay(t) => Some(vec2(0.0, smooth_func(*t) * screen.y)),
        Transition::FromPlayToCampaign(t) => Some(vec2(0.0, smooth_func(1.0 - *t) * screen.y)),
        Transition::Campaign => Some(vec2(0.0, 0.0)),
        Transition::FromMainMenuToCampaign(t) => {
            Some(vec2(-screen.x, -screen.y) * smooth_func(1.0 - *t))
        }
        Transition::FromCampaignToMainMenu(t) => Some(vec2(-screen.x, -screen.y) * smooth_func(*t)),
        _ => None,
        // _ => {
        //     panic!(
        //         "logic error: computing campaign layout on a transition '{:?}'",
        //         transition
        //     );
        // }
    };
    fake_top_left
}

pub fn compute_play_layout(screen: Vec2, theme: &Theme) -> (Rect, f32) {
    let text_rect = get_campaign_text_rect(screen, theme);
    let c_campaign_rect = text_rect.rect();
    (c_campaign_rect, 1.0)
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

pub fn draw_background_text(
    material: &Material,
    text_rect: &TextRect,
    aux_texture: &RenderTarget,
    panel: Rect,
) {
    let period = 60.0;
    let t = ((now() % period) / period) as f32;
    let factor = panel.w * 1.5 / text_rect.rect().h;
    let horiz_size = text_rect.rect().size() * factor;
    let vert_size = vec2(horiz_size.y, horiz_size.x);
    let big_anchor = Anchor::center(
        panel.center().x * 0.6,
        panel.center().y + (t - 0.6) * vert_size.y * 1.1,
    );
    let big_rect = big_anchor.get_rect(vert_size);
    let big_rect_h = big_anchor.get_rect(horiz_size);
    // draw_rect(add_contour(big_rect, -vec2(2.0, 2.0)), macroquad::color::RED);
    gl_use_material(&material);
    material.set_uniform(DOT_SIZE_NAME, 1.0 / big_rect_h.size());
    draw_texture_ex(
        &aux_texture.texture,
        big_rect_h.x,
        big_rect_h.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(big_rect_h.size()),
            source: Some(text_rect.rect()),
            rotation: -PI * 0.5,
            ..Default::default()
        },
    );
    gl_use_default_material();
}

pub fn prepare_background_text(theme: &Theme) -> (TextRect, RenderTarget) {
    let anchor = Anchor::top_left(0.0, 0.0);
    let text_rect = new_text_internal(
        "LOOPESTRY",
        anchor,
        2.0,
        &theme.layout,
        Some(theme.resources.title_font()),
    );
    let mut aux_texture = render_target(text_rect.rect().w as u32, text_rect.rect().h as u32);

    set_camera(&Camera2D {
        target: text_rect.rect().size() * Vec2::splat(0.5),
        zoom: 2.0 / text_rect.rect().size(),
        render_target: Some(aux_texture.clone()),
        ..Default::default()
    });
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    text_rect.render_default(&TEXT_STYLE);
    set_default_camera();
    (text_rect, aux_texture)
}
