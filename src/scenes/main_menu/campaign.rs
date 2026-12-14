use crate::scenes::main_menu::campaign;
use crate::scenes::main_menu::main_menu::MAIN_MENU_CAMPAIGN_STYLE;
use crate::scenes::play::new_text_pad;
use crate::theme::{Theme, render_text};
use crate::{BACKGROUND, TRANSPARENT};
use juquad::draw::{draw_rect, draw_rect_lines};
use juquad::input::input_trait::InputTrait;
use juquad::lazy::text::mq_measure_text;
use juquad::widgets::anchor::{Anchor, Horizontal};
use juquad::widgets::{Interaction, StateStyle, Widget};
use macroquad::color::WHITE;
use macroquad::material::{gl_use_default_material, gl_use_material};
use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::{DrawTextureParams, Image, Texture2D, draw_texture_ex};
use crate::shaders::{FILL_COLOR_NAME, TEXTURE_POS_NAME, TEXTURE_SIZE_NAME};

pub struct Campaign {
    rect: Rect,
    image: Image,
    sample: f64,
}

impl Campaign {
    pub fn new() -> Self {
        let rect = Rect::default();
        let image = Image::gen_image_color(1, 1, BACKGROUND);
        let sample = 0.5_f64;
        Self {
            rect,
            image,
            sample,
        }
    }
    pub fn update_layout(campaign_rect: Rect, campaign: &mut Campaign) {
        if campaign_rect.size() != campaign.rect.size() {
            campaign.image = Image::gen_image_color(campaign_rect.w as u16, 1, WHITE);
        }
        campaign.rect = campaign_rect;
    }
    pub fn interact(
        input: &Box<dyn InputTrait>,
        theme: &Theme,
        campaign: &mut Campaign,
    ) -> Interaction {
        campaign::interact(
            campaign.rect,
            &input,
            theme,
            &mut campaign.sample,
            &mut campaign.image,
        )
    }
    pub fn render(interaction: Interaction, theme: &Theme, campaign: &Campaign) {
        render(interaction, &campaign.image, campaign.rect, theme)
    }
}

fn interact(
    campaign_rect: Rect,
    input: &Box<dyn InputTrait>,
    theme: &Theme,
    sample: &mut f64,
    campaign_image: &mut Image,
) -> Interaction {
    let phi = (1.0 + 5.0_f64.sqrt()) * 0.5;
    let interaction = juquad::widgets::interact(campaign_rect, &input);
    if interaction.is_hovered() && theme.preferences.texture_animations {
        let pixels = campaign_image.get_image_data_mut();
        for pixel in pixels {
            pixel[0] = pixel[0].max(1) - 1;
            pixel[1] = pixel[1].max(1) - 1;
            pixel[2] = pixel[2].max(1) - 1;
        }
        let pixel_x =
            (campaign_image.width as f32 * *sample as f32) as u32 % campaign_image.width as u32;
        campaign_image.set_pixel(pixel_x, 0, WHITE);
        *sample = (*sample + phi).fract();
    }
    interaction
}

fn render(interaction: Interaction, campaign_image: &Image, campaign_rect: Rect, theme: &Theme) {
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
    let button_margin_v = Vec2::splat(theme.menu_button_margin());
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
    let times =
        ((campaign_rect.h - theme.menu_button_margin()) / text_height_repetition).floor() as i32;
    let mut color = state_style.text_color;
    for i in 0..times {
        if i == 0 {
            let shader = &theme.resources.shaders.outline;
            gl_use_material(shader);
            shader.set_uniform(FILL_COLOR_NAME, state_style.text_color);
            render_text(
                &campaign_text,
                &StateStyle {
                    bg_color: TRANSPARENT,
                    text_color: state_style.border_color,
                    border_color: TRANSPARENT,
                },
            );
            gl_use_default_material();
        } else {
            render_text(
                &campaign_text,
                &StateStyle {
                    bg_color: TRANSPARENT,
                    text_color: color,
                    border_color: TRANSPARENT,
                },
            );
        }
        if i == 0 {
            color.a = 0.5;
        }
        color.a *= 0.7;
        campaign_text.rect.y += text_height_repetition;
    }
}
