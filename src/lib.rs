pub mod logic {
    pub mod constraints;
    pub mod grid;
    pub mod intersection;
    pub mod pixel_grid;
    pub mod rails;
}
pub mod args;
pub mod level_history;
pub mod levels;
pub mod render;
pub mod shaders;
pub mod slider;
pub mod sound;
pub mod theme;

pub mod scenes {
    pub mod help;
    pub use help::help;
    pub mod main_menu {
        pub mod campaign_button;
        pub mod exit_button;
        pub mod main_menu;
        pub mod options_button;
    }
    pub use main_menu::main_menu::main_menu;
    pub mod options;
    pub use options::options;
    pub mod loading_screen;
    pub use loading_screen::loading_screen;
    pub mod level_selector;
    pub use level_selector::level_selector;
    pub mod play {
        pub mod panel;
        pub mod play;
        pub use play::*;
    }
    pub use play::play::play;
}

use crate::args::{Args, parse_args};
use crate::level_history::GameTrack;
use crate::logic::constraints::{Constraints, RailCoord};
use crate::logic::grid::{Grid, get};
use crate::scenes::main_menu::campaign_button::Campaign;
use crate::scenes::main_menu::main_menu::Transition;
use crate::scenes::main_menu::options_button::Options;
use crate::theme::Theme;
use juquad::widgets::anchor::Vertical;
use juquad::widgets::{StateStyle, Style};
use macroquad::miniquad::date::now;
use macroquad::prelude::*;
use macroquad::rand::srand;

pub const STARTING_SECTION: i32 = 0;
pub const STARTING_LEVEL: i32 = 0;

pub const DEFAULT_SHOW_SOLUTION: bool = false;
pub const SEE_SOLUTION_DURING_GAME: bool = true;
pub const VISUALIZE: bool = false;
pub const FONT_SIZE_CHANGING: bool = false;
pub const STEP_GENERATION: bool = false;
pub const SHOW_FPS: bool = false;
pub const CACHE_TEXTURE: bool = true;
pub const SHOW_SLIDER: bool = false;

pub const DEFAULT_VOLUME: f32 = 0.3;
// pub const DEFAULT_VOLUME: f32 = 0.0;
pub const TOOLTIP_DELAY: f64 = 2.5;

pub const TRANSPARENT: Color = Color::new(0.0, 0.0, 0.0, 0.0);
pub const BACKGROUND: Color = BLACK;
// pub const BACKGROUND: Color = Color::new(0.1, 0.1, 0.1, 1.00);
// pub const BACKGROUND: Color = DARKDARKGRAY;
pub const BACKGROUND_2: Color = color_average_weight(BACKGROUND, GRAY, 0.5);
pub const PANEL_BACKGROUND: Color = DISABLED_CELL;
// pub const PANEL_BACKGROUND: Color = LIGHTGRAY;

pub const SUCCESS: Color = RAIL;
pub const FAILING_DARK: Color = color_average_weight(BACKGROUND, FAILING, 0.5);
// pub const FAILING: Color = color_average_weight(color_average_weight(BACKGROUND, SUCCESS, 0.3), ORANGE, 0.5);
pub const FAILING: Color = Color::from_hex(0xFF6268); // red
pub const FAILING_TRANSPARENT: Color = color_average_weight(FAILING, TRANSPARENT, 0.2);
// pub const SUCCESS: Color = Color::new(0.10, 0.75, 0.19, 1.00); // less saturated GREEN
pub const FAILING_TRANSPARENT_DARK: Color = color_average_weight(FAILING_DARK, TRANSPARENT, 0.2);
pub const SUCCESS_DARK: Color = color_average_weight(BACKGROUND, SUCCESS, 0.5);
pub const SUCCESS_TRANSPARENT: Color = color_average_weight(SUCCESS, TRANSPARENT, 0.2);
pub const SUCCESS_LIGHT: Color = color_average_weight(SUCCESS, WHITE, 0.4);

