use dioxus::prelude::*;

use crate::components::{Icon, Modal};
use crate::state::app_state::*;
use crate::state::conn;

#[component]
pub fn AuthModal() -> Element {
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut register = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| Option::<String>::None);

    let mut submit = move || {
        let u = username.read().trim().to_string();
        let p = password.read().clone();
        if u.is_empty() || p.is_empty() {
            error.set(Some("Username dan password wajib diisi".into()));
            return;
        }
        let is_register = register();
        error.set(None);
        busy.set(true);
        spawn(async move {
            let result = if is_register {
                conn::register(u, p).await
            } else {
                conn::login(u, p).await
            };
            match result {
                Ok(()) => {
                    toast(format!(
                        "Masuk sebagai {}",
                        conn::USERNAME().unwrap_or_default()
                    ));
                    set_sig(&AUTH_OPEN, false);
                }
                Err(err) => error.set(Some(err)),
            }
            busy.set(false);
        });
    };

    let btn_opacity = if busy() { 0.6 } else { 1.0 };
    let title = if register() { "Buat akun Discordo" } else { "Masuk ke Discordo" };

    rsx! {
        Modal { width: "440px".to_string(), onclose: move |_| set_sig(&AUTH_OPEN,  false),
            div { class: "p-6 flex flex-col gap-4",
                div { class: "flex items-center justify-between",
                    div { class: "flex items-center gap-2",
                        Icon { name: "sparkles".to_string(), size: 18, color: "#5865F2".to_string() }
                        span { class: "font-semibold text-[17px]", "{title}" }
                    }
                    button { style: "color: var(--muted);", onclick: move |_| set_sig(&AUTH_OPEN,  false),
                        Icon { name: "x".to_string(), size: 16 }
                    }
                }

                div { class: "px-3 py-2 rounded-lg text-[12px] flex items-start gap-2",
                    style: "background: rgba(88,101,242,.10); border: 1px solid rgba(88,101,242,.30); color: #c7d2fe;",
                    Icon { name: "zap".to_string(), size: 14, color: "#a5b4fc".to_string() }
                    span { "Server tujuan: {conn::SERVER_URL()} — ubah di menu Koneksi bila perlu." }
                }

                input {
                    class: "w-full px-3 py-2.5 rounded-lg outline-none text-[14px]",
                    style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                    placeholder: "username (3-32: huruf, angka, _ -)",
                    value: "{username}",
                    oninput: move |e| username.set(e.value()),
                }
                input {
                    class: "w-full px-3 py-2.5 rounded-lg outline-none text-[14px]",
                    style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                    placeholder: "Password (min 8 karakter)",
                    r#type: "password",
                    value: "{password}",
                    oninput: move |e| password.set(e.value()),
                    onkeydown: move |e| {
                        if e.key() == Key::Enter {
                            submit();
                        }
                    },
                }

                if let Some(err) = error() {
                    div { class: "text-[12px]", style: "color: #F87171;", "{err}" }
                }

                button {
                    class: "w-full py-2.5 rounded-lg font-medium text-[14px] transition-all duration-200",
                    style: "background: #5865F2; color: #050507; opacity: {btn_opacity};",
                    disabled: busy(),
                    onclick: move |_| submit(),
                    if busy() {
                        "Menghubungkan…"
                    } else if register() {
                        "Daftar"
                    } else {
                        "Masuk"
                    }
                }

                button {
                    class: "text-[12px] text-center transition-colors",
                    style: "color: var(--muted);",
                    onclick: move |_| {
                        error.set(None);
                        register.set(!register());
                    },
                    if register() { "Sudah punya akun? Masuk" } else { "Belum punya akun? Daftar" }
                }

                div { class: "flex items-center gap-2 text-[11px]", style: "color: var(--muted);",
                    div { class: "h-px flex-1", style: "background: var(--line);" }
                    "atau"
                    div { class: "h-px flex-1", style: "background: var(--line);" }
                }

                button {
                    class: "w-full py-2.5 rounded-lg font-medium text-[14px] flex items-center justify-center gap-2 transition-all duration-200",
                    style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                    onclick: move |_| {
                        conn::apply(conn::Mode::Guest);
                        set_sig(&AUTH_OPEN,  false);
                        toast("Mode Guest Demo aktif, data di memori");
                    },
                    Icon { name: "zap".to_string(), size: 16, color: "#22C55E".to_string() }
                    "Coba Guest Demo 1-Klik"
                }
            }
        }
    }
}
