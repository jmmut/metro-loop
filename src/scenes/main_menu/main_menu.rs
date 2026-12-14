use crate::scenes::main_menu::options_button::{Options, pinpoint_animation_stage};
use crate::scenes::main_menu::{campaign, exit};
use crate::theme::Theme;
use crate::{
    AnyError, BACKGROUND, FAILING, HOVERED_CELL, NextStage, STATIC_RAIL, STYLE, SUCCESS, USER_FIX_MARKER, new_layout,
};
use juquad::draw::to_rect;
use juquad::input::input_macroquad::InputMacroquad;
use juquad::input::input_trait::InputTrait;
use juquad::widgets::anchor::{Anchor, Horizontal, Vertical};
use juquad::widgets::Style;
use macroquad::color::WHITE;
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Color, Image, Rect, Vec2, clear_background,
    next_frame, screen_height, screen_width, vec2,
};

pub const MAIN_MENU_CAMPAIGN_STYLE: Style = get_main_menu_style(SUCCESS);
pub const MAIN_MENU_OPTIONS_STYLE: Style = get_main_menu_style(USER_FIX_MARKER);
pub const MAIN_MENU_EXIT_STYLE: Style = get_main_menu_style(FAILING);

const fn get_main_menu_style(color: Color) -> Style {
    let mut style = STYLE;
    style.hovered.text_color = BACKGROUND;
    style.hovered.bg_color = color;
    style.hovered.border_color = color;
    style.pressed.text_color = BACKGROUND;
    style.pressed.bg_color = color;
    style.pressed.border_color = color;
    style.at_rest.text_color = STATIC_RAIL;
    style.at_rest.bg_color = HOVERED_CELL;
    style.at_rest.border_color = STATIC_RAIL;
    style
}

pub async fn main_menu(theme: &mut Theme) -> Result<NextStage, AnyError> {
    let input: Box<dyn InputTrait> = Box::new(InputMacroquad);
    let mut previous_screen = Vec2::default();
    let mut previous_time = now();

    let mut options = Options::new();

    let mut campaign_image = Image::gen_image_color(1, 1, BACKGROUND);
    let mut sample = 0.5_f64;

    let mut exit_elapsed = 0.0;
    loop {
        let current_time = now();
        let delta_time = current_time - previous_time;
        let screen = vec2(screen_width(), screen_height());
        theme.layout = new_layout(screen.x, screen.y);

        let panel_size = Vec2::splat(screen.x.min(screen.y)) - 2.0 * theme.menu_button_margin();
        let panel_pos = vec2(
            screen.x * 0.5 - panel_size.x * 0.5,
            theme.menu_button_margin(),
        );
        let panel = to_rect(panel_pos, panel_size);

        let (options_rect, campaign_rect, exit_rect) = compute_layout(panel, theme);

        if screen != previous_screen {
            Options::update_layout(options_rect, &theme, &mut options);
            campaign_image = Image::gen_image_color((campaign_rect.w) as u16, 1, WHITE);
        }
        previous_screen = screen;

        clear_background(BACKGROUND);
        // draw_rect(panel, DARKGRAY);

        ////////////////////// options
        let interaction = Options::interact(delta_time, &input, &theme, &mut options);
        if interaction.is_clicked() {
            return Ok(NextStage::Options);
        }
        Options::render(interaction, &theme, &options);

        ////////////////// campaign
        let interaction = campaign::interact_campaign(
            campaign_rect,
            &input,
            theme,
            &mut sample,
            &mut campaign_image,
        );
        if interaction.is_clicked() {
            return Ok(NextStage::LevelSelector);
        }
        campaign::render_campaign(interaction, &campaign_image, campaign_rect, &theme);

        ////////////////////// exit
        let interaction = exit::interact(delta_time, exit_rect, &input, theme, &mut exit_elapsed);
        if interaction.is_clicked() || is_key_pressed(KeyCode::Escape) {
            return Ok(NextStage::Quit);
        }
        exit::render(interaction, exit_rect, &theme, &mut exit_elapsed);

        /////////////////////// handling other keyboard events
        if is_key_pressed(KeyCode::P) {
            let (start, end, f) =
                pinpoint_animation_stage(&options.julia_positions, options.animation_duration);
            println!(
                "animation position {}, between {} and {}, at {}",
                options.animation, start, end, f
            );
        }
        if is_key_pressed(KeyCode::R) {
            return Ok(NextStage::MainMenu);
        }
        previous_time = current_time;
        next_frame().await;
    }
}

fn compute_layout(panel: Rect, theme: &Theme) -> (Rect, Rect, Rect) {
    let button_margin = theme.menu_button_margin();
    let options_anchor = Anchor::from_right(panel, Vertical::Center, Vec2::default());
    let options_rect = options_anchor.get_rect(panel.size() * vec2(0.3, 1.0));

    let campaign_anchor = Anchor::from_top(panel, Horizontal::Left, Vec2::default());
    let campaign_rect = campaign_anchor.get_rect(vec2(
        panel.size().x - options_rect.w - button_margin,
        panel.size().y * 0.8,
    ));

    let exit_anchor = Anchor::below(campaign_rect, Horizontal::Left, button_margin);
    let exit_rect = exit_anchor.get_rect(vec2(
        campaign_rect.w,
        panel.size().y - button_margin - campaign_rect.h,
    ));
    (options_rect, campaign_rect, exit_rect)
}
