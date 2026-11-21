use juquad::widgets::Widget;
use crate::theme::{labels_from_theme, new_button, new_button_group_generic, render_button, Theme, new_text, render_text};
use crate::{new_layout, AnyError, NextStage, BACKGROUND, PANEL_BACKGROUND, TEXT_STYLE};
use juquad::draw::draw_rect;
use juquad::widgets::anchor::{Anchor, Horizontal, Vertical};
use juquad::widgets::button::Button;
use juquad::widgets::button_group::LabelGroup;
use juquad::widgets::text::TextRect;
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::math::{Rect, Vec2};
use macroquad::prelude::{clear_background, next_frame, screen_height, screen_width, vec2};

pub struct Ui {
    title: TextRect,
    resume: Button,
    previous: Button,
    next: Button,
}

pub async fn help(theme: &mut Theme) -> Result<NextStage, AnyError> {
    let mut screen = vec2(screen_width(), screen_height());
    loop {
        let new_screen = vec2(screen_width(), screen_height());
        if new_screen != screen {
            screen = new_screen;
            theme.layout = new_layout(screen.x, screen.y);
        }
        let panel = Rect::new(
            theme.grid_pad(),
            theme.grid_pad(),
            screen.x - 2.0 * theme.grid_pad(),
            screen.y - 2.0 * theme.grid_pad(),
        );
        clear_background(BACKGROUND);
        draw_rect(panel, PANEL_BACKGROUND);
        
        let button_margin = Vec2::splat(theme.button_margin());
        let anchor = Anchor::from_bottom(panel, Horizontal::Center, button_margin);
        let resume = new_button("RESUME", anchor, theme);
        
        let anchor = Anchor::from_top(panel, Horizontal::Center, button_margin);
        let title = new_text("HELP", anchor, 1.0, theme);
        
        let anchor = Anchor::leftwards(title.rect(), Vertical::Center, theme.button_margin());
        let previous = new_button("PREVIOUS", anchor, theme);
        let anchor = Anchor::rightwards(title.rect(), Vertical::Center, theme.button_margin());
        let next = new_button("NEXT", anchor, theme);
        
        let mut ui = Ui {title, resume, previous, next};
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
        if is_key_pressed(KeyCode::Escape) || ui.resume.interact().is_clicked() {
            return Ok(NextStage::Play);
        }

        render_text(&ui.title, &TEXT_STYLE);
        render_button(&ui.previous);
        render_button(&ui.next);
        render_button(&ui.resume);
        
        next_frame().await;
    }
}
