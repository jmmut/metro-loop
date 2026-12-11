use crate::AnyResult;
use macroquad::Error;
use macroquad::material::{MaterialParams, load_material};
use macroquad::miniquad::{PipelineParams, ShaderSource, UniformDesc, UniformType};
use macroquad::prelude::Material;

pub const TIME_NAME: &str = "time";
pub const VALUE_NAME: &str = "value";
pub const POSITION_NAME: &str = "position";
pub const ASPECT_NAME: &str = "aspect_ratio";

const VERTEX: &'static str = include_str!("shaders/vertex.glsl");
const FRAG_BANDS: &'static str = include_str!("shaders/frag.bands.glsl");
const FRAG_JULIA: &'static str = include_str!("shaders/frag.julia.glsl");

#[derive(Clone)]
pub struct Materials {
    pub bands: Material,
    pub julia: Material,
}

impl Materials {
    pub fn load() -> AnyResult<Self> {
        Ok(Self {
            julia: init_julia_shader()?,
            bands: init_bands_shader()?,
        })
    }
}

pub fn init_bands_shader() -> AnyResult<Material> {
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

pub fn init_julia_shader() -> AnyResult<Material> {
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

pub fn load_shader(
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
