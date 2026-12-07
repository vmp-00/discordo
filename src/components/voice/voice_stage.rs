use dioxus::prelude::*;

use crate::components::{Avatar, Icon};
use crate::state::app_state::*;
use crate::state::mock_data;

/// Stage voice/video: grid peserta + ring hijau saat berbicara.
#[component]
pub fn VoiceStage() -> Element {
    let participants = mock_data::voice_participants();
    let muted = VOICE_MUTED();
    let camera = VOICE_CAMERA();
    let screen = VOICE_SCREEN();

    rsx! {
        div {
            class: "absolute inset-0 z-20 flex flex-col p-4 gap-3 overflow-y-auto",
            style: "background: rgba(5,5,7,.94); backdrop-filter: blur(14px);",

            div { class: "flex items-center justify-between",
                div { class: "flex items-center gap-2",
                    span { class: "w-2 h-2 rounded-full", style: "background: #22C55E;" }
                    span { class: "text-[13px] font-medium", "Terhubung · General Voice" }
                    span { class: "text-[11px]", style: "color: var(--muted);", "· 42 ms · Rust simulated" }
                }
                button {
                    class: "p-1.5 rounded-md",
                    style: "color: var(--muted);",
                    onclick: move |_| set_sig(&VOICE_JOINED,  false),
                    Icon { name: "x".to_string(), size: 16 }
                }
            }

            div { class: "grid gap-3", style: "grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));",
                for p in participants.iter() {
                    {
                        let is_me = p.id == "u-me";
                        let speaking = if is_me { !muted } else { p.speaking };
                        let video = if is_me { camera } else { p.video };
                        let sharing = if is_me { screen } else { p.screen };
                        let ring = if speaking {
                            "0 0 0 3px #22C55E, 0 0 24px rgba(34,197,94,.45)"
                        } else {
                            "0 0 0 1px var(--line)"
                        };
                        rsx! {
                            div {
                                key: "{p.id}",
                                class: "relative rounded-2xl flex flex-col items-center justify-center gap-2 p-4 transition-all duration-300",
                                style: "aspect-ratio: 16/10; background: var(--hover); box-shadow: {ring};",
                                if video || sharing {
                                    div { class: "absolute inset-0 rounded-2xl flex items-center justify-center",
                                        style: "background: linear-gradient(135deg, {p.color}22, transparent);",
                                        Icon { name: if sharing { "monitor".to_string() } else { "video".to_string() }, size: 32, color: p.color.clone() }
                                    }
                                }
                                Avatar { name: p.name.clone(), color: p.color.clone(), size: 52 }
                                div { class: "flex items-center gap-1.5",
                                    span { class: "text-[13px] font-medium", "{p.name}" }
                                    if p.muted || (is_me && muted) {
                                        Icon { name: "mic-off".to_string(), size: 13, color: "#EF4444".to_string() }
                                    }
                                    if p.deafened || (is_me && VOICE_DEAFENED()) {
                                        Icon { name: "headphone-off".to_string(), size: 13, color: "#EF4444".to_string() }
                                    }
                                }
                                if sharing {
                                    span { class: "absolute top-2 left-2 text-[10px] px-1.5 py-0.5 rounded",
                                        style: "background: #22C55E; color: #050507;", "LIVE" }
                                }
                            }
                        }
                    }
                }
            }

            div { class: "mt-auto text-[11px] text-center", style: "color: var(--muted);",
                "LiveKit belum dikonfigurasi, stage ini disimulasikan penuh di Rust."
            }
        }
    }
}
