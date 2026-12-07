use dioxus::prelude::*;

/// 34px frameless titlebar (desktop only). Drag anywhere on the strip.
#[cfg(feature = "desktop")]
#[component]
pub fn TitleBar() -> Element {
    let win = dioxus::desktop::use_window();
    let drag = win.clone();
    let dbl = win.clone();
    let min = win.clone();
    let max = win.clone();
    let close = win.clone();

    let mode = crate::state::conn::MODE();
    let (badge, fg, bg, br) = match mode {
        crate::state::conn::Mode::Guest => ("Guest Demo", "#fbbf24", "rgba(251,191,36,.14)", "rgba(251,191,36,.32)"),
        crate::state::conn::Mode::Server => ("Self-Hosted", "#4ade80", "rgba(74,222,128,.14)", "rgba(74,222,128,.32)"),
        crate::state::conn::Mode::P2p => ("P2P", "#818cf8", "rgba(129,140,248,.14)", "rgba(129,140,248,.32)"),
    };

    rsx! {
        div {
            class: "titlebar h-[34px] shrink-0 flex items-center justify-between select-none",
            style: "background: var(--rail); border-bottom: 1px solid rgba(255,255,255,.05);",

            // drag strip + brand (only this region drags the window)
            div {
                class: "flex-1 h-full flex items-center gap-2 pl-3",
                style: "cursor: default;",
                onmousedown: move |_| { let _ = drag.drag_window(); },
                ondoubleclick: move |_| dbl.toggle_maximized(),

                svg {
                    width: "17", height: "17", view_box: "0 0 24 24", fill: "none",
                    stroke: "#818cf8", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                    path { d: "M4 15a4 4 0 0 1 4-4h8a4 4 0 0 1 0 8H8a4 4 0 0 1-4-4z" }
                    path { d: "M8 11V7a4 4 0 0 1 8 0v4" }
                }
                span { class: "text-[12px] font-semibold tracking-tight", style: "color: #e8eaf2;", "Discordo" }
                button {
                    class: "text-[10px] px-1.5 py-[1px] rounded-full transition-colors",
                    style: "background: {bg}; color: {fg}; border: 1px solid {br};",
                    title: "Klik untuk ganti mode koneksi",
                    aria_label: "Mode koneksi: {badge}",
                    onmousedown: move |e| e.stop_propagation(),
                    onclick: move |e| {
                        e.stop_propagation();
                        *crate::state::conn::CONN_OPEN.write() = true;
                    },
                    "{badge}"
                }
            }

            // window controls
            div { class: "flex items-center",
                WinBtn { label: "Minimize".to_string(), icon: "M5 12h14".to_string(), onclick: move |_| min.set_minimized(true) }
                WinBtn { label: "Maximize".to_string(), icon: "M5 5h14v14H5z".to_string(), onclick: move |_| max.toggle_maximized() }
                WinBtn {
                    label: "Tutup".to_string(),
                    icon: "M6 6l12 12M18 6L6 18".to_string(),
                    danger: true,
                    // ponytail: single-window app, close() alone leaves the tao loop alive
                    onclick: move |_| {
                        close.close();
                        quit_now();
                    },
                }
            }
        }
    }
}

#[cfg(feature = "desktop")]
#[component]
fn WinBtn(
    label: String,
    icon: String,
    #[props(default = false)] danger: bool,
    onclick: EventHandler<()>,
) -> Element {
    let hover = if danger {
        "hover:bg-rose-500/90 hover:text-white"
    } else {
        "hover:bg-white/[0.08]"
    };
    rsx! {
        button {
            class: "w-11 h-[34px] flex items-center justify-center transition-colors duration-150 {hover}",
            style: "color: #8b90a0;",
            title: "{label}", aria_label: "{label}",
            onmousedown: move |e| e.stop_propagation(),
            onclick: move |_| onclick.call(()),
            svg {
                width: "12", height: "12", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round",
                path { d: "{icon}" }
            }
        }
    }
}

/// Cross-platform entry point: real titlebar on desktop, nothing on web/mobile.
#[component]
pub fn AppTitleBar() -> Element {
    #[cfg(feature = "desktop")]
    {
        rsx! { TitleBar {} }
    }
    #[cfg(not(feature = "desktop"))]
    {
        rsx! {}
    }
}

/// ponytail: closing the only window leaves the tao loop running in Dioxus 0.6,
/// so exit the process explicitly. Drop this if upstream starts exiting on last close.
#[cfg(feature = "desktop")]
fn quit_now() {
    std::process::exit(0);
}
