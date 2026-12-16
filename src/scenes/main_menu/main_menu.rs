use crate::scenes::main_menu::campaign::Campaign;
use crate::scenes::main_menu::exit;
use crate::scenes::main_menu::options_button::{Options, pinpoint_animation_stage};
use crate::theme::{Theme, new_text, new_text_internal};
use crate::{
    AnyError, BACKGROUND, FAILING, HOVERED_CELL, NextStage, STATIC_RAIL, STYLE, SUCCESS,
    USER_FIX_MARKER, new_layout,
};
use juquad::draw::to_rect;
use juquad::input::input_macroquad::InputMacroquad;
use juquad::input::input_trait::InputTrait;
use juquad::interpolation::{Interpolation, smoother};
use juquad::widgets::Style;
use juquad::widgets::Widget;
use juquad::widgets::anchor::{Anchor, Horizontal, Vertical};
use juquad::widgets::text::TextRect;
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Color, Rect, Vec2, clear_background, next_frame, screen_height, screen_width, vec2,
};

pub const MAIN_MENU_CAMPAIGN_STYLE: Style = get_main_menu_style(SUCCESS);
pub const MAIN_MENU_OPTIONS_STYLE: Style = get_main_menu_style(USER_FIX_MARKER);
pub const MAIN_MENU_EXIT_STYLE: Style = get_main_menu_style(FAILING);
const ANIMATION_DURATION: f32 = 0.3
    // * 10.0
;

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

pub enum Transition {
    MainMenu,
    FromMainMenuToOptions(f32), // from 0 to 1
    Options,
    FromOptionsToMainMenu(f32), // from 0 to 1
    Campaign,
    FromMainMenuToCampaign(f32), // from 0 to 1
    FromCampaignToMainMenu(f32), // from 0 to 1
                                 // Queue(Vec<Transition>), // TODO would this be good? if a user can queue a lot is that perceived as a bug?
}

pub async fn main_menu(
    options: Option<Options>,
    campaign: Option<Campaign>,
    transition: Option<Transition>,
    theme: &mut Theme,
) -> Result<NextStage, AnyError> {
    let input: Box<dyn InputTrait> = Box::new(InputMacroquad);
    // let mut previous_screen = Vec2::default();
    let mut previous_time = now();

    let mut options = options.unwrap_or_default();
    let mut campaign = campaign.unwrap_or_default();
    let mut exit_elapsed = 0.0;

    let mut transition = transition.unwrap_or(Transition::MainMenu);
    loop {
        let current_time = now();
        let delta_time = current_time - previous_time;
        let screen = vec2(screen_width(), screen_height());
        theme.layout = new_layout(screen.x, screen.y);

        update_transition(delta_time, &mut transition);
        if let Transition::Options = transition {
            return Ok(NextStage::Options {
                options: Some(options),
            });
        } else if let Transition::Campaign = transition {
            return Ok(NextStage::LevelSelector {
                campaign: Some(campaign),
            });
        }
        let (options_rect, campaign_rect, exit_rect) = compute_layout(screen, &transition, theme);

        Options::update_layout(options_rect, &theme, &mut options);
        Campaign::update_layout(campaign_rect, &mut campaign);
        // previous_screen = screen;

        clear_background(BACKGROUND);
        // draw_rect(panel, DARKGRAY);

        ////////////////////// options
        let interaction = Options::interact(delta_time, &input, &theme, &mut options);
        if interaction.is_pressed() {
            transition = match transition {
                Transition::MainMenu => Transition::FromMainMenuToOptions(0.0),
                Transition::FromMainMenuToOptions(t) => Transition::FromOptionsToMainMenu(1.0 - t),
                Transition::Options | Transition::Campaign => {
                    panic!("logic error");
                }
                Transition::FromOptionsToMainMenu(t) => Transition::FromMainMenuToOptions(1.0 - t),
                Transition::FromMainMenuToCampaign(_) | Transition::FromCampaignToMainMenu(_) => {
                    Transition::FromMainMenuToOptions(0.0)
                }
            }
        }
        Options::render(interaction, &theme, &options);

        ////////////////// campaign
        let interaction = Campaign::interact(&input, theme, &mut campaign);
        if interaction.is_pressed() {
            transition = match transition {
                Transition::MainMenu => Transition::FromMainMenuToCampaign(0.0),
                Transition::FromMainMenuToCampaign(t) => {
                    Transition::FromCampaignToMainMenu(1.0 - t)
                }
                Transition::Options | Transition::Campaign => {
                    panic!("logic error");
                }
                Transition::FromCampaignToMainMenu(t) => {
                    Transition::FromMainMenuToCampaign(1.0 - t)
                }
                Transition::FromMainMenuToOptions(_) | Transition::FromOptionsToMainMenu(_) => {
                    Transition::FromMainMenuToCampaign(0.0)
                }
            }
        }
        Campaign::render(interaction, &theme, &campaign);

        ////////////////////// exit
        let interaction = exit::interact(delta_time, exit_rect, &input, theme, &mut exit_elapsed);
        if interaction.is_clicked() || is_key_pressed(KeyCode::Escape) {
            return Ok(NextStage::Quit);
        }
        exit::render(interaction, exit_rect, &theme, &mut exit_elapsed);

        /////////////////////// handling other keyboard events
        if is_key_pressed(KeyCode::P) {
            let (start, end, f) =
                pinpoint_animation_stage(&options.julia_positions, options.animation_duration);
            println!(
                "animation position {}, between {} and {}, at {}",
                options.animation, start, end, f
            );
        }
        if is_key_pressed(KeyCode::R) {
            return Ok(NextStage::new_main_menu());
        }
        previous_time = current_time;
        next_frame().await;
    }
}

