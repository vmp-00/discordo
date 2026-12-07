//! Mode koneksi UI: Guest Demo · Self-Hosted Server · P2P (iroh lewat server).
//!
//! Semua I/O lewat `discordo_core::services::ServerApi`; token & URL disimpan
//! di `localStorage` (web + WebView desktop) supaya login tidak hilang.

use dioxus::prelude::*;
use discordo_core::models::{Message, MessageStatus};
use discordo_core::services::{ApiAuthor, ApiDm, ApiEvent, ApiMessage, ServerApi};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::state::app_state::*;
use crate::state::bridge;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Guest,
    Server,
    P2p,
}

impl Mode {
    pub fn key(&self) -> &'static str {
        match self {
            Mode::Guest => "guest",
            Mode::Server => "server",
            Mode::P2p => "p2p",
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            Mode::Guest => "Guest Demo",
            Mode::Server => "Self-Hosted Server",
            Mode::P2p => "P2P Direct LAN",
        }
    }
}

pub static MODE: GlobalSignal<Mode> = Signal::global(|| Mode::Guest);
pub static SERVER_URL: GlobalSignal<String> = Signal::global(|| "http://127.0.0.1:8080".to_string());
pub static TOKEN: GlobalSignal<Option<String>> = Signal::global(|| None);
pub static USERNAME: GlobalSignal<Option<String>> = Signal::global(|| None);
pub static ONLINE: GlobalSignal<Option<bool>> = Signal::global(|| None);
pub static BUSY: GlobalSignal<bool> = Signal::global(|| false);
pub static CONN_OPEN: GlobalSignal<bool> = Signal::global(|| false);
pub static TICKET: GlobalSignal<Option<String>> = Signal::global(|| None);
pub static PEER: GlobalSignal<Option<String>> = Signal::global(|| None);
/// Daftar DM milik user yang login.
pub static DMS: GlobalSignal<Vec<ApiDm>> = Signal::global(Vec::new);
/// Modal "Pesan baru".
pub static DM_OPEN: GlobalSignal<bool> = Signal::global(|| false);
/// (channel, nama pengetik, waktu ms) · kedaluwarsa 5 s.
pub static TYPING: GlobalSignal<Vec<(String, String, u64)>> = Signal::global(Vec::new);
/// Nama user yang online menurut server.
pub static ONLINE_USERS: GlobalSignal<Vec<String>> = Signal::global(Vec::new);
/// Id pesan yang di-pin di channel aktif.
pub static PINS: GlobalSignal<Vec<String>> = Signal::global(Vec::new);
/// (channel, jumlah pesan belum dibaca).
pub static UNREAD: GlobalSignal<Vec<(String, u32)>> = Signal::global(Vec::new);
/// Waktu kirim indikator "mengetik" terakhir (throttle 2 s).
static LAST_TYPING: Mutex<u64> = Mutex::new(0);
/// Kunci privat E2EE (hex) hasil restore dari `localStorage`.
static SECRET_HEX: Mutex<Option<String>> = Mutex::new(None);
/// Public key peer per channel DM (`dm-...` -> 32 byte).
static PEER_KEYS: Mutex<Option<HashMap<String, [u8; 32]>>> = Mutex::new(None);

pub fn api() -> Result<ServerApi, String> {
    ServerApi::new(&SERVER_URL(), TOKEN()).map_err(|e| e.to_string())
}

pub fn is_server_mode() -> bool {
    matches!(MODE(), Mode::Server | Mode::P2p)
}

