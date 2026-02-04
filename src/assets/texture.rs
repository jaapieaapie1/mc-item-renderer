use anyhow::{Context, Result};
use image::RgbaImage;
use std::path::Path;

pub fn load_texture(assets_path: &Path, texture_id: &str) -> Result<RgbaImage> {
    let (namespace, path) = parse_resource_id(texture_id);
    let texture_path = assets_path
        .join(&namespace)
        .join("textures")
        .join(format!("{}.png", path));

    let img = image::open(&texture_path)
        .with_context(|| format!("Failed to load texture: {}", texture_path.display()))?;

    Ok(img.to_rgba8())
}

pub fn parse_resource_id(id: &str) -> (String, String) {
    if let Some((namespace, path)) = id.split_once(':') {
        (namespace.to_string(), path.to_string())
    } else {
        ("minecraft".to_string(), id.to_string())
    }
}
