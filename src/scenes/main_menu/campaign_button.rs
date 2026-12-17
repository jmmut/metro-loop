use crate::scenes::main_menu::campaign_button;
use crate::scenes::main_menu::main_menu::MAIN_MENU_CAMPAIGN_STYLE;
use crate::theme::{Theme, new_text_internal, render_text};
use crate::{BACKGROUND, TRANSPARENT};
use juquad::draw::{draw_rect, draw_rect_lines};
use juquad::input::input_trait::InputTrait;
use juquad::widgets::anchor::{Anchor, Horizontal};
use juquad::widgets::{Interaction, StateStyle, Widget};
use macroquad::color::WHITE;
use macroquad::math::{Rect, vec2};
use macroquad::prelude::{DrawTextureParams, Image, Texture2D, draw_texture_ex};

pub struct Campaign {
    rect: Rect,
    font_size_coef: f32,
    image: Image,
    sample: f64,
}
impl Default for Campaign {
    fn default() -> Self {
        Campaign::new()
    }
}
impl Campaign {
    pub fn new() -> Self {
        Self {
            rect: Rect::default(),
            image: Image::gen_image_color(1, 1, BACKGROUND),
            sample: 0.5_f64,
            font_size_coef: 1.0,
        }
    }
    pub fn rect(&self) -> Rect {
        self.rect
    }
    pub fn update_layout(campaign_rect: Rect, font_size_coef: f32, campaign: &mut Campaign) {
        if campaign_rect.size() != campaign.rect.size() {
            campaign.image = Image::gen_image_color(campaign_rect.w as u16, 1, WHITE);
        }
        campaign.rect = campaign_rect;
        campaign.font_size_coef = font_size_coef;
    }
    pub fn interact(
        input: &Box<dyn InputTrait>,
        theme: &Theme,
        campaign: &mut Campaign,
    ) -> Interaction {
        campaign_button::interact(
            campaign.rect,
            &input,
            theme,
            &mut campaign.sample,
            &mut campaign.image,
        )
    }
    pub fn render(interaction: Interaction, theme: &Theme, campaign: &Campaign) {
        render(
            interaction,
            &campaign.image,
            campaign.rect,
            campaign.font_size_coef,
            theme,
        )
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
    if (interaction.is_hovered() || interaction.is_down()) && theme.preferences.texture_animations {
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

fn render(
    interaction: Interaction,
    campaign_image: &Image,
    campaign_rect: Rect,
    font_size_coef: f32,
    theme: &Theme,
) {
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
    // let button_margin_v = Vec2::splat(theme.menu_button_margin());
    let no_pad = vec2(0.0, 0.0);
    // let anchor = Anchor::from_top(campaign_rect, Horizontal::Left, button_margin_v);
    let anchor = Anchor::from_top(campaign_rect, Horizontal::Left, no_pad);
    let mut campaign_text = new_text_internal(
        "CAMPAIGN",
        anchor,
        font_size_coef,
        &theme.layout,
        Some(&theme.resources.title_font),
    );
    // let pad = vec2(0.0, 0.5);
    // let mut campaign_text = new_text_pad(
    //     "CAMPAIGN",
    //     anchor,
    //     2.0 * theme.font_size(),
    //     Some(&theme.resources.title_font),
    //     pad,
    //     mq_measure_text,
    // );
    let text_height_repetition = campaign_text.rect().h - theme.font_size() * 1.5;
    let times =
        ((campaign_rect.h - theme.menu_button_margin()) / text_height_repetition).floor() as i32;
    let mut text_color = state_style.text_color;
    for i in 0..times {
        render_text(
            &campaign_text,
            &StateStyle {
                bg_color: TRANSPARENT,
                text_color,
                border_color: TRANSPARENT,
            },
        );
        if i == 0 {
            text_color.a = 0.5;
        }
        text_color.a *= 0.7;
        campaign_text.rect.y += text_height_repetition;
    }
}
