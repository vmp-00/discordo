use dioxus::prelude::*;

use crate::components::{Icon, Modal};
use crate::services::supabase_client;
use crate::state::app_state::*;

#[component]
pub fn AuthModal() -> Element {
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| Option::<String>::None);
    let backend_ready = supabase_client::configured();

    let mut do_login = move || {
        let e = email.read().trim().to_string();
        let p = password.read().clone();
        if e.is_empty() || p.is_empty() {
            error.set(Some("Email dan password wajib diisi".into()));
            return;
        }
        error.set(None);
        busy.set(true);
        spawn(async move {
            match supabase_client::sign_in(&e, &p).await {
                Ok(session) => {
                    set_sig(&AUTHED,  true);
                    set_sig(&GUEST_MODE,  false);
                    toast(format!("Masuk sebagai {}", session.email));
                    set_sig(&AUTH_OPEN,  false);
                }
                Err(err) => error.set(Some(err.to_string())),
            }
            busy.set(false);
        });
    };

    let btn_opacity = if busy() { 0.6 } else { 1.0 };

    rsx! {
        Modal { width: "440px".to_string(), onclose: move |_| set_sig(&AUTH_OPEN,  false),
            div { class: "p-6 flex flex-col gap-4",
                div { class: "flex items-center justify-between",
                    div { class: "flex items-center gap-2",
                        Icon { name: "sparkles".to_string(), size: 18, color: "#5865F2".to_string() }
                        span { class: "font-semibold text-[17px]", "Masuk ke Discordo" }
                    }
                    button { style: "color: var(--muted);", onclick: move |_| set_sig(&AUTH_OPEN,  false),
                        Icon { name: "x".to_string(), size: 16 }
                    }
                }

                if !backend_ready {
                    div { class: "px-3 py-2 rounded-lg text-[12px] flex items-start gap-2",
                        style: "background: rgba(245,158,11,.12); border: 1px solid rgba(245,158,11,.35); color: #FCD34D;",
                        Icon { name: "zap".to_string(), size: 14, color: "#FCD34D".to_string() }
                        span { "SUPABASE_URL belum diisi, jadi login butuh backend. Pakai Guest Demo untuk mencoba semua fitur." }
                    }
                }

                input {
                    class: "w-full px-3 py-2.5 rounded-lg outline-none text-[14px]",
                    style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                    placeholder: "email@kamu.dev",
                    r#type: "email",
                    value: "{email}",
                    oninput: move |e| email.set(e.value()),
                }
                input {
                    class: "w-full px-3 py-2.5 rounded-lg outline-none text-[14px]",
                    style: "background: var(--hover); border: 1px solid var(--line); color: var(--fg);",
                    placeholder: "Password",
                    r#type: "password",
                    value: "{password}",
                    oninput: move |e| password.set(e.value()),
                }

                if let Some(err) = error() {
                    div { class: "text-[12px]", style: "color: #F87171;", "{err}" }
                }

                button {
                    class: "w-full py-2.5 rounded-lg font-medium text-[14px] transition-all duration-200",
                    style: "background: #5865F2; color: #050507; opacity: {btn_opacity};",
                    disabled: busy(),
                    onclick: move |_| do_login(),
                    if busy() { "Menghubungkan…" } else { "Masuk" }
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
                        set_sig(&GUEST_MODE,  true);
                        set_sig(&AUTHED,  false);
                        set_sig(&AUTH_OPEN,  false);
                        toast("Mode Guest Demo aktif, data di memori");
                    },
                    Icon { name: "zap".to_string(), size: 16, color: "#22C55E".to_string() }
                    "Coba Guest Demo 1-Klik"
                }

                div { class: "text-[11px] text-center", style: "color: var(--muted);",
                    "Guest mode memuat 3 server contoh, thread, reaction, dan bot balas 1,5 detik."
                }
            }
        }
    }
}
