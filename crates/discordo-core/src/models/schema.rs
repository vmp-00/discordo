use serde::{Deserialize, Serialize};

// ---------- Presence ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Presence {
    Online,
    Idle,
    Dnd,
    Offline,
}

impl Presence {
    pub fn color(&self) -> &'static str {
        match self {
            Presence::Online => "#22C55E",
            Presence::Idle => "#F59E0B",
            Presence::Dnd => "#EF4444",
            Presence::Offline => "#6B7280",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Presence::Online => "Online",
            Presence::Idle => "Idle",
            Presence::Dnd => "Do Not Disturb",
            Presence::Offline => "Offline",
        }
    }

    pub fn is_online(&self) -> bool {
        !matches!(self, Presence::Offline)
    }
}

// ---------- Profile ----------
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub accent_color: String,
    pub status: Presence,
    pub custom_status: Option<String>,
    pub roles: Vec<String>,
}

impl Profile {
    pub fn initials(&self) -> String {
        self.display_name
            .split_whitespace()
            .filter_map(|w| w.chars().next())
            .take(2)
            .collect::<String>()
            .to_uppercase()
    }
}

// ---------- Server ----------
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub accent_color: String,
    pub icon_url: Option<String>,
    pub invite_code: String,
}

impl Server {
    pub fn short(&self) -> String {
        self.name
            .split_whitespace()
            .filter_map(|w| w.chars().next())
            .take(2)
            .collect::<String>()
            .to_uppercase()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Role {
    pub id: String,
    pub name: String,
    pub color: String,
    pub position: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub position: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChannelKind {
    Text,
    Voice,
    Announcement,
}

impl ChannelKind {
    pub fn icon(&self) -> &'static str {
        match self {
            ChannelKind::Text => "hash",
            ChannelKind::Voice => "volume",
            ChannelKind::Announcement => "megaphone",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Channel {
    pub id: String,
    pub server_id: String,
    pub category_id: Option<String>,
    pub name: String,
    pub kind: ChannelKind,
    pub topic: Option<String>,
    pub position: i32,
    pub unread: u32,
}

// ---------- Messages ----------
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reaction {
    pub emoji: String,
    pub count: u32,
    pub me: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessagePreview {
    pub author: String,
    pub content: String,
}

/// Status pengiriman pesan (Optimistic UI: `Sending` -> `Sent`/`Failed`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageStatus {
    #[default]
    Sent,
    Sending,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub channel_id: String,
    pub author_id: String,
    pub author_name: String,
    pub author_color: String,
    pub content: String,
    pub created_at: String,
    pub edited: bool,
    /// Baris dari backend tidak punya kolom ini -> default `Sent`.
    #[serde(default)]
    pub status: MessageStatus,
    pub reactions: Vec<Reaction>,
    pub reply_to: Option<MessagePreview>,
    pub attachment: Option<String>,
}

impl Message {
    /// Optimistic UI: pesan belum dikonfirmasi backend.
    pub fn pending(&self) -> bool {
        self.status == MessageStatus::Sending
    }

    pub fn new(channel_id: &str, author: &Profile, content: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            channel_id: channel_id.to_string(),
            author_id: author.id.clone(),
            author_name: author.display_name.clone(),
            author_color: author.accent_color.clone(),
            content: content.to_string(),
            created_at: now_clock(),
            edited: false,
            status: MessageStatus::Sending,
            reactions: Vec::new(),
            reply_to: None,
            attachment: None,
        }
    }

    /// Gabungkan reaksi yang sama (emoji) untuk tampilan pill.
    pub fn reaction_pills(&self) -> Vec<Reaction> {
        let mut out: Vec<Reaction> = Vec::new();
        for r in &self.reactions {
            match out.iter_mut().find(|x| x.emoji == r.emoji) {
                Some(existing) => {
                    existing.count += 1;
                    existing.me = existing.me || r.me;
                }
                None => out.push(r.clone()),
            }
        }
        out
    }
}

pub fn now_clock() -> String {
    chrono::Local::now().format("%H:%M").to_string()
}

pub fn now_date() -> String {
    chrono::Local::now().format("%d %b %Y").to_string()
}

// ---------- DMs ----------
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DmRoom {
    pub id: String,
    pub is_group: bool,
    pub name: Option<String>,
    pub participants: Vec<Profile>,
}

// ---------- Voice ----------
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VoiceParticipant {
    pub id: String,
    pub name: String,
    pub color: String,
    pub muted: bool,
    pub deafened: bool,
    pub speaking: bool,
    pub video: bool,
    pub screen: bool,
}
