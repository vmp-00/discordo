use dioxus::prelude::*;

use crate::components::Icon;
use crate::toast;
use crate::state::app_state::ACTIVE_CHANNEL;
use crate::state::conn;

/// `onsend` membawa (teks, url lampiran opsional).
#[component]
pub fn MessageInput(channel_name: String, onsend: EventHandler<(String, Option<String>)>) -> Element {
    let mut draft = use_signal(String::new);
    let mut emoji_open = use_signal(|| false);
    let mut reply = use_signal(|| Option::<String>::None);
    let mut att = use_signal(|| Option::<(String, String)>::None);
    let mut uploading = use_signal(|| false);

    let mut submit = move || {
        let text = draft.read().trim().to_string();
        let attachment = att.read().as_ref().map(|(_, url)| url.clone());
        if text.is_empty() && attachment.is_none() {
            return;
        }
        onsend.call((text, attachment));
        draft.set(String::new());
        att.set(None);
        reply.set(None);
        emoji_open.set(false);
    };

    let empty = draft.read().trim().is_empty() && att.read().is_none();
    let send_cls = if empty {
        "composer-send is-idle w-9 h-9 shrink-0 mb-0.5 rounded-xl flex items-center justify-center transition-all duration-200 active:scale-90"
    } else {
        "composer-send w-9 h-9 shrink-0 mb-0.5 rounded-xl flex items-center justify-center transition-all duration-200 active:scale-90"
    };
    let att_label = att.read().as_ref().map(|(name, _)| name.clone());

    rsx! {
        div { class: "px-3 md:px-5 pb-3 md:pb-4 pt-1 shrink-0",
            div { class: "composer rounded-2xl overflow-visible",

                // input file tersembunyi: dipicu tombol +
                input {
                    r#type: "file",
                    id: "discordo-file",
                    style: "display: none;",
                    onchange: move |evt: FormEvent| {
                        let Some(engine) = evt.files() else { return };
                        let names = engine.files();
                        let Some(name) = names.first().cloned() else { return };
                        uploading.set(true);
                        spawn(async move {
                            let bytes = engine.read_file(&name).await.unwrap_or_default();
                            if bytes.is_empty() {
                                toast("File kosong atau tidak terbaca");
                                uploading.set(false);
                                return;
                            }
                            let mime = guess_mime(&name);
                            match conn::upload(name.clone(), mime, bytes).await {
                                Ok(url) => {
                                    att.set(Some((name, url)));
                                    toast("Lampiran siap dikirim");
                                }
                                Err(e) => toast(e),
                            }
                            uploading.set(false);
                        });
                    },
                }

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

                // chip lampiran
                if let Some(label) = att_label {
                    div {
                        class: "flex items-center gap-2 px-3 py-1.5 text-[11px]",
                        style: "background: rgba(34,197,94,.08); color: #86efac; border-bottom: 1px solid rgba(34,197,94,.18);",
                        Icon { name: "paperclip".to_string(), size: 12 }
                        span { class: "truncate flex-1", "{label}" }
                        button { onclick: move |_| att.set(None), Icon { name: "x".to_string(), size: 12 } }
                    }
                }

                div { class: "flex items-end gap-1.5 px-2 py-1.5",
                    // circular attachment
                    button {
                        class: "w-8 h-8 shrink-0 mb-0.5 rounded-full flex items-center justify-center transition-all duration-300 hover:rotate-90 active:scale-90",
                        style: "background: rgba(255,255,255,.06); color: var(--text);",
                        title: "Lampirkan file", aria_label: "Lampirkan file",
                        disabled: uploading(),
                        onclick: move |_| {
                            if conn::MODE() == conn::Mode::Guest {
                                toast("Upload butuh mode server · aktifkan di menu Koneksi");
                                return;
                            }
                            spawn(async move {
                                let _ = document::eval(
                                    "document.getElementById('discordo-file')?.click()",
                                )
                                .await;
                            });
                        },
                        Icon { name: "plus".to_string(), size: 16 }
                    }

                    textarea {
                        class: "flex-1 bg-transparent outline-none resize-none py-2 px-1 text-[14px]",
                        style: "color: var(--fg); max-height: 180px; min-height: 38px;",
                        rows: "1",
                        placeholder: if uploading() { "Mengunggah…".to_string() } else { format!("Kirim pesan ke #{channel_name}") },
                        value: "{draft}",
                        oninput: move |e| {
                            draft.set(e.value());
                            if !e.value().trim().is_empty() {
                                let ch = ACTIVE_CHANNEL();
                                spawn(async move { conn::notify_typing(&ch).await });
                            }
                        },
                        onkeydown: move |e| {
                            if e.key() == Key::Enter && !e.modifiers().shift() {
                                e.prevent_default();
                                submit();
                            }
                        },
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
                span { "Enter kirim · Shift+Enter baris baru · + lampirkan file" }
                span { "Markdown + ||spoiler||" }
            }
        }
    }
}

fn guess_mime(name: &str) -> String {
    let lower = name.to_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    match ext {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" | "md" => "text/plain",
        "json" => "application/json",
        _ => "application/octet-stream",
    }
    .to_string()
}
