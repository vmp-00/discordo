//! Adapter data UI: baca snapshot `discordo-core` (bukan data mock statis).
//!
//! Guest Demo tetap terisi karena core menyemai `mock_data` saat start; mode
//! server/P2P mengisi daftar yang sama dari REST, jadi komponen tidak berubah.

use crate::models::*;
use crate::state::{bridge, mock_data};

pub fn servers() -> Vec<Server> {
    bridge::snapshot().servers
}

pub fn me() -> Profile {
    bridge::snapshot().me
}

pub fn members(_server_id: &str) -> Vec<Profile> {
    bridge::snapshot().members
}

pub fn channels(server_id: &str) -> Vec<Channel> {
    bridge::snapshot()
        .channels
        .into_iter()
        .filter(|c| c.server_id == server_id)
        .collect()
}

pub fn messages(channel_id: &str) -> Vec<Message> {
    bridge::snapshot()
        .messages
        .get(channel_id)
        .cloned()
        .unwrap_or_default()
}

/// Kategori dari seed demo; untuk channel hasil server (tanpa kategori) dibuat
/// satu grup "Teks" supaya sidebar tetap punya header.
pub fn categories(server_id: &str) -> Vec<Category> {
    let seeded = mock_data::categories(server_id);
    let chans = channels(server_id);
    if chans.is_empty() {
        return seeded;
    }
    let known: Vec<&str> = seeded.iter().map(|c| c.id.as_str()).collect();
    let all_known = chans
        .iter()
        .all(|c| c.category_id.as_deref().map(|id| known.contains(&id)).unwrap_or(false));
    if all_known {
        return seeded;
    }
    vec![Category { id: String::new(), name: "Teks".to_string(), position: 0 }]
}
