use crate::models::*;

/// User demo (guest) — dipakai saat Guest Demo Mode aktif.
pub fn demo_user() -> Profile {
    Profile {
        id: "u-me".into(),
        username: "wildan".into(),
        display_name: "Wildan".into(),
        avatar_url: None,
        accent_color: "#5865F2".into(),
        status: Presence::Online,
        custom_status: Some("Building Discordo in Rust 🦀".into()),
        roles: vec!["Owner".into()],
    }
}

pub fn servers() -> Vec<Server> {
    vec![
        Server {
            id: "s-hq".into(),
            name: "Discordo Rust HQ".into(),
            accent_color: "#5865F2".into(),
            icon_url: None,
            invite_code: "rusthq01".into(),
        },
        Server {
            id: "s-builders".into(),
            name: "Tauri & Dioxus Builders".into(),
            accent_color: "#22D3EE".into(),
            icon_url: None,
            invite_code: "builders".into(),
        },
        Server {
            id: "s-lounge".into(),
            name: "Midnight Lounge".into(),
            accent_color: "#A855F7".into(),
            icon_url: None,
            invite_code: "midnight".into(),
        },
    ]
}

pub fn categories(server_id: &str) -> Vec<Category> {
    vec![
        Category {
            id: format!("cat-{server_id}-text"),
            name: "Text Channels".into(),
            position: 0,
        },
        Category {
            id: format!("cat-{server_id}-voice"),
            name: "Voice Channels".into(),
            position: 1,
        },
        Category {
            id: format!("cat-{server_id}-info"),
            name: "Information".into(),
            position: 2,
        },
    ]
}

pub fn channels(server_id: &str) -> Vec<Channel> {
    let mk = |suffix: &str, name: &str, kind: ChannelKind, topic: Option<&str>, pos: i32, cat: &str, unread: u32| Channel {
        id: format!("c-{suffix}"),
        server_id: server_id.to_string(),
        category_id: Some(format!("cat-{server_id}-{cat}")),
        name: name.to_string(),
        kind,
        topic: topic.map(|t| t.to_string()),
        position: pos,
        unread,
    };

    match server_id {
        "s-builders" => vec![
            mk("bld-welcome", "welcome", ChannelKind::Text, Some("Mulai dari sini 🚀"), 0, "text", 0),
            mk("bld-dioxus", "dioxus", ChannelKind::Text, Some("Signals, RSX, dan hot-reload"), 1, "text", 12),
            mk("bld-tauri", "tauri", ChannelKind::Text, Some("IPC, plugin, dan bundling"), 2, "text", 3),
            mk("bld-showcase", "showcase", ChannelKind::Text, Some("Pamer aplikasi desktop kamu"), 3, "text", 0),
            mk("bld-voice", "Build Room", ChannelKind::Voice, None, 0, "voice", 0),
            mk("bld-rules", "rules", ChannelKind::Announcement, Some("Wajib dibaca"), 0, "info", 0),
        ],
        "s-lounge" => vec![
            mk("lng-general", "general", ChannelKind::Text, Some("Obrolan santai tengah malam"), 0, "text", 0),
            mk("lng-music", "music", ChannelKind::Text, Some("Share playlist"), 1, "text", 5),
            mk("lng-voice", "Late Night Voice", ChannelKind::Voice, None, 0, "voice", 0),
        ],
        _ => vec![
            mk("hq-welcome", "welcome", ChannelKind::Text, Some("Baca dulu sebelum ngobrol 👋"), 0, "text", 0),
            mk("hq-general", "general", ChannelKind::Text, Some("Obrolan bebas soal Rust, Dioxus, Tauri"), 1, "text", 0),
            mk("hq-showcase", "showcase", ChannelKind::Text, Some("Pamer project Rust kamu"), 2, "text", 7),
            mk("hq-help", "help-desk", ChannelKind::Text, Some("Tanya error borrow checker di sini"), 3, "text", 2),
            mk("hq-voice", "General Voice", ChannelKind::Voice, None, 0, "voice", 0),
            mk("hq-announce", "announcements", ChannelKind::Announcement, Some("Rilis & changelog"), 0, "info", 0),
        ],
    }
}

