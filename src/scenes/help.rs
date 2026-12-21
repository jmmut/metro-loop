use crate::levels::{Level, Levels};
use crate::logic::grid::Grid;
use crate::render::{
    Animation, Animations, draw_blockade, draw_rail, draw_station, render_cells_pos,
    render_constraints_params, render_grid_pos,
};
use crate::scenes::loading_screen::{Resources, Textures};
use crate::scenes::main_menu::main_menu::Transition;
use crate::sound::Sounds;
use crate::theme::{
    Theme, new_button, new_layout_v, new_text, render_button, render_disablable_button, render_text,
};
use crate::{
    AnyResult, BACKGROUND, DISABLED_CELL, ENABLED_CELL, FAILING, FAILING_DARK, NextStage,
    PANEL_BACKGROUND, SUCCESS, SUCCESS_DARK, TEXT_STYLE, TRANSPARENT,
};
use juquad::SizeInPixels2d;
use juquad::draw::{draw_rect, to_rect};
use juquad::widgets::anchor::{Anchor, Horizontal, Vertical};
use juquad::widgets::button::Button;
use juquad::widgets::text::TextRect;
use juquad::widgets::{StateStyle, Widget};
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::math::{Rect, Vec2};
use macroquad::prelude::{
    Texture2D, clear_background, next_frame, screen_height, screen_width, vec2,
};
// const SIZE_COEF: f32 = 0.6;
// const CELL_HEIGHT: f32 = crate::CELL_HEIGHT * SIZE_COEF;
// const CELL_WIDTH: f32 = crate::CELL_WIDTH * SIZE_COEF;
// const CELL_PAD: f32 = crate::CELL_PAD * SIZE_COEF;
// const GRID_PAD: f32 = crate::GRID_PAD * SIZE_COEF;

const PAGES: &[fn(panel: Rect, theme: &Theme)] = &[page_0, page_1, page_2, page_3];
const HELP_ROWS: i32 = 14;
const HELP_COLUMNS: i32 = 11;

pub struct Ui {
    title: TextRect,
    resume: Button,
    previous: Button,
    next: Button,
}

pub async fn help(global_theme: &mut Theme) -> AnyResult<NextStage> {
    let theme = &mut Theme {
        resources: Resources {
            sounds: Sounds::new(Vec::new()),
            text_font: global_theme.resources.text_font.clone(),
            title_font: global_theme.resources.title_font.clone(),
            levels: Levels {
                sections: Vec::new(),
            },
            shaders: global_theme.resources.shaders.clone(),
            textures: Textures {
                proserpina: Texture2D::from_rgba8(1, 1, &[0, 0, 0, 0]),
            },
        },
        layout: global_theme.layout.clone(),
        preferences: global_theme.preferences,
    };
    let mut screen = vec2(screen_width(), screen_height());
    theme.layout = new_layout_v(screen).resize_grid(HELP_ROWS, HELP_COLUMNS);
    let mut page = 0;
    loop {
        let new_screen = vec2(screen_width(), screen_height());
        if new_screen != screen {
            screen = new_screen;
            theme.layout = new_layout_v(screen).resize_grid(HELP_ROWS, HELP_COLUMNS);
        }
        let panel = Rect::new(
            theme.button_margin(),
            theme.button_margin(),
            screen.x - 2.0 * theme.button_margin(),
            screen.y - 2.0 * theme.button_margin(),
        );
        clear_background(BACKGROUND);
        draw_rect(panel, PANEL_BACKGROUND);

        let mut ui = create_buttons(panel, theme);
        let next_disabled = page + 1 >= PAGES.len();
        let previous_disabled = page == 0;

        if !previous_disabled && ui.previous.interact().is_clicked() {
            page -= 1;
        }

        if !next_disabled && ui.next.interact().is_clicked() {
            page += 1;
        }

        if is_key_pressed(KeyCode::Escape) || ui.resume.interact().is_clicked() {
            return Ok(NextStage::Play {
                campaign: None,
                transition: Transition::Play,
            });
        }

        render_text(&ui.title, &TEXT_STYLE);
        render_disablable_button(&ui.next, next_disabled);
        render_disablable_button(&ui.previous, previous_disabled);
        render_button(&ui.resume);

        let y = ui.title.rect().bottom();
        let h = ui.resume.rect().y - y;
        let remaining = Rect::new(panel.x, y, panel.w, h);
        render_page(page, remaining, theme);

        next_frame().await;
    }
}

