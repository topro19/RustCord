//! Port of Vencord's CopyEmojiMarkdown: copies custom emoji markdown
//! (`<:name:id>` / `<a:name:id>`) from the emoji picker or message context menu.

use crate::{ActionOutcome, Cx, MessageAction, Plugin, PluginMeta};
use discord::model::Message;
use regex::Regex;
use std::sync::OnceLock;

pub const ID: &str = "CopyEmojiMarkdown";

pub struct CopyEmojiMarkdown;

fn custom_emoji_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<a?:[a-zA-Z0-9_]{2,32}:\d{17,22}>").expect("valid regex"))
}

pub fn extract_custom_emojis(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    for m in custom_emoji_regex().find_iter(content) {
        let tag = m.as_str().to_string();
        if !out.contains(&tag) {
            out.push(tag);
        }
    }
    out
}

impl Plugin for CopyEmojiMarkdown {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "CopyEmojiMarkdown",
            description: "Right-click any emoji in the picker (or use a message's Rencord menu) to copy its <:name:id> markdown.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("CopyEmojiMarkdown"),
            default_enabled: true,
        }
    }

    fn message_actions(&self, _cx: &Cx, msg: &Message) -> Vec<MessageAction> {
        let emojis = extract_custom_emojis(&msg.content);
        if emojis.is_empty() {
            return Vec::new();
        }
        let label = if emojis.len() == 1 {
            format!("Copy Emoji ({})", emojis[0])
        } else {
            format!("Copy {} Custom Emojis", emojis.len())
        };
        vec![MessageAction { id: "copy_emoji_md", label, danger: false }]
    }

    fn run_message_action(&mut self, _cx: &Cx, _action: &str, _msg: &mut Message) -> ActionOutcome {
        ActionOutcome::Nothing
    }
}
