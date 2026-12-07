//! Jembatan FFI untuk `discordo-core`.
//!
//! - UniFFI -> Kotlin (Android `.so`) + Swift (iOS `.a`/`.xcframework`)
//! - wasm-bindgen -> Web (`--features web`, target `wasm32-unknown-unknown`)
//!
//! Semua payload lintas bahasa berupa JSON string: model Rust tetap satu
//! sumber kebenaran, dan binding tidak perlu tahu struct internal.

use std::sync::{Arc, Mutex};

use discordo_core::client::Event;
use discordo_core::models::Presence;
use discordo_core::{DiscordoClient, DiscordoError, StateObserver, SubscriptionId};

uniffi::setup_scaffolding!();

/// Error yang dilempar ke Kotlin/Swift.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiError {
    #[error("{message}")]
    Core { message: String },
}

impl From<DiscordoError> for FfiError {
    fn from(e: DiscordoError) -> Self {
        Self::Core {
            message: e.to_string(),
        }
    }
}

/// Observer sisi host (Kotlin/Swift): dipanggil dari thread Rust.
#[uniffi::export(callback_interface)]
pub trait FfiObserver: Send + Sync {
    /// `event_json` = `{"type":"OnNewMessage","message":{...}}` dst.
    fn on_event(&self, event_json: String);
}

struct ObserverBridge {
    inner: Box<dyn FfiObserver>,
}

impl StateObserver for ObserverBridge {
    fn on_event(&self, event: &Event) {
        self.inner.on_event(event_json(event));
    }
}

/// Klien yang dipakai aplikasi native.
#[derive(uniffi::Object)]
pub struct FfiClient {
    inner: DiscordoClient,
    subs: Mutex<Vec<SubscriptionId>>,
}

#[uniffi::export]
impl FfiClient {
    /// Guest Demo Mode: 3 server, bot membalas 1.5 s.
    #[uniffi::constructor]
    pub fn new_guest() -> Arc<Self> {
        Arc::new(Self {
            inner: DiscordoClient::new_guest(),
            subs: Mutex::new(Vec::new()),
        })
    }

    pub fn subscribe(&self, observer: Box<dyn FfiObserver>) -> u64 {
        let id = self.inner.subscribe(Arc::new(ObserverBridge { inner: observer }));
        if let Ok(mut subs) = self.subs.lock() {
            subs.push(id);
        }
        id
    }

    pub fn unsubscribe(&self, id: u64) {
        self.inner.unsubscribe(id);
        if let Ok(mut subs) = self.subs.lock() {
            subs.retain(|s| *s != id);
        }
    }

    /// State lengkap untuk dirender, sebagai JSON (`AppState`).
    pub fn snapshot_json(&self) -> String {
        serde_json::to_string(&self.inner.snapshot()).unwrap_or_else(|_| "{}".into())
    }

    pub fn send_message(&self, channel_id: String, content: String) -> Result<String, FfiError> {
        Ok(self.inner.send_message(&channel_id, &content)?)
    }

    /// Majukan jam core (ticker UI ~60 Hz atau timer native).
    pub fn tick(&self, now_ms: u64) -> Vec<String> {
        self.inner.tick(now_ms).iter().map(event_json).collect()
    }

    pub fn switch_channel(&self, channel_id: String) -> Result<(), FfiError> {
        Ok(self.inner.switch_channel(&channel_id)?)
    }

    pub fn set_presence(&self, user_id: String, presence: String) -> Result<(), FfiError> {
        let parsed = parse_presence(&presence).ok_or_else(|| FfiError::Core {
            message: format!("presence tidak dikenal: {presence}"),
        })?;
        self.inner.set_presence(&user_id, parsed);
        Ok(())
    }

    pub fn join_voice(&self, url: String, token: String) -> Result<(), FfiError> {
        Ok(self.inner.join_voice(&url, &token)?)
    }

    pub fn leave_voice(&self) -> Result<(), FfiError> {
        Ok(self.inner.leave_voice()?)
    }

