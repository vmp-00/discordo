use dioxus::prelude::*;

use crate::components::Icon;
use crate::state::app_state::*;
use crate::state::bridge;

#[component]
pub fn VoiceControlBar() -> Element {
    if !VOICE_JOINED() {
        return rsx! {};
    }

    let muted = VOICE_MUTED();
    let deafened = VOICE_DEAFENED();
    let camera = VOICE_CAMERA();
    let screen = VOICE_SCREEN();

    rsx! {
        div {
            class: "absolute bottom-24 left-3 md:left-5 z-30 flex items-center gap-1 px-2 py-1.5 rounded-2xl rise",
            style: "background: var(--panel); border: 1px solid var(--line); box-shadow: 0 16px 40px rgba(0,0,0,.55);",

            span { class: "w-2 h-2 rounded-full mx-1", style: "background: #22C55E;" }
            span { class: "text-[12px] pr-2 hidden sm:block", style: "color: var(--muted);", "General Voice" }

            Btn {
                active: muted, danger: muted,
                icon: if muted { "mic-off".to_string() } else { "mic".to_string() },
                tip: "Mute",
                onclick: move |_| match bridge::client().toggle_mute() {
                    Ok(m) => set_sig(&VOICE_MUTED, m),
                    Err(e) => toast(e.to_string()),
                },
            }
            Btn {
                active: deafened, danger: deafened,
                icon: if deafened { "headphone-off".to_string() } else { "headphones".to_string() },
                tip: "Deafen",
                onclick: move |_| match bridge::client().toggle_deafen() {
                    Ok(d) => {
                        set_sig(&VOICE_DEAFENED, d);
                        set_sig(&VOICE_MUTED, d || VOICE_MUTED());
                    }
                    Err(e) => toast(e.to_string()),
                },
            }
            Btn { active: camera, danger: false, icon: "video".to_string(), tip: "Kamera", onclick: move |_| set_sig(&VOICE_CAMERA,  !camera) }
            Btn { active: screen, danger: false, icon: "monitor".to_string(), tip: "Share screen", onclick: move |_| set_sig(&VOICE_SCREEN,  !screen) }
            Btn { active: false, danger: true, icon: "phone-off".to_string(), tip: "Keluar", onclick: move |_| {
                match bridge::client().leave_voice() {
                    Ok(()) => { set_sig(&VOICE_JOINED,  false); toast("Keluar dari voice"); }
                    Err(e) => toast(e.to_string()),
                }
            } }
        }
    }
}

#[component]
fn Btn(active: bool, danger: bool, icon: String, tip: String, onclick: EventHandler<()>) -> Element {
    let bg = if danger {
        "rgba(239,68,68,.18)".to_string()
    } else if active {
        "rgba(88,101,242,.22)".to_string()
    } else {
        "var(--hover)".to_string()
    };
    let color = if danger { "#EF4444" } else if active { "#A5B4FC" } else { "var(--muted)" };

    rsx! {
        button {
            class: "p-2 rounded-xl transition-all duration-200 hover:opacity-80",
            style: "background: {bg}; color: {color};",
            title: "{tip}", aria_label: "{tip}",
            onclick: move |_| onclick.call(()),
            Icon { name: icon, size: 17 }
        }
    }
}
