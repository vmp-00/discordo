use dioxus::prelude::*;

use crate::components::Icon;

#[component]
pub fn MessageInput(channel_name: String, onsend: EventHandler<String>) -> Element {
    let mut draft = use_signal(String::new);
    let mut emoji_open = use_signal(|| false);
    let mut reply = use_signal(|| Option::<String>::None);

    let mut submit = move || {
        let text = draft.read().trim().to_string();
        if text.is_empty() {
            return;
        }
        onsend.call(text);
        draft.set(String::new());
        reply.set(None);
        emoji_open.set(false);
    };

    let empty = draft.read().trim().is_empty();
    let send_cls = if empty {
        "composer-send is-idle w-9 h-9 shrink-0 mb-0.5 rounded-xl flex items-center justify-center transition-all duration-200 active:scale-90"
    } else {
        "composer-send w-9 h-9 shrink-0 mb-0.5 rounded-xl flex items-center justify-center transition-all duration-200 active:scale-90"
    };

    rsx! {
        div { class: "px-3 md:px-5 pb-3 md:pb-4 pt-1 shrink-0",
            div { class: "composer rounded-2xl overflow-visible",

                // reply banner
                if let Some(text) = reply() {
                    div {
                        class: "flex items-center gap-2 px-3 py-1.5 text-[11px] rounded-t-2xl",
                        style: "background: rgba(99,102,241,.08); color: #a5b4fc; border-bottom: 1px solid rgba(99,102,241,.15);",
                        Icon { name: "reply".to_string(), size: 12 }
                        span { class: "truncate flex-1", "Membalas: {text}" }
                        button { onclick: move |_| reply.set(None), Icon { name: "x".to_string(), size: 12 } }
                    }
                }

                div { class: "flex items-end gap-1.5 px-2 py-1.5",
                    // circular attachment
                    button {
                        class: "w-8 h-8 shrink-0 mb-0.5 rounded-full flex items-center justify-center transition-all duration-300 hover:rotate-90 active:scale-90",
                        style: "background: rgba(255,255,255,.06); color: var(--text);",
                        title: "Lampirkan file", aria_label: "Lampirkan file",
                        onclick: move |_| crate::state::app_state::toast("Pemilih file dibuka (demo)"),
                        Icon { name: "plus".to_string(), size: 16 }
                    }

                    textarea {
                        class: "flex-1 bg-transparent outline-none resize-none py-2 px-1 text-[14px]",
                        style: "color: var(--fg); max-height: 180px; min-height: 38px;",
                        rows: "1",
                        placeholder: "Kirim pesan ke #{channel_name}",
                        value: "{draft}",
                        oninput: move |e| draft.set(e.value()),
                        onkeydown: move |e| {
                            if e.key() == Key::Enter && !e.modifiers().shift() {
                                e.prevent_default();
                                submit();
                            }
                        },
                    }

                    button {
                        class: "w-8 h-8 shrink-0 mb-0.5 rounded-lg flex items-center justify-center text-[10px] font-bold tracking-wide transition-all duration-200 hover:bg-white/[0.12] active:scale-90",
                        style: "background: rgba(255,255,255,.06); color: var(--text);",
                        title: "GIF", aria_label: "GIF",
                        onclick: move |_| crate::state::app_state::toast("Pencarian GIF (demo)"),
                        "GIF"
                    }

                    div { class: "relative",
                        button {
                            class: "w-8 h-8 mb-0.5 rounded-lg flex items-center justify-center transition-all duration-200 hover:bg-white/[0.12] active:scale-90",
                            style: "color: var(--muted);",
                            title: "Emoji", aria_label: "Emoji",
                            onclick: move |_| emoji_open.set(!emoji_open()),
                            Icon { name: "smile".to_string(), size: 17 }
                        }
                        if emoji_open() {
                            div {
                                class: "absolute bottom-11 right-0 p-2 rounded-xl grid grid-cols-6 gap-1 rise z-30",
                                style: "background: var(--card); border: 1px solid rgba(255,255,255,.08); box-shadow: 0 16px 40px rgba(0,0,0,.6); width: 224px;",
                                for e in ["😀", "😂", "🥲", "🔥", "🦀", "👍", "👀", "🎉", "💜", "😎", "🤝", "🚀"] {
                                    button {
                                        class: "text-[18px] p-1 rounded hover:opacity-70",
                                        onclick: {
                                            let ch = e;
                                            move |_| {
                                                let mut d = draft.read().clone();
                                                d.push_str(ch);
                                                draft.set(d);
                                            }
                                        },
                                        "{e}"
                                    }
                                }
                            }
                        }
                    }

                    button {
                        class: "{send_cls}",
                        title: "Kirim", aria_label: "Kirim",
                        onclick: move |_| submit(),
                        Icon { name: "send".to_string(), size: 16, color: "#fff".to_string() }
                    }
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-x-3 gap-y-0.5 px-2 pt-1 text-[10px] leading-tight", style: "color: var(--muted);",
                span { "Enter kirim · Shift+Enter baris baru" }
                span { "Markdown + ||spoiler||" }
            }
        }
    }
}
