//! Port of Vencord's UnlockedAvatarZoom: allows zooming avatars past 1× and
//! raises the media viewer's maximum zoom factor.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "UnlockedAvatarZoom";

pub struct UnlockedAvatarZoom;

impl Plugin for UnlockedAvatarZoom {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "UnlockedAvatarZoom",
            description: "Allows zooming avatars and profile pictures up to your configured zoom multiplier.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("UnlockedAvatarZoom"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::number(
            "zoomMultiplier",
            "Zoom multiplier",
            "How far avatars can zoom in (default 4×).",
            4.0,
            1.0,
            16.0,
        )]
    }
}
