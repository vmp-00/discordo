//! Jembatan `discordo-core` -> GlobalSignal UI.
//!
//! Satu `DiscordoClient` (Guest Demo Mode) hidup sepanjang aplikasi. Observer
//! core mendorong event ke sinyal Dioxus; komponen cukup membaca sinyal.

use std::sync::{Arc, OnceLock};

use dioxus::prelude::*;
use discordo_core::client::Event;
use discordo_core::{DiscordoClient, StateObserver};

use crate::state::app_state::{set_sig, TYPING};

/// Naik setiap ada event core -> memicu re-render pembaca snapshot.
pub static REV: GlobalSignal<u64> = Signal::global(|| 0);

static CLIENT: OnceLock<DiscordoClient> = OnceLock::new();

pub fn client() -> &'static DiscordoClient {
    CLIENT.get_or_init(DiscordoClient::new_guest)
}

/// Panggil sekali di `App` sebelum UI dirender.
pub fn init() {
    static ONCE: OnceLock<()> = OnceLock::new();
    if ONCE.set(()).is_err() {
        return;
    }
    client().subscribe(Arc::new(UiObserver));
}

struct UiObserver;

impl StateObserver for UiObserver {
    fn on_event(&self, event: &Event) {
        match event {
            Event::OnTyping(typing) => set_sig(&TYPING, *typing),
            Event::OnPresenceUpdate { .. } => {}
            _ => {}
        }
        let mut rev = REV.write();
        *rev = rev.wrapping_add(1);
    }
}

/// Snapshot state core (clone) untuk komponen yang butuh daftar server/channel/pesan.
pub fn snapshot() -> discordo_core::state::AppState {
    let _ = REV();
    client().snapshot()
}

/// Jam milidetik untuk `DiscordoClient::tick`.
#[cfg(any(feature = "desktop", feature = "mobile"))]
pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(not(any(feature = "desktop", feature = "mobile")))]
pub fn now_ms() -> u64 {
    js_sys::Date::now() as u64
}
