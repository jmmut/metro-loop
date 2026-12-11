use crate::scenes::play::reset_render_target;
use crate::shaders::{ASPECT_NAME, POSITION_NAME};
use crate::theme::Theme;
use crate::{
    AnyError, BACKGROUND, FAILING, NextStage, STYLE, SUCCESS, USER_FIX_MARKER, new_layout,
};
use juquad::SizeInPixels2d;
use juquad::draw::{draw_rect, draw_rect_lines, to_rect};
use juquad::input::input_macroquad::InputMacroquad;
use juquad::input::input_trait::InputTrait;
use juquad::widgets::anchor::{Anchor, Horizontal, Vertical};
use juquad::widgets::button::Button;
use juquad::widgets::{Style, interact};
use macroquad::camera::{Camera2D, set_camera, set_default_camera};
use macroquad::color::WHITE;
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::material::{gl_use_default_material, gl_use_material};
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Color, RenderTarget, Vec2, clear_background, draw_texture, next_frame, screen_height,
    screen_width, vec2,
};
use std::f32::consts::PI;

const MAIN_MENU_CAMPAIGN_STYLE: Style = get_main_menu_style(SUCCESS);
const MAIN_MENU_OPTIONS_STYLE: Style = get_main_menu_style(USER_FIX_MARKER);
const MAIN_MENU_EXIT_STYLE: Style = get_main_menu_style(FAILING);
const JULIA_POS: Vec2 = vec2(-0.08827681, 0.8681079);

const fn get_main_menu_style(color: Color) -> Style {
    let mut style = STYLE;
    style.hovered.text_color = BACKGROUND;
    style.hovered.bg_color = color;
    style.hovered.border_color = color;
    style.pressed.text_color = BACKGROUND;
    style.pressed.bg_color = color;
    style.pressed.border_color = color;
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
    let mut screen = vec2(screen_width(), screen_height());
    let mut panel_size = Vec2::splat(screen.x.min(screen.y)) - 2.0 * theme.button_margin();
    let mut julia_texture = if theme.preferences.bands {
        let options_size = get_options_size(panel_size);
        Some(reset_render_target(options_size, 1.0))
    } else {
        None
    };
    let mut animate = false;
    let mut animation = Vec2::default();
    let mut previous_time = now();
    let mut animation_duration = 0.0;
    loop {
        let current_time = now();
        let new_screen = vec2(screen_width(), screen_height());
        if new_screen != screen {
            screen = new_screen;
            theme.layout = new_layout(screen.x, screen.y);
            panel_size = Vec2::splat(screen.x.min(screen.y)) - 2.0 * theme.button_margin();
            julia_texture = if theme.preferences.bands {
                let options_size = get_options_size(panel_size);
                Some(reset_render_target(options_size, 1.0))
            } else {
                None
            };
        }
        let panel_size = Vec2::splat(screen.x.min(screen.y)) - 2.0 * theme.button_margin();
        let panel_pos = vec2(screen.x * 0.5 - panel_size.x * 0.5, theme.button_margin());
        let panel = to_rect(panel_pos, panel_size);

        if let Some(texture) = &julia_texture {
            update_texture(
                &texture,
                animate,
                previous_time,
                current_time,
                panel_size,
                &theme,
                &mut animation,
                &mut animation_duration,
            );
        }

        clear_background(BACKGROUND);
        // draw_rect(panel, DARKGRAY);

        let button_margin = panel_size.x * 0.02;

        let options_anchor = Anchor::from_right(panel, Vertical::Center, Vec2::default());
        let options_rect = options_anchor.get_rect(get_options_size(panel.size()));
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
                state_style.border_color,
            )
        } else {
            draw_rect(options_rect, state_style.bg_color);
        }
        draw_rect_lines(options_rect, 2.0, state_style.border_color);

        let campaign_anchor = Anchor::from_top(panel, Horizontal::Left, Vec2::default());
        let campaign_rect = campaign_anchor.get_rect(vec2(
            panel.size().x - options_rect.w - button_margin,
            panel.size().y * 0.8,
        ));
        let interaction = interact(campaign_rect, &input);
        if interaction.is_clicked() {
            return Ok(NextStage::LevelSelector);
        }
        let state_style = MAIN_MENU_CAMPAIGN_STYLE.choose(interaction);
        draw_rect(campaign_rect, state_style.bg_color);
        draw_rect_lines(campaign_rect, 2.0, state_style.border_color);

        let exit_anchor = Anchor::below(campaign_rect, Horizontal::Left, button_margin);
        let exit_rect = exit_anchor.get_rect(vec2(
            campaign_rect.w,
            panel.size().y - button_margin - campaign_rect.h,
        ));
        let interaction = interact(exit_rect, &input);
        if interaction.is_clicked() {
            return Ok(NextStage::Quit);
        }
        let state_style = MAIN_MENU_EXIT_STYLE.choose(interaction);
        draw_rect(exit_rect, state_style.bg_color);
        draw_rect_lines(exit_rect, 2.0, state_style.border_color);
        // let anchor = Anchor::center_v(panel.center());
        // let labels = new_button_group_generic(
        //     theme,
        //     LabelGroup {
        //         font_size: 1.5,
        //         anchor,
        //         pad_x: Some(theme.button_margin() * 4.0),
        //         ..labels_from_theme(theme)
        //     },
        // );
        // let mut buttons: Buttons = labels.create(["CAMPAIGN", "OPTIONS", "QUIT"]).into();
        //
        // if buttons.campaign.interact().is_clicked() {
        //     return Ok(NextStage::LevelSelector);
        // }
        // if buttons.options.interact().is_clicked() {
        //     return Ok(NextStage::Options);
        // }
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

fn update_texture(
    texture: &RenderTarget,
    animate: bool,
    previous_time: f64,
    current_time: f64,
    panel_size: Vec2,
    theme: &Theme,
    animation: &mut Vec2,
    animation_duration: &mut f64,
) {
    if animate {
        *animation_duration += current_time - previous_time;
        *animation_duration = *animation_duration % 10000.0;
        let t = *animation_duration;
        let t = (t % 10000.0 * 0.01) as f32;
        let revolutions = 2.0 * PI;
        let t = t * revolutions;
        *animation = vec2((14.0 * t).sin(), (15.0 * t).sin()) * 0.01;
    }

    let shader = &theme.resources.shaders.julia;
    set_camera(&Camera2D {
        target: texture.texture.size() * 0.5,
        zoom: vec2(2.0, 2.0) / texture.texture.size(),
        render_target: Some(texture.clone()),
        ..Default::default()
    });
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    gl_use_material(&shader);
    shader.set_uniform(POSITION_NAME, JULIA_POS + *animation);
    let options_size = get_options_size(panel_size);
    shader.set_uniform(ASPECT_NAME, options_size.x / options_size.y);
    draw_rect(to_rect(vec2(0.0, 0.0), texture.texture.size()), WHITE);
    gl_use_default_material();
    set_default_camera();
}

fn get_options_size(panel_size: SizeInPixels2d) -> Vec2 {
    panel_size * vec2(0.3, 1.0)
}
