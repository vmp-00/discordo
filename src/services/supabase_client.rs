//! Klien Supabase minimal (Auth + PostgREST + Storage) ditulis langsung di Rust.
//!
//! - Native (desktop/android): `reqwest`
//! - Web (WASM): `gloo-net`
//!
//! Kalau `SUPABASE_URL` / `SUPABASE_ANON_KEY` kosong, aplikasi otomatis
//! memakai Guest Demo Mode (semua data di memori, lihat `state::mock_data`).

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

/// Login email + password ke Supabase Auth.
pub async fn sign_in(email: &str, password: &str) -> Result<Session, String> {
    let base = url().ok_or("SUPABASE_URL belum diisi")?;
    let key = anon_key().ok_or("SUPABASE_ANON_KEY belum diisi")?;
    let endpoint = format!("{}/auth/v1/token?grant_type=password", base);
    let body = PasswordLogin { email, password };
    let text = post_json(&endpoint, &key, &body).await?;

    let parsed: AuthResponse =
        serde_json::from_str(&text).map_err(|e| format!("respons auth tidak valid: {e}"))?;

    Ok(Session {
        access_token: parsed.access_token,
        refresh_token: parsed.refresh_token,
        user_id: parsed.user.id,
        email: parsed.user.email.unwrap_or_else(|| email.to_string()),
    })
}

/// Ambil profil sendiri dari PostgREST.
pub async fn fetch_profile(session: &Session) -> Result<Profile, String> {
    let base = url().ok_or("SUPABASE_URL belum diisi")?;
    let key = anon_key().ok_or("SUPABASE_ANON_KEY belum diisi")?;
    let endpoint = format!("{}/rest/v1/profiles?id=eq.{}&select=*", base, session.user_id);
    let text = get_with_token(&endpoint, &key, &session.access_token).await?;
    let rows: Vec<Profile> =
        serde_json::from_str(&text).map_err(|e| format!("profil tidak valid: {e}"))?;
    rows.into_iter().next().ok_or_else(|| "profil kosong".to_string())
}

/// Kirim pesan ke tabel `messages` (PostgREST insert).
pub async fn insert_message(
    session: &Session,
    channel_id: &str,
    content: &str,
) -> Result<(), String> {
    let base = url().ok_or("SUPABASE_URL belum diisi")?;
    let key = anon_key().ok_or("SUPABASE_ANON_KEY belum diisi")?;
    let endpoint = format!("{}/rest/v1/messages", base);
    let payload = serde_json::json!({
        "channel_id": channel_id,
        "author_id": session.user_id,
        "content": content,
    });
    post_json_with_token(&endpoint, &key, &session.access_token, &payload)
        .await
        .map(|_| ())
}

// ---------------- transport: native ----------------
#[cfg(not(target_arch = "wasm32"))]
async fn post_json<T: Serialize>(endpoint: &str, key: &str, body: &T) -> Result<String, String> {
    let resp = reqwest::Client::new()
        .post(endpoint)
        .header("apikey", key)
        .header("Content-Type", "application/json")
        .json(body)
        .send()
        .await
        .map_err(|e| format!("koneksi gagal: {e}"))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("HTTP {status}: {text}"));
    }
    Ok(text)
}

#[cfg(not(target_arch = "wasm32"))]
async fn post_json_with_token<T: Serialize>(
    endpoint: &str,
    key: &str,
    token: &str,
    body: &T,
) -> Result<String, String> {
    let resp = reqwest::Client::new()
        .post(endpoint)
        .header("apikey", key)
        .header("Authorization", format!("Bearer {token}"))
        .header("Prefer", "return=minimal")
        .json(body)
        .send()
        .await
        .map_err(|e| format!("koneksi gagal: {e}"))?;
    let status = resp.status();
    if !status.is_success() {
        return Err(format!("HTTP {status}: {}", resp.text().await.unwrap_or_default()));
    }
    Ok(String::new())
}

#[cfg(not(target_arch = "wasm32"))]
async fn get_with_token(endpoint: &str, key: &str, token: &str) -> Result<String, String> {
    let resp = reqwest::Client::new()
        .get(endpoint)
        .header("apikey", key)
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("koneksi gagal: {e}"))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("HTTP {status}: {text}"));
    }
    Ok(text)
}

// ---------------- transport: web ----------------
#[cfg(target_arch = "wasm32")]
async fn post_json<T: Serialize>(endpoint: &str, key: &str, body: &T) -> Result<String, String> {
    let payload = serde_json::to_string(body).map_err(|e| e.to_string())?;
    let resp = gloo_net::http::Request::post(endpoint)
        .header("apikey", key)
        .header("Content-Type", "application/json")
        .body(payload)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| format!("koneksi gagal: {e}"))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(format!("HTTP {status}: {text}"));
    }
    Ok(text)
}

#[cfg(target_arch = "wasm32")]
async fn post_json_with_token<T: Serialize>(
    endpoint: &str,
    key: &str,
    token: &str,
    body: &T,
) -> Result<String, String> {
    let payload = serde_json::to_string(body).map_err(|e| e.to_string())?;
    let resp = gloo_net::http::Request::post(endpoint)
        .header("apikey", key)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Prefer", "return=minimal")
        .body(payload)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| format!("koneksi gagal: {e}"))?;
    let status = resp.status();
    if !(200..300).contains(&status) {
        return Err(format!("HTTP {status}: {}", resp.text().await.unwrap_or_default()));
    }
    Ok(String::new())
}

#[cfg(target_arch = "wasm32")]
async fn get_with_token(endpoint: &str, key: &str, token: &str) -> Result<String, String> {
    let resp = gloo_net::http::Request::get(endpoint)
        .header("apikey", key)
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("koneksi gagal: {e}"))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(format!("HTTP {status}: {text}"));
    }
    Ok(text)
}