/// Set mode + sinkron state core (Guest = bot demo, lainnya = kosong + tarik server).
pub fn apply(mode: Mode) {
    set_sig(&MODE, mode);
    set_sig(&GUEST_MODE, mode == Mode::Guest);
    let _ = bridge::client().set_demo(mode == Mode::Guest);
    if mode == Mode::Guest {
        set_sig(&ONLINE, None);
        let _ = bridge::client().reset_workspace();
        let _ = bridge::client().restore_guest();
        return;
    }
    let _ = bridge::client().reset_workspace();
    if let Some(name) = USERNAME() {
        let _ = bridge::client().set_me(&name);
    }
    save();
    spawn(async move {
        set_sig(&BUSY, true);
        match refresh().await {
            Ok(()) => {
                set_sig(&ONLINE, Some(true));
                let _ = load_dms().await;
                publish_key().await;
                start_realtime();
            }
            Err(e) => {
                set_sig(&ONLINE, Some(false));
                toast(e);
            }
        }
        set_sig(&BUSY, false);
    });
}

/// Tarik daftar server/channel + riwayat channel aktif dari backend.
pub async fn refresh() -> Result<(), String> {
    let api = api()?;
    api.health().await.map_err(|e| e.to_string())?;
    let servers = api.servers().await.map_err(|e| e.to_string())?;
    for s in &servers {
        let _ = bridge::client().import_server(&s.id, &s.name);
        for c in &s.channels {
            let _ = bridge::client().import_channel(&c.id, &s.id, &c.name);
        }
    }
    if let Some(first) = servers.first().and_then(|s| s.channels.first()) {
        let _ = bridge::client().switch_channel(&first.id);
        set_sig(&ACTIVE_SERVER, 0);
        set_sig(&ACTIVE_CHANNEL, first.id.clone());
        pull(&first.id).await?;
    }
    set_sig(&ONLINE, Some(true));
    Ok(())
}

/// Ambil pesan channel dari server dan gabungkan ke state core.
pub async fn pull(channel_id: &str) -> Result<usize, String> {
    let api = api()?;
    let list = api.messages(channel_id, 0).await.map_err(|e| e.to_string())?;
    let added = merge(&list);
    if let Ok(pins) = api.pins(channel_id).await {
        set_sig(&PINS, pins);
    }
    if let Ok(users) = api.presence().await {
        set_sig(&ONLINE_USERS, users.into_iter().map(|u| u.name).collect());
    }
    Ok(added)
}

/// Kabari server bahwa kita mengetik (maks. sekali tiap 2 detik).
pub async fn notify_typing(channel_id: &str) {
    if !is_server_mode() {
        return;
    }
    let now = bridge::now_ms();
    {
        let mut last = LAST_TYPING.lock().unwrap_or_else(|e| e.into_inner());
        if now - *last < 2_000 {
            return;
        }
        *last = now;
    }
    if let Ok(api) = api() {
        let _ = api.send_typing(channel_id).await;
    }
}

/// Pin/lepas pin pesan (hanya mode server; Guest hanya toast).
pub async fn toggle_pin(channel_id: &str, message_id: &str) {
    if !is_server_mode() {
        crate::toast("Pin butuh mode server · aktifkan di menu Koneksi");
        return;
    }
    let on = !PINS().iter().any(|id| id == message_id);
    match api() {
        Ok(api) => match api.pin(channel_id, message_id, on).await {
            Ok(()) => {
                let mut pins = PINS.write();
                pins.retain(|id| id != message_id);
                if on {
                    pins.insert(0, message_id.to_string());
                }
                crate::toast(if on { "Pesan di-pin" } else { "Pin dilepas" });
            }
            Err(e) => crate::toast(e.to_string()),
        },
        Err(e) => crate::toast(e.to_string()),
    }
}

/// Hapus pesan milik sendiri, lalu buang dari cache.
pub async fn delete_message(channel_id: &str, message_id: &str) {
    if !is_server_mode() {
        crate::toast("Hapus pesan butuh mode server");
        return;
    }
    match api() {
        Ok(api) => match api.delete_message(channel_id, message_id).await {
            Ok(()) => {
                let _ = bridge::client().remove_message(channel_id, message_id);
                PINS.write().retain(|id| id != message_id);
                crate::toast("Pesan dihapus");
            }
            Err(e) => crate::toast(e.to_string()),
        },
        Err(e) => crate::toast(e.to_string()),
    }
}

