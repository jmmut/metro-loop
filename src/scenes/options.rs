use crate::slider::Slider;
use crate::theme::{
    Theme, labels_from_theme, new_button, new_button_group_direction, new_text_group,
    new_text_group_generic, render_button, render_text,
};
use crate::{new_layout, AnyError, NextStage, BACKGROUND, PANEL_BACKGROUND, STYLE, SUCCESS_DARK, TEXT_STYLE, SUCCESS};
use juquad::draw::{draw_rect, draw_rect_lines};
use juquad::lazy::text::mq_measure_text;
use juquad::widgets::{interact, Widget, Interaction, StateStyle};
use juquad::widgets::anchor::{Anchor, Horizontal, Vertical};
use juquad::widgets::button_group;
use juquad::widgets::button_group::LabelGroup;
use juquad::widgets::text::TextRect;
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::math::Rect;
use macroquad::prelude::{clear_background, draw_line, next_frame, screen_height, screen_width, vec2, TextDimensions, Vec2};
use std::ops::{Add, Sub};
use juquad::elm::button::Button;
use juquad::input::input_macroquad::InputMacroquad;
use juquad::input::input_trait::InputTrait;
use juquad::widgets::button::draw_panel_border;
use crate::render::{draw_line_thickness, draw_line_v};
use crate::scenes::help::virtual_rect;

const PLUS_MINUS_THICKNESS: f32 = 0.75;

pub async fn options(theme: &mut Theme) -> Result<NextStage, AnyError> {
    let mut screen = vec2(screen_width(), screen_height());
    let mut volume = change_volume(theme, vec2(0.0, 0.0));
    loop {
        let new_screen = vec2(screen_width(), screen_height());
        if new_screen != screen {
            screen = new_screen;
            theme.layout = new_layout(screen.x, screen.y);
            volume = change_volume(theme, vec2(0.0, 0.0));
        }
        let panel = Rect::new(
            theme.grid_pad(),
            theme.grid_pad(),
            screen.x - 2.0 * theme.grid_pad(),
            screen.y - 2.0 * theme.grid_pad(),
        );

        clear_background(BACKGROUND);
        draw_rect(panel, PANEL_BACKGROUND);

        let point = vec2(panel.center().x, panel.y + theme.button_margin());

        let current = theme.font_size();
        let font_size_str = format!("font size: {}", current);
        let current = theme.preferred_rows();
        let rows_str = format!("Rows in procedural levels: {}", current);
        let current = theme.preferred_columns();
        let columns_str = format!("Columns in procedural levels: {}", current);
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
        let [font_size_text, rows_text, columns_text, volume_text] =
            group.create([font_size_str, rows_str, columns_str, volume_str]);

        change_font_ui(theme, &font_size_text);
        change_rows(theme, &rows_text);
        change_columns(theme, &columns_text);
        interact_volume(&mut volume, theme, volume_text);

        let anchor_point = vec2(panel.center().x, panel.bottom() - theme.button_margin());

        let mut back = new_button("MENU", Anchor::bottom_center_v(anchor_point), theme);
        if is_key_pressed(KeyCode::Escape) || back.interact().is_clicked() {
            return Ok(NextStage::MainMenu);
        }
        render_button(&back);
        next_frame().await
    }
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
    let text = format!("Rows in procedural levels: {}", current);
    let new = inc_dec(theme, text_rect, current, 1);
    let new = new.clamp(4, 50);
    *theme.preferred_rows_mut() = new;
}
fn change_columns(theme: &mut Theme, text_rect: &TextRect) {
    let current = theme.preferred_columns();
    let text = format!("Columns in procedural levels: {}", current);
    let new = inc_dec(theme, text_rect, current, 1);
    let new = new.clamp(3, 51);
    *theme.preferred_columns_mut() = new;
}
fn change_volume(theme: &mut Theme, anchor_point: Vec2) -> Slider {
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
    let input: Box<dyn InputTrait> = Box::new(InputMacroquad);
    let previous_rect = virtual_rect(Anchor::rightwards(title.rect(), Vertical::Center, theme.cell_pad()));

    let (rect_minus, decrease) = next(title, &input, previous_rect);
    let (rect_plus, increase) = next(title, &input, rect_minus);
    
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

fn next(title: &TextRect, input: &Box<dyn InputTrait>, previous_rect: Rect) -> (Rect, Interaction) {
    let anchor = Anchor::rightwards(previous_rect, Vertical::Center, 0.0);
    let rect = anchor.get_rect(Vec2::splat(title.size().y));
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
    let left = rect.point() + vec2(size.x * 0.25, size.y * 0.5);
    let right = rect.point() + vec2(size.x * 0.75, size.y * 0.5);
    draw_line_thickness(left, right, theme.cell_pad() * PLUS_MINUS_THICKNESS, state_style.text_color);
}

fn render_vert(rect: Rect, theme: &Theme, state_style: &StateStyle, size: Vec2) {
    let top = rect.point() + vec2(size.x * 0.5, size.y * 0.25);
    let bottom = rect.point() + vec2(size.x * 0.5, size.y * 0.75);
    draw_line_thickness(top, bottom, theme.cell_pad() * PLUS_MINUS_THICKNESS, state_style.text_color);
}