//! The lights and cloud field are evaluated on the sky, not a flat backdrop.
//! WGSL is embedded, so the single executable also works outside the repo.
use bevy::{
    asset::{load_internal_asset, uuid_handle},
    prelude::*,
    reflect::TypePath,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

const SKY: Handle<Shader> = uuid_handle!("c69fe886-153a-4c8b-a579-919b75046f39");

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Horizon {
    #[uniform(0)]
    pub mood: Vec4,
}
impl Material for Horizon {
    fn fragment_shader() -> ShaderRef {
        SKY.into()
    }
}
pub fn install(app: &mut App) {
    load_internal_asset!(app, SKY, "sky.wgsl", Shader::from_wgsl);
    app.add_plugins(MaterialPlugin::<Horizon>::default());
}
