use crate::scenes::main_menu::exit;
use crate::scenes::main_menu::options_button::{Options, pinpoint_animation_stage};
use crate::scenes::play::new_text_pad;
use crate::theme::{Theme, render_text};
use crate::{
    AnyError, BACKGROUND, FAILING, HOVERED_CELL, NextStage, STATIC_RAIL, STYLE, SUCCESS,
    TRANSPARENT, USER_FIX_MARKER, new_layout,
};
use juquad::draw::{draw_rect, draw_rect_lines, to_rect};
use juquad::input::input_macroquad::InputMacroquad;
use juquad::input::input_trait::InputTrait;
use juquad::lazy::text::mq_measure_text;
use juquad::widgets::Widget;
use juquad::widgets::anchor::{Anchor, Horizontal, Vertical};
use juquad::widgets::{StateStyle, Style, interact};
use macroquad::color::WHITE;
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Color, DrawTextureParams, Image, Rect, Texture2D, Vec2, clear_background, draw_texture_ex,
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
    let mut options = Options::new();
    let mut previous_time = now();

    let mut campaign_image = Image::gen_image_color(1, 1, BACKGROUND);
    let mut sample = 0.5_f64;
    let phi = (1.0 + 5.0_f64.sqrt()) * 0.5;

    let mut exit_elapsed = 0.0;
    loop {
        let current_time = now();
        let delta_time = current_time - previous_time;
        let screen = vec2(screen_width(), screen_height());
        theme.layout = new_layout(screen.x, screen.y);

        let button_margin = theme.button_margin() * 0.5;
        let button_margin_v = vec2(button_margin, button_margin);

        let panel_size = Vec2::splat(screen.x.min(screen.y)) - 2.0 * button_margin;
        let panel_pos = vec2(screen.x * 0.5 - panel_size.x * 0.5, button_margin);
        let panel = to_rect(panel_pos, panel_size);

        let (options_rect, campaign_rect, exit_rect) = compute_layout(panel, button_margin);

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
        Options::render(interaction, button_margin, &theme, &options);

        ////////////////// campaign
        let interaction = interact(campaign_rect, &input);
        if interaction.is_clicked() {
            return Ok(NextStage::LevelSelector);
        }
        if interaction.is_hovered() && theme.preferences.texture_animations {
            let pixels = campaign_image.get_image_data_mut();
            for pixel in pixels {
                pixel[0] = pixel[0].max(1) - 1;
                pixel[1] = pixel[1].max(1) - 1;
                pixel[2] = pixel[2].max(1) - 1;
            }
            let pixel_x =
                (campaign_image.width as f32 * sample as f32) as u32 % campaign_image.width as u32;
            campaign_image.set_pixel(pixel_x, 0, WHITE);
            sample = (sample + phi).fract();
        }
        let state_style = MAIN_MENU_CAMPAIGN_STYLE.choose(interaction);
        if theme.preferences.texture_animations {
            draw_texture_ex(
                &Texture2D::from_image(&campaign_image),
                campaign_rect.x,
                campaign_rect.y,
                state_style.bg_color,
                DrawTextureParams {
                    dest_size: Some(campaign_rect.size()),
                    ..DrawTextureParams::default()
                },
            );
        } else {
            draw_rect(campaign_rect, state_style.bg_color);
        }
        draw_rect_lines(campaign_rect, 2.0, state_style.border_color);
        let anchor = Anchor::from_top(campaign_rect, Horizontal::Left, button_margin_v);
        let pad = vec2(0.0, 0.5);
        let mut campaign_text = new_text_pad(
            "CAMPAIGN",
            anchor,
            2.0 * theme.font_size(),
            Some(&theme.resources.title_font),
            pad,
            mq_measure_text,
        );
        let text_height_repetition = campaign_text.rect().h - theme.font_size() * 0.75;
        let times = ((campaign_rect.h - button_margin) / text_height_repetition).floor() as i32;
        let mut color = state_style.text_color;
        for i in 0..times {
            render_text(
                &campaign_text,
                &StateStyle {
                    bg_color: TRANSPARENT,
                    text_color: color,
                    border_color: TRANSPARENT,
                },
            );
            if i == 0 {
                color.a = 0.5;
            }
            color.a *= 0.7;
            campaign_text.rect.y += text_height_repetition;
        }

        ////////////////////// exit
        let interaction = interact(exit_rect, &input);
        if interaction.is_clicked() {
            return Ok(NextStage::Quit);
        }
        exit::render(
            delta_time,
            interaction,
            exit_rect,
            &theme,
            &mut exit_elapsed,
        );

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
        if is_key_pressed(KeyCode::Escape)
        // || buttons.quit.interact().is_clicked()
        {
            return Ok(NextStage::Quit);
        }
        //
        // for b in buttons.list() {
        //     render_button(b);
        // }
        previous_time = current_time;
        next_frame().await;
    }
}

fn compute_layout(panel: Rect, button_margin: f32) -> (Rect, Rect, Rect) {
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
