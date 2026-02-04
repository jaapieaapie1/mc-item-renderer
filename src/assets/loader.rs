use crate::assets::items::{ItemsDefinition, TintSource};
use crate::assets::model::{
    DisplayTransform, Element, RawModel, ResolvedElement, ResolvedFace, ResolvedModel,
};
use crate::assets::texture::{load_texture, parse_resource_id};
use anyhow::{anyhow, Context, Result};
use image::RgbaImage;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub struct AssetLoader {
    assets_path: PathBuf,
}

impl AssetLoader {
    pub fn new(assets_path: &Path) -> Self {
        Self {
            assets_path: assets_path.to_path_buf(),
        }
    }

    pub fn load_item(&self, item_id: &str) -> Result<ResolvedModel> {
        let (namespace, path) = parse_resource_id(item_id);

        let items_path = self
            .assets_path
            .join(&namespace)
            .join("items")
            .join(format!("{}.json", path));

        let items_json = fs::read_to_string(&items_path)
            .with_context(|| format!("Failed to read items file: {}", items_path.display()))?;

        let items_def: ItemsDefinition = serde_json::from_str(&items_json)
            .with_context(|| format!("Failed to parse items file: {}", items_path.display()))?;

        let (model_path, tints, special_type) = items_def
            .model
            .resolve_first_model()
            .ok_or_else(|| anyhow!("No model found for item '{}'", item_id))?;

        if special_type.is_some() {
            return Ok(ResolvedModel {
                is_special: true,
                special_type,
                ..Default::default()
            });
        }

        self.load_model(&model_path, tints)
    }

    pub fn load_model(&self, model_id: &str, tints: Vec<TintSource>) -> Result<ResolvedModel> {
        let chain = self.load_model_chain(model_id)?;

        let is_generated = chain.iter().any(|(id, _)| id == "builtin/generated");

        let mut merged_textures: HashMap<String, String> = HashMap::new();
        let mut merged_elements: Option<Vec<Element>> = None;
        let mut merged_display: HashMap<String, DisplayTransform> = HashMap::new();
        let mut gui_light = "side".to_string();

        for (_, model) in chain.iter().rev() {
            for (k, v) in &model.textures {
                merged_textures.insert(k.clone(), v.clone());
            }
            if model.elements.is_some() {
                merged_elements = model.elements.clone();
            }
            if let Some(display) = &model.display {
                for (k, v) in display {
                    merged_display.insert(k.clone(), v.clone());
                }
            }
            if let Some(light) = &model.gui_light {
                gui_light = light.clone();
            }
        }

        let resolved_textures = self.resolve_texture_references(&merged_textures);

        let layer_textures = self.extract_layer_textures(&resolved_textures);

        let display = merged_display
            .get("gui")
            .cloned()
            .unwrap_or_else(|| DisplayTransform {
                rotation: [30.0, 225.0, 0.0],
                translation: [0.0, 0.0, 0.0],
                scale: [0.625, 0.625, 0.625],
            });

        let elements = if let Some(elements) = merged_elements {
            self.resolve_elements(&elements, &resolved_textures)?
        } else {
            vec![]
        };

        Ok(ResolvedModel {
            elements,
            display,
            is_generated,
            layer_textures,
            tints,
            gui_light,
            is_special: false,
            special_type: None,
        })
    }

    fn load_model_chain(&self, model_id: &str) -> Result<Vec<(String, RawModel)>> {
        let mut chain = Vec::new();
        let mut current_id = model_id.to_string();
        let mut visited = std::collections::HashSet::new();

        loop {
            if visited.contains(&current_id) {
                return Err(anyhow!("Circular model reference detected: {}", current_id));
            }
            visited.insert(current_id.clone());

            if current_id == "builtin/generated" || current_id == "minecraft:builtin/generated" {
                chain.push(("builtin/generated".to_string(), RawModel::default()));
                break;
            }

            if current_id.starts_with("builtin/") {
                chain.push((current_id.clone(), RawModel::default()));
                break;
            }

            let (namespace, path) = parse_resource_id(&current_id);
            let model_path = self
                .assets_path
                .join(&namespace)
                .join("models")
                .join(format!("{}.json", path));

            let model_json = fs::read_to_string(&model_path)
                .with_context(|| format!("Failed to read model file: {}", model_path.display()))?;

            let model: RawModel = serde_json::from_str(&model_json)
                .with_context(|| format!("Failed to parse model file: {}", model_path.display()))?;

            let parent = model.parent.clone();
            chain.push((current_id.clone(), model));

            if let Some(parent_id) = parent {
                current_id = parent_id;
            } else {
                break;
            }
        }

        Ok(chain)
    }

