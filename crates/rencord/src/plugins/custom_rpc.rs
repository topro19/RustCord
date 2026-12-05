//! Port of Vencord's CustomRPC: broadcasts a customizable Rich Presence activity
//! from Rencord settings without needing an external IPC application.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};
use serde_json::{json, Value};

pub const ID: &str = "CustomRPC";

pub struct CustomRpc;

/// Build `(client_id, rpc_activity_json)` suitable for RustCord's `Command::RpcActivities`
/// pipeline, or `None` if no activity name is configured.
pub fn build_rpc_activity(
    settings: &PluginSettings,
    app_started_secs: u64,
    enabled_at_secs: u64,
) -> Option<(String, Value)> {
    let name = settings.text("appName").trim().to_string();
    if name.is_empty() {
        return None;
    }
    let client_id = {
        let id = settings.text("appId").trim().to_string();
        if id.is_empty() {
            "1105152069706555432".to_string()
        } else {
            id
        }
    };
    let kind: u64 = settings.text("type").trim().parse().unwrap_or(3);
    let mut act = json!({
        "name": name,
        "type": kind,
    });
    let details = settings.text("details");
    if !details.trim().is_empty() {
        act["details"] = Value::String(details);
    }
    let state = settings.text("state");
    if !state.trim().is_empty() {
        act["state"] = Value::String(state);
    }
    let stream_url = settings.text("streamUrl");
    if kind == 1 && !stream_url.trim().is_empty() {
        act["url"] = Value::String(stream_url);
    }
    let ts_mode = settings.text("timestampMode");
    match ts_mode.as_str() {
        "1" => {
            act["timestamps"] = json!({ "start": app_started_secs });
        }
        "2" => {
            act["timestamps"] = json!({ "start": enabled_at_secs });
        }
        "3" => {
            if let Ok(custom) = settings.text("customTimestamp").trim().parse::<u64>() {
                act["timestamps"] = json!({ "start": custom });
            }
        }
        _ => {}
    }
    let mut assets = serde_json::Map::new();
    let large_img = settings.text("largeImage");
    if !large_img.trim().is_empty() {
        assets.insert("large_image".into(), Value::String(large_img));
    }
    let large_text = settings.text("largeText");
    if !large_text.trim().is_empty() {
        assets.insert("large_text".into(), Value::String(large_text));
    }
    let small_img = settings.text("smallImage");
    if !small_img.trim().is_empty() {
        assets.insert("small_image".into(), Value::String(small_img));
    }
    let small_text = settings.text("smallText");
    if !small_text.trim().is_empty() {
        assets.insert("small_text".into(), Value::String(small_text));
    }
    if !assets.is_empty() {
        act["assets"] = Value::Object(assets);
    }
    let mut buttons = Vec::new();
    for (lbl_key, url_key) in [("button1Text", "button1Url"), ("button2Text", "button2Url")] {
        let lbl = settings.text(lbl_key);
        let url = settings.text(url_key);
        if !lbl.trim().is_empty() && !url.trim().is_empty() {
            buttons.push(json!({ "label": lbl, "url": url }));
        }
    }
    if !buttons.is_empty() {
        act["buttons"] = Value::Array(buttons);
    }
    Some((client_id, act))
}

impl Plugin for CustomRpc {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "CustomRPC",
            description: "Set a customizable Rich Presence activity directly from RustCord.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("CustomRPC"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select(
                "type",
                "Activity type",
                "How your custom activity is phrased on your profile.",
                "3",
                &[
                    ("0", "Playing"),
                    ("1", "Streaming"),
                    ("2", "Listening to"),
                    ("3", "Watching"),
                    ("5", "Competing in"),
                ],
            ),
            SettingDef::text("appName", "Activity name", "Name shown after Playing / Watching / Listening to.", "RustCord", false),
            SettingDef::text("appId", "Application ID (optional)", "Discord Application ID for custom assets.", "1105152069706555432", false),
            SettingDef::text("details", "Details", "First line under the activity name.", "Line 1", false),
            SettingDef::text("state", "State", "Second line under details.", "Line 2", false),
            SettingDef::text("streamUrl", "Stream URL (for Streaming)", "Twitch or YouTube URL.", "https://twitch.tv/...", false),
            SettingDef::select(
                "timestampMode",
                "Timestamp mode",
                "Elapsed timer shown on your activity.",
                "0",
                &[
                    ("0", "None"),
                    ("1", "Since RustCord opened"),
                    ("2", "Since CustomRPC started"),
                    ("3", "Custom Unix timestamp"),
                ],
            ),
            SettingDef::text("customTimestamp", "Custom Unix timestamp", "Seconds since epoch when Timestamp mode is Custom.", "", false),
            SettingDef::text("largeImage", "Large image URL / key", "Direct image URL or Discord app asset key.", "https://...", false),
            SettingDef::text("largeText", "Large image tooltip", "Hover text on the large image.", "", false),
            SettingDef::text("smallImage", "Small image URL / key", "Direct image URL or Discord app asset key.", "", false),
            SettingDef::text("smallText", "Small image tooltip", "Hover text on the small image.", "", false),
            SettingDef::text("button1Text", "Button 1 label", "Optional Rich Presence button label.", "", false),
            SettingDef::text("button1Url", "Button 1 URL", "https://...", "", false),
            SettingDef::text("button2Text", "Button 2 label", "Optional second button label.", "", false),
            SettingDef::text("button2Url", "Button 2 URL", "https://...", "", false),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingValue;
    use std::collections::BTreeMap;

    #[test]
    fn builds_watching_activity_when_named() {
        let mut vals = BTreeMap::new();
        vals.insert("appName".into(), SettingValue::Text("Anime".into()));
        vals.insert("details".into(), SettingValue::Text("Episode 12".into()));
        let s = PluginSettings::new(CustomRpc.settings(), vals);
        let (id, act) = build_rpc_activity(&s, 100, 200).expect("activity");
        assert!(!id.is_empty());
        assert_eq!(act["type"], 3);
        assert_eq!(act["name"], "Anime");
        assert_eq!(act["details"], "Episode 12");
    }
}
