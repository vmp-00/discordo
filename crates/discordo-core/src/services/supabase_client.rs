//! Klien Supabase minimal (Auth + PostgREST) ditulis langsung di Rust.
//!
//! - Native (desktop/android): `reqwest`, feature `native-net`
//! - Web (WASM): `gloo-net`, feature `web-net`
//!
//! Kalau `SUPABASE_URL` / `SUPABASE_ANON_KEY` kosong, aplikasi otomatis
//! memakai Guest Demo Mode (lihat [`crate::mock_data`]).

use crate::error::{DiscordoError, Result};
use crate::models::Profile;
use serde::{Deserialize, Serialize};

pub fn url() -> Option<String> {
    option_env!("SUPABASE_URL")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn anon_key() -> Option<String> {
    option_env!("SUPABASE_ANON_KEY")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn livekit_url() -> Option<String> {
    option_env!("LIVEKIT_URL")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Backend siap dipakai?
pub fn configured() -> bool {
    url().is_some() && anon_key().is_some()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    pub user_id: String,
    pub email: String,
}

#[derive(Deserialize)]
struct AuthUser {
    id: String,
    #[serde(default)]
    email: Option<String>,
}

#[derive(Deserialize)]
struct AuthResponse {
    access_token: String,
    refresh_token: String,
    user: AuthUser,
}

#[derive(Serialize)]
struct PasswordLogin<'a> {
    email: &'a str,
    password: &'a str,
}

fn endpoint(path: &str) -> Result<(String, String)> {
    let base = url().ok_or(DiscordoError::NotConfigured)?;
    let key = anon_key().ok_or(DiscordoError::NotConfigured)?;
    Ok((format!("{}{}", base.trim_end_matches('/'), path), key))
}

/// Login email + password ke Supabase Auth.
pub async fn sign_in(email: &str, password: &str) -> Result<Session> {
    let (url, key) = endpoint("/auth/v1/token?grant_type=password")?;
    let body = PasswordLogin { email, password };
    let text = post_json(&url, &key, &body).await?;

    let parsed: AuthResponse =
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))?;

    Ok(Session {
        access_token: parsed.access_token,
        refresh_token: parsed.refresh_token,
        user_id: parsed.user.id,
        email: parsed.user.email.unwrap_or_else(|| email.to_string()),
    })
}

/// Ambil profil sendiri dari PostgREST.
pub async fn fetch_profile(session: &Session) -> Result<Profile> {
    let (url, key) = endpoint(&format!(
        "/rest/v1/profiles?id=eq.{}&select=*",
        session.user_id
    ))?;
    let text = get_with_token(&url, &key, &session.access_token).await?;
    let rows: Vec<Profile> =
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))?;
    rows.into_iter()
        .next()
        .ok_or_else(|| DiscordoError::NotFound(format!("profil {}", session.user_id)))
}

/// Kirim pesan ke tabel `messages` (PostgREST insert).
pub async fn insert_message(session: &Session, channel_id: &str, content: &str) -> Result<()> {
    let (url, key) = endpoint("/rest/v1/messages")?;
    let payload = serde_json::json!({
        "channel_id": channel_id,
        "author_id": session.user_id,
        "content": content,
    });
    post_json_with_token(&url, &key, &session.access_token, &payload)
        .await
        .map(|_| ())
}

// ---------------- transport: native ----------------
#[cfg(all(feature = "native-net", not(target_arch = "wasm32")))]
async fn post_json<T: Serialize>(endpoint: &str, key: &str, body: &T) -> Result<String> {
    let resp = reqwest::Client::new()
        .post(endpoint)
        .header("apikey", key)
        .header("Content-Type", "application/json")
        .json(body)
        .send()
        .await
        .map_err(|e| DiscordoError::Transport(e.to_string()))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(DiscordoError::Transport(format!("HTTP {status}: {text}")));
    }
    Ok(text)
}

#[cfg(all(feature = "native-net", not(target_arch = "wasm32")))]
async fn post_json_with_token<T: Serialize>(
    endpoint: &str,
    key: &str,
    token: &str,
    body: &T,
) -> Result<String> {
    let resp = reqwest::Client::new()
        .post(endpoint)
        .header("apikey", key)
        .header("Authorization", format!("Bearer {token}"))
        .header("Prefer", "return=minimal")
        .json(body)
        .send()
        .await
        .map_err(|e| DiscordoError::Transport(e.to_string()))?;
    let status = resp.status();
    if !status.is_success() {
        return Err(DiscordoError::Transport(format!(
            "HTTP {status}: {}",
            resp.text().await.unwrap_or_default()
        )));
    }
    Ok(String::new())
}