    fn resolve_texture_references(
        &self,
        textures: &HashMap<String, String>,
    ) -> HashMap<String, String> {
        let mut resolved = HashMap::new();

        for (key, value) in textures {
            let final_value = self.resolve_single_texture(value, textures);
            resolved.insert(key.clone(), final_value);
        }

        resolved
    }

    fn resolve_single_texture(&self, value: &str, textures: &HashMap<String, String>) -> String {
        if let Some(ref_name) = value.strip_prefix('#') {
            if let Some(referenced) = textures.get(ref_name) {
                self.resolve_single_texture(referenced, textures)
            } else {
                value.to_string()
            }
        } else {
            value.to_string()
        }
    }

    fn extract_layer_textures(&self, textures: &HashMap<String, String>) -> Vec<String> {
        let mut layers = Vec::new();
        for i in 0..16 {
            let key = format!("layer{}", i);
            if let Some(tex) = textures.get(&key) {
                layers.push(tex.clone());
            } else {
                break;
            }
        }
        layers
    }

    fn resolve_elements(
        &self,
        elements: &[Element],
        textures: &HashMap<String, String>,
    ) -> Result<Vec<ResolvedElement>> {
        let mut resolved = Vec::new();

        for element in elements {
            let mut resolved_faces = HashMap::new();

            for (face_name, face) in &element.faces {
                let texture_ref = face.texture.strip_prefix('#').unwrap_or(&face.texture);
                let texture = textures
                    .get(texture_ref)
                    .cloned()
                    .unwrap_or_else(|| face.texture.clone());

                let uv = face
                    .uv
                    .unwrap_or_else(|| self.default_uv_for_face(face_name, element));

                resolved_faces.insert(
                    face_name.clone(),
                    ResolvedFace {
                        uv,
                        texture,
                        cullface: face.cullface.clone(),
                        rotation: face.rotation.unwrap_or(0),
                        tintindex: face.tintindex,
                    },
                );
            }

            resolved.push(ResolvedElement {
                from: element.from,
                to: element.to,
                faces: resolved_faces,
                rotation: element.rotation.clone(),
                shade: element.shade,
            });
        }

        Ok(resolved)
    }

    fn default_uv_for_face(&self, face_name: &str, element: &Element) -> [f32; 4] {
        let from = element.from;
        let to = element.to;

        match face_name {
            "up" | "down" => [from[0], from[2], to[0], to[2]],
            "north" | "south" => [from[0], 16.0 - to[1], to[0], 16.0 - from[1]],
            "east" | "west" => [from[2], 16.0 - to[1], to[2], 16.0 - from[1]],
            _ => [0.0, 0.0, 16.0, 16.0],
        }
    }

    pub fn load_texture(&self, texture_id: &str) -> Result<RgbaImage> {
        load_texture(&self.assets_path, texture_id)
    }

    pub fn load_colormap(&self, name: &str) -> Result<RgbaImage> {
        let colormap_path = self
            .assets_path
            .join("minecraft")
            .join("textures")
            .join("colormap")
            .join(format!("{}.png", name));

        let img = image::open(&colormap_path)
            .with_context(|| format!("Failed to load colormap: {}", colormap_path.display()))?;

        Ok(img.to_rgba8())
    }

    pub fn assets_path(&self) -> &Path {
        &self.assets_path
    }
}
