//! Port of Vencord's PlatformIndicators: shows desktop, mobile, web, and
//! embedded platform badges in member lists, profiles, and chat messages.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "PlatformIndicators";

pub struct PlatformIndicators;

impl Plugin for PlatformIndicators {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "PlatformIndicators",
            description: "Adds Desktop, Mobile, Web, and Embedded platform icons next to users in member lists, messages, and profiles.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("PlatformIndicators"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("list", "Show in member list", "Display platform icons next to members.", true),
            SettingDef::bool("badges", "Show in profiles", "Display platform icons on profile cards.", true),
            SettingDef::bool("messages", "Show in messages", "Display platform icons beside message authors.", true),
            SettingDef::bool("colorMobileIndicator", "Color mobile icon", "Match Discord's status color on the mobile indicator.", true),
        ]
    }
}
