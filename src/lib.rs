pub mod assets;
pub mod glint;
pub mod mesh;
pub mod render;
pub mod tint;

use anyhow::{anyhow, Context, Result};
use image::{ImageBuffer, Rgba, RgbaImage};
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub use assets::loader::AssetLoader;
pub use assets::model::ResolvedModel;
pub use mesh::generator::Mesh;
pub use render::renderer::Renderer;

pub struct RenderOptions {
    pub item_id: String,
    pub output_path: PathBuf,
    pub size: u32,
    pub enchanted: bool,
    pub assets_path: PathBuf,
}

#[derive(Debug, Default)]
pub struct RenderTimings {
    pub model_loading: Duration,
    pub mesh_generation: Duration,
    pub gpu_init: Duration,
    pub rendering: Duration,
    pub glint: Duration,
    pub saving: Duration,
}

pub fn render_item(options: &RenderOptions) -> Result<RenderTimings> {
    let mut timings = RenderTimings::default();
    let loader = AssetLoader::new(&options.assets_path);

    let start = Instant::now();
    let resolved = loader
        .load_item(&options.item_id)
        .with_context(|| format!("Failed to load item '{}'", options.item_id))?;
    timings.model_loading = start.elapsed();

    if resolved.is_special {
        eprintln!(
            "Warning: Special render type '{}' not yet supported",
            resolved.special_type.as_deref().unwrap_or("unknown")
        );
        return Ok(timings);
    }

    if resolved.is_generated {
        render_generated_item(options, &loader, &resolved, &mut timings)?;
    } else {
        render_3d_model(options, &loader, &resolved, &mut timings)?;
    }

    Ok(timings)
}

/// Render an item to PNG bytes using a shared Renderer instance.
/// This is optimized for server use where the GPU is initialized once.
pub fn render_to_bytes(
    item_id: &str,
    size: u32,
    enchanted: bool,
    loader: &AssetLoader,
    renderer: &Mutex<Renderer>,
) -> Result<(Vec<u8>, RenderTimings)> {
    let mut timings = RenderTimings::default();

    let start = Instant::now();
    let resolved = loader
        .load_item(item_id)
        .with_context(|| format!("Failed to load item '{}'", item_id))?;
    timings.model_loading = start.elapsed();

    if resolved.is_special {
        return Err(anyhow!(
            "Special render type '{}' not supported",
            resolved.special_type.as_deref().unwrap_or("unknown")
        ));
    }

    let output = if resolved.is_generated {
        render_generated_to_image(size, enchanted, loader, &resolved, &mut timings)?
    } else {
        render_3d_to_image(size, enchanted, loader, &resolved, renderer, &mut timings)?
    };

    let start = Instant::now();
    let mut bytes = Vec::new();
    let mut cursor = Cursor::new(&mut bytes);
    output
        .write_to(&mut cursor, image::ImageFormat::Png)
        .context("Failed to encode PNG")?;
    timings.saving = start.elapsed();

    Ok((bytes, timings))
}

fn render_generated_to_image(
    size: u32,
    enchanted: bool,
    loader: &AssetLoader,
    resolved: &ResolvedModel,
    timings: &mut RenderTimings,
) -> Result<RgbaImage> {
    let start = Instant::now();
    let mut output: RgbaImage = ImageBuffer::new(size, size);

    for (layer_idx, texture_path) in resolved.layer_textures.iter().enumerate() {
        let texture = loader
            .load_texture(texture_path)
            .with_context(|| format!("Failed to load layer texture '{}'", texture_path))?;

        let tint = resolved
            .tints
            .get(layer_idx)
            .map(|t| tint::resolve_tint(t, loader))
            .unwrap_or([1.0, 1.0, 1.0, 1.0]);

        let (tex_w, tex_h) = texture.dimensions();
        for y in 0..size {
            for x in 0..size {
                let src_x = (x * tex_w / size).min(tex_w - 1);
                let src_y = (y * tex_h / size).min(tex_h - 1);
                let src_pixel = texture.get_pixel(src_x, src_y);

                if src_pixel[3] > 0 {
                    let tinted = Rgba([
                        (src_pixel[0] as f32 * tint[0]).min(255.0) as u8,
                        (src_pixel[1] as f32 * tint[1]).min(255.0) as u8,
                        (src_pixel[2] as f32 * tint[2]).min(255.0) as u8,
                        src_pixel[3],
                    ]);
                    let dst = output.get_pixel_mut(x, y);
                    *dst = alpha_blend(*dst, tinted);
                }
            }
        }
    }
    timings.rendering = start.elapsed();

    if enchanted {
        let start = Instant::now();
        glint::apply_glint(&mut output, loader)?;
        timings.glint = start.elapsed();
    }

    Ok(output)
}