#[cfg(all(feature = "native-net", not(target_arch = "wasm32")))]
async fn get_with_token(endpoint: &str, key: &str, token: &str) -> Result<String> {
    let resp = reqwest::Client::new()
        .get(endpoint)
        .header("apikey", key)
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| DiscordoError::Transport(e.to_string()))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(DiscordoError::Transport(format!("HTTP {status}: {text}")));
    }
    Ok(text)
}

// ---------------- transport: web ----------------
#[cfg(all(feature = "web-net", target_arch = "wasm32"))]
async fn post_json<T: Serialize>(endpoint: &str, key: &str, body: &T) -> Result<String> {
    let payload = serde_json::to_string(body).map_err(|e| DiscordoError::Parse(e.to_string()))?;
    let resp = gloo_net::http::Request::post(endpoint)
        .header("apikey", key)
        .header("Content-Type", "application/json")
        .body(payload)
        .map_err(|e| DiscordoError::Transport(e.to_string()))?
        .send()
        .await
        .map_err(|e| DiscordoError::Transport(e.to_string()))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(DiscordoError::Transport(format!("HTTP {status}: {text}")));
    }
    Ok(text)
}

#[cfg(all(feature = "web-net", target_arch = "wasm32"))]
async fn post_json_with_token<T: Serialize>(
    endpoint: &str,
    key: &str,
    token: &str,
    body: &T,
) -> Result<String> {
    let payload = serde_json::to_string(body).map_err(|e| DiscordoError::Parse(e.to_string()))?;
    let resp = gloo_net::http::Request::post(endpoint)
        .header("apikey", key)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Prefer", "return=minimal")
        .body(payload)
        .map_err(|e| DiscordoError::Transport(e.to_string()))?
        .send()
        .await
        .map_err(|e| DiscordoError::Transport(e.to_string()))?;
    let status = resp.status();
    if !(200..300).contains(&status) {
        return Err(DiscordoError::Transport(format!(
            "HTTP {status}: {}",
            resp.text().await.unwrap_or_default()
        )));
    }
    Ok(String::new())
}

#[cfg(all(feature = "web-net", target_arch = "wasm32"))]
async fn get_with_token(endpoint: &str, key: &str, token: &str) -> Result<String> {
    let resp = gloo_net::http::Request::get(endpoint)
        .header("apikey", key)
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| DiscordoError::Transport(e.to_string()))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(DiscordoError::Transport(format!("HTTP {status}: {text}")));
    }
    Ok(text)
}

// ---------------- transport: tidak aktif ----------------
#[cfg(not(any(
    all(feature = "native-net", not(target_arch = "wasm32")),
    all(feature = "web-net", target_arch = "wasm32")
)))]
async fn post_json<T: Serialize>(_endpoint: &str, _key: &str, _body: &T) -> Result<String> {
    Err(DiscordoError::TransportDisabled)
}

#[cfg(not(any(
    all(feature = "native-net", not(target_arch = "wasm32")),
    all(feature = "web-net", target_arch = "wasm32")
)))]
async fn post_json_with_token<T: Serialize>(
    _endpoint: &str,
    _key: &str,
    _token: &str,
    _body: &T,
) -> Result<String> {
    Err(DiscordoError::TransportDisabled)
}

#[cfg(not(any(
    all(feature = "native-net", not(target_arch = "wasm32")),
    all(feature = "web-net", target_arch = "wasm32")
)))]
async fn get_with_token(_endpoint: &str, _key: &str, _token: &str) -> Result<String> {
    Err(DiscordoError::TransportDisabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_unconfigured_backend() {
        // Tidak ada SUPABASE_URL saat test -> jalur guest mode.
        assert!(!configured());
    }

    #[tokio::test]
    async fn sign_in_without_backend_is_not_configured() {
        let err = sign_in("a@b.c", "pw").await.expect_err("harus gagal");
        assert!(matches!(
            err,
            DiscordoError::NotConfigured | DiscordoError::TransportDisabled
        ));
    }
}
