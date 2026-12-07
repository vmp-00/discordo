use dioxus::prelude::*;

use crate::components::{Avatar, Icon};
use crate::models::{Presence, Profile};
use crate::state::app_state::*;
use crate::state::data;
use crate::state::mock_data;

#[component]
pub fn MemberSidebar() -> Element {
    let server_idx = ACTIVE_SERVER();
    let servers = data::servers();
    let server_id = servers.get(server_idx).map(|s| s.id.clone()).unwrap_or_default();
    let members = data::members(&server_id);

    let online: Vec<Profile> = members
        .iter()
        .filter(|m| m.status != Presence::Offline)
        .cloned()
        .collect();
    let offline: Vec<Profile> = members
        .iter()
        .filter(|m| m.status == Presence::Offline)
        .cloned()
        .collect();

    rsx! {
        div {
            class: "flex flex-col h-full w-full",
            style: "background: var(--panel); border-left: 1px solid var(--line);",
            div { class: "h-14 px-4 flex items-center justify-between",
                span { class: "text-[12px] font-semibold uppercase tracking-wide", style: "color: var(--muted);",
                    "Anggota · {members.len()}"
                }
                button {
                    class: "md:hidden p-1",
                    style: "color: var(--muted);",
                    aria_label: "Tutup daftar anggota",
                    onclick: move |_| set_sig(&DRAWER_RIGHT,  false),
                    Icon { name: "x".to_string(), size: 16 }
                }
            }
            div { class: "flex-1 overflow-y-auto px-2 pb-4",
                Group { title: "Online".to_string(), list: online }
                if !offline.is_empty() {
                    Group { title: "Offline".to_string(), list: offline }
                }
            }
        }
    }
}

#[component]
fn Group(title: String, list: Vec<Profile>) -> Element {
    rsx! {
        div { class: "mt-3",
            div { class: "px-2 pb-1 text-[11px] font-semibold uppercase tracking-wide", style: "color: var(--muted);",
                "{title} · {list.len()}"
            }
            for m in list.iter() {
                MemberRow { key: "{m.id}", profile: m.clone() }
            }
        }
    }
}

#[component]
fn MemberRow(profile: Profile) -> Element {
    let mut hover = use_signal(|| false);
    let role = profile.roles.first().cloned().unwrap_or_default();
    let opacity = if profile.status == Presence::Offline { "0.45" } else { "1" };
    let bg = if *hover.read() { "var(--hover)" } else { "transparent" };
    let role_icon = match role.as_str() {
        "Owner" => Some("crown"),
        "Moderator" => Some("shield"),
        _ => None,
    };

    rsx! {
        div {
            class: "flex items-center gap-2 px-2 py-1.5 rounded-md cursor-pointer transition-colors",
            style: "background: {bg}; opacity: {opacity};",
            onmouseenter: move |_| hover.set(true),
            onmouseleave: move |_| hover.set(false),
            onclick: move |_| toast(format!("Profil {} dibuka", profile.display_name)),
            Avatar { name: profile.display_name.clone(), color: profile.accent_color.clone(), size: 32, status: Some(profile.status) }
            div { class: "min-w-0 flex-1",
                div { class: "flex items-center gap-1",
                    span { class: "text-[13px] font-medium truncate", style: "color: {profile.accent_color};",
                        "{profile.display_name}"
                    }
                    if let Some(icon) = role_icon {
                        Icon { name: icon.to_string(), size: 11, color: profile.accent_color.clone() }
                    }
                }
                if let Some(cs) = profile.custom_status.clone() {
                    div { class: "text-[11px] truncate", style: "color: var(--muted);", "{cs}" }
                }
            }
        }
    }
}
