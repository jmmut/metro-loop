use crate::AnyResult;
use juquad::shaders::alpha_blending;
use macroquad::Error;
use macroquad::material::{MaterialParams, load_material};
use macroquad::miniquad::{PipelineParams, ShaderSource, UniformDesc, UniformType};
use macroquad::prelude::Material;

pub const TIME_NAME: &str = "time";
pub const VALUE_NAME: &str = "value";
pub const POSITION_NAME: &str = "position";
pub const ASPECT_NAME: &str = "aspect_ratio";
pub const TEXTURE_SIZE_NAME: &str = "texture_size";
pub const TEXTURE_POS_NAME: &str = "texture_pos";
pub const OUTLINE_COLOR_NAME: &str = "outline_color";
pub const DOT_SIZE_NAME: &str = "dot_size";

const VERTEX: &'static str = include_str!("shaders/vertex.glsl");
const VERTEX_300: &'static str = include_str!("shaders/vertex_300.glsl");
// const VERT_POS: &'static str = include_str!("shaders/vert.pos.glsl");
const FRAGMENT: &'static str = include_str!("shaders/fragment.glsl");
const FRAG_BANDS: &'static str = include_str!("shaders/frag.bands.glsl");
const FRAG_JULIA: &'static str = include_str!("shaders/frag.julia.glsl");
const FRAG_DITHERING: &'static str = include_str!("shaders/frag.dithering.glsl");
const FRAG_TRAMA: &'static str = include_str!("shaders/frag.trama.glsl");
const FRAG_OUTLINE: &'static str = include_str!("shaders/frag.outline.glsl");

#[derive(Clone)]
pub struct Materials {
    pub bands: Material,
    pub julia: Material,
    pub outline: Material,
    pub trama: Material,
    pub dithering: Material,
}

impl Materials {
    pub fn load() -> AnyResult<Self> {
        Ok(Self {
            julia: init_julia_shader()?,
            bands: init_bands_shader()?,
            outline: init_outline_shader()?,
            trama: init_trama_shader()?,
            dithering: init_dithering_shader()?,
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

pub fn init_trama_shader() -> AnyResult<Material> {
    let params = MaterialParams {
        pipeline_params: PipelineParams {
            // depth_test: Comparison::LessOrEqual,  // enable z buffer
            // depth_write: true,
            color_blend: alpha_blending(), // enable alpha-blending
            ..Default::default()
        },
        uniforms: vec![
            UniformDesc::new(ASPECT_NAME, UniformType::Float1),
            UniformDesc::new(DOT_SIZE_NAME, UniformType::Float2),
        ],
        textures: vec![],
    };
    let material = load_shader("trama", VERTEX, FRAG_TRAMA, params)?;
    Ok(material)
}

pub fn init_dithering_shader() -> AnyResult<Material> {
    let params = MaterialParams {
        pipeline_params: PipelineParams {
            // depth_test: Comparison::LessOrEqual,  // enable z buffer
            // depth_write: true,
            color_blend: alpha_blending(), // enable alpha-blending
            ..Default::default()
        },
        uniforms: vec![
            // UniformDesc::new(POSITION_NAME, UniformType::Float2),
            UniformDesc::new(ASPECT_NAME, UniformType::Float1),
            UniformDesc::new(DOT_SIZE_NAME, UniformType::Float2),
            UniformDesc::new(VALUE_NAME, UniformType::Float1),
        ],
        textures: vec![],
    };
    let material = load_shader("dithering", VERTEX, FRAG_DITHERING, params)?;
    Ok(material)
}

pub fn init_outline_shader() -> AnyResult<Material> {
    let params = MaterialParams {
        pipeline_params: PipelineParams {
            color_blend: alpha_blending(), // enable alpha-blending
            ..Default::default()
        },
        uniforms: vec![
            // UniformDesc::new(TEXTURE_SIZE_NAME, UniformType::Float2),
            // UniformDesc::new(TEXTURE_POS_NAME, UniformType::Float2),
            UniformDesc::new(OUTLINE_COLOR_NAME, UniformType::Float4),
            // UniformDesc::new(VALUE_NAME, UniformType::Float1),
        ],
        textures: vec![],
    };
    let material = load_shader("outline", VERTEX_300, FRAG_OUTLINE, params)?;
    Ok(material)
}

pub fn init_noop_material() -> Material {
    load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: FRAGMENT,
        },
        MaterialParams::default(),
    )
    .unwrap()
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