pub fn members(server_id: &str) -> Vec<Profile> {
    let p = |id: &str, name: &str, color: &str, status: Presence, role: &str, custom: Option<&str>| Profile {
        id: id.into(),
        username: name.to_lowercase().replace(' ', ""),
        display_name: name.into(),
        avatar_url: None,
        accent_color: color.into(),
        status,
        custom_status: custom.map(|c| c.to_string()),
        roles: vec![role.into()],
    };

    let mut out = vec![
        demo_user(),
        p("u-1", "Raka", "#F472B6", Presence::Online, "Owner", Some("Shipping v0.2")),
        p("u-2", "Nadia", "#22D3EE", Presence::Online, "Moderator", None),
        p("u-3", "Bima", "#F59E0B", Presence::Idle, "Member", Some("AFK — kopi dulu"),
        ),
        p("u-4", "Sinta", "#A78BFA", Presence::Online, "Member", None),
        p("u-5", "Yoga", "#34D399", Presence::Dnd, "Member", Some("Deep work 20:00–23:00")),
        p("u-6", "Tirta", "#60A5FA", Presence::Offline, "Member", None),
        p("u-7", "Laras", "#FB7185", Presence::Offline, "Member", None),
    ];
    if server_id == "s-builders" {
        out.push(p("u-8", "Kevin", "#FBBF24", Presence::Online, "Member", Some("dx serve --platform web")));
    }
    out
}

pub fn voice_participants() -> Vec<VoiceParticipant> {
    vec![
        VoiceParticipant {
            id: "u-1".into(),
            name: "Raka".into(),
            color: "#F472B6".into(),
            muted: false,
            deafened: false,
            speaking: true,
            video: false,
            screen: false,
        },
        VoiceParticipant {
            id: "u-me".into(),
            name: "Wildan".into(),
            color: "#5865F2".into(),
            muted: false,
            deafened: false,
            speaking: false,
            video: true,
            screen: false,
        },
        VoiceParticipant {
            id: "u-2".into(),
            name: "Nadia".into(),
            color: "#22D3EE".into(),
            muted: true,
            deafened: false,
            speaking: false,
            video: false,
            screen: true,
        },
    ]
}

fn m(
    id: &str,
    channel: &str,
    author: (&str, &str, &str),
    content: &str,
    time: &str,
    reactions: &[(&str, u32, bool)],
) -> Message {
    Message {
        id: id.into(),
        channel_id: channel.into(),
        author_id: author.0.into(),
        author_name: author.1.into(),
        author_color: author.2.into(),
        content: content.into(),
        created_at: time.into(),
        edited: false,
        status: MessageStatus::Sent,
        reactions: reactions
            .iter()
            .map(|(emoji, count, me)| Reaction {
                emoji: emoji.to_string(),
                count: *count,
                me: *me,
            })
            .collect(),
        reply_to: None,
        attachment: None,
    }
}