fn render_3d_to_image(
    size: u32,
    enchanted: bool,
    loader: &AssetLoader,
    resolved: &ResolvedModel,
    renderer: &Mutex<Renderer>,
    timings: &mut RenderTimings,
) -> Result<RgbaImage> {
    let start = Instant::now();
    let (mesh, atlas) = mesh::generator::generate_mesh(resolved, loader)?;
    timings.mesh_generation = start.elapsed();

    let start = Instant::now();
    let mut output = {
        let mut renderer = renderer
            .lock()
            .map_err(|e| anyhow!("Failed to acquire renderer lock: {}", e))?;
        renderer.render(&mesh, &atlas, &resolved.display, size)?
    };
    timings.rendering = start.elapsed();

    if enchanted {
        let start = Instant::now();
        glint::apply_glint(&mut output, loader)?;
        timings.glint = start.elapsed();
    }

    Ok(output)
}

fn render_generated_item(
    options: &RenderOptions,
    loader: &AssetLoader,
    resolved: &ResolvedModel,
    timings: &mut RenderTimings,
) -> Result<()> {
    let output =
        render_generated_to_image(options.size, options.enchanted, loader, resolved, timings)?;

    let start = Instant::now();
    output
        .save(&options.output_path)
        .context("Failed to save output image")?;
    timings.saving = start.elapsed();

    Ok(())
}

fn render_3d_model(
    options: &RenderOptions,
    loader: &AssetLoader,
    resolved: &ResolvedModel,
    timings: &mut RenderTimings,
) -> Result<()> {
    let start = Instant::now();
    let (mesh, atlas) = mesh::generator::generate_mesh(resolved, loader)?;
    timings.mesh_generation = start.elapsed();

    let start = Instant::now();
    let mut renderer = Renderer::new()?;
    timings.gpu_init = start.elapsed();

    let start = Instant::now();
    let mut output = renderer.render(&mesh, &atlas, &resolved.display, options.size)?;
    timings.rendering = start.elapsed();

    if options.enchanted {
        let start = Instant::now();
        glint::apply_glint(&mut output, loader)?;
        timings.glint = start.elapsed();
    }

    let start = Instant::now();
    output
        .save(&options.output_path)
        .context("Failed to save output image")?;
    timings.saving = start.elapsed();

    Ok(())
}

fn alpha_blend(dst: Rgba<u8>, src: Rgba<u8>) -> Rgba<u8> {
    use image::Rgba;

    let src_a = src[3] as f32 / 255.0;
    let dst_a = dst[3] as f32 / 255.0;
    let out_a = src_a + dst_a * (1.0 - src_a);

    if out_a == 0.0 {
        return Rgba([0, 0, 0, 0]);
    }

    let blend = |s: u8, d: u8| -> u8 {
        ((s as f32 * src_a + d as f32 * dst_a * (1.0 - src_a)) / out_a).min(255.0) as u8
    };

    Rgba([
        blend(src[0], dst[0]),
        blend(src[1], dst[1]),
        blend(src[2], dst[2]),
        (out_a * 255.0) as u8,
    ])
}
