//! Cache offline: pesan yang dikirim lewat `DiscordoClient` harus tersedia
//! lagi setelah aplikasi ditutup (client baru dari file SQLite yang sama).

#![cfg(feature = "cache")]

use discordo_core::DiscordoClient;

fn temp_db(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join("discordo-cache-test");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.db"));
    let _ = std::fs::remove_file(&path);
    path
}

#[test]
fn message_survives_restart() {
    let path = temp_db("survives_restart");
    let channel = "c-hq-general";
    let content = "pesan yang harus selamat dari restart";

    {
        let client = DiscordoClient::open_cached(&path).expect("buka cache");
        client.send_message(channel, content).expect("kirim pesan");
        client.tick(now() + 5_000);
    }

    let reopened = DiscordoClient::open_cached(&path).expect("buka ulang cache");
    let messages = reopened.snapshot().messages.get(channel).cloned().unwrap_or_default();
    assert!(
        messages.iter().any(|m| m.content == content),
        "pesan tidak ditemukan setelah restart: {messages:?}"
    );
}

#[test]
fn cache_hydrates_seed_history() {
    let path = temp_db("hydrates_seed");
    let client = DiscordoClient::open_cached(&path).expect("buka cache");
    client.send_message("c-hq-general", "satu").expect("kirim");
    client.tick(now() + 5_000);

    let reopened = DiscordoClient::open_cached(&path).expect("buka ulang");
    let seeded = reopened.snapshot().messages.get("c-hq-general").cloned().unwrap_or_default();
    // Riwayat seed Guest Demo + pesan baru, urut sesuai insert.
    assert!(seeded.len() >= 2, "cache kosong: {seeded:?}");
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
