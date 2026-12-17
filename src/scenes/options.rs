use crate::render::{draw_line_thickness, render_cross_style, render_tick_style};
use crate::scenes::help::{rect_from_to, virtual_rect};
use crate::scenes::main_menu::main_menu::{Transition, compute_options_layout};
use crate::scenes::main_menu::options_button::Options;
use crate::slider::Slider;
use crate::theme::{
    Theme, labels_from_theme, new_button, new_layout, new_text_group_generic, render_button,
    render_text,
};
use crate::{AnyError, BACKGROUND, NextStage, PANEL_BACKGROUND, STYLE, TEXT_STYLE};
use juquad::draw::draw_rect;
use juquad::input::input_macroquad::InputMacroquad;
use juquad::input::input_trait::InputTrait;
use juquad::widgets::anchor::{Anchor, Horizontal, Vertical};
use juquad::widgets::button::draw_panel_border;
use juquad::widgets::button_group::LabelGroup;
use juquad::widgets::text::TextRect;
use juquad::widgets::{Interaction, StateStyle, Widget, interact};
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::math::Rect;
use macroquad::miniquad::date::now;
use macroquad::prelude::{Vec2, clear_background, next_frame, screen_height, screen_width, vec2};
use std::ops::{Add, Sub};

const PLUS_MINUS_THICKNESS: f32 = 0.6;
const PLUS_MINUS_PAD: f32 = 0.3;
const PLUS_MINUS_PAD_END: f32 = 1.0 - PLUS_MINUS_PAD;

pub async fn options(options: Option<Options>, theme: &mut Theme) -> Result<NextStage, AnyError> {
    let input: Box<dyn InputTrait> = Box::new(InputMacroquad);
    let mut screen = vec2(screen_width(), screen_height());
    let mut volume = create_volume_slider(theme, vec2(0.0, 0.0));
    let mut options = options.unwrap_or_default();
    let mut previous_time = now();
    loop {
        let current_time = now();
        let delta_time = current_time - previous_time;
        let new_screen = vec2(screen_width(), screen_height());
        if new_screen != screen {
            screen = new_screen;
            theme.layout = new_layout(screen.x, screen.y);
            Options::update_layout(compute_options_layout(screen, theme), theme, &mut options);
            volume = create_volume_slider(theme, vec2(0.0, 0.0));
        }
        let panel = compute_options_panel(theme, screen, &options);

        clear_background(BACKGROUND);
        // draw_rect(panel, macroquad::color::RED);

        render_options(panel, screen, &mut volume, &mut options, theme);

        let interaction = Options::interact(delta_time, &input, theme, &mut options);
        if interaction.is_pressed()
            || is_key_pressed(KeyCode::Escape)
        {
            return Ok(NextStage::MainMenu {
                options: Some(options),
                campaign: None,
                transition: Transition::FromOptionsToMainMenu(0.0),
            });
        }
        Options::render(interaction, theme, &options);
        previous_time = current_time;
        next_frame().await
    }
}

pub fn compute_options_panel(theme: &Theme, screen: Vec2, options: &Options) -> Rect {
    let margin = Vec2::splat(theme.menu_button_margin());
    let top_left = vec2(options.rect.right(), 0.0) + margin;
    let bottom_right = screen - margin;
    let panel = rect_from_to(top_left, bottom_right);
    panel
}

pub fn render_options(panel: Rect, screen: Vec2, mut volume: &mut Slider, mut options: &mut Options, theme: &mut Theme) {
    let point = vec2(panel.center().x, panel.y + theme.button_margin());

    let current = theme.font_size();
    let font_size_str = format!("font size: {}", current);
    let current = theme.preferred_rows();
    let rows_str = format!("Rows in procedural levels: {}", current);
    let current = theme.preferred_columns();
    let columns_str = format!("Columns in procedural levels: {}", current);
    let bands_str = "Animated textures".to_string();
    let current = theme.volume();
    let volume_str = if stopped(current) {
        "Audio volume: stopped".to_string()
    } else {
        format!("Audio volume: {:.2}", current)
    };
    let group = new_text_group_generic(
        Anchor::top_right_v(point),
        theme,
        LabelGroup {
            alignment: Horizontal::Right,
            margin: theme.cell_pad(),
            ..labels_from_theme(theme)
        },
    );
    let [
    font_size_text,
    rows_text,
    columns_text,
    bands_text,
    volume_text,
    ] = group.create([font_size_str, rows_str, columns_str, bands_str, volume_str]);

    change_font_ui(theme, &font_size_text);
    change_rows(theme, &rows_text);
    change_columns(theme, &columns_text);
    change_bands(theme, &mut options, screen, &bands_text);
    interact_volume(&mut volume, theme, volume_text);
}

