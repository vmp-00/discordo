//! E2EE untuk DM: X25519 (pertukaran kunci) + HKDF-SHA256 + ChaCha20-Poly1305.
//!
//! Format ciphertext: `base64(nonce[12] || tag+ct)`. Kunci simetris diturunkan
//! dari shared secret DH + info kontekstual, jadi kunci DM tidak pernah dikirim
//! ke Supabase.

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use hkdf::Hkdf;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

use crate::error::{DiscordoError, Result};

const NONCE_LEN: usize = 12;
const INFO: &[u8] = b"discordo/dm/v1";

/// Identitas E2EE milik satu user. Simpan `secret` hanya di perangkat user.
pub struct Identity {
    secret: StaticSecret,
}

impl Identity {
    /// Kunci privat acak baru (dari CSPRNG sistem).
    pub fn generate() -> Result<Self> {
        let mut bytes = [0u8; 32];
        getrandom::getrandom(&mut bytes)
            .map_err(|e| DiscordoError::Crypto(format!("rng gagal: {e}")))?;
        Ok(Self {
            secret: StaticSecret::from(bytes),
        })
    }

    /// Pulihkan dari kunci privat tersimpan.
    pub fn from_secret(secret: [u8; 32]) -> Self {
        Self {
            secret: StaticSecret::from(secret),
        }
    }

    pub fn secret_bytes(&self) -> [u8; 32] {
        self.secret.to_bytes()
    }

    pub fn public_key(&self) -> [u8; 32] {
        PublicKey::from(&self.secret).to_bytes()
    }

    /// Kunci simetris DM dengan peer tertentu.
    fn dm_key(&self, peer_public: &[u8; 32]) -> [u8; 32] {
        let shared = self
            .secret
            .diffie_hellman(&PublicKey::from(*peer_public))
            .to_bytes();
        let mut key = [0u8; 32];
        // `expand` hanya gagal kalau panjang output > 255*hashlen; 32 aman.
        let _ = Hkdf::<Sha256>::new(None, &shared).expand(INFO, &mut key);
        key
    }

    /// AAD simetris: kedua public key diurutkan, jadi pengirim dan penerima
    /// menghitung byte yang sama.
    fn aad(&self, peer_public: &[u8; 32]) -> [u8; 64] {
        let me = self.public_key();
        let mut aad = [0u8; 64];
        let (lo, hi) = if me < *peer_public { (me, *peer_public) } else { (*peer_public, me) };
        aad[..32].copy_from_slice(&lo);
        aad[32..].copy_from_slice(&hi);
        aad
    }

    /// Enkripsi pesan DM untuk `peer_public`.
    pub fn seal(&self, peer_public: &[u8; 32], plaintext: &str) -> Result<String> {
        let key = self.dm_key(peer_public);
        let mut nonce_bytes = [0u8; NONCE_LEN];
        getrandom::getrandom(&mut nonce_bytes)
            .map_err(|e| DiscordoError::Crypto(format!("rng gagal: {e}")))?;
        let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
        let ct = cipher
            .encrypt(
                Nonce::from_slice(&nonce_bytes),
                Payload {
                    msg: plaintext.as_bytes(),
                    aad: &self.aad(peer_public),
                },
            )
            .map_err(|_| DiscordoError::Crypto("enkripsi gagal".into()))?;
        let mut out = Vec::with_capacity(NONCE_LEN + ct.len());
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ct);
        Ok(B64.encode(out))
    }

    /// Dekripsi pesan DM dari `peer_public`.
    pub fn open(&self, peer_public: &[u8; 32], sealed: &str) -> Result<String> {
        let raw = B64
            .decode(sealed)
            .map_err(|e| DiscordoError::Crypto(format!("base64 rusak: {e}")))?;
        if raw.len() <= NONCE_LEN {
            return Err(DiscordoError::Crypto("ciphertext terlalu pendek".into()));
        }
        let (nonce_bytes, ct) = raw.split_at(NONCE_LEN);
        let key = self.dm_key(peer_public);
        let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
        let pt = cipher
            .decrypt(
                Nonce::from_slice(nonce_bytes),
                Payload {
                    msg: ct,
                    aad: &self.aad(peer_public),
                },
            )
            .map_err(|_| DiscordoError::Crypto("dekripsi gagal (kunci salah / data diubah)".into()))?;
        String::from_utf8(pt).map_err(|e| DiscordoError::Crypto(format!("utf8 rusak: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_between_two_identities() {
        let alice = Identity::generate().unwrap();
        let bob = Identity::generate().unwrap();
        let sealed = alice.seal(&bob.public_key(), "rahasia dm").unwrap();
        assert_ne!(sealed, "rahasia dm");
        assert_eq!(bob.open(&alice.public_key(), &sealed).unwrap(), "rahasia dm");
    }

    #[test]
    fn nonce_makes_ciphertext_unique() {
        let a = Identity::generate().unwrap();
        let b = Identity::generate().unwrap();
        let x = a.seal(&b.public_key(), "sama").unwrap();
        let y = a.seal(&b.public_key(), "sama").unwrap();
        assert_ne!(x, y);
    }

    #[test]
    fn wrong_key_is_rejected() {
        let alice = Identity::generate().unwrap();
        let bob = Identity::generate().unwrap();
        let eve = Identity::generate().unwrap();
        let sealed = alice.seal(&bob.public_key(), "jangan dibaca").unwrap();
        assert!(matches!(
            eve.open(&alice.public_key(), &sealed),
            Err(DiscordoError::Crypto(_))
        ));
    }
}
