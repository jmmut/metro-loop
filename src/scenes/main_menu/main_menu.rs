use crate::level_history::GameTrack;
use crate::scenes::level_selector::{
    compute_levels_grid_layout, draw_levels, get_levels_grid_dimension,
};
use crate::scenes::main_menu::campaign_button::Campaign;
use crate::scenes::main_menu::exit_button;
use crate::scenes::main_menu::options_button::{Options, pinpoint_animation_stage};
use crate::scenes::options::{compute_options_panel, create_volume_slider, render_options};
use crate::theme::{Theme, new_layout};
use crate::{
    AnyError, BACKGROUND, FAILING, HOVERED_CELL, NextStage, STATIC_RAIL, STYLE, SUCCESS,
    USER_FIX_MARKER,
};
use juquad::draw::to_rect;
use juquad::input::input_macroquad::InputMacroquad;
use juquad::input::input_trait::InputTrait;
use juquad::interpolation::{Interpolation, smoother};
use juquad::widgets::Style;
use juquad::widgets::anchor::{Anchor, Horizontal, Vertical};
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Color, Rect, Vec2, clear_background, next_frame, screen_height, screen_width, vec2,
};

pub const MAIN_MENU_CAMPAIGN_STYLE: Style = get_main_menu_style(SUCCESS);
pub const MAIN_MENU_OPTIONS_STYLE: Style = get_main_menu_style(USER_FIX_MARKER);
pub const MAIN_MENU_EXIT_STYLE: Style = get_main_menu_style(FAILING);
const ANIMATION_DURATION: f32 = 0.4
    // * 5.0
;

const OPTIONS_SIZE_COEF: Vec2 = vec2(0.3, 1.0);
const CAMPAIGN_SIZE_COEF: Vec2 = vec2(1.0, 0.8);
// const CAMPAIGN_SMALL_SIZE_COEF: Vec2 = vec2(0.9, 0.2);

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

#[derive(Debug)]
pub enum Transition {
    MainMenu,
    Options,
    FromMainMenuToOptions(f32), // from 0 to 1
    FromOptionsToMainMenu(f32), // from 0 to 1
    Campaign,
    FromMainMenuToCampaign(f32), // from 0 to 1
    FromCampaignToMainMenu(f32), // from 0 to 1
    Play,
    FromPlayToCampaign(f32), // from 0 to 1
    FromCampaignToPlay(f32), // from 0 to 1
                             // Queue(Vec<Transition>), // TODO would this be good? if a user can queue a lot is that perceived as a bug?
}
impl Transition {
    pub fn update(delta_time: f64, transition: &mut Transition) {
        let destination_t = match transition {
            Transition::MainMenu => None,
            Transition::Options => None,
            Transition::Campaign => None,
            Transition::Play => None,
            Transition::FromMainMenuToOptions(t) => Some((Transition::Options, t)),
            Transition::FromOptionsToMainMenu(t) => Some((Transition::MainMenu, t)),
            Transition::FromMainMenuToCampaign(t) => Some((Transition::Campaign, t)),
            Transition::FromCampaignToMainMenu(t) => Some((Transition::MainMenu, t)),
            Transition::FromPlayToCampaign(t) => Some((Transition::Campaign, t)),
            Transition::FromCampaignToPlay(t) => Some((Transition::Play, t)),
        };
        if let Some((destination, t)) = destination_t {
            *t += delta_time as f32 / ANIMATION_DURATION;
            if *t >= 1.0 {
                *transition = destination;
            }
        }
    }
}

