//! Port of Vencord's FakeProfileThemes: decodes `[#hex1,#hex2]` (plain or
//! invisible Unicode 3y3 tag-block encoded) theme colors from user bios.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "FakeProfileThemes";

pub struct FakeProfileThemes;

/// Decode invisible Unicode Tags (`U+E0000..=U+E007F`) back into ASCII.
fn decode_3y3(input: &str) -> String {
    let mut out = String::new();
    for ch in input.chars() {
        let cp = ch as u32;
        if (0xE0000..=0xE007F).contains(&cp) {
            if let Some(ascii) = char::from_u32(cp - 0xE0000) {
                out.push(ascii);
            }
        }
    }
    out
}

fn parse_hex_color(s: &str) -> Option<u32> {
    let hex = s.trim().strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

fn parse_bracket_colors(text: &str) -> Option<(u32, u32)> {
    let mut rest = text;
    while let Some(start) = rest.find('[') {
        let after = &rest[start + 1..];
        let Some(end) = after.find(']') else { break };
        let inside = &after[..end];
        if let Some((a, b)) = inside.split_once(',') {
            if let (Some(ca), Some(cb)) = (parse_hex_color(a), parse_hex_color(b)) {
                return Some((ca, cb));
            }
        }
        rest = &after[end + 1..];
    }
    None
}

/// Extract `(primary, accent)` 0xRRGGBB colors from a bio if it carries a
/// FakeProfileThemes tag (either invisible 3y3 or plain `[#RRGGBB,#RRGGBB]`).
pub fn extract_bio_colors(bio: &str) -> Option<(u32, u32)> {
    let decoded = decode_3y3(bio);
    if !decoded.is_empty() {
        if let Some(colors) = parse_bracket_colors(&decoded) {
            return Some(colors);
        }
    }
    parse_bracket_colors(bio)
}

/// Strip invisible 3y3 tag characters from a bio for cleaner display.
pub fn strip_3y3(bio: &str) -> String {
    bio.chars().filter(|c| !(0xE0000..=0xE007F).contains(&(*c as u32))).collect()
}

impl Plugin for FakeProfileThemes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "FakeProfileThemes",
            description: "Applies FakeProfileThemes [#hex,#hex] / 3y3 profile colors encoded in user bios.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("FakeProfileThemes"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "nitroFirst",
            "Nitro themes take priority",
            "Prefer official Discord Nitro profile colors over FakeProfileThemes when a user has both.",
            true,
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_3y3(s: &str) -> String {
        s.chars().filter_map(|c| char::from_u32(c as u32 + 0xE0000)).collect()
    }

    #[test]
    fn parses_plain_and_3y3_bio_colors() {
        assert_eq!(extract_bio_colors("hello [#5865F2,#EB459E]"), Some((0x5865F2, 0xEB459E)));
        let hidden = format!("hi {}", encode_3y3("[#112233,#AABBCC]"));
        assert_eq!(extract_bio_colors(&hidden), Some((0x112233, 0xAABBCC)));
        assert_eq!(strip_3y3(&hidden).trim(), "hi");
    }
}
