//! Port of Vencord's oneko: draws a pixel-art cat that chases your mouse
//! cursor across RustCord and naps when idle.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "oneko";

pub struct Oneko;

impl Plugin for Oneko {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "oneko",
            description: "Spawns a cute pixel-art cat that chases your mouse cursor around the window.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("oneko"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::number(
            "speed",
            "Cat speed",
            "Movement speed in pixels per step (default 10).",
            10.0,
            4.0,
            28.0,
        )]
    }
}
