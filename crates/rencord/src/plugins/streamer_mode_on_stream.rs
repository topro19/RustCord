//! Port of Vencord's StreamerModeOnStream: automatically turns Streamer Mode
//! on when you start Go Live and restores it when your stream ends.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "StreamerModeOnStream";

pub struct StreamerModeOnStream;

impl Plugin for StreamerModeOnStream {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "StreamerModeOnStream",
            description: "Automatically enables Streamer Mode while you are Go Live streaming and restores it afterwards.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("StreamerModeOnStream"),
            default_enabled: true,
        }
    }
}
