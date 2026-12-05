//! Port of Vencord's DisableCallIdle: prevents automatic idle disconnects
//! or idle throttling while connected to a voice call.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "DisableCallIdle";

pub struct DisableCallIdle;

impl Plugin for DisableCallIdle {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "DisableCallIdle",
            description: "Prevents getting kicked or throttled for being idle while in a voice call.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("DisableCallIdle"),
            default_enabled: true,
        }
    }
}
