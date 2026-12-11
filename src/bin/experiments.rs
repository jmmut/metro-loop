use juquad::draw::draw_rect;
use juquad::widgets::anchor::{Anchor, Horizontal};
use juquad::widgets::text::TextRect;
use macroquad::Error;
use macroquad::color::{BLACK, GRAY, WHITE};
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::math::Rect;
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Conf, Material, MaterialParams, PipelineParams, ShaderSource, UniformDesc, UniformType, Vec2,
    clear_background, gl_use_material, load_material, mouse_position, next_frame, screen_height,
    screen_width, vec2,
};
use metro_loop::slider::Slider;
use metro_loop::{
    AnyError, AnyResult, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_TITLE, DEFAULT_WINDOW_WIDTH, STYLE,
};
use std::f32::consts::PI;

pub const TIME_NAME: &str = "time";
pub const VALUE_NAME: &str = "value";
const POSITION_NAME: &str = "position";
const ASPECT_NAME: &str = "aspect_ratio";

const VERTEX: &'static str = include_str!("../shaders/vertex.glsl");
const FRAG_BANDS: &'static str = include_str!("../shaders/frag.bands.glsl");
const FRAG_JULIA: &'static str = include_str!("../shaders/frag.julia.glsl");

#[macroquad::main(window_conf)]
async fn main() {
    if let Err(e) = fallible_main().await {
        println!("Error: {}", e)
    }
}
async fn fallible_main() -> AnyResult<()> {
    let mut current = 1.0;
    let rect = Rect::new(screen_width() * 0.03, 20.0, screen_width() * 0.2, 15.0);
    let mut slider = Slider::new(0.0, 2.0, current, rect);
    let material = init_julia_shader()?;
    let mut modify = false;
    let mut animate = false;
    let p = vec2(-0.08827681, 0.8681079);
    let mut extra = Vec2::default();
    let mut animation = Vec2::default();
    let mut previous_now = now();
    let mut animation_duration = 0.0;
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

        let rect = Rect::new(
            screen.x * 0.25,
            screen.y * 0.05,
            screen.x * 0.5,
            screen.y * 0.9,
        );
        // material.set_uniform(VALUE_NAME, slider.current);
        // material.set_uniform(TIME_NAME, 0.1 * (now() %10000.0) as f32);
        let position = get_mouse_position(screen);
        if modify {
            extra = position * 0.05;
            // material.set_uniform(POSITION_NAME, 0.1 * position);
        }
        if animate {
            animation_duration += now() - previous_now;
            animation_duration = animation_duration % 10000.0;
            let t = animation_duration;
            let t = (t % 10000.0 * 0.01) as f32;
            let revolutions = 2.0 * PI;
            let t = t * revolutions;
            animation = vec2((14.0 * t).sin(), (15.0 * t).sin()) * 0.01;
            let anim_rect = Rect::new(
                screen.x * 0.1 + animation.x * 1000.0,
                screen.y * 0.5 + animation.y * 1000.0,
                10.0,
                10.0,
            );
            // let anim_rect = Rect::new(screen.x * 0.1, screen.y * 0.5, 10.0, 10.0);
            draw_rect(anim_rect, WHITE);
        }
        gl_use_material(&material);
        material.set_uniform(POSITION_NAME, p + extra + animation);
        material.set_uniform(ASPECT_NAME, rect.w / rect.h);

        draw_rect(rect, WHITE);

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

fn get_mouse_position(screen: Vec2) -> Vec2 {
    let position_in_pixels = Vec2::from(mouse_position());
    let position_minus_1_to_1 = position_in_pixels / screen * 2.0 - 1.0;

    position_minus_1_to_1
}
fn init_bands_shader() -> AnyResult<Material> {
    let params = MaterialParams {
        pipeline_params: PipelineParams {
            // depth_test: Comparison::LessOrEqual,  // enable z buffer
            // depth_write: true,

            // color_blend: alpha_blending(),   // enable alpha-blending
            ..Default::default()
        },
        uniforms: vec![
            UniformDesc::new(TIME_NAME, UniformType::Float1),
            UniformDesc::new(VALUE_NAME, UniformType::Float1),
        ],
        textures: vec![],
    };
    let material = load_shader("bands", VERTEX, FRAG_BANDS, params)?;
    Ok(material)
}

fn init_julia_shader() -> AnyResult<Material> {
    let params = MaterialParams {
        pipeline_params: PipelineParams {
            // depth_test: Comparison::LessOrEqual,  // enable z buffer
            // depth_write: true,

            // color_blend: alpha_blending(),   // enable alpha-blending
            ..Default::default()
        },
        uniforms: vec![
            UniformDesc::new(POSITION_NAME, UniformType::Float2),
            UniformDesc::new(ASPECT_NAME, UniformType::Float1),
        ],
        textures: vec![],
    };
    let material = load_shader("julia", VERTEX, FRAG_JULIA, params)?;
    Ok(material)
}

fn load_shader(
    name: &str,
    vertex_code: &str,
    fragment_code: &str,
    material_params: MaterialParams,
) -> AnyResult<Material> {
    let loaded = load_material(
        ShaderSource::Glsl {
            vertex: vertex_code,
            fragment: fragment_code,
        },
        material_params,
    )
    .map_err(|e| {
        let mq_message = match e {
            // Shader Error has a good specific formatting that is lost on Error::to_string.
            Error::ShaderError(shader_error) => shader_error.to_string(),
            _ => e.to_string(),
        };
        format!("Failed to compile shader '{}': {}", name, mq_message).into()
    });
    loaded
}
