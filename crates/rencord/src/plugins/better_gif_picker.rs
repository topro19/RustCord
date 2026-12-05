//! Port of Vencord's BetterGifPicker: quick navigation pills, one-click URL copy,
//! Shift-click multi-send, and direct Favourites option in the GIF picker.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "BetterGifPicker";

pub struct BetterGifPicker;

impl Plugin for BetterGifPicker {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "BetterGifPicker",
            description: "Adds quick Favourites/Trending tabs, a copy-URL button on GIFs, and Shift-click to keep the picker open.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("BetterGifPicker"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "openFavourites",
            "Start on Favourites",
            "Open directly to your Favourites tab when switching to GIFs.",
            false,
        )]
    }
}
