use crate::assets::items::TintSource;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct RawModel {
    pub parent: Option<String>,
    #[serde(default)]
    pub textures: HashMap<String, String>,
    pub elements: Option<Vec<Element>>,
    pub display: Option<HashMap<String, DisplayTransform>>,
    pub gui_light: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Element {
    pub from: [f32; 3],
    pub to: [f32; 3],
    #[serde(default)]
    pub faces: HashMap<String, Face>,
    pub rotation: Option<ElementRotation>,
    #[serde(default = "default_shade")]
    pub shade: bool,
}

fn default_shade() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
pub struct ElementRotation {
    pub origin: [f32; 3],
    pub axis: String,
    pub angle: f32,
    #[serde(default)]
    pub rescale: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Face {
    pub uv: Option<[f32; 4]>,
    pub texture: String,
    pub cullface: Option<String>,
    pub rotation: Option<i32>,
    pub tintindex: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct DisplayTransform {
    #[serde(default)]
    pub rotation: [f32; 3],
    #[serde(default)]
    pub translation: [f32; 3],
    #[serde(default = "default_scale")]
    pub scale: [f32; 3],
}

fn default_scale() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}

#[derive(Debug, Clone)]
pub struct ResolvedModel {
    pub elements: Vec<ResolvedElement>,
    pub display: DisplayTransform,
    pub is_generated: bool,
    pub layer_textures: Vec<String>,
    pub tints: Vec<TintSource>,
    pub gui_light: String,
    pub is_special: bool,
    pub special_type: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ResolvedElement {
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub faces: HashMap<String, ResolvedFace>,
    pub rotation: Option<ElementRotation>,
    pub shade: bool,
}

#[derive(Debug, Clone)]
pub struct ResolvedFace {
    pub uv: [f32; 4],
    pub texture: String,
    pub cullface: Option<String>,
    pub rotation: i32,
    pub tintindex: Option<i32>,
}

impl Default for ResolvedModel {
    fn default() -> Self {
        Self {
            elements: vec![],
            display: DisplayTransform::default(),
            is_generated: false,
            layer_textures: vec![],
            tints: vec![],
            gui_light: "side".to_string(),
            is_special: false,
            special_type: None,
        }
    }
}

impl ResolvedModel {
    pub fn get_gui_display(&self) -> &DisplayTransform {
        &self.display
    }
}
