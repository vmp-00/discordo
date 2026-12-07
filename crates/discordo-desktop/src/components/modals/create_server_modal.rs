use dioxus::prelude::*;

use crate::components::{Icon, Modal};
use crate::state::app_state::*;

#[component]
pub fn CreateServerModal() -> Element {
    let mut name = use_signal(String::new);
    let mut invite = use_signal(String::new);

    rsx! {
        Modal { width: "460px".to_string(), onclose: move |_| set_sig(&CREATE_SERVER_OPEN,  false),
            div { class: "p-6 flex flex-col gap-4",
                div { class: "flex items-center justify-between",
                    span { class: "font-semibold text-[17px]", "Buat atau gabung server" }
                    button { style: "color: var(--muted);", onclick: move |_| set_sig(&CREATE_SERVER_OPEN,  false),
                        Icon { name: "x".to_string(), size: 16 }
                    }
                }

                div { class: "flex flex-col gap-2",
                    label { class: "text-[11px] uppercase tracking-wide", style: "color: var(--muted);", "Nama server" }
                    input {
                        class: "w-full px-3 py-2.5 rounded-lg outline-none text-[14px]",
                        style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                        placeholder: "Contoh: Rust Sidoarjo",
                        value: "{name}",
                        oninput: move |e| name.set(e.value()),
                    }
                    button {
                        class: "w-full py-2.5 rounded-lg font-medium text-[14px]",
                        style: "background: #5865F2; color: #050507;",
                        onclick: move |_| {
                            let n = name.read().trim().to_string();
                            if n.is_empty() {
                                toast("Nama server kosong");
                                return;
                            }
                            toast(format!("Server “{n}” dibuat (demo)"));
                            set_sig(&CREATE_SERVER_OPEN,  false);
                        },
                        "Buat server"
                    }
                }

                div { class: "flex items-center gap-2 text-[11px]", style: "color: var(--muted);",
                    div { class: "h-px flex-1", style: "background: var(--line);" } "atau"
                    div { class: "h-px flex-1", style: "background: var(--line);" }
                }

                div { class: "flex flex-col gap-2",
                    label { class: "text-[11px] uppercase tracking-wide", style: "color: var(--muted);", "Invite code" }
                    div { class: "flex gap-2",
                        input {
                            class: "flex-1 px-3 py-2.5 rounded-lg outline-none text-[14px]",
                            style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                            placeholder: "rusthq01",
                            value: "{invite}",
                            oninput: move |e| invite.set(e.value()),
                        }
                        button {
                            class: "px-4 rounded-lg text-[14px] font-medium",
                            style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                            onclick: move |_| {
                                let code = invite.read().trim().to_string();
                                if code.is_empty() { toast("Isi invite code dulu"); return; }
                                toast(format!("Bergabung via {code} (demo)"));
                                set_sig(&CREATE_SERVER_OPEN,  false);
                            },
                            "Gabung"
                        }
                    }
                }
            }
        }
    }
}
