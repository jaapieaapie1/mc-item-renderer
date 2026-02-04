use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ItemsModel {
    #[serde(rename = "minecraft:model")]
    Model {
        model: String,
        #[serde(default)]
        tints: Vec<TintSource>,
    },
    #[serde(rename = "minecraft:composite")]
    Composite { models: Vec<ItemsModel> },
    #[serde(rename = "minecraft:condition")]
    Condition {
        property: String,
        on_true: Box<ItemsModel>,
        on_false: Box<ItemsModel>,
    },
    #[serde(rename = "minecraft:select")]
    Select {
        property: String,
        #[serde(default)]
        cases: Vec<SelectCase>,
        fallback: Box<ItemsModel>,
    },
    #[serde(rename = "minecraft:range_dispatch")]
    RangeDispatch {
        property: String,
        #[serde(default)]
        entries: Vec<RangeEntry>,
        fallback: Box<ItemsModel>,
    },
    #[serde(rename = "minecraft:empty")]
    Empty {},
    #[serde(rename = "minecraft:special")]
    Special {
        base: String,
        model: SpecialModel,
    },
    #[serde(rename = "minecraft:bundle/selected_item")]
    BundleSelectedItem {},
}

#[derive(Debug, Clone, Deserialize)]
pub struct SelectCase {
    #[serde(rename = "when")]
    pub when_value: serde_json::Value,
    pub model: ItemsModel,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RangeEntry {
    pub threshold: f32,
    pub model: ItemsModel,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SpecialModel {
    #[serde(rename = "minecraft:chest")]
    Chest { texture: String },
    #[serde(rename = "minecraft:head")]
    Head {
        #[serde(default)]
        kind: String,
        #[serde(default)]
        texture: Option<String>,
    },
    #[serde(rename = "minecraft:shield")]
    Shield {},
    #[serde(rename = "minecraft:banner")]
    Banner {},
    #[serde(rename = "minecraft:trident")]
    Trident {},
    #[serde(rename = "minecraft:decorated_pot")]
    DecoratedPot {},
    #[serde(rename = "minecraft:standing_sign")]
    StandingSign { wood_type: String },
    #[serde(rename = "minecraft:hanging_sign")]
    HangingSign { wood_type: String },
    #[serde(rename = "minecraft:conduit")]
    Conduit {},
    #[serde(rename = "minecraft:bed")]
    Bed { texture: String },
    #[serde(rename = "minecraft:shulker_box")]
    ShulkerBox {
        #[serde(default)]
        texture: Option<String>,
    },
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TintSource {
    #[serde(rename = "minecraft:constant")]
    Constant { value: i32 },
    #[serde(rename = "minecraft:grass")]
    Grass {
        #[serde(default = "default_temperature")]
        temperature: f32,
        #[serde(default = "default_downfall")]
        downfall: f32,
    },
    #[serde(rename = "minecraft:dye")]
    Dye {
        #[serde(default)]
        default: Option<i32>,
    },
    #[serde(rename = "minecraft:firework")]
    Firework {
        #[serde(default)]
        default: Option<i32>,
    },
    #[serde(rename = "minecraft:potion")]
    Potion {
        #[serde(default)]
        default: Option<i32>,
    },
    #[serde(rename = "minecraft:map_color")]
    MapColor {
        #[serde(default)]
        default: Option<i32>,
    },
    #[serde(rename = "minecraft:team")]
    Team {
        #[serde(default)]
        default: Option<i32>,
    },
    #[serde(rename = "minecraft:custom_model_data")]
    CustomModelData {
        #[serde(default)]
        default: Option<i32>,
        #[serde(default)]
        index: i32,
    },
}

fn default_temperature() -> f32 {
    0.5
}

fn default_downfall() -> f32 {
    1.0
}

#[derive(Debug, Clone, Deserialize)]
pub struct ItemsDefinition {
    pub model: ItemsModel,
}

impl ItemsModel {
    pub fn resolve_first_model(&self) -> Option<(String, Vec<TintSource>, Option<String>)> {
        match self {
            ItemsModel::Model { model, tints } => Some((model.clone(), tints.clone(), None)),
            ItemsModel::Composite { models } => {
                models.first().and_then(|m| m.resolve_first_model())
            }
            ItemsModel::Condition { on_false, .. } => on_false.resolve_first_model(),
            ItemsModel::Select { fallback, .. } => fallback.resolve_first_model(),
            ItemsModel::RangeDispatch { fallback, .. } => fallback.resolve_first_model(),
            ItemsModel::Empty {} | ItemsModel::BundleSelectedItem {} => None,
            ItemsModel::Special { base, model } => {
                let special_type = match model {
                    SpecialModel::Chest { .. } => "chest",
                    SpecialModel::Head { .. } => "head",
                    SpecialModel::Shield {} => "shield",
                    SpecialModel::Banner {} => "banner",
                    SpecialModel::Trident {} => "trident",
                    SpecialModel::DecoratedPot {} => "decorated_pot",
                    SpecialModel::StandingSign { .. } => "standing_sign",
                    SpecialModel::HangingSign { .. } => "hanging_sign",
                    SpecialModel::Conduit {} => "conduit",
                    SpecialModel::Bed { .. } => "bed",
                    SpecialModel::ShulkerBox { .. } => "shulker_box",
                    SpecialModel::Unknown => "unknown",
                };
                Some((base.clone(), vec![], Some(special_type.to_string())))
            }
        }
    }
}
