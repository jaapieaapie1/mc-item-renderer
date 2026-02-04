use crate::assets::loader::AssetLoader;
use anyhow::{Context, Result};
use image::{Rgba, RgbaImage};

pub fn apply_glint(image: &mut RgbaImage, loader: &AssetLoader) -> Result<()> {
    let glint_texture = loader
        .load_texture("minecraft:misc/enchanted_glint_item")
        .context("Failed to load enchantment glint texture")?;

    let (width, height) = image.dimensions();
    let (glint_w, glint_h) = glint_texture.dimensions();

    let purple_tint = [0.6f32, 0.3, 0.9];
    let intensity = 0.5f32;

    let scale = 4.0f32;

    for y in 0..height {
        for x in 0..width {
            let pixel = image.get_pixel(x, y);

            if pixel[3] == 0 {
                continue;
            }

            let glint_x = ((x as f32 * scale) as u32) % glint_w;
            let glint_y = ((y as f32 * scale) as u32) % glint_h;
            let glint_pixel = glint_texture.get_pixel(glint_x, glint_y);

            let glint_brightness = glint_pixel[0] as f32 / 255.0;

            let add_r = glint_brightness * purple_tint[0] * intensity * 255.0;
            let add_g = glint_brightness * purple_tint[1] * intensity * 255.0;
            let add_b = glint_brightness * purple_tint[2] * intensity * 255.0;

            let new_r = (pixel[0] as f32 + add_r).min(255.0) as u8;
            let new_g = (pixel[1] as f32 + add_g).min(255.0) as u8;
            let new_b = (pixel[2] as f32 + add_b).min(255.0) as u8;

            image.put_pixel(x, y, Rgba([new_r, new_g, new_b, pixel[3]]));
        }
    }

    Ok(())
}