fn create_buttons(panel: Rect, theme: &Theme) -> Ui {
    let button_margin = Vec2::splat(theme.button_margin());

    let anchor = Anchor::from_bottom(panel, Horizontal::Center, button_margin);
    let resume = new_button("RESUME", anchor, theme);

    let anchor = Anchor::from_top(panel, Horizontal::Center, button_margin);
    let title = new_text("HELP", anchor, 1.0, theme);

    let anchor = Anchor::leftwards(title.rect(), Vertical::Center, theme.button_margin());
    let previous = new_button("PREVIOUS", anchor, theme);

    let anchor = Anchor::rightwards(title.rect(), Vertical::Center, theme.button_margin());
    let next = new_button("NEXT", anchor, theme);

    let ui = Ui {
        title,
        resume,
        previous,
        next,
    };
    ui
}

pub fn render_page(page: usize, panel: Rect, theme: &Theme) {
    PAGES[page](panel, theme)
}

fn page_0(panel: Rect, theme: &Theme) {
    let button_margin = Vec2::splat(theme.button_margin());
    let anchor = Anchor::from_top(panel, Horizontal::Center, button_margin);

    let level = Level::from_str(
        r#"x-x-x-x-x
---------
x-O-x-O-x
---------
x-x-%-O-x
---------
x-x-x-x-x
"#,
    );
    let grid = level.unwrap().initial_grid;
    let small_grid_pad = theme.cell_pad() * 1.0;
    let min_size = grid_render_size(&grid, theme, theme.button_margin(), small_grid_pad);

    {
        let left_anchor =
            Anchor::leftwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());
        let lines = &["In this game you activate", "and deactivate blocks."];
        let left_rect = render_lines(lines, left_anchor, vec2(min_size.x, 0.0), theme);
        let top_left = get_top_left(theme, small_grid_pad, min_size, left_rect);
        render_cells_pos(&grid, &None, true, theme, top_left);
    }

    {
        let right_anchor =
            Anchor::rightwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());
        let lines = &[
            "The active blocks define",
            "a white path in the border.",
            "Diagonals flip the clockwise direction.",
        ];
        let right_rect = render_lines(lines, right_anchor, vec2(min_size.x, 0.0), theme);
        let top_left = get_top_left(theme, small_grid_pad, min_size, right_rect);
        render_cells_pos(&grid, &None, true, theme, top_left);
        render_grid_pos(&grid, theme, &Animations::new_disabled(), top_left);
    }
}

fn get_top_left(
    theme: &Theme,
    small_grid_pad: f32,
    min_size: SizeInPixels2d,
    lines_rect: Rect,
) -> Vec2 {
    draw_help_grid_panel(theme, min_size, lines_rect);

    let grid_rect =
        Anchor::below(lines_rect, Horizontal::Center, small_grid_pad).get_rect(min_size);
    // draw_rect_lines(grid_rect, 2.0, BLUE);
    // draw_rect_lines(add_contour(grid_rect, -Vec2::splat(theme.grid_pad())), 2.0, BLUE);

    let top_left = grid_rect.point() - vec2(0.0, theme.grid_pad() - small_grid_pad);
    top_left
}