pub async fn main_menu(
    options: Option<Options>,
    campaign: Option<Campaign>,
    mut transition: Transition,
    theme: &mut Theme,
    game_track: &mut GameTrack,
) -> Result<NextStage, AnyError> {
    let input: Box<dyn InputTrait> = Box::new(InputMacroquad);
    // let mut previous_screen = Vec2::default();
    let mut previous_time = now();

    let mut options = options.unwrap_or_default();
    let mut campaign = campaign.unwrap_or_default();
    let mut exit_elapsed = 0.0;
    let dimensions = get_levels_grid_dimension(theme);

    loop {
        let delta_time = tick(&mut previous_time);
        let screen = vec2(screen_width(), screen_height());
        theme.layout =
            new_layout(screen.x, screen.y).resize_grid(dimensions.row() + 1, dimensions.column());

        let (options_rect, campaign_rect, campaign_font_coef, exit_rect) =
            compute_layout(screen, &transition, theme);
        let levels_grid = compute_levels_grid_layout(&transition, screen, campaign_rect, theme);

        Options::update_layout(options_rect, &theme, &mut options);
        Campaign::update_layout(campaign_rect, campaign_font_coef, &mut campaign);
        // previous_screen = screen;

        clear_background(BACKGROUND);
        // draw_rect(panel, DARKGRAY);

        ////////////////////// options
        let interaction = Options::interact(delta_time, &input, &theme, &mut options);
        if interaction.is_pressed() {
            transition = match transition {
                Transition::MainMenu => Transition::FromMainMenuToOptions(0.0),
                Transition::FromMainMenuToOptions(t) => Transition::FromOptionsToMainMenu(1.0 - t),
                Transition::FromOptionsToMainMenu(t) => Transition::FromMainMenuToOptions(1.0 - t),
                Transition::FromMainMenuToCampaign(_) | Transition::FromCampaignToMainMenu(_) => {
                    Transition::FromMainMenuToOptions(0.0)
                }
                _ => {
                    panic!(
                        "logic error: main menu options pressed on a transition '{:?}'",
                        transition
                    );
                }
            }
        }
        Options::render(interaction, &theme, &options);

        if let Transition::FromMainMenuToOptions(t) = transition {
            let mut panel = compute_options_panel(theme, screen, &options);
            panel.x += screen.x * smoother(1.0 - t);
            let mut slider = create_volume_slider(theme, vec2(0.0, 0.0));
            render_options(panel, screen, &mut slider, &mut options, theme);
        } else if let Transition::FromOptionsToMainMenu(t) = transition {
            let mut panel = compute_options_panel(theme, screen, &options);
            panel.x += screen.x * smoother(t);
            let mut slider = create_volume_slider(theme, vec2(0.0, 0.0));
            render_options(panel, screen, &mut slider, &mut options, theme);
        }
        ////////////////// campaign
        let interaction = Campaign::interact(&input, theme, &mut campaign);
        if interaction.is_pressed() {
            transition = match transition {
                Transition::MainMenu => Transition::FromMainMenuToCampaign(0.0),
                Transition::FromMainMenuToCampaign(t) => {
                    Transition::FromCampaignToMainMenu(1.0 - t)
                }
                Transition::FromCampaignToMainMenu(t) => {
                    Transition::FromMainMenuToCampaign(1.0 - t)
                }
                Transition::FromMainMenuToOptions(_) | Transition::FromOptionsToMainMenu(_) => {
                    Transition::FromMainMenuToCampaign(0.0)
                }
                _ => {
                    panic!(
                        "logic error: main menu campaign pressed on a transition '{:?}'",
                        transition
                    );
                }
            }
        }
        Campaign::render(interaction, &theme, &campaign);

        if let Some(levels_grid) = levels_grid {
            draw_levels(
                theme,
                game_track,
                dimensions,
                levels_grid,
                screen,
                &transition,
            );
        }

        ////////////////////// exit
        let interaction =
            exit_button::interact(delta_time, exit_rect, &input, theme, &mut exit_elapsed);
        if interaction.is_clicked() || is_key_pressed(KeyCode::Escape) {
            return Ok(NextStage::Quit);
        }
        exit_button::render(interaction, exit_rect, &theme, &mut exit_elapsed);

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
        Transition::update(delta_time, &mut transition);
        if let Transition::Options = transition {
            return Ok(NextStage::Options {
                options: Some(options),
            });
        } else if let Transition::Campaign = transition {
            return Ok(NextStage::LevelSelector {
                campaign: Some(campaign),
                transition,
            });
        }
        next_frame().await;
    }
}

pub fn tick(previous_time: &mut f64) -> f64 {
    let current_time = now();
    let delta_time = current_time - *previous_time;
    *previous_time = current_time;
    delta_time
}

fn compute_layout(screen: Vec2, transition: &Transition, theme: &Theme) -> (Rect, Rect, f32, Rect) {
    let (mm_options_rect, mm_campaign_rect, mm_exit_rect) = compute_main_menu_layout(screen, theme);
    let o_options_rect = compute_options_layout(screen, theme);
    let c_campaign_rect = compute_campaign_layout(screen, theme);
    let smooth_func = smoother;
    let interp_pos = |from: Rect, to: Rect, t: f32| -> (Rect, Rect, Rect) {
        let diff = to.point() - from.point();
        let interp = Interpolation::new(vec2(0.0, 0.0), diff).at(smooth_func(t));
        (
            mm_options_rect.offset(interp),
            mm_campaign_rect.offset(interp),
            mm_exit_rect.offset(interp),
        )
    };
    #[rustfmt::skip]
    let rects = match transition {
        Transition::MainMenu => (mm_options_rect, mm_campaign_rect, mm_exit_rect),
        Transition::FromMainMenuToOptions(t) => interp_pos(mm_options_rect, o_options_rect, *t),
        Transition::FromOptionsToMainMenu(t) => interp_pos(mm_options_rect, o_options_rect, 1.0 - *t),
        
        Transition::FromMainMenuToCampaign(t) => interp_pos(mm_campaign_rect, c_campaign_rect, *t),
        Transition::FromCampaignToMainMenu(t) => interp_pos(mm_campaign_rect, c_campaign_rect, 1.0 - *t),

        _ => {
            panic!(
                "logic error: computing main_menu layout on a transition '{:?}'",
                transition
            );
        }
    };
    (rects.0, rects.1, 2.0, rects.2)
}

pub fn interp_rect(from: Rect, to: Rect, smooth_func: fn(f32) -> f32, t: f32) -> Rect {
    let pos = Interpolation::new(from.point(), to.point()).at(smooth_func(t));
    let size = Interpolation::new(from.size(), to.size()).at(smooth_func(t));
    let result = to_rect(pos, size);
    result
}
pub fn interp_size(from: Rect, to: Rect, smooth_func: fn(f32) -> f32, t: f32) -> Rect {
    let interp_size = Interpolation::new(from.size(), to.size());
    let size = interp_size.at(smooth_func(t));
    let result = to_rect(from.point(), size);
    result
}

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
    let button_margin = theme.menu_button_margin();
    let panel_size = get_panel_size(screen, button_margin);

    let campaign_anchor = Anchor::bottom_right_v(screen - Vec2::splat(button_margin));
    let campaign_size =
        vec2(panel_size.x - options_size.x - button_margin, panel_size.y) * CAMPAIGN_SIZE_COEF;
    let campaign_rect = round_rect(campaign_anchor.get_rect(campaign_size));

    campaign_rect
}
