use dioxus::prelude::*;

use crate::components::{Avatar, Icon};
use crate::models::ChannelKind;
use crate::state::app_state::*;
use crate::state::bridge;
use crate::state::conn;
use crate::state::data;
use crate::state::mock_data;

#[component]
pub fn ChannelSidebar() -> Element {
    let server_idx = ACTIVE_SERVER();
    let servers = data::servers();
    let server = servers.get(server_idx).cloned();
    let active_channel = ACTIVE_CHANNEL();
    let mut collapsed = use_signal(Vec::<String>::new);
    let mut dm_name = use_signal(String::new);
    let me = data::me();
    let members = data::members(&server.clone().map(|s| s.id).unwrap_or_default());
    let online = members.iter().filter(|m| m.status != crate::models::Presence::Offline).count();

    let Some(server) = server else {
        return rsx! { div { "Server tidak ditemukan" } };
    };

    let cats = data::categories(&server.id);
    let chans = data::channels(&server.id);

    rsx! {
        div {
            class: "flex flex-col h-full w-full",
            style: "background: var(--panel); border-right: 1px solid rgba(255,255,255,.06);",

            // header
            button {
                class: "h-14 px-4 flex items-center justify-between text-left shrink-0 transition-colors hover:bg-white/[0.03]",
                style: "border-bottom: 1px solid rgba(255,255,255,.06); color: var(--fg);",
                onclick: move |_| set_sig(&CREATE_SERVER_OPEN,  true),
                div { class: "min-w-0",
                    div { class: "font-semibold text-[15px] truncate", "{server.name}" }
                    div { class: "text-[11px] truncate", style: "color: var(--muted);", "{online} online" }
                }
                Icon { name: "chevron-down".to_string(), size: 16 }
            }

            // DM
            div { class: "px-2 pt-2 pb-1 shrink-0",
                div { class: "flex items-center justify-between px-1",
                    span { class: "text-[11px] font-semibold uppercase tracking-wider", style: "color: var(--muted);", "Pesan langsung" }
                    button {
                        class: "w-5 h-5 rounded flex items-center justify-center transition-colors hover:bg-white/10",
                        style: "color: var(--muted);",
                        title: "Pesan baru", aria_label: "Pesan baru",
                        onclick: move |_| set_sig(&conn::DM_OPEN, !conn::DM_OPEN()),
                        Icon { name: "plus".to_string(), size: 13 }
                    }
                }
                if conn::DM_OPEN() {
                    div { class: "flex gap-1 mt-1.5",
                        input {
                            class: "flex-1 min-w-0 px-2 py-1 rounded-md text-[12px] outline-none",
                            style: "background: var(--hover); color: var(--fg); border: 1px solid var(--line);",
                            placeholder: "@username",
                            value: "{dm_name}",
                            oninput: move |e| dm_name.set(e.value()),
                        }
                        button {
                            class: "px-2 py-1 rounded-md text-[12px] font-medium",
                            style: "background: var(--accent, #5865F2); color: #fff;",
                            onclick: move |_| {
                                let name = dm_name().trim().to_string();
                                if name.is_empty() { return; }
                                spawn(async move {
                                    match conn::open_dm(name).await {
                                        Ok(()) => { set_sig(&conn::DM_OPEN, false); dm_name.set(String::new()); toast("DM dibuka"); }
                                        Err(e) => toast(e),
                                    }
                                });
                            },
                            "Buka"
                        }
                    }
                }
                for dm in conn::DMS().iter() {
                    {
                        let id = dm.id.clone();
                        let active = ACTIVE_DM().as_deref() == Some(id.as_str());
                        let style = if active { "background: rgba(255,255,255,.07); color: #fff;" } else { "color: #8b90a0;" };
                        rsx! {
                            button {
                                key: "{dm.id}",
                                class: "w-full mt-[1px] px-2 py-1.5 rounded-lg flex items-center gap-2 text-left transition-colors hover:bg-white/[0.04]",
                                style: "{style}",
                                onclick: move |_| {
                                    let id = id.clone();
                                    spawn(async move {
                                        if let Err(e) = conn::select_dm(&id).await { toast(e); }
                                    });
                                    set_sig(&DRAWER_LEFT, false);
                                },
                                Avatar { name: dm.peer.name.clone(), color: "#5865F2".to_string(), size: 20, status: None }
                                span { class: "flex-1 truncate text-[13px]", "{dm.peer.name}" }
                                if dm.public_key.is_none() {
                                    span { style: "color: #FACC15; font-size: 10px;", title: "Peer belum punya kunci E2EE", "!" }
                                }
                            }
                        }
                    }
                }
            }

            // channels
            div { class: "flex-1 overflow-y-auto py-2",
                for cat in cats.iter() {
                    {
                        let cat_id = cat.id.clone();
                        let is_collapsed = collapsed.read().contains(&cat_id);
                        let in_cat: Vec<_> = chans.iter().filter(|c| c.category_id.clone().unwrap_or_default() == cat.id).cloned().collect();
                        rsx! {
                            div { key: "{cat.id}",
                                button {
                                    class: "w-full px-3 py-1 flex items-center gap-1 text-[11px] font-semibold uppercase tracking-wider transition-colors hover:text-zinc-200",
                                    style: "color: var(--muted);",
                                    onclick: move |_| {
                                        let mut list = collapsed.write();
                                        if let Some(pos) = list.iter().position(|c| c == &cat_id) {
                                            list.remove(pos);
                                        } else {
                                            list.push(cat_id.clone());
                                        }
                                    },
                                    Icon { name: if is_collapsed { "chevron-right".to_string() } else { "chevron-down".to_string() }, size: 12 }
                                    "{cat.name}"
                                }
                                if !is_collapsed {
                                    for ch in in_cat.iter() {
                                        ChannelRow {
                                            key: "{ch.id}",
                                            id: ch.id.clone(),
                                            name: ch.name.clone(),
                                            kind: ch.kind.clone(),
                                            unread: conn::UNREAD().iter().find(|(id, _)| id == &ch.id).map(|(_, n)| *n).unwrap_or(ch.unread),
                                            active: ch.id == active_channel,
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // tambah channel
            div { class: "px-2 pb-1",
                button {
                    class: "w-full px-2 py-1.5 rounded-lg flex items-center gap-2 text-[12px] transition-colors hover:bg-white/[0.05]",
                    style: "color: var(--muted);",
                    onclick: move |_| set_sig(&CREATE_CHANNEL_OPEN,  true),
                    Icon { name: "plus".to_string(), size: 14 }
                    "Tambah channel"
                }
            }

            // connected voice card
            if VOICE_JOINED() {
                div {
                    class: "mx-2 mb-1 p-2.5 rounded-xl rise",
                    style: "background: var(--card); border: 1px solid rgba(255,255,255,.07); box-shadow: inset 0 1px 0 0 rgba(255,255,255,.06);",
                    div { class: "flex items-center justify-between gap-2",
                        div { class: "min-w-0",
                            div { class: "flex items-center gap-1.5",
                                span { class: "w-1.5 h-1.5 rounded-full", style: "background: #22C55E;" }
                                span { class: "text-[11px] font-semibold tracking-wide", style: "color: #4ade80;", "Voice terhubung" }
                            }
                            div { class: "text-[12px] truncate mt-0.5", style: "color: var(--fg);", "General Voice" }
                        }
                        div { class: "flex items-end gap-[2px] h-4",
                            span { class: "eq-bar w-[3px] h-full rounded-sm", style: "background: #22C55E;" }
                            span { class: "eq-bar w-[3px] h-full rounded-sm", style: "background: #22C55E;" }
                            span { class: "eq-bar w-[3px] h-full rounded-sm", style: "background: #22C55E;" }
                            span { class: "eq-bar w-[3px] h-full rounded-sm", style: "background: #22C55E;" }
                        }
                    }
                    button {
                        class: "mt-2 w-full py-1 rounded-lg text-[11px] font-medium transition-all active:scale-95",
                        style: "background: rgba(244,63,94,.12); color: #fb7185; border: 1px solid rgba(244,63,94,.25);",
                        onclick: move |_| { set_sig(&VOICE_JOINED,  false); toast("Keluar dari voice"); },
                        "Putuskan"
                    }
                }
            }

            // floating user dock
            div {
                class: "m-2 p-2 rounded-xl flex items-center gap-2 backdrop-blur-md",
                style: "background: rgba(19,21,28,.95); border: 1px solid rgba(255,255,255,.07); box-shadow: 0 10px 30px -12px rgba(0,0,0,.9), inset 0 1px 0 0 rgba(255,255,255,.05);",
                Avatar { name: me.display_name.clone(), color: me.accent_color.clone(), size: 30, status: Some(me.status) }
                div { class: "min-w-0 flex-1",
                    div { class: "text-[13px] font-semibold truncate", style: "color: var(--fg);", "{me.display_name}" }
                    div { class: "text-[10px] truncate", style: "color: var(--muted);", {me.custom_status.clone().unwrap_or_default()} }
                }
                DockBtn {
                    icon: if VOICE_MUTED() { "mic-off".to_string() } else { "mic".to_string() },
                    tip: "Mute".to_string(),
                    danger: VOICE_MUTED(),
                    onclick: move |_| set_sig(&VOICE_MUTED,  !VOICE_MUTED()),
                }
                DockBtn {
                    icon: if VOICE_DEAFENED() { "headphone-off".to_string() } else { "headphones".to_string() },
                    tip: "Deafen".to_string(),
                    danger: VOICE_DEAFENED(),
                    onclick: move |_| set_sig(&VOICE_DEAFENED,  !VOICE_DEAFENED()),
                }
                DockBtn {
                    icon: "settings".to_string(),
                    tip: "Pengaturan".to_string(),
                    danger: false,
                    spin: true,
                    onclick: move |_| set_sig(&SETTINGS_OPEN,  true),
                }
            }
        }
    }
}

#[component]
fn DockBtn(
    icon: String,
    tip: String,
    #[props(default = false)] danger: bool,
    #[props(default = false)] spin: bool,
    onclick: EventHandler<()>,
) -> Element {
    let style = if danger {
        "background: rgba(244,63,94,.15); color: #fb7185;"
    } else {
        "color: var(--muted);"
    };
    let extra = if spin { "hover:rotate-45" } else { "" };
    rsx! {
        button {
            class: "w-8 h-8 rounded-lg flex items-center justify-center transition-all duration-300 hover:bg-white/[0.08] active:scale-90 {extra}",
            style: "{style}",
            title: "{tip}", aria_label: "{tip}",
            onclick: move |_| onclick.call(()),
            Icon { name: icon, size: 16 }
        }
    }
}

#[component]
fn ChannelRow(id: String, name: String, kind: ChannelKind, unread: u32, active: bool) -> Element {
    let mut hover = use_signal(|| false);
    let icon = match kind {
        ChannelKind::Text => "hash",
        ChannelKind::Voice => "volume",
        ChannelKind::Announcement => "megaphone",
    };
    let style = if active {
        "background: rgba(255,255,255,.07); color: #fff; box-shadow: inset 0 1px 0 0 rgba(255,255,255,.08);"
    } else if *hover.read() {
        "background: rgba(255,255,255,.04); color: #f4f5f8;"
    } else {
        "color: #8b90a0;"
    };
    let shift = if *hover.read() && !active { "translateX(1px)" } else { "none" };

    rsx! {
        button {
            class: "w-[calc(100%-16px)] mx-2 my-[1px] px-2 py-1.5 rounded-lg flex items-center gap-2 text-left transition-all duration-150 active:scale-[0.99]",
            style: "{style}",
            onmouseenter: move |_| hover.set(true),
            onmouseleave: move |_| hover.set(false),
            onclick: move |_| {
                if kind == ChannelKind::Voice {
                    if conn::is_server_mode() {
                        let (cid, label) = (id.clone(), name.clone());
                        spawn(async move {
                            let Ok(api) = conn::api() else {
                                toast("Server belum terhubung");
                                return;
                            };
                            match api.voice_token(&cid).await {
                                Ok(voice) => match bridge::client().join_voice(&voice.url, &voice.token) {
                                    Ok(()) => {
                                        set_sig(&VOICE_JOINED,  true);
                                        toast(format!("Bergabung ke {label}"));
                                    }
                                    Err(e) => toast(e.to_string()),
                                },
                                Err(e) => toast(format!("Voice: {e}")),
                            }
                        });
                    } else {
                        // Guest Demo: tidak ada server, transport disimulasikan.
                        match bridge::client().join_voice("local://guest", "guest-demo") {
                            Ok(()) => {
                                set_sig(&VOICE_JOINED,  true);
                                toast(format!("Bergabung ke {name} (demo)"));
                            }
                            Err(e) => toast(e.to_string()),
                        }
                    }
                } else {
                    set_sig(&ACTIVE_CHANNEL,  id.clone());
                    set_sig(&ACTIVE_DM,  None);
                }
                set_sig(&DRAWER_LEFT,  false);
            },
            span { style: "transform: {shift}; transition: transform 180ms ease; display: flex;",
                Icon { name: icon.to_string(), size: 16 }
            }
            span { class: "flex-1 truncate text-[14px]", "{name}" }
            if unread > 0 {
                span {
                    class: "text-[10px] font-bold px-1.5 py-0.5 rounded-full",
                    style: "background: #6366f1; color: #fff;",
                    "{unread}"
                }
            }
        }
    }
}