fn stopped(value: f32) -> bool {
    value < 0.001
}
// fn measure_texts(texts: impl Iterator<Item = String>, theme: &Theme) -> Vec<(String, TextDimensions)> {
//     let font = Some(&theme.resources.font);
//     let font_size = theme.font_size();
//     let reference_size = mq_measure_text("Odp", font, font_size as u16, 1.0);
//     let reference_height = reference_size.height;
//     let mut result = Vec::new();
//     for text in texts {
//         let text_dimensions = mq_measure_text(&text, font, font_size as u16, 1.0);
//         result.push((text, text_dimensions))
//     }
//     result
// }
fn change_font_ui(theme: &mut Theme, text_rect: &TextRect) {
    let current = theme.font_size();
    let new = inc_dec(theme, text_rect, current, 1.0);
    *theme.font_size_mut() = new;
}
fn change_rows(theme: &mut Theme, text_rect: &TextRect) {
    let current = theme.preferred_rows();
    let new = inc_dec(theme, text_rect, current, 1);
    let new = new.clamp(4, 50);
    *theme.preferred_rows_mut() = new;
}
fn change_columns(theme: &mut Theme, text_rect: &TextRect) {
    let current = theme.preferred_columns();
    let new = inc_dec(theme, text_rect, current, 1);
    let new = new.clamp(3, 51);
    *theme.preferred_columns_mut() = new;
}
fn change_bands(theme: &mut Theme, options: &mut Options, screen: Vec2, text_rect: &TextRect) {
    let current = theme.preferences.texture_animations;
    let anchor = Anchor::rightwards(text_rect.rect(), Vertical::Center, theme.cell_pad());
    let (rect_button, interaction) = next_icon_button(text_rect, virtual_rect(anchor));
    if interaction.is_clicked() {
        theme.preferences.texture_animations = !current;
        *options = Options::new();
        Options::update_layout(compute_options_layout(screen, theme), theme, options);
    }
    render_text(&text_rect, &TEXT_STYLE);
    let state_style = STYLE.choose(interaction);
    if current {
        render_tick_style(rect_button, theme, state_style);
    } else {
        render_cross_style(rect_button, theme, state_style);
    }
}
pub fn create_volume_slider(theme: &Theme, anchor_point: Vec2) -> Slider {
    let current = theme.volume();
    let text = format!("Audio volume: {:.2}", current);

    let half_pad = vec2(theme.cell_pad() * 0.5, 0.0);
    let anchor = Anchor::top_right_v(anchor_point - half_pad);
    let title = theme.new_text(&text, anchor);

    let anchor = Anchor::top_left_v(anchor_point + half_pad);
    let slider = Slider::new(0.0, 1.0, current, anchor.get_rect(title.rect().size()));
    slider
}

fn interact_volume(slider: &mut Slider, theme: &mut Theme, text_rect: TextRect) {
    let anchor = Anchor::rightwards(text_rect.rect(), Vertical::Center, theme.cell_pad());
    slider.reanchor(anchor);
    let new = slider.interact();
    slider.render(&STYLE);

    let new = new.clamp(0.0, 1.0);
    let current = theme.volume();
    theme.set_volume(new);
    if stopped(current) != stopped(new) {
        if stopped(new) {
            theme.resources.sounds.stop_background();
        } else {
            theme.resources.sounds.play_background();
        }
    }
    render_text(&text_rect, &TEXT_STYLE);
}

fn inc_dec<T: Add<Output = T> + Sub<Output = T>>(
    theme: &Theme,
    title: &TextRect,
    mut value: T,
    change: T,
) -> T {
    let anchor = Anchor::rightwards(title.rect(), Vertical::Center, theme.cell_pad());

    let (rect_minus, decrease) = next_icon_button(title, virtual_rect(anchor));
    let (rect_plus, increase) = next_icon_button(title, rect_minus);

    if increase.is_clicked() {
        value = value + change;
    } else if decrease.is_clicked() {
        value = value - change;
    }
    render_text(&title, &TEXT_STYLE);
    render_minus(rect_minus, theme, decrease);
    render_plus(rect_plus, theme, increase);
    value
}

fn next_icon_button(title: &TextRect, previous_rect: Rect) -> (Rect, Interaction) {
    let anchor = Anchor::rightwards(previous_rect, Vertical::Center, 0.0);
    let rect = anchor.get_rect(Vec2::splat(title.size().y));
    let input: Box<dyn InputTrait> = Box::new(InputMacroquad);
    let interaction = interact(rect, &input);
    (rect, interaction)
}

pub fn render_plus(rect: Rect, theme: &Theme, interaction: Interaction) {
    let state_style = STYLE.choose(interaction);
    draw_rect(rect, state_style.bg_color);
    draw_panel_border(rect, state_style);
    render_vert(rect, theme, state_style, rect.size());
    render_horiz(rect, theme, state_style, rect.size());
}

pub fn render_minus(rect: Rect, theme: &Theme, interaction: Interaction) {
    let state_style = STYLE.choose(interaction);
    draw_rect(rect, state_style.bg_color);
    draw_panel_border(rect, state_style);
    render_horiz(rect, theme, state_style, rect.size());
}

fn render_horiz(rect: Rect, theme: &Theme, state_style: &StateStyle, size: Vec2) {
    let from = vec2(size.x * PLUS_MINUS_PAD, size.y * 0.5);
    let to = vec2(size.x * PLUS_MINUS_PAD_END, size.y * 0.5);
    render_from_to(rect, theme, state_style, from, to);
}

fn render_vert(rect: Rect, theme: &Theme, state_style: &StateStyle, size: Vec2) {
    let from = vec2(size.x * 0.5, size.y * PLUS_MINUS_PAD);
    let to = vec2(size.x * 0.5, size.y * PLUS_MINUS_PAD_END);
    render_from_to(rect, theme, state_style, from, to);
}

fn render_from_to(rect: Rect, theme: &Theme, state_style: &StateStyle, from: Vec2, to: Vec2) {
    let from = rect.point() + from;
    let to = rect.point() + to;
    let thickness = theme.small_margin() * PLUS_MINUS_THICKNESS;
    draw_line_thickness(from, to, thickness, state_style.text_color);
}