fn draw_help_grid_panel(theme: &Theme, min_size: SizeInPixels2d, lines_rect: Rect) {
    let mut box_rect_full = lines_rect;
    box_rect_full.y = lines_rect.bottom();
    box_rect_full.h = min_size.y + theme.button_margin();
    // draw_rect(left_rect_full, Color::new(1.0, 0.0, 0.0, 0.3));
    draw_rect(box_rect_full, BACKGROUND);
}

fn page_1(panel: Rect, theme: &Theme) {
    let button_margin = Vec2::splat(theme.button_margin());
    let anchor = Anchor::from_top(panel, Horizontal::Center, button_margin);

    {
        let level = Level::from_str(
            r#"x-x-x-x-x
---------
xvO-x-Ovx
-->->----
x-x-%-O-x
---------
x-x-x-x-x
"#,
        );
        let level = level.unwrap();
        let grid = level.initial_grid;
        let small_grid_pad = theme.cell_pad() * 1.0;
        let min_size = grid_render_size(&grid, theme, theme.button_margin(), small_grid_pad);

        let left_anchor =
            Anchor::leftwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());
        let lines = &[
            "The goal is to choose which",
            "blocks create a white path that",
            "matches the arrow constraints.",
        ];
        let left_rect = render_lines(lines, left_anchor, vec2(min_size.x, 0.0), theme);
        let top_left = get_top_left(theme, small_grid_pad, min_size, left_rect);
        render_cells_pos(&grid, &None, true, theme, top_left);
        let animation = Animations::new_disabled();
        render_grid_pos(&grid, theme, &animation, top_left);
        render_constraints_params(&level.constraints, &grid, theme, &animation, top_left);
    }

    {
        let level = Level::from_str(
            r#"x-x-x-x-x
---------
xvO-x-xvx
-->->----
x-O-%-O-x
---------
x-x-x-x-x
"#,
        );
        let level = level.unwrap();
        let grid = level.initial_grid;
        let small_grid_pad = theme.cell_pad() * 1.0;
        let min_size = grid_render_size(&grid, theme, theme.button_margin(), small_grid_pad);

        let right_anchor =
            Anchor::rightwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());
        let lines = &[
            "The orange arrows mean that",
            "some blocks are incorrect because they",
            "don't define the right border.",
        ];
        let right_rect = render_lines(lines, right_anchor, vec2(min_size.x, 0.0), theme);
        let top_left = get_top_left(theme, small_grid_pad, min_size, right_rect);
        render_cells_pos(&grid, &None, true, theme, top_left);
        let animation = Animations::new_disabled();
        render_grid_pos(&grid, theme, &animation, top_left);
        render_constraints_params(&level.constraints, &grid, theme, &animation, top_left);
    }
}

fn page_2(panel: Rect, theme: &Theme) {
    let button_margin = Vec2::splat(theme.button_margin());
    let anchor = Anchor::from_top(panel, Horizontal::Center, button_margin);

    {
        let level = Level::from_str(
            r#"x-x-x-x-x
---------
x-O-x-O-x
------"--
x=x-%-O-x
---------
x-x-x-x-x
"#,
        );
        let level = level.unwrap();
        let grid = level.initial_grid;
        let small_grid_pad = theme.cell_pad() * 1.0;
        let min_size = grid_render_size(&grid, theme, theme.button_margin(), small_grid_pad);

        let left_anchor =
            Anchor::leftwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());
        let lines = &["The other type of constraint", "are these pairs of dots."];
        let left_rect = render_lines(lines, left_anchor, vec2(min_size.x, 0.0), theme);
        let top_left = get_top_left(theme, small_grid_pad, min_size, left_rect);
        render_cells_pos(&grid, &None, true, theme, top_left);
        let animation = Animations::new_disabled();
        render_grid_pos(&grid, theme, &animation, top_left);
        render_constraints_params(&level.constraints, &grid, theme, &animation, top_left);
    }

    {
        let level = Level::from_str(
            r#"x-x-x-x-x
---------
x-O-x-x-x
------"--
x=O-%-O-x
---------
x-x-x-x-x
"#,
        );
        let level = level.unwrap();
        let grid = level.initial_grid;
        let small_grid_pad = theme.cell_pad() * 1.0;
        let min_size = grid_render_size(&grid, theme, theme.button_margin(), small_grid_pad);

        let right_anchor =
            Anchor::rightwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());
        let lines = &[
            "Likewise, when they are orange",
            "the blocks are incorrect.",
        ];
        let right_rect = render_lines(lines, right_anchor, vec2(min_size.x, 0.0), theme);
        let top_left = get_top_left(theme, small_grid_pad, min_size, right_rect);
        render_cells_pos(&grid, &None, true, theme, top_left);
        let animation = Animations::new_disabled();
        render_grid_pos(&grid, theme, &animation, top_left);
        render_constraints_params(&level.constraints, &grid, theme, &animation, top_left);
    }
}

