//! Port of Vencord's USRBG: fetches the USRBG custom profile banner database
//! and applies custom banners to profile cards and voice call tiles.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "USRBG";

pub struct Usrbg;

impl Plugin for Usrbg {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "USRBG",
            description: "Displays custom USRBG banners on user profiles and voice call tiles.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("USRBG"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("nitroFirst", "Nitro banners take priority", "Keep official Nitro banners when a user has both.", true),
            SettingDef::bool("voiceBackground", "Voice backgrounds", "Use USRBG banners as backgrounds on voice call tiles.", true),
        ]
    }
}
