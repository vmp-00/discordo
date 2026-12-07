//! Token akses LiveKit (JWT HS256) dari kredensial di environment server.
//!
//! Kredensial: `DISCORDO_LIVEKIT_URL`, `DISCORDO_LIVEKIT_KEY`,
//! `DISCORDO_LIVEKIT_SECRET`. Tanpa ketiganya endpoint voice menjawab 503,
//! jadi klien tidak pernah memakai URL palsu.

use base64::Engine;
use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::ServerError;

type HmacSha256 = Hmac<Sha256>;

/// Kredensial LiveKit yang terbaca dari environment.
pub struct LiveKit {
    pub url: String,
    pub key: String,
    pub secret: String,
}

impl LiveKit {
    /// `None` kalau ada variabel yang kosong/hilang.
    pub fn from_env() -> Option<Self> {
        let get = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
        Some(Self {
            url: get("DISCORDO_LIVEKIT_URL")?,
            key: get("DISCORDO_LIVEKIT_KEY")?,
            secret: get("DISCORDO_LIVEKIT_SECRET")?,
        })
    }

    /// JWT untuk masuk room `room` sebagai `identity`.
    pub fn token(&self, room: &str, identity: &str, ttl_secs: u64) -> Result<String, ServerError> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let header = serde_json::json!({ "alg": "HS256", "typ": "JWT" });
        let claims = serde_json::json!({
            "iss": self.key,
            "sub": identity,
            "exp": now + ttl_secs,
            "nbf": now,
            "video": { "room": room, "roomJoin": true, "canPublish": true, "canSubscribe": true },
        });
        sign_hs256(&self.secret, &header.to_string(), &claims.to_string())
    }
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// JWT HS256: `base64url(header).base64url(claims).base64url(hmac)`.
pub fn sign_hs256(secret: &str, header: &str, claims: &str) -> Result<String, ServerError> {
    let body = format!("{}.{}", b64(header.as_bytes()), b64(claims.as_bytes()));
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_| ServerError::BadRequest("secret LiveKit tidak valid"))?;
    mac.update(body.as_bytes());
    Ok(format!("{body}.{}", b64(&mac.finalize().into_bytes())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hs256_matches_rfc4231_case2() {
        // RFC 4231 test case 2: key "Jefe", data "what do ya want for nothing?"
        let mut mac = HmacSha256::new_from_slice(b"Jefe").unwrap();
        mac.update(b"what do ya want for nothing?");
        let tag: String = mac
            .finalize()
            .into_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            tag,
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn token_has_three_parts_and_room() {
        let lk = LiveKit { url: "wss://x".into(), key: "k".into(), secret: "s".into() };
        let token = lk.token("c-1", "alice", 60).unwrap();
        let parts: Vec<_> = token.split('.').collect();
        assert_eq!(parts.len(), 3);
        let claims = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(parts[1])
            .unwrap();
        let claims = String::from_utf8(claims).unwrap();
        assert!(claims.contains("\"room\":\"c-1\""));
        assert!(claims.contains("\"sub\":\"alice\""));
    }

    #[test]
    fn env_missing_is_none() {
        std::env::remove_var("DISCORDO_LIVEKIT_URL");
        std::env::remove_var("DISCORDO_LIVEKIT_KEY");
        std::env::remove_var("DISCORDO_LIVEKIT_SECRET");
        assert!(LiveKit::from_env().is_none());
    }
}
