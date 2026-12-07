//! State domain murni (tanpa sinyal UI) + seed Guest Demo Mode.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::error::{DiscordoError, Result};
use crate::mock_data;
use crate::models::*;
use uuid::Uuid;

pub const BOT_ID: &str = "bot";
pub const BOT_NAME: &str = "Discordo Bot";
pub const BOT_COLOR: &str = "#22C55E";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceState {
    pub joined: bool,
    pub muted: bool,
    pub deafened: bool,
    pub camera: bool,
    pub screen: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppState {
    pub me: Profile,
    pub servers: Vec<Server>,
    pub channels: Vec<Channel>,
    pub members: Vec<Profile>,
    pub messages: HashMap<String, Vec<Message>>,
    pub active_server: usize,
    pub active_channel: String,
    pub typing: bool,
    pub voice: VoiceState,
    /// id pesan -> waktu (ms) pesan dianggap terkirim
    pub outbox: HashMap<String, u64>,
    /// id pesan -> waktu (ms) bot demo membalas
    pub bot_due: HashMap<String, u64>,
}

impl AppState {
    /// 3 server contoh + riwayat pesan, semuanya di memori.
    pub fn new_guest() -> Self {
        let servers = mock_data::servers();
        let server_id = servers.first().map(|s| s.id.clone()).unwrap_or_default();
        let channels = mock_data::channels(&server_id);
        let members = mock_data::members(&server_id);
        let active_channel = channels
            .iter()
            .find(|c| c.kind == ChannelKind::Text)
            .map(|c| c.id.clone())
            .unwrap_or_default();

        let mut messages = HashMap::new();
        for ch in &channels {
            messages.insert(ch.id.clone(), mock_data::messages(&ch.id));
        }

        Self {
            me: mock_data::demo_user(),
            servers,
            channels,
            members,
            messages,
            active_server: 0,
            active_channel,
            typing: false,
            voice: VoiceState::default(),
            outbox: HashMap::new(),
            bot_due: HashMap::new(),
        }
    }

    pub fn messages_in(&self, channel_id: &str) -> &[Message] {
        self.messages.get(channel_id).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn active_messages(&self) -> &[Message] {
        self.messages_in(&self.active_channel)
    }

    pub fn channel(&self, channel_id: &str) -> Option<&Channel> {
        self.channels.iter().find(|c| c.id == channel_id)
    }

    /// Pindah channel; tidak menyentuh riwayat (seed demo diurus `DiscordoClient`).
    pub fn switch_channel(&mut self, channel_id: &str) -> Result<()> {
        if self.channel(channel_id).is_none() {
            return Err(DiscordoError::NotFound(format!("channel {channel_id}")));
        }
        self.active_channel = channel_id.to_string();
        self.messages.entry(channel_id.to_string()).or_default();
        Ok(())
    }

    /// Kosongkan workspace saat pindah dari Guest Demo ke server/P2P.
    pub fn reset_workspace(&mut self) {
        self.servers.clear();
        self.channels.clear();
        self.messages.clear();
        self.outbox.clear();
        self.bot_due.clear();
        self.members = vec![self.me.clone()];
        self.active_server = 0;
        self.active_channel.clear();
        self.typing = false;
    }

    pub fn toggle_mute(&mut self) -> bool {
        self.voice.muted = !self.voice.muted;
        self.voice.muted
    }

    pub fn toggle_deafen(&mut self) -> bool {
        self.voice.deafened = !self.voice.deafened;
        self.voice.deafened
    }

    /// Server baru di ujung daftar; channel `general` ikut dibuat.
    pub fn add_server(&mut self, name: &str) -> Result<Server> {
        let name = name.trim();
        if name.is_empty() {
            return Err(DiscordoError::InvalidInput("nama server kosong".into()));
        }
        let server = Server {
            id: format!("s-{}", Uuid::new_v4().simple()),
            name: name.to_string(),
            accent_color: "#5865F2".to_string(),
            icon_url: None,
            invite_code: format!("{}", &Uuid::new_v4().simple().to_string()[..8]),
        };
        let channel = Channel {
            id: format!("{}-general", server.id),
            server_id: server.id.clone(),
            category_id: None,
            name: "general".to_string(),
            kind: ChannelKind::Text,
            topic: None,
            position: 0,
            unread: 0,
        };
        self.messages.entry(channel.id.clone()).or_default();
        self.channels.push(channel);
        self.servers.push(server.clone());
        Ok(server)
    }

    pub fn add_channel(&mut self, server_id: &str, name: &str, kind: ChannelKind) -> Result<Channel> {
        let name = name.trim().to_lowercase().replace(' ', "-");
        if name.is_empty() {
            return Err(DiscordoError::InvalidInput("nama channel kosong".into()));
        }
        if !self.servers.iter().any(|s| s.id == server_id) {
            return Err(DiscordoError::NotFound(format!("server {server_id}")));
        }
        let channel = Channel {
            id: format!("c-{}", Uuid::new_v4().simple()),
            server_id: server_id.to_string(),
            category_id: None,
            name,
            kind,
            topic: None,
            position: self.channels.len() as i32,
            unread: 0,
        };
        self.messages.entry(channel.id.clone()).or_default();
        self.channels.push(channel.clone());
        Ok(channel)
    }

    /// Server dari `discordo-server` (id asli dari backend).
    pub fn import_server(&mut self, id: &str, name: &str) -> Server {
        if let Some(existing) = self.servers.iter().find(|s| s.id == id) {
            return existing.clone();
        }
        let server = Server {
            id: id.to_string(),
            name: name.to_string(),
            accent_color: "#5865F2".to_string(),
            icon_url: None,
            invite_code: id.chars().take(8).collect(),
        };
        self.servers.push(server.clone());
        server
    }

    pub fn import_channel(&mut self, id: &str, server_id: &str, name: &str) -> Channel {
        if let Some(existing) = self.channels.iter().find(|c| c.id == id) {
            return existing.clone();
        }
        let channel = Channel {
            id: id.to_string(),
            server_id: server_id.to_string(),
            category_id: None,
            name: name.to_string(),
            kind: ChannelKind::Text,
            topic: None,
            position: self.channels.len() as i32,
            unread: 0,
        };
        self.messages.entry(channel.id.clone()).or_default();
        self.channels.push(channel.clone());
        channel
    }

    /// Pesan dari server/P2P; id sama diabaikan supaya fetch berulang aman.
    pub fn import_message(&mut self, message: Message) -> bool {
        let list = self.messages.entry(message.channel_id.clone()).or_default();
        if list.iter().any(|m| m.id == message.id) {
            return false;
        }
        list.push(message);
        true
    }

    /// Hapus pesan dari cache (setelah server mengonfirmasi).
    pub fn remove_message(&mut self, channel_id: &str, message_id: &str) -> bool {
        match self.messages.get_mut(channel_id) {
            Some(list) => {
                let before = list.len();
                list.retain(|m| m.id != message_id);
                list.len() != before
            }
            None => false,
        }
    }
}
