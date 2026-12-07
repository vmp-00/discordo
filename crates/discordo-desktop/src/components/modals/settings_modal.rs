use dioxus::prelude::*;

use crate::components::{Avatar, Icon, Modal};
use crate::state::app_state::*;
use crate::state::data;
use crate::state::mock_data;

#[component]
pub fn SettingsModal() -> Element {
    let me = data::me();
    let mut display = use_signal(|| me.display_name.clone());
    let mut status = use_signal(|| me.custom_status.clone().unwrap_or_default());
    let current = THEME();

    rsx! {
        Modal { width: "620px".to_string(), onclose: move |_| set_sig(&SETTINGS_OPEN,  false),
            div { class: "flex", style: "min-height: 380px;",

                // nav
                div { class: "w-[168px] p-3 flex flex-col gap-1 shrink-0",
                    style: "background: var(--rail); border-right: 1px solid var(--line);",
                    div { class: "px-2 py-2 text-[11px] uppercase tracking-wide", style: "color: var(--muted);", "Pengaturan" }
                    div { class: "px-2 py-1.5 rounded-md text-[13px]", style: "background: var(--active); color: var(--fg);", "Profil" }
                    div { class: "px-2 py-1.5 rounded-md text-[13px]", style: "color: var(--muted);", "Tampilan" }
                    div { class: "px-2 py-1.5 rounded-md text-[13px]", style: "color: var(--muted);", "Voice & Video" }
                    div { class: "mt-auto px-2 py-1.5 rounded-md text-[12px] flex items-center gap-2", style: "color: #F87171;",
                        Icon { name: "logout".to_string(), size: 14 }
                        "Keluar"
                    }
                }

                // body
                div { class: "flex-1 p-5 flex flex-col gap-4 overflow-y-auto",
                    div { class: "flex items-center justify-between",
                        span { class: "font-semibold text-[16px]", "Profil" }
                        button { style: "color: var(--muted);", onclick: move |_| set_sig(&SETTINGS_OPEN,  false),
                            Icon { name: "x".to_string(), size: 16 }
                        }
                    }

                    div { class: "flex items-center gap-3",
                        Avatar { name: display(), color: me.accent_color.clone(), size: 56, status: Some(me.status) }
                        div { class: "flex flex-col gap-1 flex-1",
                            input {
                                class: "px-3 py-2 rounded-lg outline-none text-[14px]",
                                style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                                value: "{display}",
                                oninput: move |e| display.set(e.value()),
                            }
                            input {
                                class: "px-3 py-2 rounded-lg outline-none text-[12px]",
                                style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                                placeholder: "Custom status",
                                value: "{status}",
                                oninput: move |e| status.set(e.value()),
                            }
                        }
                    }

                    div { class: "h-px", style: "background: var(--line);" }

                    div { class: "flex flex-col gap-2",
                        span { class: "text-[11px] uppercase tracking-wide", style: "color: var(--muted);", "Tema" }
                        div { class: "grid grid-cols-3 gap-2",
                            for t in Theme::ALL {
                                button {
                                    key: "{t.key()}",
                                    class: "p-3 rounded-xl text-left transition-all duration-300",
                                    style: if t == current {
                                        "border: 1px solid #5865F2; background: rgba(88,101,242,.14);"
                                    } else {
                                        "border: 1px solid var(--line); background: var(--hover);"
                                    },
                                    onclick: move |_| {
                                        set_sig(&THEME,  t);
                                        toast(format!("Tema {}", t.label()));
                                    },
                                    div { class: "text-[13px] font-medium", {t.label()} }
                                    div { class: "text-[10px]", style: "color: var(--muted);", {t.key()} }
                                }
                            }
                        }
                    }

                    div { class: "h-px", style: "background: var(--line);" }

                    div { class: "flex items-center justify-between text-[12px]",
                        div { class: "flex flex-col",
                            span { "Guest Demo Mode" }
                            span { style: "color: var(--muted);", "Data disimpan di memori Rust" }
                        }
                        button {
                            class: "px-3 py-1.5 rounded-lg text-[12px]",
                            style: if GUEST_MODE() {
                                "background: rgba(34,197,94,.18); border: 1px solid rgba(34,197,94,.45); color: #4ADE80;"
                            } else {
                                "background: var(--hover); border: 1px solid var(--line); color: var(--muted);"
                            },
                            onclick: move |_| set_sig(&GUEST_MODE,  !GUEST_MODE()),
                            if GUEST_MODE() { "Aktif" } else { "Nonaktif" }
                        }
                    }

                    button {
                        class: "mt-auto py-2.5 rounded-lg font-medium text-[14px]",
                        style: "background: #5865F2; color: #050507;",
                        onclick: move |_| {
                            toast("Profil disimpan (demo)");
                            set_sig(&SETTINGS_OPEN,  false);
                        },
                        "Simpan perubahan"
                    }
                }
            }
        }
    }
}
