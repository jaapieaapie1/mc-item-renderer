use anyhow::Result;
use image::{RgbaImage, Rgba, ImageBuffer};
use std::collections::HashMap;

pub struct TextureAtlas {
    pub image: RgbaImage,
    pub regions: HashMap<String, AtlasRegion>,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct AtlasRegion {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl TextureAtlas {
    pub fn new(textures: HashMap<String, RgbaImage>) -> Result<Self> {
        if textures.is_empty() {
            return Ok(Self {
                image: ImageBuffer::new(1, 1),
                regions: HashMap::new(),
                width: 1,
                height: 1,
            });
        }

        let mut sorted_textures: Vec<_> = textures.into_iter().collect();
        sorted_textures.sort_by(|a, b| {
            let area_a = a.1.width() * a.1.height();
            let area_b = b.1.width() * b.1.height();
            area_b.cmp(&area_a)
        });

        let total_area: u32 = sorted_textures.iter().map(|(_, img)| img.width() * img.height()).sum();
        let mut atlas_size = (total_area as f32).sqrt().ceil() as u32;
        atlas_size = atlas_size.next_power_of_two().max(16);

        let (final_image, final_regions) = pack_textures(&sorted_textures, atlas_size)?;

        Ok(Self {
            image: final_image,
            regions: final_regions,
            width: atlas_size,
            height: atlas_size,
        })
    }

    pub fn get_uv(&self, texture_id: &str, uv: [f32; 4]) -> [f32; 4] {
        if let Some(region) = self.regions.get(texture_id) {
            let atlas_w = self.width as f32;
            let atlas_h = self.height as f32;

            let u0 = (region.x as f32 + uv[0] * region.width as f32 / 16.0) / atlas_w;
            let v0 = (region.y as f32 + uv[1] * region.height as f32 / 16.0) / atlas_h;
            let u1 = (region.x as f32 + uv[2] * region.width as f32 / 16.0) / atlas_w;
            let v1 = (region.y as f32 + uv[3] * region.height as f32 / 16.0) / atlas_h;

            [u0, v0, u1, v1]
        } else {
            [0.0, 0.0, 1.0, 1.0]
        }
    }
}

fn pack_textures(textures: &[(String, RgbaImage)], atlas_size: u32) -> Result<(RgbaImage, HashMap<String, AtlasRegion>)> {
    let mut atlas: RgbaImage = ImageBuffer::from_pixel(atlas_size, atlas_size, Rgba([0, 0, 0, 0]));
    let mut regions = HashMap::new();

    let mut x = 0u32;
    let mut y = 0u32;
    let mut row_height = 0u32;

    for (name, img) in textures {
        let (w, h) = img.dimensions();

        if x + w > atlas_size {
            x = 0;
            y += row_height;
            row_height = 0;
        }

        if y + h > atlas_size {
            anyhow::bail!("Texture atlas overflow");
        }

        for py in 0..h {
            for px in 0..w {
                let pixel = img.get_pixel(px, py);
                atlas.put_pixel(x + px, y + py, *pixel);
            }
        }

        regions.insert(name.clone(), AtlasRegion {
            x,
            y,
            width: w,
            height: h,
        });

        x += w;
        row_height = row_height.max(h);
    }

    Ok((atlas, regions))
}
