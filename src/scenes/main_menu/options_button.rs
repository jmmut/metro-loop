use crate::STYLE;
use crate::render::get_safe_sample_count;
use crate::scenes::main_menu::main_menu::MAIN_MENU_OPTIONS_STYLE;
use crate::shaders::{
    ASPECT_NAME, OUTLINE_COLOR_NAME, POSITION_NAME, TEXTURE_POS_NAME, TEXTURE_SIZE_NAME, VALUE_NAME,
};
use crate::slider::Slider;
use crate::theme::Theme;
use juquad::draw::{draw_rect, draw_rect_lines, to_rect};
use juquad::input::input_trait::InputTrait;
use juquad::interpolation::{Interpolation, smoother};
use juquad::lazy::text::mq_measure_text;
use juquad::widgets::{Interaction, interact};
use macroquad::camera::{Camera2D, set_camera, set_default_camera};
use macroquad::color::{Color, WHITE};
use macroquad::material::{gl_use_default_material, gl_use_material};
use macroquad::math::{Rect, Vec2, vec2};
use macroquad::miniquad::FilterMode;
use macroquad::prelude::{
    RenderTarget, RenderTargetParams, TextParams, clear_background, draw_text_ex, draw_texture,
    render_target_ex,
};
use std::f32::consts::PI;

const OPTIONS_SPEED: f64 = 0.04;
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

pub struct Options {
    pub rect: Rect,
    pub animate: bool,
    pub julia_texture: Option<RenderTarget>,
    pub julia_positions: Vec<Vec2>,
    pub animation: Vec2,
    pub animation_duration: f64,
    pub force_texture_update_once: bool,
}
impl Default for Options {
    fn default() -> Self {
        Options::new()
    }
}
impl Options {
    pub fn new() -> Self {
        let rect = Rect::default();
        let animate = false;
        let julia_texture = None;
        let julia_positions = get_julia_positions();
        let animation = julia_positions[0];
        let animation_duration = 10.0;
        Self {
            animate,
            julia_texture,
            julia_positions,
            animation,
            animation_duration,
            rect,
            force_texture_update_once: true,
        }
    }

    pub fn update_layout(options_rect: Rect, theme: &Theme, options: &mut Options) {
        if theme.preferences.texture_animations {
            if options.rect.size() != options_rect.size() {
                let desired_sample_count = 9;
                let sample_count = get_safe_sample_count(desired_sample_count);
                let target = render_target_ex(
                    options_rect.w as u32,
                    options_rect.h as u32,
                    RenderTargetParams {
                        sample_count,
                        ..Default::default()
                    },
                );
                target.texture.set_filter(FilterMode::Nearest);
                options.julia_texture = Some(target);
                options.force_texture_update_once = true;
            }
        } else {
            options.julia_texture = None;
        }
        options.rect = options_rect;
    }

    pub fn interact(
        delta_time: f64,
        input: &Box<dyn InputTrait>,
        theme: &Theme,
        options: &mut Options,
    ) -> Interaction {
        let interaction = interact(options.rect, input);
        options.animate = interaction.is_hovered_or_clicked();
        if let Some(texture) = &mut options.julia_texture {
            update_animation_state(
                options.animate,
                delta_time,
                &options.julia_positions,
                &mut options.animation,
                &mut options.animation_duration,
            );
            if options.animate || options.force_texture_update_once {
                options.force_texture_update_once = false;
                update_texture(options.rect.size(), theme, options.animation, texture);
            }
        }
        interaction
    }

    pub fn render(interaction: Interaction, theme: &Theme, options: &Options) {
        static mut VALUE: f32 = 0.6;
        let slider_value = unsafe { VALUE };
        let mut slider = Slider::new(0.0, 1.0, slider_value, Rect::new(0.0, 0.0, 200.0, 50.0));
        let slider_value = slider.interact();
        unsafe {
            VALUE = slider_value;
        }
        slider.render(&STYLE);

        let options_rect = options.rect;
        let julia_texture = &options.julia_texture;
        let state_style = MAIN_MENU_OPTIONS_STYLE.choose(interaction);
        // let state_style = if interaction.is_hovered() {MAIN_MENU_OPTIONS_STYLE.at_rest} else {MAIN_MENU_OPTIONS_STYLE.hovered};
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
        let x = options_rect.center().x;
        let y = options_rect.y + theme.menu_button_margin();

        let draw_settings = || {
            draw_text_ex(
                "SETTINGS",
                x,
                y,
                TextParams {
                    font: Some(&theme.resources.title_font),
                    font_size: (theme.font_size() * 3.0) as u16,
                    rotation: PI * 0.5,
                    color: state_style.text_color,
                    ..TextParams::default()
                },
            );
        };
        if interaction.is_hovered() && julia_texture.is_some() {
            let shader = &theme.resources.shaders.outline;
            gl_use_material(shader);
            // let dimensions = mq_measure_text(
            //     "SETTINGS",
            //     Some(&theme.resources.title_font),
            //     (theme.font_size() * 3.0) as u16,
            //     1.0,
            // );
            // shader.set_uniform(TEXTURE_SIZE_NAME, vec2(dimensions.height, dimensions.width));
            // shader.set_uniform(TEXTURE_POS_NAME, vec2(x, y));
            shader.set_uniform(OUTLINE_COLOR_NAME, state_style.border_color);
            // shader.set_uniform(VALUE_NAME, slider_value);
            draw_settings();
            gl_use_default_material();
        } else {
            draw_settings();
        }
    }
}

fn update_animation_state(
    animate: bool,
    delta_time: f64,
    julia_positions: &Vec<Vec2>,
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
}

fn update_texture(options_size: Vec2, theme: &Theme, animation: Vec2, texture: &mut RenderTarget) {
    let shader = &theme.resources.shaders.julia;
    set_camera(&Camera2D {
        target: texture.texture.size() * 0.5,
        zoom: vec2(2.0, 2.0) / texture.texture.size(),
        render_target: Some(texture.clone()),
        ..Default::default()
    });
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    gl_use_material(&shader);
    shader.set_uniform(POSITION_NAME, animation);
    shader.set_uniform(ASPECT_NAME, options_size.x / options_size.y);
    draw_rect(to_rect(vec2(0.0, 0.0), texture.texture.size()), WHITE);
    gl_use_default_material();
    set_default_camera();
}

pub fn pinpoint_animation_stage(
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
