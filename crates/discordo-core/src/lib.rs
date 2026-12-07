//! `discordo-core` — domain + networking for Discordo, 100% Rust.
//!
//! Hard rule: this crate must never depend on `dioxus`, `web-sys`, or any UI
//! crate. UI layers (desktop, android, web) consume it through
//! [`DiscordoClient`] + [`StateObserver`], and later through `discordo-ffi`.
//!
//! Networking is opt-in via features so the core (and its tests) build with
//! zero network dependencies: `native-net` (reqwest + tungstenite) and
//! `web-net` (gloo-net HTTP).

pub mod client;
pub mod crypto;
pub mod error;
pub mod mock_data;
pub mod models;
pub mod services;
pub mod state;
pub mod voice;

#[cfg(feature = "cache")]
pub mod cache;

#[cfg(feature = "cache")]
pub use cache::Cache;
pub use crypto::Identity;

pub use client::{DiscordoClient, Event, StateObserver, SubscriptionId};
pub use error::DiscordoError;
pub use state::{AppState, VoiceState};
pub use voice::{SimulatedTransport, VoiceTransport};
