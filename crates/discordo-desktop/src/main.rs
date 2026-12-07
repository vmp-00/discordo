mod components;
mod state;

// Model + service hidup di `discordo-core` (tanpa dioxus/web-sys).
pub use discordo_core::{mock_data, models, services};

use dioxus::prelude::*;

use components::layout::app_shell::AppShell;
use components::modals::auth_modal::AuthModal;
use components::modals::command_palette::CommandPalette;
use components::modals::connection_modal::ConnectionModal;
use components::modals::create_server_modal::{CreateChannelModal, CreateServerModal};
use components::modals::settings_modal::SettingsModal;
use state::app_state::*;

const CSS: &str = include_str!("../assets/styles.css");

fn main() {
    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
        dioxus::LaunchBuilder::desktop()
            .with_cfg(
                Config::new()
                    .with_menu(None)
                    .with_window(
                        WindowBuilder::new()
                            .with_title("Discordo")
                            .with_decorations(false)
                            .with_inner_size(LogicalSize::new(1280.0, 800.0))
                            .with_min_inner_size(LogicalSize::new(900.0, 600.0)),
                    ),
            )
            .launch(App);
    }
    #[cfg(not(feature = "desktop"))]
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_hook(state::bridge::init);
    use_hook(state::conn::restore);
    let theme = THEME();
    let toast = TOAST();

    // Global keyboard shortcuts: Ctrl/Cmd+K (palette), Escape (close everything)
    let onkeydown = move |evt: KeyboardEvent| {
        let mods = evt.modifiers();
        if let Key::Character(c) = evt.key() {
            if (mods.ctrl() || mods.meta()) && c.eq_ignore_ascii_case("k") {
                evt.prevent_default();
                set_sig(&PALETTE_OPEN,  !PALETTE_OPEN());
                return;
            }
        }
        if matches!(evt.key(), Key::Escape) {
            set_sig(&PALETTE_OPEN,  false);
            set_sig(&SETTINGS_OPEN,  false);
            set_sig(&CREATE_SERVER_OPEN,  false);
            set_sig(&CREATE_CHANNEL_OPEN, false);
            set_sig(&AUTH_OPEN,  false);
            set_sig(&state::conn::CONN_OPEN, false);
            set_sig(&DRAWER_LEFT,  false);
            set_sig(&DRAWER_RIGHT,  false);
        }
    };

    rsx! {
        div {
            class: "app-canvas h-screen w-screen overflow-hidden outline-none",
            "data-theme": theme.key(),
            tabindex: "0",
            onkeydown,

            style { dangerous_inner_html: CSS }

            div { class: "flex flex-col h-full w-full",
                components::layout::titlebar::AppTitleBar {}
                div { class: "flex-1 min-h-0",
                    AppShell {}
                }
            }

            if PALETTE_OPEN() { CommandPalette {} }
            if SETTINGS_OPEN() { SettingsModal {} }
            if CREATE_SERVER_OPEN() { CreateServerModal {} }
            if CREATE_CHANNEL_OPEN() { CreateChannelModal {} }
            if AUTH_OPEN() { AuthModal {} }
            if state::conn::CONN_OPEN() { ConnectionModal {} }

            if let Some(msg) = toast {
                div {
                    class: "fixed bottom-6 left-1/2 -translate-x-1/2 z-[60] px-4 py-2 rounded-xl text-sm rise glass",
                    style: "background: var(--panel); border: 1px solid var(--line); box-shadow: 0 18px 40px rgba(0,0,0,.45);",
                    "{msg}"
                }
            }
        }
    }
}
