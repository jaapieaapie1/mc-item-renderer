use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;
use std::time::Instant;

use mc_item_renderer::{render_item, RenderOptions};

/// Minecraft Item/Block Renderer - Renders items and blocks to PNG images
#[derive(Parser, Debug)]
#[command(name = "mc-item-renderer")]
#[command(about = "Render Minecraft items and blocks to PNG images")]
struct Args {
    /// Item ID to render (e.g., minecraft:diamond_sword)
    #[arg(short, long)]
    item: String,

    /// Output PNG file path
    #[arg(short, long)]
    output: PathBuf,

    /// Output image size in pixels (default: 64)
    #[arg(short, long, default_value = "64")]
    size: u32,

    /// Apply enchantment glint effect
    #[arg(short, long, default_value = "false")]
    enchanted: bool,

    /// Path to Minecraft assets directory (default: ./assets)
    #[arg(short, long, default_value = "./assets")]
    assets: PathBuf,
}

fn main() -> Result<()> {
    env_logger::init();

    let args = Args::parse();

    let options = RenderOptions {
        item_id: args.item,
        output_path: args.output,
        size: args.size,
        enchanted: args.enchanted,
        assets_path: args.assets,
    };

    let start = Instant::now();
    let timings = render_item(&options).context("Failed to render item")?;
    let total = start.elapsed();

    println!(
        "Rendered to {} (total: {} ms | load: {} ms, mesh: {} ms, gpu_init: {} ms, render: {} ms, glint: {} ms, save: {} ms)",
        options.output_path.display(),
        total.as_millis(),
        timings.model_loading.as_millis(),
        timings.mesh_generation.as_millis(),
        timings.gpu_init.as_millis(),
        timings.rendering.as_millis(),
        timings.glint.as_millis(),
        timings.saving.as_millis(),
    );
    Ok(())
}