pub fn messages(channel_id: &str) -> Vec<Message> {
    let raka = ("u-1", "Raka", "#F472B6");
    let nadia = ("u-2", "Nadia", "#22D3EE");
    let bima = ("u-3", "Bima", "#F59E0B");
    let sinta = ("u-4", "Sinta", "#A78BFA");
    let me = ("u-me", "Wildan", "#5865F2");

    let mut list = match channel_id {
        "c-hq-general" => vec![
            m("m1", channel_id, raka, "Selamat datang di **Discordo Rust HQ** 🦀\nSemua yang kamu lihat di sini — UI, state, markdown — jalan di Rust.", "20:41", &[("👋", 6, true), ("🦀", 4, false)]),
            m("m2", channel_id, nadia, "RAM idle cuma **52 MB** di Windows. Bandingin sama klien Electron yang 300 MB+ 😅", "20:42", &[("🔥", 5, true)]),
            m("m3", channel_id, bima, "```rust\nfn main() {\n    dioxus::launch(App);\n}\n```\nSegitu doang entry point-nya.", "20:44", &[("🦀", 3, false)]),
            m("m4", channel_id, sinta, "> Optimistic UI-nya keren, pesan langsung muncul 0ms\nBeneran nggak nunggu network sama sekali?", "20:45", &[]),
            m("m5", channel_id, me, "Iya — pesan di-push ke `Signal<Vec<Message>>` dulu dengan `opacity-75`, baru jadi `opacity-100` setelah backend konfirmasi.", "20:46", &[("✅", 2, true)]),
        ],
        "c-hq-welcome" => vec![
            m("w1", channel_id, raka, "**Selamat datang!** 👋\n\n1. Baca `#announcements`\n2. Perkenalan di `#general`\n3. Pamer project di `#showcase`", "19:02", &[("👋", 9, false)]),
            m("w2", channel_id, nadia, "Rules singkat: sopan, no spam, no token/key di chat.\n||Kalau kamu baca ini, kamu teliti.||", "19:05", &[("👍", 4, true)]),
        ],
        "c-hq-showcase" => vec![
            m("s1", channel_id, bima, "Aplikasi pertama saya pakai Dioxus: **pomodoro timer**.\n```rust\nlet mut left = use_signal(|| 25 * 60);\nuse_future(move || async move {\n    loop {\n        gloo_timers::future::TimeoutFuture::new(1000).await;\n        left -= 1;\n    }\n});\n```", "18:30", &[("🚀", 7, true), ("🦀", 2, false)]),
        ],
        "c-bld-dioxus" => vec![
            m("d1", channel_id, raka, "Signals > useState. Nggak ada re-render seluruh tree, cuma komponen yang baca signal-nya.", "21:10", &[("💡", 5, false)]),
            m("d2", channel_id, nadia, "Hot reload `dx serve` beneran secepat itu? Di laptop saya 400ms.", "21:12", &[]),
        ],
        "c-lng-general" => vec![
            m("l1", channel_id, sinta, "Playlist malam ini: lo-fi + rain ☔", "23:44", &[("🎧", 3, true)]),
        ],
        _ => vec![m("g1", channel_id, raka, "Channel baru. Jadilah yang pertama ngobrol di sini 👋", "20:00", &[])],
    };

    // Reply preview untuk satu pesan, biar UI-nya kelihatan hidup.
    if let Some(msg) = list.get_mut(1) {
        if channel_id == "c-hq-general" {
            msg.reply_to = Some(MessagePreview {
                author: "Raka".into(),
                content: "Selamat datang di Discordo Rust HQ 🦀".into(),
            });
        }
    }
    list
}

pub fn bot_replies() -> Vec<&'static str> {
    vec![
        "Noted! Di Guest Demo Mode pesan ini disimpan di memori Rust, bukan di server.",
        "Menarik 👀 coba `dx serve --platform desktop` lalu cek RAM-nya di Task Manager.",
        "Kalau mau backend sungguhan, jalankan `cargo run -p discordo-server` lalu isi alamatnya di Connection.",
        "Btw kamu bisa tekan **Ctrl+K** untuk command palette.",
        "Setuju. Mau saya bantu buka thread untuk pesan ini?",
    ]
}

/// Fuzzy match sederhana untuk command palette.
pub fn fuzzy_score(haystack: &str, needle: &str) -> Option<u32> {
    if needle.is_empty() {
        return Some(0);
    }
    let h = haystack.to_lowercase();
    let mut score = 0u32;
    let mut pos = 0usize;
    for ch in needle.to_lowercase().chars() {
        let found = h[pos..].find(ch)?;
        score += 1 + (found as u32 == 0) as u32 * 2;
        pos += found + ch.len_utf8();
    }
    Some(score)
}
