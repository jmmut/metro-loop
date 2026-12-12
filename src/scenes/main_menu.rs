use crate::render::draw_triangles;
use crate::scenes::play::{new_text_pad, reset_render_target};
use crate::shaders::{ASPECT_NAME, POSITION_NAME};
use crate::theme::{Theme, new_text_internal, render_text};
use crate::{
    AnyError, BACKGROUND, FAILING, HOVERED_CELL, NextStage, STATIC_RAIL, STYLE, SUCCESS,
    TRANSPARENT, USER_FIX_MARKER, color_average_weight, new_layout,
};
use juquad::SizeInPixels2d;
use juquad::draw::{draw_rect, draw_rect_lines, to_rect};
use juquad::input::input_macroquad::InputMacroquad;
use juquad::input::input_trait::InputTrait;
use juquad::interpolation::{Interpolation, smoother};
use juquad::lazy::text::mq_measure_text;
use juquad::widgets::Widget;
use juquad::widgets::anchor::{Anchor, Horizontal, Vertical};
use juquad::widgets::button::Button;
use juquad::widgets::{StateStyle, Style, interact};
use macroquad::camera::{Camera2D, set_camera, set_default_camera};
use macroquad::color::{BLACK, WHITE};
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::material::{gl_use_default_material, gl_use_material};
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Color, DrawTextureParams, Image, RenderTarget, TextParams, Texture2D, Vec2, clear_background,
    draw_text_ex, draw_texture, draw_texture_ex, next_frame, screen_height, screen_width, vec2,
};
use std::f32::consts::PI;

const MAIN_MENU_CAMPAIGN_STYLE: Style = get_main_menu_style(SUCCESS);
const MAIN_MENU_OPTIONS_STYLE: Style = get_main_menu_style(USER_FIX_MARKER);
const MAIN_MENU_EXIT_STYLE: Style = get_main_menu_style(FAILING);

const EXIT_SPEED: f32 = 100.0;
const OPTIONS_SPEED: f64 = 0.05;
const JULIA_POSITIONS: &[Vec2] = &[
    vec2(0.27218938, 0.003968239),
    vec2(0.27066445, 0.0050890446),
    vec2(0.28402364, 0.0119047165),
    vec2(0.3212222, 0.03999996),
    vec2(0.359375, 0.093780875),
    vec2(0.38087523, 0.16793895),
    vec2(0.38087523, 0.3053435),
    vec2(0.36466777, 0.31043255),
    vec2(0.33437502, 0.42152023),
    vec2(0.2868719, 0.48346055),
    vec2(0.15721238, 0.59033084),
    vec2(0.066450596, 0.62595415),
    vec2(-0.05024314, 0.6615776),
    vec2(-0.076175034, 0.65648854),
    vec2(-0.08827681, 0.8681079),
    vec2(-0.17666125, 0.8142494),
    vec2(-0.22528362, 0.8142494),
    vec2(-0.2285251, 0.71246815),
    vec2(-0.2479741, 0.65648854),
    vec2(-0.35818475, 0.6310433),
    vec2(-0.41653162, 0.5852417),
    vec2(-0.465154, 0.54961836),
    vec2(-0.5137763, 0.58015263),
    vec2(-0.55915725, 0.4681934),
    vec2(-0.6337115, 0.40712464),
    vec2(-0.6920583, 0.3256997),
    vec2(-0.74392223, 0.3053435),
    vec2(-0.74716365, 0.15267181),
    vec2(-0.74392223, 0.12722647),
    vec2(-0.74716365, 0.09160304),
    vec2(-0.7504052, 0.061068654),
    // vec2(-0.83792543, 0.0),
];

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

pub struct Buttons {
    campaign: Button,
    options: Button,
    quit: Button,
}
impl Buttons {
    pub fn list(&self) -> Vec<&Button> {
        vec![&self.campaign, &self.options, &self.quit]
    }
}
impl From<[Button; 3]> for Buttons {
    fn from(value: [Button; 3]) -> Self {
        let [campaign, options, quit] = value;
        Self {
            campaign,
            options,
            quit,
        }
    }
}

