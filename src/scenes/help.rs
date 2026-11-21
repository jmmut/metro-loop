use crate::theme::{
    Theme, labels_from_theme, new_button, new_button_group_generic, new_text, render_button,
    render_disablable_button, render_text,
};
use crate::{AnyError, BACKGROUND, NextStage, PANEL_BACKGROUND, TEXT_STYLE, new_layout};
use juquad::draw::draw_rect;
use juquad::widgets::Widget;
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
    let mut page = 0;
    let pages: Vec<()> = Vec::new(); // TODO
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
        let mut previous_disabled = page == 0;

        let anchor = Anchor::rightwards(title.rect(), Vertical::Center, theme.button_margin());
        let next = new_button("NEXT", anchor, theme);
        let mut next_disabled = page >= pages.len();

        let mut ui = Ui {
            title,
            resume,
            previous,
            next,
        };

        if !previous_disabled && ui.previous.interact().is_clicked() {
            page -= 1;
        }

        if !next_disabled && ui.next.interact().is_clicked() {
            page += 1;
        }

        if is_key_pressed(KeyCode::Escape) || ui.resume.interact().is_clicked() {
            return Ok(NextStage::Play);
        }

        render_text(&ui.title, &TEXT_STYLE);
        render_disablable_button(&ui.next, next_disabled);
        render_disablable_button(&ui.previous, previous_disabled);
        render_button(&ui.resume);

        next_frame().await;
    }
}
