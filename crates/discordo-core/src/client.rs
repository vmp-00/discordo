//! `DiscordoClient` — satu-satunya pintu masuk ke state + logika core.
//!
//! - State di belakang `Arc<RwLock<AppState>>` (bukan sinyal UI).
//! - Perubahan dipancarkan ke [`StateObserver`] sebagai [`Event`].
//! - Guest Demo Mode: pesan optimistis (`Sending`) lalu `Sent`, bot membalas
//!   setelah [`BOT_REPLY_AFTER_MS`]. Waktu di-inject supaya bisa diuji tanpa
//!   `sleep`.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use crate::error::{DiscordoError, Result};
use crate::models::*;
use crate::state::{AppState, BOT_COLOR, BOT_ID, BOT_NAME};

/// Pesan optimistis dianggap terkirim setelah ini.
pub const SENT_AFTER_MS: u64 = 300;
/// Bot demo membalas setelah ini.
pub const BOT_REPLY_AFTER_MS: u64 = 1_500;

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    OnNewMessage(Message),
    OnMessageStatus { id: String, status: MessageStatus },
    OnTyping(bool),
    OnPresenceUpdate { user_id: String, presence: Presence },
    OnChannelSwitched(String),
    /// Workspace dikosongkan (pindah Guest Demo -> server/P2P).
    OnWorkspaceReset,
}

/// Implementasi di lapisan UI / FFI untuk menerima event reaktif.
pub trait StateObserver: Send + Sync {
    fn on_event(&self, event: &Event);
}

pub type SubscriptionId = u64;

pub struct DiscordoClient {
    state: Arc<RwLock<AppState>>,
    observers: Mutex<Vec<(SubscriptionId, Arc<dyn StateObserver>)>>,
    next_id: AtomicU64,
    /// Guest Demo Mode: bot membalas & pesan optimistis. Mati saat mode server/P2P.
    demo: AtomicBool,
    #[cfg(feature = "cache")]
    cache: Option<Arc<crate::cache::Cache>>,
    voice: Mutex<Option<Arc<dyn crate::voice::VoiceTransport>>>,
}

impl DiscordoClient {
    pub fn new_guest() -> Self {
        Self {
            state: Arc::new(RwLock::new(AppState::new_guest())),
            observers: Mutex::new(Vec::new()),
            next_id: AtomicU64::new(1),
            demo: AtomicBool::new(true),
            #[cfg(feature = "cache")]
            cache: None,
            voice: Mutex::new(Some(Arc::new(crate::voice::SimulatedTransport::default()))),
        }
    }

    /// Pasang backend voice (mis. LiveKit native) menggantikan simulasi.
    pub fn set_voice_transport(&self, transport: Arc<dyn crate::voice::VoiceTransport>) {
        if let Ok(mut slot) = self.voice.lock() {
            *slot = Some(transport);
        }
    }

    fn transport(&self) -> Option<Arc<dyn crate::voice::VoiceTransport>> {
        self.voice.lock().ok().and_then(|s| s.clone())
    }

    /// Masuk voice channel. State di core + backend voice ikut diperbarui.
    pub fn join_voice(&self, url: &str, token: &str) -> Result<()> {
        if let Some(t) = self.transport() {
            t.join(url, token)?;
        }
        let mut st = self.write()?;
        st.voice.joined = true;
        st.voice.muted = false;
        st.voice.deafened = false;
        Ok(())
    }

    pub fn leave_voice(&self) -> Result<()> {
        if let Some(t) = self.transport() {
            t.leave()?;
        }
        let mut st = self.write()?;
        st.voice = crate::state::VoiceState::default();
        Ok(())
    }

    /// Toggle mute; deafen otomatis mematikan mic (aturan Discord).
    pub fn toggle_mute(&self) -> Result<bool> {
        let muted = {
            let mut st = self.write()?;
            let muted = st.toggle_mute();
            muted
        };
        if let Some(t) = self.transport() {
            t.set_muted(muted)?;
        }
        Ok(muted)
    }

