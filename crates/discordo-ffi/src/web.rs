//! Web binding: `wasm-bindgen` di atas `discordo-core` (target wasm32).
//!
//! Build: `wasm-pack build crates/discordo-ffi --features web --target web`
//! atau `dx build --platform web` bila dipakai lewat desktop/web crate.

use std::sync::Arc;

use wasm_bindgen::prelude::*;

use discordo_core::models::Presence;
use discordo_core::{DiscordoClient, StateObserver};

use crate::event_json;

#[wasm_bindgen]
pub struct WebClient {
    inner: DiscordoClient,
}

#[wasm_bindgen]
impl WebClient {
    #[wasm_bindgen(constructor)]
    pub fn new() -> WebClient {
        WebClient {
            inner: DiscordoClient::new_guest(),
        }
    }

    /// Daftarkan callback JS: `client.subscribe((eventJson) => ...)`.
    pub fn subscribe(&self, callback: js_sys::Function) -> u32 {
        let observer = JsObserver { callback };
        self.inner.subscribe(Arc::new(observer)) as u32
    }

    pub fn unsubscribe(&self, id: u32) {
        self.inner.unsubscribe(id as u64);
    }

    pub fn snapshot_json(&self) -> String {
        serde_json::to_string(&self.inner.snapshot()).unwrap_or_else(|_| "{}".into())
    }

    pub fn send_message(&self, channel_id: &str, content: &str) -> Result<String, JsValue> {
        self.inner
            .send_message(channel_id, content)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    pub fn switch_channel(&self, channel_id: &str) -> Result<(), JsValue> {
        self.inner
            .switch_channel(channel_id)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    pub fn set_presence(&self, user_id: &str, presence: &str) {
        let parsed = match presence {
            "Idle" | "idle" => Presence::Idle,
            "Dnd" | "dnd" => Presence::Dnd,
            "Offline" | "offline" => Presence::Offline,
            _ => Presence::Online,
        };
        self.inner.set_presence(user_id, parsed);
    }

    pub fn tick(&self, now_ms: f64) -> Vec<JsValue> {
        self.inner
            .tick(now_ms.max(0.0) as u64)
            .iter()
            .map(|e| JsValue::from_str(&event_json(e)))
            .collect()
    }
}

impl Default for WebClient {
    fn default() -> Self {
        Self::new()
    }
}

struct JsObserver {
    callback: js_sys::Function,
}

impl StateObserver for JsObserver {
    fn on_event(&self, event: &discordo_core::client::Event) {
        let payload = JsValue::from_str(&event_json(event));
        let _ = self.callback.call1(&JsValue::NULL, &payload);
    }
}