// pub const TRIANGLE: Color = Color::new(0.40, 0.7, 0.9, 1.00); // darker sky blue
// pub const TRIANGLE: Color = color_average_weight(SUCCESS, FAILING, 0.2);
pub const TRIANGLE: Color = color_average_weight(GRAY, LIGHTGRAY, 0.8);
pub const TRIANGLE_BORDER: Color = color_average_weight(BACKGROUND, TRIANGLE, 0.25);
pub const STATIC_RAIL: Color = WHITE;
pub const STATIC_RAIL_BORDER: Color = color_average_weight(STATIC_RAIL, BACKGROUND, 0.5);
pub const RAIL: Color = Color::from_hex(0xAB73D1); // violet
pub const RAIL_BORDER: Color = BACKGROUND;
pub const UNREACHABLE_RAIL: Color = FAILING;

pub const ENABLED_CELL: Color = color_average_weight(STATIC_RAIL, BACKGROUND, 0.5);
pub const SOLVED_CELL: Color = STATIC_RAIL;
pub const DISABLED_CELL: Color = BACKGROUND;
pub const HOVERED_CELL: Color = color_average_weight(ENABLED_CELL, DISABLED_CELL, 0.5);
pub const FIX_MARKER: Color = color_average_weight(BLACK, DARKGRAY, 0.3);
pub const USER_FIX_MARKER: Color = Color::from_hex(0x97FF5D); // green
pub const USER_FIX_MARKER_BORDER: Color = color_average_weight(USER_FIX_MARKER, BACKGROUND, 0.5);

pub const LIGHTLIGHTGRAY: Color = color_average(LIGHTGRAY, WHITE);
pub const LIGTHDARKDARKGRAY: Color = color_average_weight(BLACK, DARKGRAY, 0.8);
pub const DARKDARKGRAY: Color = color_average_weight(BLACK, DARKGRAY, 0.7);
pub const SUCCESS_DARK_GRAY: Color = color_average_weight(SUCCESS_DARK, LIGTHDARKDARKGRAY, 0.8);

pub const STYLE: Style = Style {
    at_rest: StateStyle {
        bg_color: LIGTHDARKDARKGRAY,
        text_color: LIGHTLIGHTGRAY,
        border_color: GRAY,
    },
    hovered: StateStyle {
        bg_color: SUCCESS_DARK_GRAY,
        text_color: SUCCESS_LIGHT,
        border_color: SUCCESS,
    },
    pressed: StateStyle {
        bg_color: SUCCESS_DARK,
        text_color: SUCCESS,
        border_color: SUCCESS,
    },
};
pub const DISABLED_STYLE: Style = create_disabled_style();

pub const fn create_disabled_style() -> Style {
    let state_style = StateStyle {
        bg_color: color_average_weight(LIGTHDARKDARKGRAY, GRAY, 0.3),
        text_color: GRAY,
        border_color: GRAY,
    };
    Style {
        at_rest: state_style,
        hovered: state_style,
        pressed: state_style,
    }
}

pub const TEXT_STYLE: StateStyle = StateStyle {
    bg_color: DARKDARKGRAY,
    text_color: LIGHTGRAY,
    border_color: GRAY,
};

pub const NEGATIVE_TEXT_STYLE: StateStyle = StateStyle {
    bg_color: STATIC_RAIL,
    text_color: BACKGROUND,
    border_color: TRANSPARENT,
};
pub const BACKGROUND_TEXT_STYLE: StateStyle = StateStyle {
    bg_color: BACKGROUND,
    text_color: STATIC_RAIL,
    border_color: TRANSPARENT,
};

pub const NUM_ROWS: i32 = 10;
pub const NUM_COLUMNS: i32 = 11;
pub const MAX_CELLS_COEF: f32 = 0.5;
pub const CLUE_PERCENTAGE: u32 = 30;

// pub const BUTTON_PANEL_WIDTH: f32 = 300.0;

const DEFAULT_ASPECT_RATIO: f32 = 16.0 / 9.0;
pub const DEFAULT_WINDOW_WIDTH: i32 = 990;
pub const DEFAULT_WINDOW_HEIGHT: i32 = width_to_height_default(DEFAULT_WINDOW_WIDTH as f32) as i32;
pub const DEFAULT_WINDOW_TITLE: &str = "Loopestry";
pub const CELL_WIDTH: f32 = 50.0;
pub const CELL_HEIGHT: f32 = 50.0;
pub const CELL_PAD: f32 = 15.0;
pub const RAIL_WIDTH: f32 = 5.0;
pub const GRID_PAD: f32 = 60.0;