    pub fn toggle_deafen(&self) -> Result<bool> {
        let deafened = {
            let mut st = self.write()?;
            let deafened = st.toggle_deafen();
            deafened
        };
        if let Some(t) = self.transport() {
            t.set_deafened(deafened)?;
            t.set_muted(deafened)?;
        }
        Ok(deafened)
    }

    /// Guest mode + cache SQLite: riwayat tersimpan langsung terpasang sebelum
    /// UI menggambar frame pertama (0 ms, tanpa jaringan).
    #[cfg(feature = "cache")]
    pub fn open_cached(path: impl AsRef<std::path::Path>) -> Result<Self> {
        let cache = Arc::new(crate::cache::Cache::open(path)?);
        let client = Self {
            cache: Some(cache),
            ..Self::new_guest()
        };
        client.hydrate()?;
        Ok(client)
    }

    /// Isi `messages` dari cache untuk setiap channel yang punya riwayat.
    #[cfg(feature = "cache")]
    pub fn hydrate(&self) -> Result<()> {
        let Some(cache) = self.cache.clone() else {
            return Ok(());
        };
        let mut st = self.write()?;
        let ids: Vec<String> = st.channels.iter().map(|c| c.id.clone()).collect();
        for id in ids {
            let cached = cache.load_channel(&id)?;
            if !cached.is_empty() {
                st.messages.insert(id, cached);
            }
        }
        Ok(())
    }

    /// Salinan state untuk dirender (UI tidak boleh memegang lock).
    pub fn snapshot(&self) -> AppState {
        self.read().clone()
    }

