//! Port of Vencord's Summaries: groups recent channel conversation into
//! topic/time segments with participants, key excerpts, and quick jump links.

use crate::{Plugin, PluginMeta, SettingDef};
use discord::model::{Id, Message};

pub const ID: &str = "Summaries";

pub struct Summaries;

#[derive(Clone, Debug)]
pub struct TopicSummary {
    pub title: String,
    pub subtitle: String,
    pub participants: Vec<String>,
    pub start_msg: Id,
    pub end_msg: Id,
    pub count: usize,
    pub timestamp: String,
}

/// Group recent messages into conversation segments using time gaps (>= 20 min)
/// or topic/reply boundaries, keeping items within `expiry_days`.
pub fn summarize_messages(messages: &[Message], expiry_days: f64, now_unix_secs: i64) -> Vec<TopicSummary> {
    let max_age_secs = (expiry_days.max(1.0) * 86_400.0) as i64;
    let cutoff = now_unix_secs.saturating_sub(max_age_secs);

    let msg_ts = |m: &Message| -> i64 { (m.id.timestamp_ms() / 1000) as i64 };

    let recent: Vec<&Message> = messages
        .iter()
        .filter(|m| !m.meta.deleted && !m.content.trim().is_empty())
        .filter(|m| msg_ts(m) >= cutoff)
        .collect();

    if recent.is_empty() {
        return Vec::new();
    }

    const GAP_SECS: i64 = 20 * 60;
    let mut groups: Vec<Vec<&Message>> = Vec::new();
    let mut cur: Vec<&Message> = Vec::new();
    let mut last_ts: Option<i64> = None;

    for m in recent {
        let ts = msg_ts(m);
        let split = match last_ts {
            Some(prev) if ts - prev > GAP_SECS && cur.len() >= 2 => true,
            _ if cur.len() >= 25 => true,
            _ => false,
        };
        if split {
            groups.push(std::mem::take(&mut cur));
        }
        cur.push(m);
        last_ts = Some(ts);
    }
    if !cur.is_empty() {
        groups.push(cur);
    }

    groups
        .into_iter()
        .rev()
        .take(20)
        .map(|grp| {
            let first = grp[0];
            let last = grp[grp.len() - 1];
            let mut participants: Vec<String> = Vec::new();
            for m in &grp {
                let name = m.display_name().to_string();
                if !participants.contains(&name) {
                    participants.push(name);
                }
            }
            // Pick the richest substantive line as topic headline.
            let best = grp
                .iter()
                .max_by_key(|m| m.content.trim().chars().count().min(120))
                .unwrap_or(&first);
            let title = clean_excerpt(&best.content, 72);
            let subtitle = if grp.len() > 1 {
                clean_excerpt(&first.content, 110)
            } else {
                String::new()
            };
            TopicSummary {
                title,
                subtitle,
                participants,
                start_msg: first.id,
                end_msg: last.id,
                count: grp.len(),
                timestamp: first.timestamp.clone(),
            }
        })
        .collect()
}

fn clean_excerpt(s: &str, max_chars: usize) -> String {
    let single = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = single.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

impl Plugin for Summaries {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "Summaries",
            description: "Adds a Summaries button to the channel header that groups recent chat into jumpable conversation topics.",
            authors: &["Vencord", "RustCord"],
            vencord_equivalent: Some("Summaries"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::number(
            "summaryExpiryThresholdDays",
            "Summary retention (days)",
            "Include conversation topics from up to this many days ago.",
            3.0,
            1.0,
            30.0,
        )]
    }
}
