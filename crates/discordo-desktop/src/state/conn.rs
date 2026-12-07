//! Mode koneksi UI: Guest Demo · Self-Hosted Server · P2P (iroh lewat server).
//!
//! Semua I/O lewat `discordo_core::services::ServerApi`; token & URL disimpan
//! di `localStorage` (web + WebView desktop) supaya login tidak hilang.

use dioxus::prelude::*;
use discordo_core::models::{Message, MessageStatus};
use discordo_core::services::{ApiMessage, ServerApi};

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

fn api() -> Result<ServerApi, String> {
    ServerApi::new(&SERVER_URL(), TOKEN()).map_err(|e| e.to_string())
}

fn is_server_mode() -> bool {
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
            Ok(()) => set_sig(&ONLINE, Some(true)),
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
    Ok(merge(&list))
}

fn merge(list: &[ApiMessage]) -> usize {
    let mut added = 0;
    for m in list {
        let mut msg = Message::new(&m.channel_id, &discordo_core::mock_data::demo_user(), &m.content);
        msg.id = m.id.clone();
        msg.author_id = m.author.id.clone();
        msg.author_name = m.author.name.clone();
        msg.author_color = "#a5b4fc".to_string();
        msg.status = MessageStatus::Sent;
        msg.attachment = m.attachment.clone().map(|u| absolute(&u));
        if let Ok(true) = bridge::client().import_message(msg) {
            added += 1;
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
    let sent = api
        .send_message(channel_id, text)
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

/// Identitas E2EE (chacha20poly1305) untuk DM di sesi ini.
static IDENTITY: std::sync::OnceLock<discordo_core::Identity> = std::sync::OnceLock::new();

pub fn identity() -> &'static discordo_core::Identity {
    IDENTITY.get_or_init(|| {
        discordo_core::Identity::generate()
            .unwrap_or_else(|_| discordo_core::Identity::from_secret([0u8; 32]))
    })
}

/// Public key hex (64 karakter) untuk ditampilkan / disalin.
pub fn public_key_hex() -> String {
    identity().public_key().iter().map(|b| format!("{b:02x}")).collect()
}

// ---------------- persistensi ----------------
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
        }
    });
}
