//! Background fetchers for Vencord cosmetic services: USRBG custom profile
//! banners and Decor community avatar decorations.

use crate::backend::{Emitter, Event};
use discord::model::Id;
use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;

const USRBG_URL: &str = "https://usrbg.is-hardly.online/users";
const DECOR_API: &str = "https://decor.fieryflames.dev/api/users";
pub const DECOR_CDN: &str = "https://ugc.decor.fieryflames.dev";

#[derive(Deserialize)]
struct UsrbgResponse {
    endpoint: String,
    bucket: String,
    prefix: String,
    users: HashMap<String, String>,
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent("RustCord")
        .build()
        .map_err(|e| e.to_string())
}

pub async fn fetch_usrbg(em: Emitter) {
    let Ok(c) = client() else { return };
    let Ok(resp) = c.get(USRBG_URL).send().await else { return };
    if !resp.status().is_success() {
        return;
    }
    let Ok(data) = resp.json::<UsrbgResponse>().await else { return };
    let ep = data.endpoint.trim_end_matches('/');
    let bucket = data.bucket.trim_matches('/');
    let map = data
        .users
        .into_iter()
        .filter_map(|(uid, etag)| {
            let id = uid.parse::<u64>().ok().map(Id)?;
            let url = format!("{ep}/{bucket}/{}{uid}?{etag}", data.prefix);
            Some((id, url))
        })
        .collect();
    em.emit(Event::Usrbg(map));
}

pub async fn fetch_decor(em: Emitter, ids: Vec<Id>) {
    if ids.is_empty() {
        return;
    }
    let Ok(c) = client() else { return };
    let id_strings: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
    let Ok(ids_json) = serde_json::to_string(&id_strings) else { return };
    let Ok(resp) = c.get(DECOR_API).query(&[("ids", ids_json)]).send().await else { return };
    if !resp.status().is_success() {
        return;
    }
    let Ok(raw) = resp.json::<HashMap<String, Option<String>>>().await else { return };
    let mut out = HashMap::new();
    for id in ids {
        let hash = raw.get(&id.to_string()).cloned().unwrap_or(None);
        out.insert(id, hash);
    }
    em.emit(Event::Decor(out));
}
