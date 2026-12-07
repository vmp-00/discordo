use dioxus::prelude::*;

use crate::components::chat::message_input::MessageInput;
use crate::components::chat::message_item::MessageItem;
use crate::components::chat::thread_drawer::ThreadDrawer;
use crate::components::Icon;
use crate::models::{ChannelKind, Message};
use crate::state::app_state::*;
use crate::state::bridge;
use crate::state::conn;
use crate::state::data;
use crate::state::mock_data;

#[component]
pub fn ChatArea() -> Element {
    let channel_id = ACTIVE_CHANNEL();
    let server_idx = ACTIVE_SERVER();
    let servers = data::servers();
    let server_id = servers.get(server_idx).map(|s| s.id.clone()).unwrap_or_default();
    let channels = data::channels(&server_id);
    let channel = channels.iter().find(|c| c.id == channel_id).cloned();
    let accent = servers
        .get(server_idx)
        .map(|s| s.accent_color.clone())
        .unwrap_or_else(|| "#5865F2".to_string());

    // Feed = snapshot `discordo-core`; re-render saat observer menaikkan REV.
    let mut messages = use_signal(|| core_messages(&channel_id));
    use_effect(move || {
        let _ = bridge::REV();
        let ch = ACTIVE_CHANNEL();
        let _ = bridge::client().switch_channel(&ch);
        conn::clear_unread(&ch);
        let fresh = core_messages(&ch);
        // Reaksi belum ada di core: pertahankan toggle lokal saat re-seed.
        let prev = messages.peek().clone();
        messages.set(
            fresh
                .into_iter()
                .map(|mut m| {
                    if let Some(old) = prev.iter().find(|p| p.id == m.id) {
                        m.reactions = old.reactions.clone();
                    }
                    m
                })
                .collect(),
        );
    });

    // Ticker core + polling server: konfirmasi `Sending` -> `Sent`, bot demo,
    // dan tarik pesan baru tiap ~3 s saat mode Server/P2P.
    use_future(move || async move {
        let mut ticks: u32 = 0;
        loop {
            sleep_ms(200).await;
            let _ = bridge::client().tick(bridge::now_ms());
            ticks = ticks.wrapping_add(1);
            // Buang indikator "mengetik" yang kedaluwarsa.
            if ticks % 5 == 0 {
                let now = bridge::now_ms();
                conn::TYPING.write().retain(|(_, _, at)| now - at < 5_000);
            }
            if ticks % 15 == 0
                && matches!(conn::MODE(), conn::Mode::Server | conn::Mode::P2p)
            {
                let ch = ACTIVE_CHANNEL();
                if conn::pull(&ch).await.is_err() {
                    set_sig(&conn::ONLINE, Some(false));
                }
            }
        }
    });

    let name = channel
        .as_ref()
        .map(|c| c.name.clone())
        .unwrap_or_else(|| "general".to_string());
    let topic = channel.as_ref().and_then(|c| c.topic.clone()).unwrap_or_default();
    let mut kind = channel.as_ref().map(|c| c.kind.clone()).unwrap_or(ChannelKind::Text);
    // DM: judul = nama peer, bukan nama channel.
    let dm_id = ACTIVE_DM();
    let dm_peer = dm_id
        .as_ref()
        .and_then(|id| conn::DMS().into_iter().find(|d| &d.id == id));
    let name = match &dm_peer {
        Some(dm) => dm.peer.name.clone(),
        None => name,
    };
    if dm_peer.is_some() {
        kind = ChannelKind::Text;
    }
    let e2ee = dm_peer.as_ref().map(|d| d.public_key.is_some()).unwrap_or(false);
    // Kunci peer DM yang sudah dimuat di memori: prasyarat enkripsi nyata.
    let can_seal = dm_id.as_deref().and_then(conn::peer_key).is_some();

    let onsend = EventHandler::new(move |(text, attachment): (String, Option<String>)| {
        let ch = ACTIVE_CHANNEL();
        spawn(async move {
            if let Err(e) = conn::send(&ch, &text, attachment).await {
                toast(e);
            }
        });
        scroll_feed();
    });

    let toggle_reaction = move |(msg_id, emoji): (String, String)| {
        let mut list = messages.write();
        if let Some(msg) = list.iter_mut().find(|m| m.id == msg_id) {
            if let Some(r) = msg.reactions.iter_mut().find(|r| r.emoji == emoji) {
                r.me = !r.me;
                if r.me {
                    r.count += 1;
                } else {
                    r.count = r.count.saturating_sub(1);
                }
            } else {
                msg.reactions.push(crate::models::Reaction { emoji, count: 1, me: true });
            }
        }
    };

    let typing_label = {
        let now = bridge::now_ms();
        let me_name = conn::USERNAME().unwrap_or_default();
        let names: Vec<String> = conn::TYPING()
            .into_iter()
            .filter(|(c, a, at)| c == &channel_id && now - at < 5_000 && a != &me_name)
            .map(|(_, a, _)| a)
            .collect();
        if names.is_empty() { String::new() } else { format!("{} sedang menulis…", names.join(", ")) }
    };

    let few = messages.read().len() <= 2;
    let starter = onsend;
    let quick: Vec<(&str, &str)> = vec![
        ("Sapa komunitas 👋", "Halo semua! Baru gabung di sini 👋"),
        ("Bagikan update rilis 🚀", "Update rilis terbaru sudah live, cek changelog ya 🚀"),
        ("Tanya soal setup 🛠️", "Ada yang punya panduan setup awal? 🛠️"),
    ];

    rsx! {
        div { class: "flex flex-col flex-1 min-w-0 h-full relative z-10",

            // header
            div {
                class: "h-14 px-3 md:px-4 flex items-center gap-2 shrink-0",
                style: "border-bottom: 1px solid var(--line);",
                button {
                    class: "md:hidden p-1.5 rounded-md",
                    style: "color: var(--muted);",
                    aria_label: "Buka daftar kanal",
                    onclick: move |_| set_sig(&DRAWER_LEFT,  true),
                    Icon { name: "menu".to_string(), size: 20 }
                }
                Icon {
                    name: if dm_peer.is_some() { "message".to_string() } else if kind == ChannelKind::Voice { "volume".to_string() } else { "hash".to_string() },
                    size: 20,
                    color: accent.clone(),
                }
                div { class: "min-w-0 flex-1",
                    div { class: "font-semibold text-[15px] truncate", "{name}" }
                    if !topic.is_empty() {
                        div { class: "text-[11px] truncate hidden sm:block", style: "color: var(--muted);", "{topic}" }
                    }
                }
                if dm_peer.is_some() {
                button {
                    class: "flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-[12px] transition-colors",
                    style: if e2ee {
                        "background: rgba(34,197,94,.10); border: 1px solid rgba(34,197,94,.28); color: #4ADE80;"
                    } else {
                        "background: rgba(250,204,21,.10); border: 1px solid rgba(250,204,21,.28); color: #FACC15;"
                    },
                    title: if e2ee { "DM terenkripsi ujung-ke-ujung (X25519 + ChaCha20-Poly1305) · klik untuk salin public key" } else { "Peer belum punya public key: DM belum terenkripsi" },
                    aria_label: "Status enkripsi DM",
                    onclick: move |_| {
                        let key = conn::public_key_hex();
                        spawn(async move {
                            let js = format!(
                                "navigator.clipboard.writeText({})",
                                serde_json::to_string(&key).unwrap_or_default()
                            );
                            let _ = document::eval(&js).await;
                            toast(format!("Public key disalin · {}…", &key[..16.min(key.len())]));
                        });
                    },
                    Icon { name: "lock".to_string(), size: 13 }
                    if e2ee && can_seal { "E2EE" } else { "Tanpa E2EE" }
                }
                }
                button {
                    class: "hidden sm:flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-[12px] transition-colors",
                    style: "background: var(--hover); color: var(--muted);",
                    onclick: move |_| set_sig(&PALETTE_OPEN,  true),
                    Icon { name: "search".to_string(), size: 14 }
                    "Cari"
                    span { class: "text-[10px] px-1 rounded", style: "border: 1px solid var(--line);", "Ctrl K" }
                }
                button {
                    class: "p-2 rounded-md transition-colors",
                    style: "color: var(--muted);",
                    title: "Thread", aria_label: "Thread",
                    onclick: move |_| {
                        if let Some(first) = messages.read().first() {
                            set_sig(&THREAD_OPEN,  Some(first.id.clone()));
                        }
                    },
                    Icon { name: "message".to_string(), size: 18 }
                }
                button {
                    class: "p-2 rounded-md transition-colors",
                    style: "color: var(--muted);",
                    title: "Daftar anggota", aria_label: "Daftar anggota",
                    onclick: move |_| {
                        set_sig(&MEMBERS_VISIBLE,  !MEMBERS_VISIBLE());
                        set_sig(&DRAWER_RIGHT,  MEMBERS_VISIBLE());
                    },
                    Icon { name: "users".to_string(), size: 18 }
                }
            }

            // feed
            div {
                id: "feed",
                class: "flex-1 overflow-y-auto px-3 md:px-5 pt-4 pb-6 flex flex-col gap-1",

                if few {
                    div { class: "rise mb-4 mt-2",
                        div {
                            class: "relative overflow-hidden rounded-2xl px-5 py-6",
                            style: "background: linear-gradient(160deg, rgba(99,102,241,.10) 0%, rgba(14,16,21,0) 70%); border: 1px solid rgba(255,255,255,.07); box-shadow: inset 0 1px 0 0 rgba(255,255,255,.06);",
                            div { class: "absolute -top-16 -left-10 w-56 h-56 rounded-full blur-3xl pointer-events-none",
                                style: "background: rgba(99,102,241,.18);" }
                            div { class: "relative flex items-start gap-4",
                                div {
                                    class: "w-16 h-16 shrink-0 rounded-2xl flex items-center justify-center",
                                    style: "background: linear-gradient(135deg, rgba(99,102,241,.20) 0%, rgba(168,85,247,.10) 100%); border: 1px solid rgba(99,102,241,.20); box-shadow: 0 12px 30px -12px rgba(99,102,241,.6);",
                                    Icon { name: "hash".to_string(), size: 30, color: "#a5b4fc".to_string() }
                                }
                                div { class: "min-w-0 flex-1",
                                    h2 { class: "text-[19px] font-bold tracking-tight", style: "color: var(--fg);",
                                        "Selamat datang di #{name}!"
                                    }
                                    p { class: "text-[13px] mt-1 leading-relaxed", style: "color: var(--muted);",
                                        if topic.is_empty() {
                                            "Ini awal dari channel ini. Mulai percakapan dengan salah satu pintasan di bawah."
                                        } else {
                                            "{topic}"
                                        }
                                    }
                                    div { class: "flex flex-wrap gap-2 mt-3.5",
                                        for (label, text) in quick.iter() {
                                            button {
                                                key: "{label}",
                                                class: "px-3 py-1.5 rounded-full text-[12px] font-medium transition-all duration-200 hover:-translate-y-[1px] hover:border-indigo-400/40 active:scale-95",
                                                style: "background: rgba(255,255,255,.05); color: var(--fg); border: 1px solid rgba(255,255,255,.08);",
                                                onclick: {
                                                    let text = text.to_string();
                                                    move |_| starter.call((text.clone(), None))
                                                },
                                                "{label}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                for msg in messages.read().iter() {
                    MessageItem {
                        key: "{msg.id}",
                        message: msg.clone(),
                        onreact: toggle_reaction,
                    }
                }
                if !typing_label.is_empty() {
                    div { class: "flex items-center gap-2 px-2 py-2 text-[12px]", style: "color: var(--muted);",
                        span { class: "w-1.5 h-1.5 rounded-full animate-bounce", style: "background: var(--muted);" }
                        span { class: "w-1.5 h-1.5 rounded-full animate-bounce", style: "background: var(--muted); animation-delay: .12s;" }
                        span { class: "w-1.5 h-1.5 rounded-full animate-bounce", style: "background: var(--muted); animation-delay: .24s;" }
                        "{typing_label}"
                    }
                }
            }

            // input
            MessageInput { channel_name: name.clone(), onsend }

            // thread drawer
            if THREAD_OPEN().is_some() {
                ThreadDrawer {}
            }
        }
    }
}

/// Feed kanal dari snapshot core (riwayat Guest Demo Mode sudah ter-seed).
fn core_messages(channel_id: &str) -> Vec<Message> {
    bridge::client()
        .snapshot()
        .messages
        .get(channel_id)
        .cloned()
        .unwrap_or_default()
}

fn scroll_feed() {
    spawn(async {
        let _ = document::eval(
            "const f = document.getElementById('feed'); if (f) f.scrollTop = f.scrollHeight;",
        )
        .await;
    });
}

#[cfg(any(feature = "desktop", feature = "mobile"))]
async fn sleep_ms(ms: u64) {
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
}

#[cfg(not(any(feature = "desktop", feature = "mobile")))]
async fn sleep_ms(ms: u64) {
    let _ = document::eval(&format!("await new Promise(r => setTimeout(r, {ms}));")).await;
}
