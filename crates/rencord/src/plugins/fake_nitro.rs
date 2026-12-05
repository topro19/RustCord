//! Port of Vencord's FakeNitro: unlocks cross-server & animated emoji/stickers
//! via CDN link/hyperlink fallbacks and defaults Go Live to higher quality.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use discord::model::Id;
use regex::Regex;
use std::sync::OnceLock;

pub const ID: &str = "FakeNitro";

pub struct FakeNitro;

fn emoji_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<(a?):([a-zA-Z0-9_]{2,32}):(\d{17,22})>").expect("valid regex"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FakeNitroMedia {
    Emoji { id: Id, animated: bool },
    Sticker { id: Id, animated: bool },
}

/// Recognize Discord CDN emoji/sticker links produced by FakeNitro (both masked
/// `[name](url)` and bare URLs).
pub fn parse_fake_nitro_media_url(raw: &str) -> Option<FakeNitroMedia> {
    let url = url::Url::parse(raw.trim()).ok()?;
    let host = url.host_str()?.to_ascii_lowercase();
    if !matches!(host.as_str(), "cdn.discordapp.com" | "media.discordapp.net") {
        return None;
    }
    let mut segs = url.path_segments()?;
    let kind = segs.next()?;
    let file = segs.next()?;
    if segs.next().is_some() {
        return None;
    }
    let (id_str, ext) = file.split_once('.')?;
    let id = Id(id_str.parse::<u64>().ok()?);
    let ext = ext.to_ascii_lowercase();
    let animated = ext == "gif"
        || ext == "apng"
        || url.query_pairs().any(|(k, v)| k == "animated" && v == "true");
    match kind {
        "emojis" if matches!(ext.as_str(), "png" | "webp" | "gif") => {
            Some(FakeNitroMedia::Emoji { id, animated })
        }
        "stickers" if matches!(ext.as_str(), "png" | "webp" | "gif" | "apng") => {
            Some(FakeNitroMedia::Sticker { id, animated })
        }
        _ => None,
    }
}

pub fn emoji_cdn_url(id: Id, animated: bool, size: u32) -> String {
    let ext = if animated { "gif" } else { "webp" };
    format!("https://cdn.discordapp.com/emojis/{id}.{ext}?size={size}&quality=lossless")
}

pub fn sticker_cdn_url(id: Id, format: u8, size: u32) -> String {
    // Discord sticker format_type: 1 PNG, 2 APNG, 3 Lottie, 4 GIF.
    let ext = match format {
        4 => "gif",
        _ => "png",
    };
    format!("https://media.discordapp.net/stickers/{id}.{ext}?size={size}&quality=lossless")
}

pub fn format_emoji_link(settings: &PluginSettings, name: &str, id: Id, animated: bool) -> String {
    let size = settings.number("emojiSize").round().clamp(16.0, 128.0) as u32;
    let url = emoji_cdn_url(id, animated, size);
    if settings.bool("useHyperLinks") {
        let template = settings.text("hyperLinkText");
        let label = if template.trim().is_empty() {
            name.to_string()
        } else {
            template.replace("{{NAME}}", name)
        };
        format!("[{label}]({url})")
    } else {
        url
    }
}

pub fn format_sticker_link(settings: &PluginSettings, name: &str, id: Id, format: u8) -> String {
    let size = settings.number("stickerSize").round().clamp(64.0, 320.0) as u32;
    let url = sticker_cdn_url(id, format, size);
    if settings.bool("useHyperLinks") {
        format!("[{name}]({url})")
    } else {
        url
    }
}

/// Replace `<:name:id>` / `<a:name:id>` with FakeNitro links when `is_usable(id)`
/// returns `false` (i.e. Nitro would otherwise be required).
pub fn transform_message_emojis(
    settings: &PluginSettings,
    content: &str,
    mut is_usable: impl FnMut(Id) -> bool,
) -> String {
    if !settings.bool("enableEmojiBypass") || !settings.bool("transformEmojis") {
        return content.to_string();
    }
    emoji_regex()
        .replace_all(content, |caps: &regex::Captures| {
            let animated = !caps[1].is_empty();
            let name = &caps[2];
            let Ok(id_num) = caps[3].parse::<u64>() else {
                return caps[0].to_string();
            };
            let id = Id(id_num);
            if is_usable(id) {
                caps[0].to_string()
            } else {
                format_emoji_link(settings, name, id, animated)
            }
        })
        .into_owned()
}

impl Plugin for FakeNitro {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "FakeNitro",
            description: "Allows sending external/animated emojis and stickers as CDN links, and defaults Go Live to 1080p 60fps.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("FakeNitro"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enableEmojiBypass", "Emoji bypass", "Unlock locked custom/animated emojis and send them as links.", true),
            SettingDef::bool("transformEmojis", "Transform emojis in messages", "Convert unusable <:name:id> tags into FakeNitro links on send.", true),
            SettingDef::number("emojiSize", "Emoji size", "Size parameter (px) for sent emoji links.", 48.0, 16.0, 128.0),
            SettingDef::bool("enableStickerBypass", "Sticker bypass", "Unlock cross-server stickers and send them as links.", true),
            SettingDef::bool("transformStickers", "Transform stickers", "Send locked stickers as CDN links.", true),
            SettingDef::number("stickerSize", "Sticker size", "Size parameter (px) for sent sticker links.", 160.0, 64.0, 320.0),
            SettingDef::bool("enableStreamQualityBypass", "Stream quality bypass", "Default screen shares to 1080p 60fps without Nitro.", true),
            SettingDef::bool("useHyperLinks", "Use markdown hyperlinks", "Send [name](url) instead of a raw URL.", true),
            SettingDef::text_default("hyperLinkText", "Hyperlink label", "Text inside [label](url). Use {{NAME}} for the emoji name.", "{{NAME}}", "{{NAME}}", false),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_unusable_emoji_with_hyperlink() {
        let s = PluginSettings::new(FakeNitro.settings(), Default::default());
        let out = transform_message_emojis(&s, "hi <:cool:123456789012345678> <a:wave:987654321098765432>", |id| {
            id.0 == 123456789012345678
        });
        assert_eq!(
            out,
            "hi <:cool:123456789012345678> [wave](https://cdn.discordapp.com/emojis/987654321098765432.gif?size=48&quality=lossless)"
        );
    }

    #[test]
    fn parses_fake_nitro_emoji_and_sticker_urls() {
        assert_eq!(
            parse_fake_nitro_media_url("https://cdn.discordapp.com/emojis/987654321098765432.gif?size=48&quality=lossless"),
            Some(FakeNitroMedia::Emoji { id: Id(987654321098765432), animated: true })
        );
        assert_eq!(
            parse_fake_nitro_media_url("https://media.discordapp.net/stickers/111222333444555666.png?size=160"),
            Some(FakeNitroMedia::Sticker { id: Id(111222333444555666), animated: false })
        );
        assert_eq!(parse_fake_nitro_media_url("https://example.com/foo.png"), None);
    }
}
