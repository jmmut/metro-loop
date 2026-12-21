use juquad::draw::draw_rect;
use juquad::widgets::Widget;
use juquad::widgets::anchor::{Anchor, Horizontal};
use juquad::widgets::text::TextRect;
use macroquad::camera::{Camera2D, set_camera, set_default_camera};
use macroquad::color::{BLACK, Color, GRAY, RED, WHITE};
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::material::{gl_use_default_material, load_material};
use macroquad::math::Rect;
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Conf, DrawTextureParams, Vec2, clear_background, draw_texture, draw_texture_ex,
    gl_use_material, load_ttf_font_from_bytes, mouse_position, next_frame, render_target,
    screen_height, screen_width, vec2,
};
use metro_loop::levels::Levels;
use metro_loop::scenes::loading_screen::Resources;
use metro_loop::shaders::{
    ASPECT_NAME, DOT_SIZE_NAME, Materials, POSITION_NAME, init_dithering_shader, init_julia_shader,
    init_noop_material,
};
use metro_loop::slider::Slider;
use metro_loop::sound::Sounds;
use metro_loop::theme::{Preferences, Theme, new_layout, new_text, new_text_internal, render_text};
use metro_loop::{
    AnyResult, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_TITLE, DEFAULT_WINDOW_WIDTH, STYLE, TEXT_STYLE,
};
use std::f32::consts::PI;

#[macroquad::main(window_conf)]
async fn main() {
    if let Err(e) = fallible_main().await {
        println!("Error: {}", e)
    }
}
async fn fallible_main() -> AnyResult<()> {
    let theme = basic_theme()?;
    let mut current = 1.0;
    let rect = Rect::new(screen_width() * 0.03, 20.0, screen_width() * 0.2, 15.0);
    let mut slider = Slider::new(0.0, 2.0, current, rect);
    let material = init_dithering_shader()?;
    let mut modify = false;
    let mut animate = false;
    let p = vec2(-0.08827681, 0.8681079);
    let mut extra = Vec2::default();
    let mut animation = Vec2::default();
    let mut previous_now = now();
    let mut animation_duration = 0.0;

    let anchor = Anchor::top_left(0.0, 0.0);
    let text_rect = new_text_internal(
        "LOOPESTRY",
        anchor,
        2.0,
        &theme.layout,
        Some(theme.resources.title_font()),
    );
    let mut aux_texture = render_target(text_rect.rect().w as u32, text_rect.rect().h as u32);

    set_camera(&Camera2D {
        target: text_rect.rect().size() * Vec2::splat(0.5),
        zoom: 2.0 / text_rect.rect().size(),
        render_target: Some(aux_texture.clone()),
        ..Default::default()
    });
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    text_rect.render_default(&TEXT_STYLE);
    set_default_camera();

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::P) {
            println!("{}", p + extra);
        }
        if is_key_pressed(KeyCode::R) {
            extra = Vec2::default();
            animation_duration = 0.0;
            animation = Vec2::default();
        }
        if is_key_pressed(KeyCode::Space) {
            modify = !modify;
        }
        if is_key_pressed(KeyCode::A) {
            if animate {}
            animate = !animate;
        }
        let screen = vec2(screen_width(), screen_height());

        clear_background(GRAY);
        current = slider.interact();
        slider.render(&STYLE);

        let anchor = Anchor::below(rect, Horizontal::Left, 10.0);
        TextRect::new(&format!("value: {}", current), anchor, 16.0).render_text(BLACK);

        gl_use_material(&material);
        let big_anchor = Anchor::top_right(screen.x, 0.0);
        let big_rect = big_anchor.get_rect(text_rect.rect().size() * 4.0);
        material.set_uniform(DOT_SIZE_NAME, 2.0 / big_rect.size());
        draw_texture_ex(
            &aux_texture.texture,
            big_rect.x,
            big_rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(big_rect.size()),
                source: Some(text_rect.rect()),
                ..Default::default()
            },
        );
        gl_use_default_material();
        // draw_rect(rect, RED);

        previous_now = now();
        next_frame().await;
    }
    Ok(())
}

fn window_conf() -> Conf {
    Conf {
        window_title: DEFAULT_WINDOW_TITLE.to_owned(),
        window_width: DEFAULT_WINDOW_WIDTH,
        window_height: DEFAULT_WINDOW_HEIGHT,
        high_dpi: true,
        ..Default::default()
    }
}

fn basic_theme() -> AnyResult<Theme> {
    let text_font_bytes = include_bytes!("../../assets/fonts/TitilliumWeb-SemiBold.ttf");
    let title_font_bytes = include_bytes!("../../assets/fonts/lemon_milk/LEMONMILK-Bold.otf");
    let text_font = load_ttf_font_from_bytes(text_font_bytes)?;
    let title_font = load_ttf_font_from_bytes(title_font_bytes)?;
    let (sw, sh) = (screen_width(), screen_height());
    let layout = new_layout(sw, sh);
    let preferences = Preferences::new();
    let levels = Levels {
        sections: Vec::new(),
    };
    let sounds = Sounds::new_disabled();

    let noop_material = init_noop_material();
    let shaders = Materials {
        bands: noop_material.clone(),
        julia: noop_material.clone(),
        outline: noop_material,
    };
    let resources = Resources {
        sounds,
        text_font,
        title_font,
        levels,
        shaders,
    };
    let theme = Theme {
        resources,
        layout,
        preferences,
    };
    Ok(theme)
}

fn get_mouse_position(screen: Vec2) -> Vec2 {
    let position_in_pixels = Vec2::from(mouse_position());
    let position_minus_1_to_1 = position_in_pixels / screen * 2.0 - 1.0;

    position_minus_1_to_1
}
