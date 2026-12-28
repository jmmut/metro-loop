use juquad::widgets::anchor::{Anchor, Horizontal};
use juquad::widgets::text::TextRect;
use macroquad::color::{BLACK, GRAY, WHITE};
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::material::{Material, gl_use_default_material};
use macroquad::math::Rect;
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Conf, Texture2D, Vec2, clear_background, draw_texture, gl_use_material, load_texture,
    mouse_position, next_frame, screen_height, screen_width, vec2,
};
use metro_loop::shaders::{DOT_SIZE_NAME, VALUE_NAME, init_dithering_shader};
use metro_loop::slider::Slider;
use metro_loop::theme::basic_theme;
use metro_loop::{
    AnyResult, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_TITLE, DEFAULT_WINDOW_WIDTH, STYLE,
};

#[macroquad::main(window_conf)]
async fn main() {
    if let Err(e) = fallible_main().await {
        println!("Error: {}", e)
    }
}
async fn fallible_main() -> AnyResult<()> {
    let _theme = basic_theme()?;
    let mut current = 0.5;
    let rect = Rect::new(screen_width() * 0.03, 20.0, screen_width() * 0.2, 15.0);
    let mut slider = Slider::new(0.0, 2.0, current, rect);
    let material = init_dithering_shader()?;
    let mut modify = false;
    let mut animate = false;
    let p = vec2(-0.08827681, 0.8681079);
    let mut extra = Vec2::default();
    let mut _animation = Vec2::default();
    let mut _previous_now = now();
    let mut _animation_duration = 0.0;

    // let (text_rect, aux_texture) = prepare_background_text(&theme);
    let proserpina = load_texture("assets/images/proserpina_cropped_small.png").await?;

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::P) {
            println!("{}", p + extra);
        }
        if is_key_pressed(KeyCode::R) {
            extra = Vec2::default();
            _animation_duration = 0.0;
            _animation = Vec2::default();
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

        let panel = Rect::new(
            screen.x * 0.25,
            screen.y * 0.05,
            screen.x * 0.5,
            screen.y * 0.9,
        );
        // draw_background_text(&material, &text_rect, &aux_texture, panel);

        draw_dithering(&material, &proserpina, panel);

        // draw_rect(rect, RED);

        _previous_now = now();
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

fn draw_dithering(material: &Material, proserpina: &Texture2D, panel: Rect) {
    gl_use_material(&material);
    material.set_uniform(DOT_SIZE_NAME, 1.0 / proserpina.size());
    material.set_uniform(VALUE_NAME, now().fract() as f32);
    draw_texture(&proserpina, panel.x, panel.y, WHITE);
    gl_use_default_material();
}

#[allow(unused)]
fn get_mouse_position(screen: Vec2) -> Vec2 {
    let position_in_pixels = Vec2::from(mouse_position());
    let position_minus_1_to_1 = position_in_pixels / screen * 2.0 - 1.0;

    position_minus_1_to_1
}