fn update_transition(delta_time: f64, transition: &mut Transition) {
    match transition {
        Transition::MainMenu => {}
        Transition::Options => {}
        Transition::Campaign => {}
        Transition::FromMainMenuToOptions(t) => {
            *t += delta_time as f32 / ANIMATION_DURATION;
            if *t >= 1.0 {
                *transition = Transition::Options;
            }
        }
        Transition::FromOptionsToMainMenu(t) => {
            *t += delta_time as f32 / ANIMATION_DURATION;
            if *t >= 1.0 {
                *transition = Transition::MainMenu;
            }
        }
        Transition::FromMainMenuToCampaign(t) => {
            *t += delta_time as f32 / ANIMATION_DURATION;
            if *t >= 1.0 {
                *transition = Transition::Campaign;
            }
        }
        Transition::FromCampaignToMainMenu(t) => {
            *t += delta_time as f32 / ANIMATION_DURATION;
            if *t >= 1.0 {
                *transition = Transition::MainMenu;
            }
        }
    }
}

fn compute_layout(screen: Vec2, transition: &Transition, theme: &Theme) -> (Rect, Rect, Rect) {
    let (mm_options_rect, mm_campaign_rect, mm_exit_rect) = compute_main_menu_layout(screen, theme);
    let o_options_rect = compute_options_layout(screen, theme);
    let c_campaign_rect = compute_campaign_layout_reuse(screen, mm_options_rect.size(), theme);
    let smooth_func = smoother;
    match transition {
        Transition::MainMenu => (mm_options_rect, mm_campaign_rect, mm_exit_rect),
        Transition::FromMainMenuToOptions(t) => {
            let diff = o_options_rect.point() - mm_options_rect.point();
            let interp = Interpolation::new(vec2(0.0, 0.0), diff).at(smooth_func(*t));
            (
                mm_options_rect.offset(interp),
                mm_campaign_rect.offset(interp),
                mm_exit_rect.offset(interp),
            )
        }
        Transition::FromOptionsToMainMenu(t) => {
            let diff = o_options_rect.point() - mm_options_rect.point();
            let interp = Interpolation::new(diff, vec2(0.0, 0.0)).at(smooth_func(*t));
            (
                mm_options_rect.offset(interp),
                mm_campaign_rect.offset(interp),
                mm_exit_rect.offset(interp),
            )
        }
        Transition::Options => {
            panic!("logic error");
        }
        Transition::Campaign => {
            panic!("logic error");
        }
        Transition::FromMainMenuToCampaign(t) => {
            let diff = c_campaign_rect.point() - mm_campaign_rect.point();
            let interp = Interpolation::new(vec2(0.0, 0.0), diff).at(smooth_func(*t));
            let interp_size = Interpolation::new(mm_campaign_rect.size(), c_campaign_rect.size());
            let campaign_size = interp_size.at(smooth_func(*t));

            (
                mm_options_rect.offset(interp),
                to_rect(mm_campaign_rect.offset(interp).point(), campaign_size),
                mm_exit_rect.offset(interp),
            )
        }
        Transition::FromCampaignToMainMenu(t) => {
            let diff = c_campaign_rect.point() - mm_campaign_rect.point();
            let interp = Interpolation::new(diff, vec2(0.0, 0.0)).at(smooth_func(*t));
            let interp_size = Interpolation::new(c_campaign_rect.size(), mm_campaign_rect.size());
            let campaign_size = interp_size.at(smooth_func(*t));
            (
                mm_options_rect.offset(interp),
                to_rect(mm_campaign_rect.offset(interp).point(), campaign_size),
                mm_exit_rect.offset(interp),
            )
        }
    }
}

