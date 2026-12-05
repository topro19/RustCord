//! Port of Vencord's Decor: fetches custom avatar decorations from
//! decor.fieryflames.dev and overlays them on avatars.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "Decor";

pub struct Decor;

impl Plugin for Decor {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "Decor",
            description: "Displays custom community avatar decorations from Decor (decor.fieryflames.dev).",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("Decor"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "agreedToGuidelines",
            "Agreed to Decor guidelines",
            "Required before fetching/showing Decor presets.",
            true,
        )]
    }
}
