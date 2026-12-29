use macroquad::miniquad::conf::{Platform, WebGLVersion};
use macroquad::prelude::Conf;
use metro_loop::{
    DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_TITLE, DEFAULT_WINDOW_WIDTH, fallible_main_sound,
};

#[macroquad::main(window_conf)]
async fn main() {
    if let Err(e) = fallible_main_sound().await {
        macroquad::logging::error!("Error: {}", e);
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: DEFAULT_WINDOW_TITLE.to_owned(),
        window_width: DEFAULT_WINDOW_WIDTH,
        window_height: DEFAULT_WINDOW_HEIGHT,
        high_dpi: true,
        platform: Platform {
            webgl_version: WebGLVersion::WebGL2,
            ..Default::default()
        },
        ..Default::default()
    }
}
