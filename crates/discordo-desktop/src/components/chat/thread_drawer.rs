use dioxus::prelude::*;

use crate::components::chat::message_item::MessageItem;
use crate::components::Icon;
use crate::models::{Message, MessageStatus};
use crate::state::app_state::*;
use crate::state::mock_data;

#[component]
pub fn ThreadDrawer() -> Element {
    let Some(parent_id) = THREAD_OPEN() else {
        return rsx! {};
    };

    let me = use_signal(mock_data::demo_user);
    let parent = Message {
        id: parent_id.clone(),
        channel_id: ACTIVE_CHANNEL(),
        author_id: "u-1".into(),
        author_name: "Raka".into(),
        author_color: "#F472B6".into(),
        content: "Thread ini terbuka dari pesan yang kamu pilih. Balasan di bawah disimpan di memori.".into(),
        created_at: "20:41".into(),
        edited: false,
        status: MessageStatus::Sent,
        reactions: vec![],
        reply_to: None,
        attachment: None,
    };

    let mut replies = use_signal(|| {
        vec![Message {
            id: "t-1".into(),
            channel_id: ACTIVE_CHANNEL(),
            author_id: "u-2".into(),
            author_name: "Nadia".into(),
            author_color: "#22D3EE".into(),
            content: "Setuju, thread bikin channel utama tetap rapi.".into(),
            created_at: "20:43".into(),
            edited: false,
            status: MessageStatus::Sent,
            reactions: vec![crate::models::Reaction { emoji: "\u{1F44D}".into(), count: 2, me: false }],
            reply_to: None,
            attachment: None,
        }]
    });
    let mut draft = use_signal(String::new);

    let mut send = move || {
        let text = draft.read().trim().to_string();
        if text.is_empty() {
            return;
        }
        let m = me.read();
        let mut list = replies.write();
        let next_id = format!("t-{}", list.len() + 1);
        list.push(Message {
            id: next_id,
            channel_id: ACTIVE_CHANNEL(),
            author_id: m.id.clone(),
            author_name: m.display_name.clone(),
            author_color: m.accent_color.clone(),
            content: text,
            created_at: "baru saja".into(),
            edited: false,
            status: MessageStatus::Sent,
            reactions: vec![],
            reply_to: None,
            attachment: None,
        });
        drop(list);
        draft.set(String::new());
    };

    rsx! {
        div {
            class: "absolute inset-y-0 right-0 w-full sm:w-[380px] z-30 flex flex-col rise",
            style: "background: var(--panel); border-left: 1px solid var(--line); box-shadow: -20px 0 60px rgba(0,0,0,.5);",

            div { class: "h-14 px-4 flex items-center justify-between shrink-0",
                style: "border-bottom: 1px solid var(--line);",
                div { class: "flex items-center gap-2",
                    Icon { name: "message".to_string(), size: 16 }
                    span { class: "font-semibold text-[14px]", "Thread" }
                }
                button {
                    class: "p-1.5 rounded-md",
                    style: "color: var(--muted);",
                    onclick: move |_| set_sig(&THREAD_OPEN, None),
                    Icon { name: "x".to_string(), size: 16 }
                }
            }

            div { class: "flex-1 overflow-y-auto px-2 py-3 flex flex-col gap-1",
                MessageItem { message: parent, onreact: move |_| {} }
                div { class: "px-3 py-1 text-[11px] flex items-center gap-2", style: "color: var(--muted);",
                    div { class: "h-px flex-1", style: "background: var(--line);" }
                    "{replies.read().len()} balasan"
                    div { class: "h-px flex-1", style: "background: var(--line);" }
                }
                for r in replies.read().iter() {
                    MessageItem { key: "{r.id}", message: r.clone(), onreact: move |_| {} }
                }
            }

            div { class: "p-3 shrink-0",
                div { class: "flex items-end gap-1 rounded-xl px-2 py-1",
                    style: "background: var(--hover); border: 1px solid var(--line);",
                    textarea {
                        class: "flex-1 bg-transparent outline-none resize-none py-2 text-[13px]",
                        style: "color: var(--fg);",
                        rows: "1",
                        placeholder: "Balas thread…",
                        value: "{draft}",
                        oninput: move |e| draft.set(e.value()),
                        onkeydown: move |e| {
                            if e.key() == Key::Enter && !e.modifiers().shift() {
                                e.prevent_default();
                                send();
                            }
                        },
                    }
                    button {
                        class: "p-2",
                        style: "color: #5865F2;",
                        onclick: move |_| send(),
                        Icon { name: "send".to_string(), size: 16 }
                    }
                }
            }
        }
    }
}
