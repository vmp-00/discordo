//! Voice engine: state machine di core, transport bisa ditukar.
//!
//! Default = [`SimulatedTransport`] (Guest Demo Mode, tanpa jaringan).
//! Native LiveKit dipasang lewat feature `voice-livekit` (lihat
//! `voice_livekit.rs`), jadi core tetap bebas dependensi UI.

use std::sync::Mutex;

use crate::error::Result;

/// Kontrak minimal yang harus dipenuhi backend voice apa pun.
pub trait VoiceTransport: Send + Sync {
    fn join(&self, url: &str, token: &str) -> Result<()>;
    fn leave(&self) -> Result<()>;
    fn set_muted(&self, muted: bool) -> Result<()>;
    fn set_deafened(&self, deafened: bool) -> Result<()>;
}

/// Guest Demo Mode: tidak menyentuh jaringan, hanya mencatat state.
#[derive(Default)]
pub struct SimulatedTransport {
    joined: Mutex<Option<String>>,
}

impl VoiceTransport for SimulatedTransport {
    fn join(&self, url: &str, token: &str) -> Result<()> {
        if url.trim().is_empty() || token.trim().is_empty() {
            return Err(crate::error::DiscordoError::InvalidInput(
                "url/token voice kosong".into(),
            ));
        }
        if let Ok(mut slot) = self.joined.lock() {
            *slot = Some(url.to_string());
        }
        Ok(())
    }

    fn leave(&self) -> Result<()> {
        if let Ok(mut slot) = self.joined.lock() {
            *slot = None;
        }
        Ok(())
    }

    fn set_muted(&self, _muted: bool) -> Result<()> {
        Ok(())
    }

    fn set_deafened(&self, _deafened: bool) -> Result<()> {
        Ok(())
    }
}

impl SimulatedTransport {
    pub fn is_connected(&self) -> bool {
        self.joined.lock().map(|s| s.is_some()).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulated_transport_requires_url_and_token() {
        let t = SimulatedTransport::default();
        assert!(t.join("", "tok").is_err());
        assert!(t.join("wss://x", "  ").is_err());
        assert!(t.join("wss://x", "tok").is_ok());
        assert!(t.is_connected());
        t.leave().unwrap();
        assert!(!t.is_connected());
    }
}
