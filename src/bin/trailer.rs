use juquad::draw::{draw_rect, draw_rect_lines, to_rect};
use juquad::interpolation::{Interpolation, smooth, smoother};
use macroquad::color::{GRAY, GREEN, MAGENTA, WHITE};
use macroquad::math::{Rect, vec2};
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Conf, KeyCode, Vec2, clear_background, is_key_pressed, load_ttf_font_from_bytes, next_frame,
    screen_height, screen_width,
};
use macroquad::rand::srand;
use metro_loop::level_history::GameTrack;
use metro_loop::levels::{Levels, RawLevels, RawSection};
use metro_loop::scenes::loading_screen::Resources;
use metro_loop::sound::Sounds;
use metro_loop::theme::{Preferences, Theme};
use metro_loop::{
    AnyError, BACKGROUND, DEFAULT_WINDOW_TITLE, DISABLED_CELL, color_average_weight, new_layout,
    width_to_height_default,
};
use metro_loop::shaders::Materials;

const ANIMATION_PERIOD: f32 = 5.0;

#[macroquad::main(window_conf)]
async fn main() -> Result<(), AnyError> {
    srand(4381433); // reproducible

    let text_font_bytes = include_bytes!("../../assets/fonts/TitilliumWeb-SemiBold.ttf");
    let title_font_bytes = include_bytes!("../../assets/fonts/lemon_milk/LEMONMILK-Bold.otf");
    let text_font = load_ttf_font_from_bytes(text_font_bytes)?;
    let title_font = load_ttf_font_from_bytes(title_font_bytes)?;
    let (sw, sh) = (screen_width(), screen_height());
    let layout = new_layout(sw, sh);
    let preferences = Preferences::new();
    let levels = Levels::build_from(RAW_TRAILER_LEVELS)?;
    let sounds = Sounds::new_disabled();
    let shaders = Materials::load()?;
    let resources = Resources {
        sounds,
        text_font,
        title_font,
        levels,
        shaders,
    };
    let mut theme = Theme {
        resources,
        layout,
        preferences,
    };
    let _game_track = GameTrack::new(0, 0, &theme.resources.levels)?;

    let mut stage = 0;
    let mut start = true;
    let mut start_time = now();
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
        // draw_rect(panel, PANEL_BACKGROUND);
        if stage == 0 {
            // plot_smooth(screen);
        } else if stage == 1 {
            if start {
                start = false;
                start_time = now();
            } else {
                let elapsed = now() - start_time;
                let t = (elapsed as f32 / ANIMATION_PERIOD).clamp(0.0, 1.0);
                let cell_size = vec2(theme.cell_width(), theme.cell_height());

                let pos = panel.center();
                let animated_size = smooth_overshoot(t, 1.25);
                let size = Vec2::splat(animated_size) * cell_size;
                let rect = to_rect(pos, size);
                // draw_line(0.0, rect.bottom(), screen.x, rect.bottom(), 1.0, GREEN);
                draw_rect(rect, DISABLED_CELL);

                let pos = panel.center() + vec2(cell_size.x * 2.0, 0.0);
                let animated_size = smoother_overshoot(t, 1.25);
                let size = Vec2::splat(animated_size) * cell_size;
                let rect = to_rect(pos, size);
                // draw_line(0.0, rect.bottom(), screen.x, rect.bottom(), 1.0, MAGENTA);
                draw_rect(rect, DISABLED_CELL);
            }
        }
        if is_key_pressed(KeyCode::Space) {
            stage += 1;
            start = true;
        }
        if is_key_pressed(KeyCode::Left) {
            stage -= 1;
            start = true;
        }
        if is_key_pressed(KeyCode::R) {
            start = true;
        }
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        next_frame().await
    }
    Ok(())
}

#[allow(unused)]
fn plot_smooth(screen: Vec2) {
    let pos = screen * 0.25;
    let size = Vec2::splat(screen.y * 0.5);
    draw_rect_lines(
        to_rect(pos, size),
        2.0,
        color_average_weight(WHITE, GRAY, 0.5),
    );
    let point_size = vec2(2.0, 2.0);
    let point_count = 100;
    for i in 0..=point_count {
        let x = i as f32 / point_count as f32;
        // {
        let y = smooth(x);
        // let y = smooth_overshoot(x, 1.25);
        // let y = Interpolation::new(1.25, 1.0).at(smooth(x));
        let rect = to_rect(
            vec2(pos.x + x * size.x, pos.y + size.y - y * size.y),
            point_size,
        );
        draw_rect(rect, GREEN);
        // }
        // {
        let y_2 = smoother(x);
        let rect = to_rect(
            vec2(pos.x + x * size.x, pos.y + size.y - y_2 * size.y),
            point_size,
        );
        draw_rect(rect, MAGENTA);
        // }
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

fn smooth_overshoot(t: f32, overshot: f32) -> f32 {
    overshoot(t, overshot, smooth)
}
fn smoother_overshoot(t: f32, overshot: f32) -> f32 {
    overshoot(t, overshot, smoother)
}
fn overshoot(t: f32, overshoot: f32, interp: fn(f32) -> f32) -> f32 {
    if t < 0.5 {
        interp(t * 2.0) * overshoot
    } else {
        Interpolation::new(overshoot, 1.0).at(interp(t * 2.0 - 1.0))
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
