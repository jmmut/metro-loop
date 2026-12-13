use crate::scenes::main_menu::main_menu::MAIN_MENU_OPTIONS_STYLE;
use crate::scenes::play::reset_render_target;
use crate::shaders::{ASPECT_NAME, POSITION_NAME};
use crate::theme::Theme;
use juquad::SizeInPixels2d;
use juquad::draw::{draw_rect, draw_rect_lines, to_rect};
use juquad::interpolation::{Interpolation, smoother};
use juquad::widgets::Interaction;
use macroquad::camera::{Camera2D, set_camera, set_default_camera};
use macroquad::color::{Color, WHITE};
use macroquad::material::{gl_use_default_material, gl_use_material};
use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::{RenderTarget, TextParams, clear_background, draw_text_ex, draw_texture};
use std::f32::consts::PI;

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

pub struct Options {
    pub rect: Rect,
    pub animate: bool,
    pub julia_texture: Option<RenderTarget>,
    pub julia_positions: Vec<Vec2>,
    pub animation: Vec2,
    pub animation_duration: f64,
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
        }
    }
    pub fn resize(options_rect: Rect, theme: &Theme, options: &mut Options) {
        options.julia_texture = if theme.preferences.texture_animations {
            options.rect = options_rect;
            Some(reset_render_target(options_rect.size(), 1.0))
        } else {
            None
        };
    }
    pub fn update(delta_time: f64, theme: &Theme, options: &mut Options) {
        if let Some(texture) = &mut options.julia_texture {
            update_texture(
                options.animate,
                delta_time,
                options.rect.size(),
                &options.julia_positions,
                &theme,
                &mut options.animation,
                &mut options.animation_duration,
                texture,
            );
        }
    }
    pub fn render(
        interaction: Interaction,
        button_margin: f32,
        theme: &Theme,
        options: &mut Options,
    ) {
        render_options_f(
            options.rect,
            interaction,
            button_margin,
            theme,
            &options.julia_texture,
            &mut options.animate,
        )
    }
}

pub fn get_options_size(panel_size: SizeInPixels2d) -> Vec2 {
    panel_size * vec2(0.3, 1.0)
}

fn update_texture(
    animate: bool,
    delta_time: f64,
    options_size: Vec2,
    julia_positions: &Vec<Vec2>,
    theme: &Theme,
    animation: &mut Vec2,
    animation_duration: &mut f64,
    texture: &mut RenderTarget,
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

fn render_options_f(
    options_rect: Rect,
    interaction: Interaction,
    button_margin: f32,
    theme: &Theme,
    julia_texture: &Option<RenderTarget>,
    animate: &mut bool,
) {
    *animate = interaction.is_hovered_or_clicked();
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
}
