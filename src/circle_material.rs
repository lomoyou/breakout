use bevy::prelude::*;
use bevy::render::render_resource::*;
use bevy::sprite::Material2d;

const SHADER_ASSET_PATH: &str = "shaders/circle.wgsl";

/// Circle material with smooth edge
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CircleMaterial {
    #[uniform(0)]
    pub color: Vec4,
    #[uniform(1)]
    pub radius: f32,
    #[uniform(2)]
    pub feather: f32,
}

impl Default for CircleMaterial {
    fn default() -> Self {
        Self {
            color: Vec4::new(1.0, 1.0, 1.0, 1.0),
            radius: 0.5,
            feather: 0.05,
        }
    }
}

impl Material2d for CircleMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}
