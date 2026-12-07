use dioxus::prelude::*;

use crate::components::{Icon, Modal};
use crate::state::app_state::*;
use crate::state::conn;
use crate::state::data;
use crate::state::mock_data;

#[derive(Clone, PartialEq)]
enum Action {
    Channel(usize, String, String),
    Theme(String),
    Settings,
    CreateServer,
    Voice,
    Guest,
    Connection,
    Auth,
    Message(String),
}

#[component]
pub fn CommandPalette() -> Element {
    let mut query = use_signal(String::new);
    let q = query();
    // Hasil pencarian isi pesan dari server (mode Server saja).
    let mut hits = use_signal(Vec::<discordo_core::services::ApiMessage>::new);
    use_effect(move || {
        let text = query().trim().to_string();
        if text.len() < 2 || !conn::is_server_mode() {
            hits.set(Vec::new());
            return;
        }
        spawn(async move {
            if let Ok(api) = conn::api() {
                if let Ok(found) = api.search(&text).await {
                    hits.set(found.into_iter().take(6).collect());
                }
            }
        });
    });

    let servers = data::servers();
    let mut items: Vec<(String, String, String, Action)> = Vec::new(); // (label, hint, icon, action)

    for (si, s) in servers.iter().enumerate() {
        for ch in data::channels(&s.id) {
            items.push((
                ch.name.clone(),
                s.name.clone(),
                if ch.kind == crate::models::ChannelKind::Voice { "volume".into() } else { "hash".into() },
                Action::Channel(si, ch.id.clone(), ch.name.clone()),
            ));
        }
    }
    for t in Theme::ALL {
        items.push((
            format!("Tema: {}", t.label()),
            "Tampilan".into(),
            "palette".into(),
            Action::Theme(t.key().to_string()),
        ));
    }
    items.push(("Buka Pengaturan".into(), "Profil & tema".into(), "settings".into(), Action::Settings));
    items.push(("Buat / Gabung Server".into(), "Invite code".into(), "plus".into(), Action::CreateServer));
    items.push(("Masuk ke General Voice".into(), "Voice stage".into(), "volume".into(), Action::Voice));
    items.push(("Mode Guest Demo".into(), "Tanpa backend".into(), "sparkles".into(), Action::Guest));
    items.push(("Koneksi & Mode".into(), conn::MODE().label().into(), "zap".into(), Action::Connection));
    items.push(("Login / Daftar".into(), conn::SERVER_URL(), "lock".into(), Action::Auth));

    for m in hits.read().iter() {
        items.push((
            m.content.chars().take(80).collect::<String>(),
            m.author.name.clone(),
            "search".into(),
            Action::Message(m.channel_id.clone()),
        ));
    }

    let mut results: Vec<_> = items
        .into_iter()
        .filter_map(|(label, hint, icon, action)| {
            mock_data::fuzzy_score(&label, &q).map(|score| (score, label, hint, icon, action))
        })
        .collect();
    results.sort_by(|a, b| b.0.cmp(&a.0));
    results.truncate(8);

    rsx! {
        Modal { width: "600px".to_string(), onclose: move |_| set_sig(&PALETTE_OPEN,  false),
            div { class: "p-3", style: "border-bottom: 1px solid var(--line);",
                div { class: "flex items-center gap-2 px-2",
                    Icon { name: "search".to_string(), size: 18, color: "var(--muted)".to_string() }
                    input {
                        class: "flex-1 bg-transparent outline-none py-2 text-[15px]",
                        style: "color: var(--fg);",
                        placeholder: "Cari channel, tema, atau aksi…",
                        autofocus: true,
                        value: "{query}",
                        oninput: move |e| query.set(e.value()),
                    }
                    span { class: "text-[10px] px-1.5 py-0.5 rounded", style: "border: 1px solid var(--line); color: var(--muted);", "Esc" }
                }
            }
            div { class: "p-2 max-h-[380px] overflow-y-auto",
                if results.is_empty() {
                    div { class: "px-3 py-6 text-center text-[13px]", style: "color: var(--muted);",
                        "Tidak ada hasil untuk “{q}”"
                    }
                }
                for (i, (_, label, hint, icon, action)) in results.iter().enumerate() {
                    button {
                        key: "{i}",
                        class: "w-full flex items-center gap-3 px-3 py-2 rounded-lg text-left transition-colors hover:opacity-90",
                        style: "background: transparent;",
                        onclick: {
                            let action = action.clone();
                            move |_| {
                                match action.clone() {
                                    Action::Channel(si, cid, name) => {
                                        set_sig(&ACTIVE_SERVER,  si);
                                        set_sig(&ACTIVE_CHANNEL,  cid);
                                        toast(format!("Pindah ke #{name}"));
                                    }
                                    Action::Theme(key) => {
                                        for t in Theme::ALL {
                                            if t.key() == key {
                                                set_sig(&THEME,  t);
                                            }
                                        }
                                        toast(format!("Tema: {key}"));
                                    }
                                    Action::Settings => set_sig(&SETTINGS_OPEN,  true),
                                    Action::CreateServer => set_sig(&CREATE_SERVER_OPEN,  true),
                                    Action::Voice => {
                                        set_sig(&VOICE_JOINED,  true);
                                        toast("Masuk General Voice");
                                    }
                                    Action::Guest => {
                                        conn::apply(conn::Mode::Guest);
                                        toast("Guest Demo Mode aktif");
                                    }
                                    Action::Connection => set_sig(&conn::CONN_OPEN, true),
                                    Action::Auth => set_sig(&AUTH_OPEN, true),
                                    Action::Message(cid) => {
                                        set_sig(&ACTIVE_CHANNEL,  cid);
                                        toast("Pindah ke channel hasil pencarian");
                                    }
                                }
                                set_sig(&PALETTE_OPEN,  false);
                            }
                        },
                        Icon { name: icon.clone(), size: 16, color: "var(--muted)".to_string() }
                        span { class: "flex-1 text-[14px] truncate", "{label}" }
                        span { class: "text-[11px] truncate", style: "color: var(--muted);", "{hint}" }
                    }
                }
            }
        }
    }
}
