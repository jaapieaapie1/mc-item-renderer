use crate::assets::items::TintSource;
use crate::assets::loader::AssetLoader;

pub fn resolve_tint(tint: &TintSource, loader: &AssetLoader) -> [f32; 4] {
    match tint {
        TintSource::Constant { value } => int_color_to_float(*value),
        TintSource::Grass {
            temperature,
            downfall,
        } => resolve_grass_tint(loader, *temperature, *downfall),
        TintSource::Dye { default } => {
            if let Some(color) = default {
                int_color_to_float(*color)
            } else {
                [1.0, 1.0, 1.0, 1.0]
            }
        }
        TintSource::Firework { default }
        | TintSource::Potion { default }
        | TintSource::MapColor { default }
        | TintSource::Team { default } => {
            if let Some(color) = default {
                int_color_to_float(*color)
            } else {
                [1.0, 1.0, 1.0, 1.0]
            }
        }
        TintSource::CustomModelData { default, .. } => {
            if let Some(color) = default {
                int_color_to_float(*color)
            } else {
                [1.0, 1.0, 1.0, 1.0]
            }
        }
    }
}

fn int_color_to_float(color: i32) -> [f32; 4] {
    let bytes = color.to_be_bytes();
    [
        bytes[1] as f32 / 255.0,
        bytes[2] as f32 / 255.0,
        bytes[3] as f32 / 255.0,
        1.0,
    ]
}

fn resolve_grass_tint(loader: &AssetLoader, temperature: f32, downfall: f32) -> [f32; 4] {
    if let Ok(colormap) = loader.load_colormap("grass") {
        let (width, height) = colormap.dimensions();

        let temp = temperature.clamp(0.0, 1.0);
        let down = downfall.clamp(0.0, 1.0);

        let adjusted_down = down * temp;

        let x = ((1.0 - temp) * (width - 1) as f32) as u32;
        let y = ((1.0 - adjusted_down) * (height - 1) as f32) as u32;

        let x = x.min(width - 1);
        let y = y.min(height - 1);

        let pixel = colormap.get_pixel(x, y);
        [
            pixel[0] as f32 / 255.0,
            pixel[1] as f32 / 255.0,
            pixel[2] as f32 / 255.0,
            1.0,
        ]
    } else {
        [0.47, 0.74, 0.34, 1.0]
    }
}