/// Tandai channel dibaca (hapus badge).
pub fn clear_unread(channel_id: &str) {
    let mut list = UNREAD.write();
    list.retain(|(id, _)| id != channel_id);
}

fn bump_unread(channel_id: &str) {
    let mut list = UNREAD.write();
    match list.iter_mut().find(|(id, _)| id == channel_id) {
        Some(slot) => slot.1 = slot.1.saturating_add(1),
        None => list.push((channel_id.to_string(), 1)),
    }
}

/// Notifikasi desktop/browser kalau jendela tidak aktif.
fn notify(title: &str, body: &str) {
    let title = serde_json::to_string(title).unwrap_or_default();
    let body = serde_json::to_string(body).unwrap_or_default();
    let js = format!(
        "try {{ if (document.hidden && Notification && Notification.permission === 'granted') new Notification({title}, {{ body: {body} }}) }} catch (e) {{}}"
    );
    spawn(async move {
        let _ = document::eval(&js).await;
    });
}

fn merge(list: &[ApiMessage]) -> usize {
    let mut added = 0;
    for m in list {
        let text = open_payload(&m.channel_id, &m.content);
        let mut msg = Message::new(&m.channel_id, &discordo_core::mock_data::demo_user(), &text);
        msg.id = m.id.clone();
        msg.author_id = m.author.id.clone();
        msg.author_name = m.author.name.clone();
        msg.author_color = "#a5b4fc".to_string();
        msg.status = MessageStatus::Sent;
        msg.attachment = m.attachment.clone().map(|u| absolute(&u));
        if let Ok(true) = bridge::client().import_message(msg) {
            added += 1;
            // Pesan dari orang lain di channel lain: badge + notifikasi.
            if m.channel_id != ACTIVE_CHANNEL() && Some(&m.author.name) != USERNAME().as_ref() {
                bump_unread(&m.channel_id);
                notify(&m.author.name, &text.chars().take(140).collect::<String>());
            }
        }
    }
    added
}

/// `/files/x.png` -> `http://host/files/x.png` supaya `<img src>` bisa memuatnya.
pub fn absolute(url: &str) -> String {
    if url.starts_with("http://") || url.starts_with("https://") {
        url.to_string()
    } else {
        format!("{}{}", SERVER_URL(), url)
    }
}

/// Kebalikan `absolute`: buang host supaya server menyimpan path relatif.
fn relative(url: &str) -> String {
    url.strip_prefix(&SERVER_URL()).unwrap_or(url).to_string()
}

/// Kirim pesan; Guest lewat core (bot demo), Server/P2P lewat REST.
pub async fn send(channel_id: &str, text: &str, attachment: Option<String>) -> Result<(), String> {
    if !is_server_mode() {
        return match attachment {
            Some(url) => bridge::client().send_attachment(channel_id, text, &url),
            None => bridge::client().send_message(channel_id, text),
        }
        .map(|_| ())
        .map_err(|e| e.to_string());
    }
    let api = api()?;
    let payload = seal_for(channel_id, text);
    let att = attachment.as_deref().map(relative);
    let sent = api
        .send_message(channel_id, &payload, att.as_deref())
        .await
        .map_err(|e| e.to_string())?;
    let mut msg = Message::new(channel_id, &discordo_core::mock_data::demo_user(), text);
    msg.id = sent.id;
    msg.author_id = sent.author.id;
    msg.author_name = sent.author.name;
    msg.status = MessageStatus::Sent;
    msg.attachment = attachment;
    let _ = bridge::client().import_message(msg);
    Ok(())
}