pub type AnyError = Box<dyn std::error::Error>;
pub type AnyResult<T> = Result<T, AnyError>;

pub async fn fallible_main_sound() -> AnyResult<()> {
    let seed = now() as u64;
    srand(seed);

    let args = parse_args()?;
    let mut theme = scenes::loading_screen(args.sound_enabled).await?;

    let res = fallible_main(args, &mut theme).await;

    let sounds = &mut theme.resources.sounds;
    let mut volume = sounds.get_volume();
    for _ in 0..4 {
        volume *= 0.5;
        sounds.set_volume(volume);
    }
    sounds.set_volume(0.0);
    res
}

async fn fallible_main(args: Args, theme: &mut Theme) -> AnyResult<()> {
    let mut game_track = GameTrack::new(args.section, args.level, &theme.resources.levels)?;
    let mut next_stage = NextStage::new_main_menu();
    loop {
        next_stage = match next_stage {
            NextStage::MainMenu {
                options,
                campaign,
                transition,
            } => scenes::main_menu(options, campaign, transition, theme, &mut game_track).await?,
            NextStage::LevelSelector {
                campaign,
                transition,
            } => scenes::level_selector(campaign, transition, theme, &mut game_track).await?,
            NextStage::Play {
                campaign,
                transition,
            } => scenes::play(campaign, transition, theme, &mut game_track).await?,
            NextStage::Help => scenes::help(theme).await?,
            NextStage::Options { options } => scenes::options(options, theme).await?,
            NextStage::Quit => return Ok(()),
        };
        next_frame().await // necessary to stop using events from the previous scene
    }
}

pub enum NextStage {
    MainMenu {
        options: Option<Options>,
        campaign: Option<Campaign>,
        transition: Transition,
    },
    LevelSelector {
        campaign: Option<Campaign>,
        transition: Transition,
    },
    Play {
        campaign: Option<Campaign>,
        transition: Transition,
    },
    Help,
    Options {
        options: Option<Options>,
    },
    Quit,
}
impl NextStage {
    pub fn new_main_menu() -> Self {
        Self::MainMenu {
            options: None,
            campaign: None,
            transition: Transition::MainMenu,
        }
    }
}

pub const fn color_average(color_1: Color, color_2: Color) -> Color {
    color_average_weight(color_1, color_2, 0.5)
}
pub const fn color_average_weight(color_1: Color, color_2: Color, weight: f32) -> Color {
    Color::new(
        color_1.r * (1.0 - weight) + color_2.r * weight,
        color_1.g * (1.0 - weight) + color_2.g * weight,
        color_1.b * (1.0 - weight) + color_2.b * weight,
        color_1.a * (1.0 - weight) + color_2.a * weight,
    )
}

const fn choose_scale(width: f32, height: f32, font_size: f32) -> f32 {
    let min_side = width.min(height * 16.0 / 9.0);
    font_size
        * if min_side < 800.0 {
            0.75
        } else if min_side < 1500.0 {
            1.0
        } else if min_side < 2500.0 {
            1.5
        } else {
            2.0
        }
}

fn generate_nested_vec<T: Clone>(num_rows: usize, num_columns: usize, default: T) -> Vec<Vec<T>> {
    let row = vec![default; num_columns];
    let rows = vec![row; num_rows];
    rows
}
pub const fn width_to_height_default(width: f32) -> f32 {
    width_to_height(width, DEFAULT_ASPECT_RATIO)
}
pub const fn width_to_height(width: f32, aspect_ratio: f32) -> f32 {
    width / aspect_ratio
}
pub const fn height_to_width_default(height: f32) -> f32 {
    width_to_height(height, DEFAULT_ASPECT_RATIO)
}
pub const fn height_to_width(height: f32, aspect_ratio: f32) -> f32 {
    height * aspect_ratio
}
