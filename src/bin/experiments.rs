use juquad::draw::draw_rect;
use juquad::widgets::anchor::{Anchor, Horizontal};
use juquad::widgets::text::TextRect;
use macroquad::Error;
use macroquad::color::{BLACK, GRAY, WHITE};
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::math::Rect;
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Conf, Material, MaterialParams, PipelineParams, ShaderSource, UniformDesc, UniformType,
    clear_background, gl_use_material, load_material, next_frame, screen_height, screen_width,
    vec2,
};
use metro_loop::slider::Slider;
use metro_loop::{
    AnyError, AnyResult, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_TITLE, DEFAULT_WINDOW_WIDTH, STYLE,
};

pub const TIME_NAME: &str = "time";
pub const VALUE_NAME: &str = "value";

const VERTEX: &'static str = include_str!("../shaders/vertex.glsl");
const FRAGMENT: &'static str = include_str!("../shaders/bands.frag.glsl");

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
    let material = init_shader()?;
    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        let screen = vec2(screen_width(), screen_height());
        clear_background(GRAY);
        current = slider.interact();
        slider.render(&STYLE);

        let anchor = Anchor::below(rect, Horizontal::Left, 10.0);
        TextRect::new(&format!("value: {}", current), anchor, 16.0).render_text(BLACK);

        gl_use_material(&material);
        material.set_uniform(VALUE_NAME, slider.current);
        material.set_uniform(TIME_NAME, 0.1 * (now() %10000.0) as f32);

        let rect = Rect::new(
            screen.x * 0.25,
            screen.y * 0.05,
            screen.y * 0.9,
            screen.y * 0.9,
        );
        draw_rect(rect, WHITE);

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

fn init_shader() -> AnyResult<Material> {
    let params = MaterialParams {
        pipeline_params: PipelineParams {
            // depth_test: Comparison::LessOrEqual,  // enable z buffer
            // depth_write: true,

            // color_blend: alpha_blending(),   // enable alpha-blending
            ..Default::default()
        },
        uniforms: vec![UniformDesc::new(TIME_NAME, UniformType::Float1),
                       UniformDesc::new(VALUE_NAME, UniformType::Float1)],
        textures: vec![],
    };
    let material = load_shader("experiments", VERTEX, FRAGMENT, params)?;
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
