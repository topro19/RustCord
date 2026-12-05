//! Port of Vencord's CallTimer: displays elapsed time in the active voice call.

use crate::{Plugin, PluginMeta, PluginSettings, SettingDef};

pub const ID: &str = "CallTimer";

pub struct CallTimer;

pub fn format_duration(secs: u64, format: &str) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    match format {
        "human" => {
            if h > 0 {
                format!("{h}h {m}m {s}s")
            } else if m > 0 {
                format!("{m}m {s}s")
            } else {
                format!("{s}s")
            }
        }
        "digital" => {
            if h > 0 {
                format!("{h}:{m:02}:{s:02}")
            } else {
                format!("{m}:{s:02}")
            }
        }
        // "stopwatch" (default, matching Vencord's stopwatch format)
        _ => {
            if h > 0 {
                format!("{h:02}:{m:02}:{s:02}")
            } else {
                format!("{m:02}:{s:02}")
            }
        }
    }
}

pub fn format_from_settings(settings: &PluginSettings, secs: u64) -> String {
    format_duration(secs, &settings.text("format"))
}

impl Plugin for CallTimer {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "CallTimer",
            description: "Adds a live timer to the Voice Connected panel showing how long you've been in the call.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("CallTimer"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "format",
            "Timer format",
            "How the elapsed call duration is formatted.",
            "stopwatch",
            &[
                ("stopwatch", "Stopwatch (00:05:12)"),
                ("digital", "Digital (5:12)"),
                ("human", "Human (5m 12s)"),
            ],
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_all_modes() {
        assert_eq!(format_duration(75, "stopwatch"), "01:15");
        assert_eq!(format_duration(3665, "stopwatch"), "01:01:05");
        assert_eq!(format_duration(75, "digital"), "1:15");
        assert_eq!(format_duration(75, "human"), "1m 15s");
    }
}
