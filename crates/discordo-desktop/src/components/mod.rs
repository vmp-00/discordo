use dioxus::prelude::*;

use crate::models::Presence;

pub mod chat {
    pub mod chat_area;
    pub mod message_input;
    pub mod message_item;
    pub mod thread_drawer;
}

pub mod layout {
    pub mod app_shell;
    pub mod channel_sidebar;
    pub mod member_sidebar;
    pub mod titlebar;
    pub mod server_sidebar;
}

pub mod modals {
    pub mod auth_modal;
    pub mod command_palette;
    pub mod connection_modal;
    pub mod create_server_modal;
    pub mod settings_modal;
}

pub mod voice {
    pub mod voice_control_bar;
    pub mod voice_stage;
}

// ---------------------------------------------------------------- icons
fn paths(name: &str) -> &'static [&'static str] {
    match name {
        "hash" => &["M4 9h16", "M4 15h16", "M10 3L8 21", "M16 3l-2 18"],
        "volume" => &["M11 5L6 9H3v6h3l5 4z", "M16 9a4 4 0 0 1 0 6", "M19 6a8 8 0 0 1 0 12"],
        "megaphone" => &["M3 11l14-6v14L3 13z", "M7 12v6", "M3 11v2"],
        "settings" => &[
            "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
            "M12 2v3", "M12 19v3", "M2 12h3", "M19 12h3",
            "M4.9 4.9l2.1 2.1", "M17 17l2.1 2.1", "M19.1 4.9L17 7", "M7 17l-2.1 2.1",
        ],
        "plus" => &["M12 5v14", "M5 12h14"],
        "mic" => &[
            "M12 2a3 3 0 0 1 3 3v6a3 3 0 0 1-6 0V5a3 3 0 0 1 3-3z",
            "M19 10v1a7 7 0 0 1-14 0v-1", "M12 18v4", "M8 22h8",
        ],
        "mic-off" => &[
            "M3 3l18 18", "M9 9v2a3 3 0 0 0 4.6 2.6", "M15 9V5a3 3 0 0 0-5.8-1",
            "M19 10v1a7 7 0 0 1-10.5 6", "M12 18v4", "M8 22h8",
        ],
        "headphones" => &[
            "M4 14v-2a8 8 0 0 1 16 0v2",
            "M4 14a2 2 0 0 1 2-2h1v6H6a2 2 0 0 1-2-2z",
            "M20 14a2 2 0 0 0-2-2h-1v6h1a2 2 0 0 0 2-2z",
        ],
        "headphone-off" => &[
            "M3 3l18 18", "M4 14v-2a8 8 0 0 1 12-6.9", "M20 14v-2",
            "M4 14a2 2 0 0 1 2-2h1v6H6a2 2 0 0 1-2-2z", "M18 12h1a2 2 0 0 1 2 2v2",
        ],
        "video" => &["M3 7h10a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2z", "M15 10l6-3v10l-6-3z"],
        "monitor" => &["M3 4h18v12H3z", "M8 20h8", "M12 16v4"],
        "phone-off" => &["M3 3l18 18", "M5 4h3l2 5-2 2a12 12 0 0 0 5 5l2-2 5 2v3a2 2 0 0 1-2 2A17 17 0 0 1 3 6a2 2 0 0 1 2-2z"],
        "search" => &["M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16z", "M21 21l-4.3-4.3"],
        "send" => &["M22 2L11 13", "M22 2l-7 20-4-9-9-4z"],
        "paperclip" => &["M21 12l-8.5 8.5a5 5 0 0 1-7-7L14 5a3.5 3.5 0 0 1 5 5l-8.5 8.5a2 2 0 0 1-3-3L15 7"],
        "smile" => &["M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z", "M8 14s1.5 2 4 2 4-2 4-2", "M9 9h.01", "M15 9h.01"],
        "users" => &["M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2", "M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8z", "M22 21v-2a4 4 0 0 0-3-3.9", "M16 3.1a4 4 0 0 1 0 7.8"],
        "menu" => &["M3 6h18", "M3 12h18", "M3 18h18"],
        "x" => &["M18 6L6 18", "M6 6l12 12"],
        "chevron-down" => &["M6 9l6 6 6-6"],
        "chevron-left" => &["M15 18l-6-6 6-6"],
        "chevron-right" => &["M9 6l6 6-6 6"],
        "sparkles" => &["M12 3l1.8 4.6L18 9.5l-4.2 1.9L12 16l-1.8-4.6L6 9.5l4.2-1.9z", "M18 15l.9 2.3L21 18l-2.1.7L18 21l-.9-2.3L15 18l2.1-.7z"],
        "palette" => &["M12 21a9 9 0 1 1 0-18c5 0 9 3.6 9 8 0 2.2-1.8 4-4 4h-1.5a1.5 1.5 0 0 0-1.1 2.5A2 2 0 0 1 12 21z", "M7.5 10.5h.01", "M11 7.5h.01", "M15.5 9h.01"],
        "message" => &["M21 15a3 3 0 0 1-3 3H8l-5 4V6a3 3 0 0 1 3-3h12a3 3 0 0 1 3 3z"],
        "mark" => &["M5 14a4 4 0 0 1 4-4h6a4 4 0 0 1 0 8H9a4 4 0 0 1-4-4z", "M9 10V7a3 3 0 0 1 6 0v3"],
        "moon" => &["M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z"],
        "gif" => &["M4 5h16v14H4z", "M8 10v4", "M11 10h2a2 2 0 0 1 0 4h-2v-4z", "M16 10h3", "M16 12h2"],
        "more" => &["M5 12h.01", "M12 12h.01", "M19 12h.01"],
        "globe" => &["M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z", "M3 12h18", "M12 3a15 15 0 0 1 0 18a15 15 0 0 1 0-18z"],
        "lock" => &["M5 11h14v10H5z", "M8 11V7a4 4 0 0 1 8 0v4"],
        "reply" => &["M9 14L4 9l5-5", "M20 21v-6a5 5 0 0 0-5-5H4"],
        "pin" => &["M12 17v5", "M9 3h6l-1 6 3 3v2H7v-2l3-3z"],
        "bell" => &["M18 8a6 6 0 1 0-12 0c0 7-3 8-3 8h18s-3-1-3-8", "M10.3 21a2 2 0 0 0 3.4 0"],
        "edit" => &["M12 20h9", "M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z"],
        "trash" => &["M3 6h18", "M8 6V4h8v2", "M19 6l-1 14H6L5 6", "M10 11v6", "M14 11v6"],
        "check" => &["M20 6L9 17l-5-5"],
        "clock" => &["M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z", "M12 7v5l3 2"],
        "zap" => &["M13 2L3 14h7l-1 8 10-12h-7z"],
        "crown" => &["M3 8l4 4 5-7 5 7 4-4-2 12H5z"],
        "shield" => &["M12 3l8 3v6c0 5-3.4 8.2-8 9-4.6-.8-8-4-8-9V6z"],
        "grid" => &["M4 4h7v7H4z", "M13 4h7v7h-7z", "M4 13h7v7H4z", "M13 13h7v7h-7z"],
        "logout" => &["M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4", "M16 17l5-5-5-5", "M21 12H9"],
        "download" => &["M12 3v12", "M7 10l5 5 5-5", "M4 21h16"],
        "refresh" => &["M21 12a9 9 0 1 1-3-6.7", "M21 3v6h-6"],
        "star" => &["M12 3l2.9 6 6.1.9-4.5 4.3 1.1 6.1L12 17.8 6.4 20.3l1.1-6.1L3 9.9 9.1 9z"],
        "inbox" => &["M4 13h4l2 3h4l2-3h4", "M4 13V6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v7", "M4 13v5a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-5"],
        _ => &["M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z"],
    }
}