    pub fn toggle_mute(&self) -> Result<bool, FfiError> {
        Ok(self.inner.toggle_mute()?)
    }

    pub fn toggle_deafen(&self) -> Result<bool, FfiError> {
        Ok(self.inner.toggle_deafen()?)
    }
}

/// Constructor cache dipisah: `#[cfg]` di dalam blok `#[uniffi::export]`
/// membuat scaffolding UniFFI menunjuk fungsi yang sudah dibuang.
#[cfg(feature = "cache")]
#[uniffi::export]
impl FfiClient {
    /// Guest mode + cache SQLite di `db_path` (riwayat tampil 0 ms).
    #[uniffi::constructor]
    pub fn open_cached(db_path: String) -> Result<Arc<Self>, FfiError> {
        Ok(Arc::new(Self {
            inner: DiscordoClient::open_cached(db_path)?,
            subs: Mutex::new(Vec::new()),
        }))
    }
}

/// Kunci privat E2EE baru (hex 64 karakter) untuk disimpan di keystore OS.
#[uniffi::export]
pub fn generate_identity() -> Result<String, FfiError> {
    let id = discordo_core::Identity::generate()?;
    Ok(hex(&id.secret_bytes()))
}

/// Public key yang dibagikan ke lawan bicara (hex 64 karakter).
#[uniffi::export]
pub fn identity_public(secret_hex: String) -> Result<String, FfiError> {
    let id = discordo_core::Identity::from_secret(hex32(&secret_hex)?);
    Ok(hex(&id.public_key()))
}

/// Enkripsi DM di perangkat sebelum dikirim ke backend.
#[uniffi::export]
pub fn seal_dm(
    secret_hex: String,
    peer_public_hex: String,
    text: String,
) -> Result<String, FfiError> {
    let id = discordo_core::Identity::from_secret(hex32(&secret_hex)?);
    Ok(id.seal(&hex32(&peer_public_hex)?, &text)?)
}

#[uniffi::export]
pub fn open_dm(
    secret_hex: String,
    peer_public_hex: String,
    sealed: String,
) -> Result<String, FfiError> {
    let id = discordo_core::Identity::from_secret(hex32(&secret_hex)?);
    Ok(id.open(&hex32(&peer_public_hex)?, &sealed)?)
}

/// Event core -> JSON datar untuk host.
pub fn event_json(event: &Event) -> String {
    let value = match event {
        Event::OnNewMessage(message) => serde_json::json!({
            "type": "OnNewMessage",
            "message": message,
        }),
        Event::OnMessageStatus { id, status } => serde_json::json!({
            "type": "OnMessageStatus",
            "id": id,
            "status": format!("{status:?}"),
        }),
        Event::OnTyping(typing) => serde_json::json!({
            "type": "OnTyping",
            "typing": typing,
        }),
        Event::OnPresenceUpdate { user_id, presence } => serde_json::json!({
            "type": "OnPresenceUpdate",
            "userId": user_id,
            "presence": format!("{presence:?}"),
        }),
        Event::OnChannelSwitched(id) => serde_json::json!({
            "type": "OnChannelSwitched",
            "channelId": id,
        }),
        Event::OnWorkspaceReset => serde_json::json!({ "type": "OnWorkspaceReset" }),
    };
    value.to_string()
}

fn parse_presence(s: &str) -> Option<Presence> {
    match s {
        "Online" | "online" => Some(Presence::Online),
        "Idle" | "idle" => Some(Presence::Idle),
        "Dnd" | "dnd" => Some(Presence::Dnd),
        "Offline" | "offline" => Some(Presence::Offline),
        _ => None,
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex32(s: &str) -> Result<[u8; 32], FfiError> {
    if s.len() != 64 {
        return Err(FfiError::Core {
            message: "butuh 32 byte hex (64 karakter)".into(),
        });
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).map_err(|_| FfiError::Core {
            message: format!("hex tidak valid di posisi {}", i * 2),
        })?;
    }
    Ok(out)
}

#[cfg(feature = "web")]
mod web;
