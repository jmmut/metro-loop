use juquad::draw::draw_rect;
use macroquad::math::{Rect, vec2};
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Conf, clear_background, load_ttf_font_from_bytes, next_frame, screen_height, screen_width,
};
use macroquad::rand::srand;
use metro_loop::level_history::GameTrack;
use metro_loop::levels::{Levels, RawLevels, RawSection};
use metro_loop::scenes::loading_screen::Resources;
use metro_loop::sound::Sounds;
use metro_loop::theme::{Preferences, Theme};
use metro_loop::{new_layout, scenes, width_to_height_default, AnyError, NextStage, BACKGROUND, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_TITLE, DEFAULT_WINDOW_WIDTH, PANEL_BACKGROUND, STARTING_LEVEL, STARTING_SECTION};

#[macroquad::main(window_conf)]
async fn main() -> Result<(), AnyError> {
    srand(4381433); // reproducible

    let font_bytes = include_bytes!("../../assets/fonts/TitilliumWeb-SemiBold.ttf");
    let font = load_ttf_font_from_bytes(font_bytes)?;
    let (sw, sh) = (screen_width(), screen_height());
    let layout = new_layout(sw, sh);
    let preferences = Preferences::new();
    let levels = Levels::build_from(RAW_TRAILER_LEVELS)?;
    let sounds = Sounds::new_disabled();
    let resources = Resources {
        sounds,
        font,
        levels,
    };
    let mut theme = Theme {
        resources,
        layout,
        preferences,
    };
    let mut game_track = GameTrack::new(0, 0, &theme.resources.levels)?;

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
        next_frame().await
    }
}

fn window_conf() -> Conf {
    let width = 1600.0;
    let height = width_to_height_default(width);
    Conf {
        window_title: DEFAULT_WINDOW_TITLE.to_owned(),
        window_width: width as i32,
        window_height: height as i32,
        high_dpi: true,
        ..Default::default()
    }
}

pub const RAW_TRAILER_LEVELS: RawLevels = RawLevels {
    sections: &[RawSection {
        levels: &[(
            "L",
            r#"
.-.-.-.-.-.-.-.-.
-----------------
.-x-x-x-x-x-x-x-.
--x-x-x-x-x-x-x--
.-x-x-x-x-x-x-x-.
--x-x-x-x-x-x-x--
.-x-x-x-x-x-x-x-.
--x-x-x-x-x-x-x--
.-x-x-x-O-x-x-x-.
--x-x-x-x-x-x-x--
.-x-x-x-x-x-x-x-.
--x-x-x-x-x-x-x--
.-x-x-x-x-x-x-x-.
-----------------
.-.-.-.-.-.-.-.-.
"#,
        )],
    }],
};