    pub fn subscribe(&self, observer: Arc<dyn StateObserver>) -> SubscriptionId {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut list) = self.observers.lock() {
            list.push((id, observer));
        }
        id
    }

    pub fn unsubscribe(&self, id: SubscriptionId) {
        if let Ok(mut list) = self.observers.lock() {
            list.retain(|(sid, _)| *sid != id);
        }
    }

    pub fn switch_channel(&self, channel_id: &str) -> Result<()> {
        let mut events = Vec::new();
        {
            let mut st = self.write()?;
            let changed = st.active_channel != channel_id;
            st.switch_channel(channel_id)?;
            if self.demo.load(Ordering::Relaxed) {
                st.messages
                    .entry(channel_id.to_string())
                    .or_insert_with(|| crate::mock_data::messages(channel_id));
            }
            // Idempotent: tanpa ini UI yang bereaksi pada `OnChannelSwitched`
            // memanggil `switch_channel` lagi -> event -> render tak berujung.
            if changed {
                events.push(Event::OnChannelSwitched(channel_id.to_string()));
            }
        }
        self.emit(&events);
        Ok(())
    }

    /// Kosongkan workspace (dipakai saat masuk mode server / P2P).
    pub fn reset_workspace(&self) -> Result<()> {
        self.write()?.reset_workspace();
        self.emit(&[Event::OnWorkspaceReset]);
        Ok(())
    }

    /// Kembali ke Guest Demo: seed ulang 3 server contoh.
    pub fn restore_guest(&self) -> Result<()> {
        {
            let mut st = self.write()?;
            *st = AppState::new_guest();
        }
        self.emit(&[Event::OnWorkspaceReset]);
        Ok(())
    }

    /// Kirim pesan dengan jam sekarang.
    pub fn send_message(&self, channel_id: &str, content: &str) -> Result<String> {
        self.send_message_at(channel_id, content, now_ms())
    }

    /// Kirim pesan dengan lampiran (URL file dari server) + jam sekarang.
    pub fn send_attachment(&self, channel_id: &str, content: &str, url: &str) -> Result<String> {
        self.send_full(channel_id, content, Some(url), now_ms())
    }

    /// Kirim pesan dengan waktu eksplisit (dipakai test).
    pub fn send_message_at(&self, channel_id: &str, content: &str, now: u64) -> Result<String> {
        self.send_full(channel_id, content, None, now)
    }

    /// Guest Demo Mode: `Sending` lalu `Sent` pada `now + SENT_AFTER_MS` + balasan bot.
    /// Mode server/P2P: langsung `Sent`, tanpa bot (pesan datang dari jaringan).
    pub fn send_full(
        &self,
        channel_id: &str,
        content: &str,
        attachment: Option<&str>,
        now: u64,
    ) -> Result<String> {
        let demo = self.demo.load(Ordering::Relaxed);
        let body = content.trim();
        if body.is_empty() && attachment.is_none() {
            return Err(DiscordoError::InvalidInput("pesan kosong".into()));
        }

        let message = {
            let mut st = self.write()?;
            if st.channel(channel_id).is_none() {
                return Err(DiscordoError::NotFound(format!("channel {channel_id}")));
            }
            let mut msg = Message::new(channel_id, &st.me, body);
            msg.attachment = attachment.map(str::to_string);
            msg.status = if demo { MessageStatus::Sending } else { MessageStatus::Sent };
            st.messages
                .entry(channel_id.to_string())
                .or_insert_with(Vec::new)
                .push(msg.clone());
            if demo {
                st.outbox.insert(msg.id.clone(), now + SENT_AFTER_MS);
                st.bot_due.insert(msg.id.clone(), now + BOT_REPLY_AFTER_MS);
                st.typing = true;
            }
            msg
        };

        let mut events = vec![Event::OnNewMessage(message.clone())];
        if demo {
            events.push(Event::OnTyping(true));
        }
        self.emit(&events);
        self.persist(&message);
        Ok(message.id)
    }

    /// Hidup/matikan simulasi bot.
    pub fn set_demo(&self, on: bool) {
        self.demo.store(on, Ordering::Relaxed);
    }

    pub fn is_demo(&self) -> bool {
        self.demo.load(Ordering::Relaxed)
    }

    /// Buat server lokal (mode offline / sebelum sinkron ke server).
    pub fn add_server(&self, name: &str) -> Result<Server> {
        let server = { self.write()?.add_server(name)? };
        self.emit(&[Event::OnWorkspaceReset]);
        Ok(server)
    }

    pub fn add_channel(&self, server_id: &str, name: &str, kind: ChannelKind) -> Result<Channel> {
        let channel = { self.write()?.add_channel(server_id, name, kind)? };
        self.emit(&[Event::OnWorkspaceReset]);
        Ok(channel)
    }

    /// Server/channel dari backend (id asli), dedupe by id.
    pub fn import_server(&self, id: &str, name: &str) -> Result<Server> {
        let server = { self.write()?.import_server(id, name) };
        self.emit(&[Event::OnWorkspaceReset]);
        Ok(server)
    }

    pub fn import_channel(&self, id: &str, server_id: &str, name: &str) -> Result<Channel> {
        let channel = { self.write()?.import_channel(id, server_id, name) };
        self.emit(&[Event::OnWorkspaceReset]);
        Ok(channel)
    }

    /// Ganti identitas lokal (username hasil login).
    pub fn set_me(&self, name: &str) -> Result<()> {
        let mut st = self.write()?;
        st.me.display_name = name.to_string();
        st.me.username = name.to_lowercase();
        Ok(())
    }

    /// Masukkan pesan dari server/P2P; `true` kalau benar-benar baru.
    pub fn import_message(&self, message: Message) -> Result<bool> {
        let added = {
            let mut st = self.write()?;
            st.import_message(message.clone())
        };
        if added {
            self.emit(&[Event::OnNewMessage(message.clone())]);
            self.persist(&message);
        }
        Ok(added)
    }

    /// Majukan waktu: tandai pesan terkirim, balas dengan bot demo.
    /// Mengembalikan event yang dipancarkan (urutan = urutan kejadian).
    /// Buang pesan yang sudah dihapus di server.
    pub fn remove_message(&self, channel_id: &str, message_id: &str) -> Result<bool> {
        let mut state = self.state.write().expect("state lock");
                Ok(state.remove_message(channel_id, message_id))
    }

    pub fn tick(&self, now: u64) -> Vec<Event> {
        let mut events = Vec::new();
        {
            let mut st = match self.state.write() {
                Ok(g) => g,
                Err(_) => return events,
            };

            let sent: Vec<String> = st
                .outbox
                .iter()
                .filter(|(_, due)| **due <= now)
                .map(|(id, _)| id.clone())
                .collect();
            let mut touched: Vec<Message> = Vec::new();
            for id in sent {
                st.outbox.remove(&id);
                if let Some(msg) = find_mut(&mut st.messages, &id) {
                    msg.status = MessageStatus::Sent;
                    touched.push(msg.clone());
                }
                events.push(Event::OnMessageStatus {
                    id,
                    status: MessageStatus::Sent,
                });
            }

            let due: Vec<String> = st
                .bot_due
                .iter()
                .filter(|(_, due)| **due <= now)
                .map(|(id, _)| id.clone())
                .collect();
            for id in due {
                st.bot_due.remove(&id);
                let Some(channel_id) = find(&st.messages, &id).map(|m| m.channel_id.clone()) else {
                    continue;
                };
                let list_len = st.messages.get(&channel_id).map(Vec::len).unwrap_or(0);
                let replies = crate::mock_data::bot_replies();
                let pick = (list_len + channel_id.len()) % replies.len();
                let bot = Message {
                    id: format!("bot-{}", self.next_id.fetch_add(1, Ordering::Relaxed)),
                    channel_id: channel_id.clone(),
                    author_id: BOT_ID.to_string(),
                    author_name: BOT_NAME.to_string(),
                    author_color: BOT_COLOR.to_string(),
                    content: replies[pick].to_string(),
                    created_at: now_clock(),
                    edited: false,
                    status: MessageStatus::Sent,
                    reactions: Vec::new(),
                    reply_to: None,
                    attachment: None,
                };
                st.messages
                    .entry(channel_id)
                    .or_insert_with(Vec::new)
                    .push(bot.clone());
                st.typing = false;
                events.push(Event::OnTyping(false));
                events.push(Event::OnNewMessage(bot.clone()));
                touched.push(bot);
            }
            drop(st);
            for msg in touched {
                self.persist(&msg);
            }
        }
        self.emit(&events);
        events
    }

    pub fn set_presence(&self, user_id: &str, presence: Presence) {
        let found = {
            let Ok(mut st) = self.state.write() else {
                return;
            };
            match st.members.iter_mut().find(|m| m.id == user_id) {
                Some(m) => {
                    m.status = presence;
                    true
                }
                None => false,
            }
        };
        if found {
            self.emit(&[Event::OnPresenceUpdate {
                user_id: user_id.to_string(),
                presence,
            }]);
        }
    }

    fn read(&self) -> std::sync::RwLockReadGuard<'_, AppState> {
        // Lock teracuni hanya bisa terjadi kalau ada panic di dalamnya; kita
        // pulihkan isinya daripada mematikan aplikasi.
        self.state.read().unwrap_or_else(|e| e.into_inner())
    }

    fn write(&self) -> Result<std::sync::RwLockWriteGuard<'_, AppState>> {
        self.state
            .write()
            .map_err(|_| DiscordoError::Poisoned)
    }

    /// Tulis satu pesan ke cache bila aktif. Kegagalan cache tidak boleh
    /// menggagalkan pengiriman (UI sudah optimistis).
    fn persist(&self, _message: &Message) {
        #[cfg(feature = "cache")]
        if let Some(cache) = &self.cache {
            let _ = cache.save_message(_message);
        }
    }

    fn emit(&self, events: &[Event]) {
        if events.is_empty() {
            return;
        }
        let Ok(list) = self.observers.lock() else {
            return;
        };
        for (_, observer) in list.iter() {
            for ev in events {
                observer.on_event(ev);
            }
        }
    }
}

fn find<'a>(map: &'a std::collections::HashMap<String, Vec<Message>>, id: &str) -> Option<&'a Message> {
    map.values().flatten().find(|m| m.id == id)
}

fn find_mut<'a>(
    map: &'a mut std::collections::HashMap<String, Vec<Message>>,
    id: &str,
) -> Option<&'a mut Message> {
    map.values_mut().flatten().find(|m| m.id == id)
}

/// Jam dinding dalam milidetik (epoch), jalan di native maupun wasm.
pub fn now_ms() -> u64 {
    chrono::Utc::now().timestamp_millis().max(0) as u64
}
