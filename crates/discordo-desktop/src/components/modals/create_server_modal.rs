use dioxus::prelude::*;

use crate::components::{Icon, Modal};
use crate::state::app_state::*;
use crate::state::conn;
use crate::state::data;

#[component]
pub fn CreateServerModal() -> Element {
    let mut name = use_signal(String::new);
    let mut busy = use_signal(|| false);

    rsx! {
        Modal { width: "460px".to_string(), onclose: move |_| set_sig(&CREATE_SERVER_OPEN,  false),
            div { class: "p-6 flex flex-col gap-4",
                div { class: "flex items-center justify-between",
                    span { class: "font-semibold text-[17px]", "Buat server" }
                    button { style: "color: var(--muted);", onclick: move |_| set_sig(&CREATE_SERVER_OPEN,  false),
                        Icon { name: "x".to_string(), size: 16 }
                    }
                }

                div { class: "text-[12px]", style: "color: var(--muted);",
                    if conn::MODE() == conn::Mode::Guest {
                        "Guest Demo: server hanya ada di memori sesi ini."
                    } else {
                        "Dibuat di {conn::SERVER_URL()} dan langsung tampil di sidebar."
                    }
                }

                input {
                    class: "w-full px-3 py-2.5 rounded-lg outline-none text-[14px]",
                    style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                    placeholder: "Contoh: Rust Sidoarjo",
                    value: "{name}",
                    oninput: move |e| name.set(e.value()),
                    onkeydown: move |e| {
                        if e.key() == Key::Enter {
                            spawn(async move {
                                let n = name.read().trim().to_string();
                                if n.is_empty() { toast("Nama server kosong"); return; }
                                set_sig(&CREATE_SERVER_OPEN,  false);
                                busy.set(true);
                                match conn::create_server(n.clone()).await {
                                    Ok(()) => toast(format!("Server “{n}” dibuat")),
                                    Err(e) => toast(e),
                                }
                                busy.set(false);
                            });
                        }
                    },
                }
                button {
                    class: "w-full py-2.5 rounded-lg font-medium text-[14px]",
                    style: "background: #5865F2; color: #050507;",
                    disabled: busy(),
                    onclick: move |_| {
                        let n = name.read().trim().to_string();
                        if n.is_empty() {
                            toast("Nama server kosong");
                            return;
                        }
                        set_sig(&CREATE_SERVER_OPEN,  false);
                        busy.set(true);
                        spawn(async move {
                            match conn::create_server(n.clone()).await {
                                Ok(()) => toast(format!("Server “{n}” dibuat")),
                                Err(e) => toast(e),
                            }
                            busy.set(false);
                        });
                    },
                    if busy() { "Membuat…" } else { "Buat server" }
                }
            }
        }
    }
}

#[component]
pub fn CreateChannelModal() -> Element {
    let mut name = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let server_id = data::servers()
        .get(ACTIVE_SERVER())
        .map(|s| s.id.clone())
        .unwrap_or_default();

    rsx! {
        Modal { width: "420px".to_string(), onclose: move |_| set_sig(&CREATE_CHANNEL_OPEN,  false),
            div { class: "p-6 flex flex-col gap-4",
                div { class: "flex items-center justify-between",
                    span { class: "font-semibold text-[17px]", "Buat channel" }
                    button { style: "color: var(--muted);", onclick: move |_| set_sig(&CREATE_CHANNEL_OPEN,  false),
                        Icon { name: "x".to_string(), size: 16 }
                    }
                }
                input {
                    class: "w-full px-3 py-2.5 rounded-lg outline-none text-[14px]",
                    style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                    placeholder: "nama-channel",
                    value: "{name}",
                    oninput: move |e| name.set(e.value()),
                }
                button {
                    class: "w-full py-2.5 rounded-lg font-medium text-[14px]",
                    style: "background: #5865F2; color: #050507;",
                    disabled: busy(),
                    onclick: move |_| {
                        let n = name.read().trim().to_string();
                        let sid = server_id.clone();
                        if n.is_empty() { toast("Nama channel kosong"); return; }
                        if sid.is_empty() { toast("Pilih server dulu"); return; }
                        set_sig(&CREATE_CHANNEL_OPEN,  false);
                        busy.set(true);
                        spawn(async move {
                            match conn::create_channel(sid, n.clone()).await {
                                Ok(()) => toast(format!("Channel #{n} dibuat")),
                                Err(e) => toast(e),
                            }
                            busy.set(false);
                        });
                    },
                    if busy() { "Membuat…" } else { "Buat channel" }
                }
            }
        }
    }
}