fn page_3(panel: Rect, theme: &Theme) {
    let button_margin = Vec2::splat(theme.button_margin());
    let anchor = Anchor::from_top(panel, Horizontal::Center, button_margin);
    let small_grid_pad = theme.cell_pad() * 1.0;

    {
        let left_anchor =
            Anchor::leftwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());
        let lines = &[
            "Arrow constraints require one adjacent block",
            "activated and the other deactivated.",
        ];
        let cell_size = vec2(theme.cell_width(), theme.cell_height());
        let min_size = cell_size * vec2(5.0, 4.0);
        let left_rect = render_lines(lines, left_anchor, vec2(min_size.x, 0.0), theme);
        draw_help_grid_panel(theme, min_size, left_rect);
        let anchor = Anchor::below(left_rect, Horizontal::Center, button_margin.y * 0.75);

        {
            let left_left =
                Anchor::leftwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());
            let close_rect = left_left.get_rect(cell_size);
            draw_rect(close_rect, ENABLED_CELL);
            let left_left_far = Anchor::leftwards(close_rect, Vertical::Top, theme.cell_pad());
            let far_rect = left_left_far.get_rect(cell_size);
            draw_rect(far_rect, DISABLED_CELL);

            let rail_x = close_rect.x - theme.cell_pad() * 0.5;
            let start = vec2(rail_x, close_rect.bottom());
            let end = vec2(rail_x, close_rect.top());
            draw_rail(start, end, theme, true, &Animation::new_disabled());
            draw_station(
                theme,
                true,
                SUCCESS,
                SUCCESS_DARK,
                start,
                end - start,
                true,
                false,
            );
        }

        {
            let left_right =
                Anchor::rightwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());

            let close_rect = left_right.get_rect(cell_size);
            draw_rect(close_rect, ENABLED_CELL);
            let left_right_far = Anchor::rightwards(close_rect, Vertical::Top, theme.cell_pad());
            let far_rect = left_right_far.get_rect(cell_size);
            draw_rect(far_rect, DISABLED_CELL);

            let rail_x = far_rect.x - theme.cell_pad() * 0.5;
            let start = vec2(rail_x, close_rect.bottom());
            let end = vec2(rail_x, close_rect.top());
            draw_rail(start, end, theme, true, &Animation::new_disabled());
            draw_station(
                theme,
                true,
                SUCCESS,
                SUCCESS_DARK,
                start,
                end - start,
                true,
                false,
            );
        }

        let anchor = Anchor::below(
            anchor.get_rect(cell_size * 2.0),
            Horizontal::Center,
            small_grid_pad,
        );
        {
            let left_left =
                Anchor::leftwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());
            let close_rect = left_left.get_rect(cell_size);
            draw_rect(close_rect, ENABLED_CELL);
            let left_left_far = Anchor::leftwards(close_rect, Vertical::Top, theme.cell_pad());
            let far_rect = left_left_far.get_rect(cell_size);
            draw_rect(far_rect, ENABLED_CELL);

            let rail_x = close_rect.x - theme.cell_pad() * 0.5;
            let start = vec2(rail_x, close_rect.bottom());
            let end = vec2(rail_x, close_rect.top());
            // draw_rail(start, end, theme, true, &Animation::new_disabled());
            draw_station(
                theme,
                false,
                FAILING,
                FAILING_DARK,
                start,
                end - start,
                false,
                false,
            );
        }

        {
            let left_right =
                Anchor::rightwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());

            let close_rect = left_right.get_rect(cell_size);
            draw_rect(close_rect, DISABLED_CELL);
            let left_right_far = Anchor::rightwards(close_rect, Vertical::Top, theme.cell_pad());
            let far_rect = left_right_far.get_rect(cell_size);
            draw_rect(far_rect, DISABLED_CELL);

            let rail_x = far_rect.x - theme.cell_pad() * 0.5;
            let start = vec2(rail_x, close_rect.bottom());
            let end = vec2(rail_x, close_rect.top());
            // draw_rail(start, end, theme, true, &Animation::new_disabled());
            draw_station(
                theme,
                false,
                FAILING,
                FAILING_DARK,
                start,
                end - start,
                false,
                false,
            );
        }
    }

    {
        let right_anchor =
            Anchor::rightwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());
        let lines = &[
            "Dots constraints require both blocks",
            "to be activated or both deactivated.",
        ];
        let cell_size = vec2(theme.cell_width(), theme.cell_height());
        let min_size = cell_size * vec2(5.0, 4.0);
        let left_rect = render_lines(lines, right_anchor, vec2(min_size.x, 0.0), theme);
        draw_help_grid_panel(theme, min_size, left_rect);
        let anchor = Anchor::below(left_rect, Horizontal::Center, button_margin.y * 0.75);

        {
            let left_left =
                Anchor::leftwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());
            let close_rect = left_left.get_rect(cell_size);
            draw_rect(close_rect, ENABLED_CELL);
            let left_left_far = Anchor::leftwards(close_rect, Vertical::Top, theme.cell_pad());
            let far_rect = left_left_far.get_rect(cell_size);
            draw_rect(far_rect, ENABLED_CELL);

            let rail_x = close_rect.x - theme.cell_pad() * 0.5;
            let start = vec2(rail_x, close_rect.bottom());
            let end = vec2(rail_x, close_rect.top());
            // draw_rail(start, end, theme, true, &Animation::new_disabled());
            draw_blockade(
                theme,
                true,
                SUCCESS,
                SUCCESS_DARK,
                start,
                end - start,
                true,
                true,
                false,
            );
        }

        {
            let left_right =
                Anchor::rightwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());

            let close_rect = left_right.get_rect(cell_size);
            draw_rect(close_rect, DISABLED_CELL);
            let left_right_far = Anchor::rightwards(close_rect, Vertical::Top, theme.cell_pad());
            let far_rect = left_right_far.get_rect(cell_size);
            draw_rect(far_rect, DISABLED_CELL);

            let rail_x = far_rect.x - theme.cell_pad() * 0.5;
            let start = vec2(rail_x, close_rect.bottom());
            let end = vec2(rail_x, close_rect.top());
            // draw_rail(start, end, theme, true, &Animation::new_disabled());
            draw_blockade(
                theme,
                true,
                SUCCESS,
                SUCCESS_DARK,
                start,
                end - start,
                true,
                false,
                false,
            );
        }

        let anchor = Anchor::below(
            anchor.get_rect(cell_size * 2.0),
            Horizontal::Center,
            small_grid_pad,
        );
        {
            let left_left =
                Anchor::leftwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());
            let close_rect = left_left.get_rect(cell_size);
            draw_rect(close_rect, ENABLED_CELL);
            let left_left_far = Anchor::leftwards(close_rect, Vertical::Top, theme.cell_pad());
            let far_rect = left_left_far.get_rect(cell_size);
            draw_rect(far_rect, DISABLED_CELL);

            let rail_x = close_rect.x - theme.cell_pad() * 0.5;
            let start = vec2(rail_x, close_rect.bottom());
            let end = vec2(rail_x, close_rect.top());
            draw_rail(start, end, theme, true, &Animation::new_disabled());
            draw_blockade(
                theme,
                false,
                FAILING,
                FAILING_DARK,
                start,
                end - start,
                false,
                true,
                true,
            );
        }

        {
            let left_right =
                Anchor::rightwards(virtual_rect(anchor), Vertical::Top, theme.button_margin());

            let close_rect = left_right.get_rect(cell_size);
            draw_rect(close_rect, ENABLED_CELL);
            let left_right_far = Anchor::rightwards(close_rect, Vertical::Top, theme.cell_pad());
            let far_rect = left_right_far.get_rect(cell_size);
            draw_rect(far_rect, DISABLED_CELL);

            let rail_x = far_rect.x - theme.cell_pad() * 0.5;
            let start = vec2(rail_x, close_rect.bottom());
            let end = vec2(rail_x, close_rect.top());
            draw_rail(start, end, theme, true, &Animation::new_disabled());
            draw_blockade(
                theme,
                false,
                FAILING,
                FAILING_DARK,
                start,
                end - start,
                false,
                true,
                true,
            );
        }
    }
}

