use dioxus::prelude::*;

use crate::components::{Avatar, Icon};
use crate::models::Message;

/// Render Markdown → HTML di Rust (pulldown-cmark), plus dukungan spoiler `||teks||`.
pub fn render_markdown(src: &str) -> String {
    // Simpan spoiler dengan penanda kontrol supaya tidak di-escape Markdown.
    let mut staged = String::with_capacity(src.len());
    let mut open = false;
    let mut chars = src.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '|' && chars.peek() == Some(&'|') {
            chars.next();
            staged.push(if open { '\u{2}' } else { '\u{1}' });
            open = !open;
        } else {
            staged.push(c);
        }
    }

    let mut options = pulldown_cmark::Options::empty();
    options.insert(pulldown_cmark::Options::ENABLE_STRIKETHROUGH);
    options.insert(pulldown_cmark::Options::ENABLE_TABLES);
    options.insert(pulldown_cmark::Options::ENABLE_TASKLISTS);
    options.insert(pulldown_cmark::Options::ENABLE_SMART_PUNCTUATION);

    let parser = pulldown_cmark::Parser::new_ext(&staged, options);
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, parser);

    html.replace('\u{1}', "<span class=\"spoiler\">")
        .replace('\u{2}', "</span>")
}

#[component]
pub fn MessageItem(message: Message, onreact: EventHandler<(String, String)>) -> Element {
    let mut hover = use_signal(|| false);
    let msg = message.clone();
    let html = use_memo(move || render_markdown(&msg.content))();
    let opacity = if message.pending() { "0.7" } else { "1" };
    let bg = if *hover.read() { "rgba(255,255,255,.025)" } else { "transparent" };

    rsx! {
        div {
            class: "group relative flex gap-3 px-2 py-1.5 rounded-lg transition-colors duration-150",
            style: "background: {bg}; opacity: {opacity};",
            onmouseenter: move |_| hover.set(true),
            onmouseleave: move |_| hover.set(false),

            Avatar {
                name: message.author_name.clone(),
                color: message.author_color.clone(),
                size: 36,
            }

            div { class: "min-w-0 flex-1",
                // reply preview
                if let Some(reply) = message.reply_to.clone() {
                    div { class: "flex items-center gap-1 text-[11px] mb-0.5", style: "color: var(--muted);",
                        Icon { name: "reply".to_string(), size: 11 }
                        span { class: "font-medium", "{reply.author}" }
                        span { class: "truncate", "{reply.content}" }
                    }
                }

                div { class: "flex items-baseline gap-2",
                    span { class: "font-semibold text-[14px]", style: "color: {message.author_color};",
                        "{message.author_name}"
                    }
                    span { class: "text-[10px]", style: "color: var(--muted);", "{message.created_at}" }
                    if message.edited {
                        span { class: "text-[10px]", style: "color: var(--muted);", "(diedit)" }
                    }
                    if message.pending() {
                        Icon { name: "clock".to_string(), size: 11, color: "var(--muted)".to_string() }
                    }
                }

                div {
                    class: "md text-[14px] leading-relaxed break-words",
                    style: "color: var(--fg);",
                    dangerous_inner_html: "{html}"
                }

                if let Some(att) = message.attachment.clone() {
                    {
                        let is_img = ["png", "jpg", "jpeg", "gif", "webp", "svg"]
                            .iter()
                            .any(|e| att.to_lowercase().ends_with(e));
                        rsx! {
                            if is_img {
                                a {
                                    href: "{att}", target: "_blank", rel: "noopener",
                                    img {
                                        class: "mt-2 rounded-xl max-h-64 max-w-[320px] object-cover",
                                        style: "border: 1px solid rgba(255,255,255,.08);",
                                        src: "{att}",
                                        alt: "lampiran",
                                    }
                                }
                            } else {
                                a {
                                    class: "mt-2 px-3 py-2 rounded-lg flex items-center gap-2 text-[12px] max-w-[320px] hover:border-indigo-400/40",
                                    style: "background: var(--card); border: 1px solid rgba(255,255,255,.07); color: var(--fg);",
                                    href: "{att}", target: "_blank", rel: "noopener",
                                    Icon { name: "paperclip".to_string(), size: 14 }
                                    span { class: "truncate", {att.rsplit('/').next().unwrap_or("file").to_string()} }
                                    Icon { name: "download".to_string(), size: 12 }
                                }
                            }
                        }
                    }
                }

                // reaction pills
                if !message.reactions.is_empty() {
                    div { class: "flex flex-wrap gap-1 mt-1.5",
                        for r in message.reactions.iter() {
                            button {
                                key: "{r.emoji}",
                                class: "px-2 py-0.5 rounded-full text-[12px] flex items-center gap-1 transition-all duration-150 hover:border-indigo-500/40 active:scale-95",
                                style: if r.me {
                                    "background: rgba(99,102,241,.15); border: 1px solid rgba(99,102,241,.5); color: #c7d2fe;"
                                } else {
                                    "background: rgba(255,255,255,.04); border: 1px solid rgba(255,255,255,.07); color: var(--text);"
                                },
                                onclick: {
                                    let id = message.id.clone();
                                    let emoji = r.emoji.clone();
                                    move |_| onreact.call((id.clone(), emoji.clone()))
                                },
                                "{r.emoji} {r.count}"
                            }
                        }
                    }
                }
            }

            // floating glass action toolbar
            if *hover.read() {
                div {
                    class: "absolute -top-3 right-4 flex items-center gap-0.5 p-0.5 rounded-lg backdrop-blur-md rise",
                    style: "background: rgba(22,25,34,.95); border: 1px solid rgba(255,255,255,.08); box-shadow: 0 12px 32px -8px rgba(0,0,0,.8), inset 0 1px 0 0 rgba(255,255,255,.06);",
                    for emoji in ["👍", "🔥", "😂", "🦀"] {
                        button {
                            class: "w-7 h-7 rounded-md flex items-center justify-center text-[14px] transition-transform duration-150 hover:scale-110 active:scale-90",
                            onclick: {
                                let id = message.id.clone();
                                move |_| onreact.call((id.clone(), emoji.to_string()))
                            },
                            "{emoji}"
                        }
                    }
                    div { class: "w-px h-4 mx-0.5", style: "background: rgba(255,255,255,.08);" }
                    button {
                        class: "w-7 h-7 rounded-md flex items-center justify-center transition-transform duration-150 hover:scale-110 active:scale-90",
                        style: "color: var(--muted);",
                        title: "Balas", aria_label: "Balas",
                        onclick: move |_| crate::state::app_state::toast("Balas pesan (demo)"),
                        Icon { name: "reply".to_string(), size: 14 }
                    }
                    button {
                        class: "w-7 h-7 rounded-md flex items-center justify-center transition-transform duration-150 hover:scale-110 active:scale-90",
                        style: "color: var(--muted);",
                        title: "Buka thread", aria_label: "Buka thread",
                        onclick: {
                            let id = message.id.clone();
                            move |_| crate::state::app_state::set_sig(&crate::state::app_state::THREAD_OPEN,  Some(id.clone()))
                        },
                        Icon { name: "message".to_string(), size: 14 }
                    }
                    {
                        let pinned = crate::state::conn::PINS().iter().any(|id| id == &message.id);
                        let mine = crate::state::conn::USERNAME().as_deref() == Some(message.author_name.as_str());
                        let (cid, mid) = (message.channel_id.clone(), message.id.clone());
                        rsx! {
                            button {
                                class: "w-7 h-7 rounded-md flex items-center justify-center transition-transform duration-150 hover:scale-110 active:scale-90",
                                style: if pinned { "color: #a5b4fc;" } else { "color: var(--muted);" },
                                title: if pinned { "Lepas pin" } else { "Pin pesan" },
                                aria_label: "Pin pesan",
                                onclick: move |_| {
                                    let (cid, mid) = (cid.clone(), mid.clone());
                                    spawn(async move { crate::state::conn::toggle_pin(&cid, &mid).await });
                                },
                                Icon { name: "pin".to_string(), size: 14 }
                            }
                            if mine {
                                button {
                                    class: "w-7 h-7 rounded-md flex items-center justify-center transition-transform duration-150 hover:scale-110 active:scale-90",
                                    style: "color: #fca5a5;",
                                    title: "Hapus pesan", aria_label: "Hapus pesan",
                                    onclick: {
                                        let (cid, mid) = (message.channel_id.clone(), message.id.clone());
                                        move |_| {
                                            let (cid, mid) = (cid.clone(), mid.clone());
                                            spawn(async move { crate::state::conn::delete_message(&cid, &mid).await });
                                        }
                                    },
                                    Icon { name: "trash".to_string(), size: 14 }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