const OPTIONS_SIZE_COEF: Vec2 = vec2(0.3, 1.0);
const CAMPAIGN_SIZE_COEF: Vec2 = vec2(1.0, 0.8);
const CAMPAIGN_SMALL_SIZE_COEF: Vec2 = vec2(0.9, 0.2);

fn compute_main_menu_layout(screen: Vec2, theme: &Theme) -> (Rect, Rect, Rect) {
    let button_margin = theme.menu_button_margin();
    let panel_size = get_panel_size(screen, button_margin);
    let panel_pos = vec2(screen.x * 0.5 - panel_size.x * 0.5, button_margin);
    let panel = round_rect(to_rect(panel_pos, panel_size));

    let options_anchor = Anchor::from_right(panel, Vertical::Center, Vec2::default());
    let options_rect = options_anchor.get_rect(panel.size() * OPTIONS_SIZE_COEF);
    let options_rect = round_rect(options_rect);

    let campaign_anchor = Anchor::from_top(panel, Horizontal::Left, Vec2::default());
    let campaign_size = vec2(
        panel.size().x - options_rect.w - button_margin,
        panel.size().y,
    ) * CAMPAIGN_SIZE_COEF;
    let campaign_rect = round_rect(campaign_anchor.get_rect(campaign_size));

    let exit_anchor = Anchor::below(campaign_rect, Horizontal::Left, button_margin);
    let exit_size = vec2(
        campaign_rect.w,
        panel.size().y - button_margin - campaign_rect.h,
    );
    let exit_rect = round_rect(exit_anchor.get_rect(exit_size));
    (options_rect, campaign_rect, exit_rect)
}

fn get_panel_size(screen: Vec2, button_margin: f32) -> Vec2 {
    Vec2::splat(screen.x.min(screen.y)) - 2.0 * button_margin
}

pub fn round_rect(rect: Rect) -> Rect {
    let x = rect.x.round();
    let y = rect.y.round();
    let w = (rect.x + rect.w).round() - x;
    let h = (rect.y + rect.h).round() - y;
    Rect { x, y, w, h }
}

pub fn compute_options_layout(screen: Vec2, theme: &Theme) -> Rect {
    let button_margin = theme.menu_button_margin();
    let panel_size = get_panel_size(screen, button_margin);

    let options_anchor = Anchor::top_left(button_margin, button_margin);
    let options_size = panel_size * OPTIONS_SIZE_COEF;
    let options_rect = round_rect(options_anchor.get_rect(options_size));
    options_rect
}

pub fn compute_campaign_layout(screen: Vec2, theme: &Theme) -> Rect {
    let o_options_rect = compute_options_layout(screen, theme);
    let c_campaign_rect = compute_campaign_layout_reuse(screen, o_options_rect.size(), theme);
    c_campaign_rect
}
pub fn compute_campaign_layout_reuse(screen: Vec2, options_size: Vec2, theme: &Theme) -> Rect {
    let text_rect = get_campaign_text_rect(screen, theme);
    // let campaign_size =
    //     vec2(panel_size.x - options_size.x - button_margin, panel_size.y) * CAMPAIGN_SMALL_SIZE_COEF;
    // let campaign_rect = round_rect(campaign_anchor.get_rect(campaign_size));

    text_rect.rect()
}

pub fn get_campaign_text_rect(screen: Vec2, theme: &Theme) -> TextRect {
    let button_margin = theme.menu_button_margin();
    // let panel_size = get_panel_size(screen, button_margin);

    let anchor = Anchor::bottom_right_v(screen - Vec2::splat(button_margin));
    let campaign_text = new_text_internal(
        "CAMPAIGN",
        anchor,
        2.0,
        &theme.layout,
        Some(&theme.resources.title_font),
    );
    campaign_text
}
