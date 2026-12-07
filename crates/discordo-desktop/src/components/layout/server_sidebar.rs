use dioxus::prelude::*;

use crate::components::Icon;
use crate::state::app_state::*;
use crate::state::data;

#[component]
pub fn ServerSidebar() -> Element {
    let servers = crate::state::data::servers();
    let active = ACTIVE_SERVER();

    rsx! {
        div {
            class: "flex flex-col items-center gap-2 py-3 h-full overflow-y-auto",
            style: "width: 72px; background: var(--rail); border-right: 1px solid rgba(255,255,255,.05);",

            button {
                class: "w-11 h-11 rounded-[24px] flex items-center justify-center transition-all duration-300 hover:rounded-[14px] active:scale-95",
                style: "background: var(--card); color: #c9cdd8; border: 1px solid rgba(255,255,255,.06);",
                title: "Direct Messages", aria_label: "Direct Messages",
                onclick: move |_| toast("Direct Messages segera hadir"),
                Icon { name: "message".to_string(), size: 19 }
            }

            div { class: "w-8 h-px my-1", style: "background: rgba(255,255,255,.06);" }

            for (i, s) in servers.iter().enumerate() {
                ServerButton {
                    key: "{s.id}",
                    index: i,
                    name: s.name.clone(),
                    accent: s.accent_color.clone(),
                    active: i == active,
                }
            }

            button {
                class: "w-11 h-11 rounded-[24px] flex items-center justify-center transition-all duration-300 hover:rounded-[14px] active:scale-95",
                style: "background: rgba(34,197,94,.10); color: #22C55E; border: 1px solid rgba(34,197,94,.22);",
                title: "Tambah server", aria_label: "Tambah server",
                onclick: move |_| set_sig(&CREATE_SERVER_OPEN,  true),
                Icon { name: "plus".to_string(), size: 19 }
            }
        }
    }
}

/// Glyph per server, so the rail reads as logos instead of letter circles.
fn glyph(index: usize) -> &'static str {
    match index {
        0 => "mark",
        1 => "zap",
        _ => "moon",
    }
}

#[component]
fn ServerButton(index: usize, name: String, accent: String, active: bool) -> Element {
    let mut hover = use_signal(|| false);
    let lifted = *hover.read() || active;
    let radius = if lifted { "14px" } else { "24px" };
    let pill_h = if active { 36 } else if *hover.read() { 20 } else { 0 };
    let pill_op = if pill_h == 0 { "0" } else { "1" };

    rsx! {
        div { class: "relative flex items-center w-full justify-center",
            span {
                class: "absolute left-0 w-1 rounded-r-full bg-white",
                style: "height: {pill_h}px; opacity: {pill_op}; transition: height 300ms cubic-bezier(0.34,1.56,0.64,1), opacity 200ms ease;"
            }
            button {
                class: "w-11 h-11 flex items-center justify-center transition-all duration-300 active:scale-95",
                style: "border-radius: {radius}; background: {accent}; color: #050507; box-shadow: 0 6px 18px -8px {accent};",
                title: "{name}", aria_label: "{name}",
                onmouseenter: move |_| hover.set(true),
                onmouseleave: move |_| hover.set(false),
                onclick: move |_| {
                    set_sig(&ACTIVE_SERVER,  index);
                    let chans = crate::state::data::channels(
                        &crate::state::data::servers()[index].id
                    );
                    if let Some(first) = chans.iter().find(|c| c.kind != crate::models::ChannelKind::Voice) {
                        set_sig(&ACTIVE_CHANNEL,  first.id.clone());
                    }
                    set_sig(&ACTIVE_DM,  None);
                    set_sig(&DRAWER_LEFT,  false);
                },
                Icon { name: glyph(index).to_string(), size: 21, color: "#050507".to_string(), stroke: 2.1 }
            }
        }
    }
}
