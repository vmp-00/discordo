//! State domain murni (tanpa sinyal UI) + seed Guest Demo Mode.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::error::{DiscordoError, Result};
use crate::mock_data;
use crate::models::*;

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

    /// Pindah channel; riwayat lama tetap, channel kosong diisi seed demo.
    pub fn switch_channel(&mut self, channel_id: &str) -> Result<()> {
        if self.channel(channel_id).is_none() {
            return Err(DiscordoError::NotFound(format!("channel {channel_id}")));
        }
        self.active_channel = channel_id.to_string();
        self.messages
            .entry(channel_id.to_string())
            .or_insert_with(|| mock_data::messages(channel_id));
        Ok(())
    }

    pub fn toggle_mute(&mut self) -> bool {
        self.voice.muted = !self.voice.muted;
        self.voice.muted
    }

    pub fn toggle_deafen(&mut self) -> bool {
        self.voice.deafened = !self.voice.deafened;
        self.voice.deafened
    }
}
