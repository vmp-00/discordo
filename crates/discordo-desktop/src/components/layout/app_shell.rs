use dioxus::prelude::*;

use crate::components::chat::chat_area::ChatArea;
use crate::components::layout::channel_sidebar::ChannelSidebar;
use crate::components::layout::member_sidebar::MemberSidebar;
use crate::components::layout::server_sidebar::ServerSidebar;
use crate::components::voice::voice_control_bar::VoiceControlBar;
use crate::components::voice::voice_stage::VoiceStage;
use crate::state::app_state::*;

/// Adaptive shell: 3 kolom di desktop, drawer slide-over di mobile.
#[component]
pub fn AppShell() -> Element {
    rsx! {
        div { class: "flex h-full w-full overflow-hidden",

            // ---- desktop: server rail + channel list ----
            div { class: "hidden md:flex shrink-0",
                ServerSidebar {}
            }
            div { class: "hidden md:flex shrink-0 w-[240px]",
                ChannelSidebar {}
            }

            // ---- main column ----
            div { class: "flex-1 min-w-0 flex flex-col relative", style: "background: var(--bg);",
                // ambient radial glow, tier 2
                div {
                    class: "pointer-events-none absolute inset-x-0 top-0 h-64 blur-3xl",
                    style: "background: radial-gradient(60% 100% at 50% 0%, rgba(99,102,241,.07) 0%, transparent 70%);",
                    aria_hidden: "true",
                }
                ChatArea {}
                if VOICE_JOINED() {
                    VoiceStage {}
                }
                VoiceControlBar {}
            }

            // ---- desktop: member list ----
            if MEMBERS_VISIBLE() {
                div { class: "hidden xl:flex shrink-0 w-[240px]", MemberSidebar {} }
            }

            // ---- mobile: left drawer ----
            if DRAWER_LEFT() {
                div {
                    class: "md:hidden fixed inset-0 z-40",
                    style: "background: rgba(0,0,0,.55);",
                    onclick: move |_| set_sig(&DRAWER_LEFT,  false),
                    div {
                        class: "absolute left-0 top-0 bottom-0 flex rise",
                        style: "box-shadow: 24px 0 60px rgba(0,0,0,.55);",
                        onclick: move |e| e.stop_propagation(),
                        ServerSidebar {}
                        div { class: "w-[240px] flex", ChannelSidebar {} }
                    }
                }
            }

            // ---- mobile: right drawer ----
            if DRAWER_RIGHT() {
                div {
                    class: "xl:hidden fixed inset-0 z-40",
                    style: "background: rgba(0,0,0,.55);",
                    onclick: move |_| set_sig(&DRAWER_RIGHT,  false),
                    div {
                        class: "absolute right-0 top-0 bottom-0 w-[260px] rise",
                        style: "box-shadow: -24px 0 60px rgba(0,0,0,.55);",
                        onclick: move |e| e.stop_propagation(),
                        MemberSidebar {}
                    }
                }
            }
        }
    }
}