pub async fn main_menu(theme: &mut Theme) -> Result<NextStage, AnyError> {
    let input: Box<dyn InputTrait> = Box::new(InputMacroquad);
    let mut previous_screen = Vec2::default();
    let mut julia_texture = None;
    let mut animate = false;
    let julia_positions = get_julia_positions();
    let mut animation = julia_positions[0];
    let mut previous_time = now();
    let mut animation_duration = 10.0;

    let mut campaign_image = Image::gen_image_color(1, 1, BACKGROUND);
    let mut sample = 0.5_f64;
    let phi = (1.0 + 5.0_f64.sqrt()) * 0.5;

    let mut exit_elapsed = 0.0;
    loop {
        let current_time = now();
        let delta_time = current_time - previous_time;
        let screen = vec2(screen_width(), screen_height());
        theme.layout = new_layout(screen.x, screen.y);
        let panel_size = Vec2::splat(screen.x.min(screen.y)) - 2.0 * theme.button_margin();
        let panel_pos = vec2(screen.x * 0.5 - panel_size.x * 0.5, theme.button_margin());
        let panel = to_rect(panel_pos, panel_size);

        let button_margin = panel_size.x * 0.02;
        let button_margin_v = vec2(button_margin, button_margin);

        let options_anchor = Anchor::from_right(panel, Vertical::Center, Vec2::default());
        let options_rect = options_anchor.get_rect(get_options_size(panel.size()));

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

        if screen != previous_screen {
            julia_texture = if theme.preferences.texture_animations {
                let options_size = get_options_size(panel_size);
                Some(reset_render_target(options_size, 1.0))
            } else {
                None
            };
            campaign_image = Image::gen_image_color((campaign_rect.w) as u16, 1, WHITE);
        }
        previous_screen = screen;
        if let Some(texture) = &julia_texture {
            update_texture(
                &texture,
                animate,
                delta_time,
                panel_size,
                &julia_positions,
                &theme,
                &mut animation,
                &mut animation_duration,
            );
        }

        clear_background(BACKGROUND);
        // draw_rect(panel, DARKGRAY);

        ////////////////////// options
        let interaction = interact(options_rect, &input);
        if interaction.is_clicked() {
            return Ok(NextStage::Options);
        }
        animate = interaction.is_hovered_or_clicked();
        let state_style = MAIN_MENU_OPTIONS_STYLE.choose(interaction);
        if let Some(texture) = &julia_texture {
            draw_texture(
                &texture.texture,
                options_rect.x,
                options_rect.y,
                state_style.bg_color,
            )
        } else {
            draw_rect(options_rect, state_style.bg_color);
        }
        draw_rect_lines(options_rect, 2.0, state_style.border_color);
        draw_text_ex(
            "SETTINGS",
            options_rect.center().x,
            options_rect.y + button_margin,
            TextParams {
                font: Some(&theme.resources.title_font),
                font_size: (theme.font_size() * 3.0) as u16,
                font_scale: 1.0,
                font_scale_aspect: 1.0,
                rotation: PI * 0.5,
                color: state_style.text_color,
            },
        );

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
        let times = ((campaign_rect.h - pad.y) / text_height_repetition).floor() as i32;
        let mut color = state_style.text_color;
        for _ in 0..times {
            render_text(
                &campaign_text,
                &StateStyle {
                    bg_color: TRANSPARENT,
                    text_color: color,
                    border_color: TRANSPARENT,
                },
            );
            color.a -= 1.0 / times as f32;
            campaign_text.rect.y += text_height_repetition;
        }

        ////////////////////// exit
        let interaction = interact(exit_rect, &input);
        if interaction.is_clicked() {
            return Ok(NextStage::Quit);
        }
        if interaction.is_hovered() && theme.preferences.texture_animations {
            exit_elapsed += delta_time;
        }
        let state_style = MAIN_MENU_EXIT_STYLE.choose(interaction);
        draw_rect(exit_rect, state_style.bg_color);
        draw_rect_lines(exit_rect, 2.0, state_style.border_color);

        let pad = Vec2::splat(theme.font_size() * 0.5);
        let mut anchor_top = Anchor::from_right(exit_rect, Vertical::Top, pad);
        let mut anchor_bottom = Anchor::from_right(exit_rect, Vertical::Bottom, pad);
        let triangle_size = Vec2::splat(theme.font_size() * 1.0) * vec2(2.0, 1.0);
        let times = if theme.preferences.texture_animations {
            ((exit_rect.w - 2.0 * pad.x) / triangle_size.x).floor() as i32
        } else {
            0
        };
        let triangles_color =
            color_average_weight(state_style.text_color, state_style.bg_color, 0.8);
        for _ in 0..times {
            {
                let rect = anchor_top.get_rect(triangle_size);
                let first = vec2(rect.right(), rect.top());
                let second = vec2(rect.center().x, rect.top());
                let third = vec2(rect.center().x, rect.bottom());
                let forth = vec2(rect.left(), rect.bottom());
                let vertices = [first, second, third, forth];
                draw_triangles(&vertices, triangles_color);
                anchor_top = Anchor::top_right_v(rect.point());
            }

            {
                let rect = anchor_bottom.get_rect(triangle_size);
                let first = vec2(rect.right(), rect.top());
                let second = vec2(rect.center().x, rect.top());
                let third = vec2(rect.center().x, rect.bottom());
                let forth = vec2(rect.left(), rect.bottom());
                let vertices = [first, second, third, forth];
                draw_triangles(&vertices, triangles_color);
                anchor_bottom = Anchor::top_right_v(rect.point());
            }

            // {
            //     let rect = anchor_bottom.get_rect(triangle_size);
            //     let first = vec2(rect.right(), rect.bottom());
            //     let second = vec2(rect.center().x, rect.bottom());
            //     let third = vec2(rect.center().x, rect.top());
            //     let forth = vec2(rect.left(), rect.top());
            //     let vertices = [first, second, third, forth];
            //     draw_triangles(&vertices, triangles_color);
            //     anchor_bottom = Anchor::top_right_v(forth);
            // }
        }

        let anchor = Anchor::from_right(exit_rect, Vertical::Center, button_margin_v);
        // let mut exit_text = new_text_internal(
        //     "EXIT",
        //     anchor,
        //     1.5,
        //     &theme.layout,
        //     Some(&theme.resources.title_font),
        // );
        let mut exit_text = new_text_pad(
            "EXIT",
            anchor,
            1.5 * theme.font_size(),
            Some(&theme.resources.title_font),
            Vec2::default(),
            mq_measure_text,
        );
        let right = exit_text.rect().right();
        let mut offset = exit_elapsed as f32 * EXIT_SPEED;
        let exits_margin = theme.font_size();
        let offset_reduction = exit_text.rect().w + exits_margin;
        if offset > exit_rect.w - button_margin {
            offset -= offset_reduction;
            exit_elapsed -= (offset_reduction / EXIT_SPEED) as f64;
        }
        exit_text.rect.x -= offset;
        while exit_text.rect().right() <= right {
            render_text(
                &exit_text,
                &StateStyle {
                    bg_color: TRANSPARENT,
                    text_color: state_style.text_color,
                    border_color: TRANSPARENT,
                },
            );
            exit_text.rect.x += offset_reduction;
        }

        if is_key_pressed(KeyCode::P) {
            let (start, end, f) = pinpoint_animation_stage(&julia_positions, animation_duration);
            println!(
                "animation position {}, between {} and {}, at {}",
                animation, start, end, f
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

fn get_julia_positions() -> Vec<Vec2> {
    let mut result = Vec::new();
    for i in 0..JULIA_POSITIONS.len() {
        result.push(JULIA_POSITIONS[i]);
    }
    for i in (0..(JULIA_POSITIONS.len() - 2)).rev() {
        result.push(JULIA_POSITIONS[i] * vec2(1.0, -1.0));
    }
    result
}

fn update_texture(
    texture: &RenderTarget,
    animate: bool,
    delta_time: f64,
    panel_size: Vec2,
    julia_positions: &Vec<Vec2>,
    theme: &Theme,
    animation: &mut Vec2,
    animation_duration: &mut f64,
) {
    if animate {
        *animation_duration += delta_time;
        *animation_duration = *animation_duration % 10000.0;
    }
    let (start, end, f) = pinpoint_animation_stage(julia_positions, *animation_duration);

    // println!("start {}, end {}, f {}", start, end, f);
    let interp = Interpolation::new(julia_positions[start], julia_positions[end]);
    let new_animation = interp.at(smoother(f));
    *animation = new_animation;

    let shader = &theme.resources.shaders.julia;
    set_camera(&Camera2D {
        target: texture.texture.size() * 0.5,
        zoom: vec2(2.0, 2.0) / texture.texture.size(),
        render_target: Some(texture.clone()),
        ..Default::default()
    });
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    gl_use_material(&shader);
    shader.set_uniform(POSITION_NAME, *animation);
    let options_size = get_options_size(panel_size);
    shader.set_uniform(ASPECT_NAME, options_size.x / options_size.y);
    draw_rect(to_rect(vec2(0.0, 0.0), texture.texture.size()), WHITE);
    gl_use_default_material();
    set_default_camera();
}

fn pinpoint_animation_stage(
    julia_positions: &Vec<Vec2>,
    animation_duration: f64,
) -> (usize, usize, f32) {
    let t_1 = animation_duration;
    let t = (t_1 * OPTIONS_SPEED % julia_positions.len() as f64) as f32;
    let start = t.floor() as usize;
    let end = ((t + 1.0).floor() % julia_positions.len() as f32) as usize;
    let f = t.fract();
    (start, end, f)
}

fn get_options_size(panel_size: SizeInPixels2d) -> Vec2 {
    panel_size * vec2(0.3, 1.0)
}