#[component]
pub fn Icon(
    name: String,
    #[props(default = 18)] size: i32,
    #[props(default = "currentColor".to_string())] color: String,
    #[props(default = 1.8)] stroke: f32,
) -> Element {
    let d = paths(&name);
    rsx! {
        svg {
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{color}",
            stroke_width: "{stroke}",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: "shrink-0",
            for (i, p) in d.iter().enumerate() {
                path { key: "{i}", d: "{p}" }
            }
        }
    }
}

// ---------------------------------------------------------------- avatar
#[component]
pub fn Avatar(
    name: String,
    color: String,
    #[props(default = 40)] size: i32,
    #[props(default)] status: Option<Presence>,
    #[props(default = true)] rounded_full: bool,
) -> Element {
    let seed: u32 = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let radius = if rounded_full { "999px" } else { "30%" };
    let dot = (size as f32 * 0.3).max(8.0) as i32;
    let pattern = seed % 4;

    rsx! {
        div { class: "relative shrink-0", style: "width: {size}px; height: {size}px;",
            div {
                class: "flex items-center justify-center overflow-hidden select-none",
                style: "width: {size}px; height: {size}px; border-radius: {radius}; background: linear-gradient(140deg, {color} 0%, rgba(6,6,8,.55) 100%); box-shadow: inset 0 1px 0 0 rgba(255,255,255,.18);",
                svg {
                    width: "{size as f32 * 0.62}", height: "{size as f32 * 0.62}", view_box: "0 0 24 24",
                    fill: "none", stroke: "rgba(6,6,8,.6)", stroke_width: "2.1",
                    stroke_linecap: "round", stroke_linejoin: "round",
                    match pattern {
                        0 => rsx! {
                            path { d: "M4 18a8 8 0 0 1 16 0" }
                            path { d: "M8 18a4 4 0 0 1 8 0" }
                            circle { cx: "12", cy: "7", r: "1.6", fill: "rgba(6,6,8,.6)", stroke: "none" }
                        },
                        1 => rsx! {
                            path { d: "M5 19L12 5l7 14" }
                            path { d: "M8.5 14h7" }
                        },
                        2 => rsx! {
                            circle { cx: "8", cy: "9", r: "2.4" }
                            circle { cx: "16", cy: "9", r: "2.4" }
                            path { d: "M5 19a7 7 0 0 1 14 0" }
                        },
                        _ => rsx! {
                            path { d: "M4 15c2.5-3 5-3 8 0s5.5 3 8 0" }
                            path { d: "M4 10c2.5-3 5-3 8 0s5.5 3 8 0" }
                        },
                    }
                }
            }
            if let Some(p) = status {
                span {
                    class: "absolute rounded-full",
                    style: "width: {dot}px; height: {dot}px; background: {p.color()}; right: -1px; bottom: -1px; box-shadow: 0 0 0 2px var(--panel);"
                }
            }
        }
    }
}

// ---------------------------------------------------------------- modal shell
#[component]
pub fn Modal(#[props(default = "".to_string())] width: String, onclose: EventHandler<()>, children: Element) -> Element {
    let w = if width.is_empty() { "560px".to_string() } else { width };
    rsx! {
        div {
            class: "fixed inset-0 z-50 flex items-center justify-center p-4",
            style: "background: rgba(0,0,0,.62); backdrop-filter: blur(6px);",
            onclick: move |_| onclose.call(()),
            div {
                class: "glass w-full rounded-2xl rise overflow-hidden",
                style: "max-width: {w}; background: var(--panel); border: 1px solid var(--line); box-shadow: 0 30px 80px rgba(0,0,0,.6);",
                onclick: move |e| e.stop_propagation(),
                {children}
            }
        }
    }
}
