use dioxus::prelude::*;

use crate::components::{Icon, Modal};
use crate::state::app_state::*;
use crate::state::conn::{self, Mode};

#[component]
pub fn ConnectionModal() -> Element {
    let mut url = use_signal(|| conn::SERVER_URL());
    let mut token = use_signal(|| conn::TOKEN().unwrap_or_default());
    let mut peer = use_signal(|| conn::PEER().unwrap_or_default());
    let mode = conn::MODE();
    let online = conn::ONLINE();
    let busy = conn::BUSY();

    let dot = match online {
        Some(true) => ("#22C55E", "Terhubung"),
        Some(false) => ("#EF4444", "Terputus"),
        None => ("#71717A", "Belum dicek"),
    };

    let mut test = move || {
        let u = url.read().trim().to_string();
        let t = token.read().trim().to_string();
        spawn(async move {
            set_sig(&conn::BUSY, true);
            let api = match discordo_core::services::ServerApi::new(
                &u,
                if t.is_empty() { None } else { Some(t.clone()) },
            ) {
                Ok(api) => api,
                Err(e) => {
                    set_sig(&conn::ONLINE, Some(false));
                    toast(e.to_string());
                    set_sig(&conn::BUSY, false);
                    return;
                }
            };
            match api.health().await {
                Ok(_) => {
                    set_sig(&conn::ONLINE, Some(true));
                    toast("Server menjawab /health");
                }
                Err(e) => {
                    set_sig(&conn::ONLINE, Some(false));
                    toast(e.to_string());
                }
            }
            set_sig(&conn::BUSY, false);
        });
    };

    let mut use_server = move || {
        set_sig(&conn::SERVER_URL, url.read().trim().to_string());
        let t = token.read().trim().to_string();
        set_sig(&conn::TOKEN, if t.is_empty() { None } else { Some(t) });
        conn::apply(Mode::Server);
        toast("Mode server aktif");
        set_sig(&conn::CONN_OPEN, false);
    };

    rsx! {
        Modal { width: "560px".to_string(), onclose: move |_| set_sig(&conn::CONN_OPEN, false),
            div { class: "p-6 flex flex-col gap-4",
                div { class: "flex items-center justify-between",
                    div { class: "flex items-center gap-2",
                        Icon { name: "zap".to_string(), size: 18, color: "#5865F2".to_string() }
                        span { class: "font-semibold text-[17px]", "Koneksi & Mode" }
                    }
                    div { class: "flex items-center gap-2",
                        span { class: "w-2 h-2 rounded-full", style: "background: {dot.0};" }
                        span { class: "text-[11px]", style: "color: var(--muted);", "{dot.1}" }
                        button { style: "color: var(--muted);", onclick: move |_| set_sig(&conn::CONN_OPEN, false),
                            Icon { name: "x".to_string(), size: 16 }
                        }
                    }
                }

                // mode switcher
                div { class: "grid grid-cols-3 gap-2",
                    for m in [Mode::Guest, Mode::Server, Mode::P2p] {
                        button {
                            key: "{m.key()}",
                            class: "p-3 rounded-xl text-left transition-all duration-200",
                            style: if m == mode {
                                "border: 1px solid #5865F2; background: rgba(88,101,242,.14);"
                            } else {
                                "border: 1px solid var(--line); background: var(--hover);"
                            },
                            onclick: move |_| {
                                match m {
                                    Mode::Guest => {
                                        conn::apply(Mode::Guest);
                                        toast("Guest Demo aktif");
                                    }
                                    Mode::Server => use_server(),
                                    Mode::P2p => {
                                        set_sig(&conn::SERVER_URL, url.read().trim().to_string());
                                        conn::apply(Mode::P2p);
                                        spawn(async move {
                                            if let Err(e) = conn::load_ticket().await {
                                                toast(format!("Ticket gagal: {e}"));
                                            }
                                        });
                                    }
                                }
                            },
                            div { class: "text-[13px] font-medium", "{m.label()}" }
                            div { class: "text-[10px]", style: "color: var(--muted);",
                                if m == mode { "Aktif" } else { "Klik untuk pakai" }
                            }
                        }
                    }
                }

                // server fields
                div { class: "flex flex-col gap-2",
                    label { class: "text-[11px] uppercase tracking-wide", style: "color: var(--muted);", "URL server" }
                    input {
                        class: "w-full px-3 py-2.5 rounded-lg outline-none text-[14px]",
                        style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                        placeholder: "http://127.0.0.1:8080",
                        value: "{url}",
                        oninput: move |e| url.set(e.value()),
                    }
                    input {
                        class: "w-full px-3 py-2.5 rounded-lg outline-none text-[14px]",
                        style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                        placeholder: "DISCORDO_TOKEN (opsional)",
                        value: "{token}",
                        oninput: move |e| token.set(e.value()),
                    }
                    div { class: "flex gap-2",
                        button {
                            class: "flex-1 py-2 rounded-lg text-[13px] font-medium",
                            style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                            disabled: busy,
                            onclick: move |_| test(),
                            if busy { "Menguji…" } else { "Test Connection" }
                        }
                        button {
                            class: "flex-1 py-2 rounded-lg text-[13px] font-medium",
                            style: "background: #5865F2; color: #050507;",
                            onclick: move |_| use_server(),
                            "Pakai server ini"
                        }
                    }
                }

                // p2p ticket
                div { class: "flex flex-col gap-2",
                    label { class: "text-[11px] uppercase tracking-wide", style: "color: var(--muted);", "My P2P Ticket" }
                    div { class: "flex gap-2",
                        input {
                            class: "flex-1 px-3 py-2 rounded-lg outline-none text-[12px] font-mono",
                            style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                            readonly: true,
                            value: "{conn::TICKET().unwrap_or_else(|| \"(jalankan server dengan DISCORDO_P2P=1)\".to_string())}",
                        }
                        button {
                            class: "px-3 rounded-lg text-[12px]",
                            style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                            onclick: move |_| {
                                let Some(t) = conn::TICKET() else { toast("Ticket belum ada"); return; };
                                spawn(async move {
                                    let js = format!("navigator.clipboard.writeText({})", serde_json::to_string(&t).unwrap_or_default());
                                    let _ = document::eval(&js).await;
                                    toast("Ticket disalin");
                                });
                            },
                            "Copy"
                        }
                        button {
                            class: "px-3 rounded-lg text-[12px]",
                            style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                            onclick: move |_| {
                                spawn(async move {
                                    if let Err(e) = conn::load_ticket().await {
                                        toast(e);
                                    } else {
                                        toast("Ticket dimuat");
                                    }
                                });
                            },
                            "Muat"
                        }
                    }
                    label { class: "text-[11px] uppercase tracking-wide", style: "color: var(--muted);", "Join Peer Ticket" }
                    div { class: "flex gap-2",
                        input {
                            class: "flex-1 px-3 py-2 rounded-lg outline-none text-[12px] font-mono",
                            style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                            placeholder: "id@ip:port",
                            value: "{peer}",
                            oninput: move |e| peer.set(e.value()),
                        }
                        button {
                            class: "px-3 rounded-lg text-[12px] font-medium",
                            style: "background: rgba(34,197,94,.14); border: 1px solid rgba(34,197,94,.35); color: #4ADE80;",
                            onclick: move |_| {
                                let t = peer.read().trim().to_string();
                                let ch = ACTIVE_CHANNEL();
                                if t.is_empty() { toast("Isi ticket peer dulu"); return; }
                                spawn(async move {
                                    match conn::join_ticket(t, ch).await {
                                        Ok(n) => toast(format!("{n} pesan dari peer digabung")),
                                        Err(e) => toast(e),
                                    }
                                });
                            },
                            "Gabung"
                        }
                    }
                }

                div { class: "text-[11px]", style: "color: var(--muted);",
                    "Guest = bot lokal tanpa jaringan · Server = REST + WebSocket · P2P = iroh lewat node server (tanpa relay)."
                }
            }
        }
    }
}