pub fn grid_render_size(
    grid: &Grid,
    theme: &Theme,
    margin_x: f32,
    margin_y: f32,
) -> SizeInPixels2d {
    let gap = theme.cell_pad();
    SizeInPixels2d::new(
        theme.cell_width() * grid.columns() as f32
            + gap * (grid.columns() as f32 - 1.0)
            + margin_x * 2.0,
        theme.cell_height() * grid.rows() as f32
            + gap * (grid.rows() as f32 - 1.0)
            + margin_y * 2.0,
    )
}
pub fn virtual_rect(anchor: Anchor) -> Rect {
    anchor.get_rect(SizeInPixels2d::new(0.0, 0.0))
}
pub fn empty_rect(position: Vec2) -> Rect {
    to_rect(position, Vec2::default())
}
pub fn rect_from_to(point_a: Vec2, point_b: Vec2) -> Rect {
    empty_rect(point_a).combine_with(empty_rect(point_b))
}
pub fn render_lines(
    lines: &[&str],
    mut anchor: Anchor,
    min_size: SizeInPixels2d,
    theme: &Theme,
) -> Rect {
    let initial_anchor = anchor;
    let overlap = theme.font_size() * 0.8;
    let mut panel_opt: Option<Rect> = None;
    let mut text_rects = Vec::new();
    for line in lines {
        let text_rect = new_text(line, anchor, 1.0, theme);
        anchor = Anchor::below(text_rect.rect(), Horizontal::Center, -overlap);
        if let Some(panel) = panel_opt {
            panel_opt = Some(panel.combine_with(text_rect.rect()));
        } else {
            panel_opt = Some(text_rect.rect());
        }
        text_rects.push(text_rect);
    }

    assert_ne!(lines.len(), 0);
    let panel_to_adjust = panel_opt.unwrap();
    let panel = initial_anchor.get_rect(panel_to_adjust.size().max(min_size));
    anchor = Anchor::from_top(panel, Horizontal::Center, vec2(0.0, 0.0));
    for text_rect in &mut text_rects {
        text_rect.rect = anchor.get_rect(text_rect.rect().size());
        anchor = Anchor::below(text_rect.rect(), Horizontal::Center, -overlap);
    }

    draw_rect(panel, TEXT_STYLE.bg_color);
    let no_background = StateStyle {
        text_color: TEXT_STYLE.text_color,
        bg_color: TRANSPARENT,
        border_color: TEXT_STYLE.border_color,
    };
    for text_rect in text_rects {
        render_text(&text_rect, &no_background);
    }
    panel
}