pub async fn upload(filename: String, mime: String, bytes: Vec<u8>) -> Result<String, String> {
    if !is_server_mode() {
        return Err("Upload butuh mode server (bukan Guest Demo)".to_string());
    }
    let api = api()?;
    let url = api
        .upload(&filename, &mime, bytes)
        .await
        .map_err(|e| e.to_string())?;
    Ok(absolute(&url))
}

pub async fn login(username: String, password: String) -> Result<(), String> {
    let api = api()?;
    let session = api
        .login(&username, &password)
        .await
        .map_err(|e| e.to_string())?;
    set_sig(&TOKEN, Some(session.token));
    set_sig(&USERNAME, Some(session.username));
    set_sig(&AUTHED, true);
    apply(Mode::Server);
    Ok(())
}

pub async fn register(username: String, password: String) -> Result<(), String> {
    let api = api()?;
    let session = api
        .register(&username, &password)
        .await
        .map_err(|e| e.to_string())?;
    set_sig(&TOKEN, Some(session.token));
    set_sig(&USERNAME, Some(session.username));
    set_sig(&AUTHED, true);
    apply(Mode::Server);
    Ok(())
}

pub async fn create_server(name: String) -> Result<(), String> {
    if is_server_mode() {
        let api = api()?;
        let s = api
            .create_server(&name)
            .await
            .map_err(|e| e.to_string())?;
        let _ = bridge::client().import_server(&s.id, &s.name);
        for c in &s.channels {
            let _ = bridge::client().import_channel(&c.id, &s.id, &c.name);
        }
        return Ok(());
    }
    bridge::client()
        .add_server(&name)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub async fn create_channel(server_id: String, name: String) -> Result<(), String> {
    if is_server_mode() {
        let api = api()?;
        let c = api
            .create_channel(&server_id, &name)
            .await
            .map_err(|e| e.to_string())?;
        let _ = bridge::client().import_channel(&c.id, &server_id, &c.name);
        return Ok(());
    }
    bridge::client()
        .add_channel(&server_id, &name, discordo_core::models::ChannelKind::Text)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Ticket P2P node lokal (butuh server dengan `DISCORDO_P2P=1`).
pub async fn load_ticket() -> Result<String, String> {
    let api = api()?;
    let ticket = api.ticket().await.map_err(|e| e.to_string())?;
    set_sig(&TICKET, Some(ticket.clone()));
    Ok(ticket)
}

/// Sambung ke peer lewat ticket; riwayatnya digabung ke channel aktif.
pub async fn join_ticket(ticket: String, channel_id: String) -> Result<usize, String> {
    let api = api()?;
    let list = api
        .p2p_join(&ticket, &channel_id)
        .await
        .map_err(|e| e.to_string())?;
    set_sig(&PEER, Some(ticket));
    Ok(merge(&list))
}

/// Identitas E2EE (x25519 + chacha20poly1305) untuk DM.
static IDENTITY: OnceLock<discordo_core::Identity> = OnceLock::new();

fn hex_to_32(hex: &str) -> Option<[u8; 32]> {
    let hex = hex.trim();
    if hex.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(hex.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Identitas E2EE; dipulihkan dari `localStorage` supaya kunci tidak berubah
/// tiap aplikasi dibuka (kalau berubah, pesan DM lama tidak bisa dibuka).
pub fn identity() -> &'static discordo_core::Identity {
    IDENTITY.get_or_init(|| {
        if let Some(secret) = SECRET_HEX.lock().ok().and_then(|s| s.as_deref().and_then(hex_to_32)) {
            return discordo_core::Identity::from_secret(secret);
        }
        let id = discordo_core::Identity::generate()
            .unwrap_or_else(|_| discordo_core::Identity::from_secret([0u8; 32]));
        let hex = to_hex(&id.secret_bytes());
        if let Ok(mut slot) = SECRET_HEX.lock() {
            *slot = Some(hex.clone());
        }
        store_item("discordo.key", &hex);
        id
    })
}

/// Public key hex (64 karakter) untuk ditampilkan / disalin.
pub fn public_key_hex() -> String {
    to_hex(&identity().public_key())
}

fn peers() -> std::sync::MutexGuard<'static, Option<HashMap<String, [u8; 32]>>> {
    PEER_KEYS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Simpan public key peer untuk channel DM tertentu.
pub fn register_peer(channel_id: &str, public_key_hex: &str) {
    if let Some(key) = hex_to_32(public_key_hex) {
        peers()
            .get_or_insert_with(HashMap::new)
            .insert(channel_id.to_string(), key);
    }
}

pub fn peer_key(channel_id: &str) -> Option<[u8; 32]> {
    peers().as_ref().and_then(|m| m.get(channel_id).copied())
}

pub fn is_dm(channel_id: &str) -> bool {
    channel_id.starts_with("dm-")
}

/// Payload yang dikirim ke server: DM disegel kalau kunci peer sudah ada.
fn seal_for(channel_id: &str, text: &str) -> String {
    match peer_key(channel_id) {
        Some(key) if is_dm(channel_id) => identity()
            .seal(&key, text)
            .map(|ct| format!("e2ee:{ct}"))
            .unwrap_or_else(|_| text.to_string()),
        _ => text.to_string(),
    }
}

/// Kebalikan `seal_for`: buka `e2ee:...` kalau kuncinya dikenal.
fn open_payload(channel_id: &str, content: &str) -> String {
    let Some(sealed) = content.strip_prefix("e2ee:") else {
        return content.to_string();
    };
    match peer_key(channel_id) {
        Some(key) => identity()
            .open(&key, sealed)
            .unwrap_or_else(|_| "[pesan terenkripsi · kunci tidak cocok]".to_string()),
        None => "[pesan terenkripsi · kunci peer belum dimuat]".to_string(),
    }
}

// ------------------------------------------------------------- DM
/// Tarik daftar DM + kunci publik peer-nya.
pub async fn load_dms() -> Result<usize, String> {
    if !is_server_mode() {
        return Ok(0);
    }
    let list = api()?.dms().await.map_err(|e| e.to_string())?;
    for dm in &list {
        if let Some(key) = &dm.public_key {
            register_peer(&dm.id, key);
        }
    }
    let len = list.len();
    set_sig(&DMS, list);
    Ok(len)
}

/// Buka DM dengan username lain (dibuat kalau belum ada) lalu tampilkan.
pub async fn open_dm(username: String) -> Result<(), String> {
    let name = username.trim().trim_start_matches('@').to_string();
    if name.is_empty() {
        return Err("username kosong".to_string());
    }
    let dm = api()?.open_dm(&name).await.map_err(|e| e.to_string())?;
    if let Some(key) = &dm.public_key {
        register_peer(&dm.id, key);
    }
    let _ = bridge::client().import_channel(&dm.id, "dm", &dm.peer.name);
    select_dm(&dm.id).await?;
    let _ = load_dms().await;
    Ok(())
}

/// Tampilkan DM berdasarkan channel id.
pub async fn select_dm(channel_id: &str) -> Result<(), String> {
    let _ = bridge::client().switch_channel(channel_id);
    set_sig(&ACTIVE_DM, Some(channel_id.to_string()));
    set_sig(&ACTIVE_CHANNEL, channel_id.to_string());
    pull(channel_id).await?;
    Ok(())
}

/// Kembali ke tampilan channel server biasa.
pub fn leave_dm() {
    set_sig(&ACTIVE_DM, None);
}

// --------------------------------------------------------- realtime
/// Langganan `GET /ws`: pesan baru masuk tanpa menunggu polling.
///
/// Loop berjalan selama mode server/P2P; putus koneksi = coba lagi tiap 2 s.
pub fn start_realtime() {
    // Web belum punya klien WS (butuh `web-sys`); desktop/mobile saja.
    #[cfg(any(feature = "desktop", feature = "mobile"))]
    spawn(async move {
        loop {
            if !is_server_mode() {
                return;
            }
            let Ok(api) = api() else { return };
            let me = ApiAuthor {
                id: USERNAME().unwrap_or_else(|| "u-lokal".to_string()),
                name: USERNAME().unwrap_or_else(|| "Lokal".to_string()),
            };
            // Putus koneksi (atau server lama) = coba lagi; polling tetap jalan.
            let _ = api
                .subscribe(me, |event| match event {
                    ApiEvent::Message(msg) => {
                        merge(&[msg]);
                    }
                    ApiEvent::Typing { channel_id, author } => {
                        let now = bridge::now_ms();
                        let mut list = TYPING.write();
                        list.retain(|(c, a, at)| now - at < 5_000 && !(c == &channel_id && a == &author));
                        list.push((channel_id, author, now));
                    }
                    ApiEvent::Presence { name, online } => {
                        let mut users = ONLINE_USERS.write();
                        users.retain(|u| u != &name);
                        if online {
                            users.push(name);
                        }
                    }
                })
                .await;
            sleep_ms(2_000).await;
        }
    });
}

#[cfg(any(feature = "desktop", feature = "mobile"))]
async fn sleep_ms(ms: u64) {
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
}

#[cfg(not(any(feature = "desktop", feature = "mobile")))]
async fn sleep_ms(_ms: u64) {}

// ---------------- persistensi ----------------
/// Tulis satu nilai ke `localStorage` (dipakai untuk kunci E2EE).
fn store_item(key: &str, value: &str) {
    let Ok(k) = serde_json::to_string(key) else { return };
    let Ok(v) = serde_json::to_string(value) else { return };
    let js = format!("try {{ localStorage.setItem({k}, {v}) }} catch (e) {{}}");
    spawn(async move {
        let _ = document::eval(&js).await;
    });
}

/// Kirim public key ke server supaya peer bisa menyegel DM untuk kita.
pub async fn publish_key() {
    if !is_server_mode() {
        return;
    }
    if let Ok(api) = api() {
        let _ = api.publish_key(&public_key_hex()).await;
    }
}

fn save() {
    let payload = serde_json::json!({
        "mode": MODE().key(),
        "url": SERVER_URL(),
        "token": TOKEN(),
        "user": USERNAME(),
    })
    .to_string();
    let js = format!(
        "try {{ localStorage.setItem('discordo.conn', {}) }} catch (e) {{}}",
        serde_json::to_string(&payload).unwrap_or_else(|_| "\"\"".into())
    );
    spawn(async move {
        let _ = document::eval(&js).await;
    });
}

/// Baca sesi tersimpan sekali saat aplikasi dibuka.
pub fn restore() {
    spawn(async move {
        let mut ev = document::eval("dioxus.send(localStorage.getItem('discordo.conn') || '')");
        let raw: String = ev.recv().await.unwrap_or_default();
        let mut key_ev = document::eval("dioxus.send(localStorage.getItem('discordo.key') || '')");
        let saved_key: String = key_ev.recv().await.unwrap_or_default();
        if let Some(secret) = hex_to_32(&saved_key) {
            if let Ok(mut slot) = SECRET_HEX.lock() {
                *slot = Some(to_hex(&secret));
            }
        }
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) else {
            return;
        };
        if let Some(url) = value["url"].as_str() {
            set_sig(&SERVER_URL, url.to_string());
        }
        if let Some(tok) = value["token"].as_str() {
            set_sig(&TOKEN, Some(tok.to_string()));
        }
        if let Some(user) = value["user"].as_str() {
            set_sig(&USERNAME, Some(user.to_string()));
            set_sig(&AUTHED, true);
        }
        let mode = match value["mode"].as_str() {
            Some("server") => Mode::Server,
            Some("p2p") => Mode::P2p,
            _ => return,
        };
        if TOKEN().is_some() {
            apply(mode);
            publish_key().await;
        }
    });
}
