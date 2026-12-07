//! Klien REST `discordo-server` (auth, server/channel, pesan, upload, ticket P2P).
//!
//! - Native (desktop/android): `reqwest`, feature `native-net`
//! - Web (WASM): `gloo-net`, feature `web-net`
//!
//! Tanpa fitur transport, semua panggilan mengembalikan
//! [`DiscordoError::TransportDisabled`] (Guest Demo Mode tetap jalan).

use crate::error::{DiscordoError, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiSession {
    pub token: String,
    pub user_id: String,
    pub username: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiChannel {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub kind: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiServer {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub channels: Vec<ApiChannel>,
}

/// Kredensial voice dari server (URL + token LiveKit).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiVoice {
    pub url: String,
    pub token: String,
}

/// Anggota server + role (`owner`/`admin`/`member`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiMember {
    pub id: String,
    pub name: String,
    pub role: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiMessage {
    pub id: String,
    pub channel_id: String,
    pub author: ApiAuthor,
    pub content: String,
    #[serde(default)]
    pub attachment: Option<String>,
    #[serde(default)]
    pub sent_at: i64,
}

#[derive(Deserialize)]
struct PostedMessage {
    message: ApiMessage,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiAuthor {
    pub id: String,
    pub name: String,
}

/// Satu percakapan DM; `id` dipakai sebagai `channel_id`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiDm {
    pub id: String,
    pub peer: ApiAuthor,
    #[serde(default)]
    pub public_key: Option<String>,
}

/// Percent-encode minimal untuk query string (tanpa dependensi baru).
fn urlencode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*byte as char),
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// Kejadian real-time dari `GET /ws`.
#[derive(Clone, Debug, PartialEq)]
pub enum ApiEvent {
    Message(ApiMessage),
    Typing { channel_id: String, author: String },
    Presence { name: String, online: bool },
}

#[derive(Deserialize)]
struct AuthOk {
    token: String,
    user: ApiAuthor,
}

#[derive(Deserialize)]
struct UploadOk {
    url: String,
}

#[derive(Deserialize)]
struct TicketOk {
    ticket: String,
}

/// Klien untuk satu URL server (mis. `http://127.0.0.1:8080`).
#[derive(Clone, Debug)]
pub struct ServerApi {
    base: String,
    token: Option<String>,
}

impl ServerApi {
    /// Validasi + normalisasi URL (hanya http/https, tanpa `/` di ujung).
    pub fn new(base: &str, token: Option<String>) -> Result<Self> {
        let base = base.trim().trim_end_matches('/').to_string();
        let ok = (base.starts_with("http://") || base.starts_with("https://")) && base.len() > 8;
        if !ok {
            return Err(DiscordoError::InvalidInput(
                "URL server harus diawali http:// atau https://".into(),
            ));
        }
        Ok(Self {
            base,
            token: token.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()),
        })
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    fn with_token(self, token: &str) -> Self {
        Self { token: Some(token.to_string()), ..self }
    }

    /// `GET /health`; error kalau server tidak menjawab 2xx.
    pub async fn health(&self) -> Result<i64> {
        let text = http_get(&self.url("/health"), self.token.as_deref()).await?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))?;
        Ok(value.get("last_seq").and_then(|v| v.as_i64()).unwrap_or(0))
    }

    pub async fn register(&self, username: &str, password: &str) -> Result<ApiSession> {
        let body = serde_json::json!({ "username": username, "password": password });
        let text = http_post(&self.url("/auth/register"), None, &body).await?;
        parse_session(&text, username)
    }

    pub async fn login(&self, username: &str, password: &str) -> Result<ApiSession> {
        let body = serde_json::json!({ "username": username, "password": password });
        let text = http_post(&self.url("/auth/login"), None, &body).await?;
        parse_session(&text, username)
    }

    pub async fn servers(&self) -> Result<Vec<ApiServer>> {
        let text = http_get(&self.url("/servers"), self.token.as_deref()).await?;
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    pub async fn create_server(&self, name: &str) -> Result<ApiServer> {
        let body = serde_json::json!({ "name": name });
        let text = http_post(&self.url("/servers"), self.token.as_deref(), &body).await?;
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    pub async fn create_channel(&self, server_id: &str, name: &str) -> Result<ApiChannel> {
        let body = serde_json::json!({ "name": name });
        let text = http_post(
            &self.url(&format!("/servers/{server_id}/channels")),
            self.token.as_deref(),
            &body,
        )
        .await?;
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    /// Riwayat pesan; `since` 0 = semua.
    pub async fn messages(&self, channel_id: &str, since: i64) -> Result<Vec<ApiMessage>> {
        let text = http_get(
            &self.url(&format!("/channels/{channel_id}/messages?since={since}")),
            self.token.as_deref(),
        )
        .await?;
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    pub async fn send_message(
        &self,
        channel_id: &str,
        content: &str,
        attachment: Option<&str>,
    ) -> Result<ApiMessage> {
        let body = serde_json::json!({ "content": content, "attachment": attachment });
        let text = http_post(
            &self.url(&format!("/channels/{channel_id}/messages")),
            self.token.as_deref(),
            &body,
        )
        .await?;
        // Server membalas `{"message": {...}}`.
        let posted: PostedMessage =
            serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))?;
        Ok(posted.message)
    }

    /// Upload mentah (server juga menerima multipart dari klien lain).
    pub async fn upload(&self, filename: &str, mime: &str, bytes: Vec<u8>) -> Result<String> {
        let text = http_post_file(
            &self.url("/upload"),
            self.token.as_deref(),
            filename,
            mime,
            bytes,
        )
        .await?;
        let ok: UploadOk =
            serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))?;
        Ok(ok.url)
    }

    /// Ticket P2P milik server ini (mode `iroh`).
    pub async fn ticket(&self) -> Result<String> {
        let text = http_get(&self.url("/p2p/ticket"), self.token.as_deref()).await?;
        let ok: TicketOk =
            serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))?;
        Ok(ok.ticket)
    }

    /// Tarik riwayat dari peer lewat ticket (server yang mem-proxy koneksi iroh).
    pub async fn p2p_join(&self, ticket: &str, channel_id: &str) -> Result<Vec<ApiMessage>> {
        let body = serde_json::json!({ "ticket": ticket, "channel_id": channel_id, "since": 0 });
        let text = http_post(&self.url("/p2p/join"), self.token.as_deref(), &body).await?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))?;
        let list = value
            .get("messages")
            .cloned()
            .unwrap_or_else(|| serde_json::json!([]));
        serde_json::from_value(list).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    /// Publikasikan public key E2EE user yang login (64 hex).
    pub async fn publish_key(&self, public_key: &str) -> Result<()> {
        let body = serde_json::json!({ "public_key": public_key });
        http_post(&self.url("/keys"), self.token.as_deref(), &body).await?;
        Ok(())
    }

    /// Public key lawan bicara (hex).
    pub async fn user_key(&self, username: &str) -> Result<String> {
        let text = http_get(
            &self.url(&format!("/users/{username}/key")),
            self.token.as_deref(),
        )
        .await?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))?;
        value
            .get("public_key")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| DiscordoError::Parse("public_key kosong".into()))
    }

    /// Buka (atau ambil) DM dengan user lain.
    pub async fn open_dm(&self, username: &str) -> Result<ApiDm> {
        let body = serde_json::json!({ "username": username });
        let text = http_post(&self.url("/dm"), self.token.as_deref(), &body).await?;
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    /// Daftar DM milik user yang login.
    pub async fn dms(&self) -> Result<Vec<ApiDm>> {
        let text = http_get(&self.url("/dm"), self.token.as_deref()).await?;
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    /// Aliran pesan real-time lewat `GET /ws` (JSON line-delimited).
    ///
    /// Memanggil `on_message` untuk tiap `Event::Message`; kembali saat socket
    /// tertutup. Versi protokol di-hardcode 1 (server menolak versi lain).
    #[cfg(all(feature = "native-net", not(target_arch = "wasm32")))]
    pub async fn subscribe<F>(&self, author: ApiAuthor, mut on_event: F) -> Result<()>
    where
        F: FnMut(ApiEvent),
    {
        use futures_util::{SinkExt, StreamExt};
        use tokio_tungstenite::tungstenite::Message as WsFrame;

        let ws_base = self
            .base
            .replacen("http://", "ws://", 1)
            .replacen("https://", "wss://", 1);
        let (mut socket, _) = tokio_tungstenite::connect_async(format!("{ws_base}/ws"))
            .await
            .map_err(|e| DiscordoError::Transport(e.to_string()))?;
        let hello = serde_json::json!({ "t": "hello", "version": 1, "author": author });
        socket
            .send(WsFrame::Text(hello.to_string().into()))
            .await
            .map_err(|e| DiscordoError::Transport(e.to_string()))?;

        while let Some(frame) = socket.next().await {
            let text = match frame.map_err(|e| DiscordoError::Transport(e.to_string()))? {
                WsFrame::Text(t) => t.to_string(),
                WsFrame::Close(_) => break,
                _ => continue,
            };
            let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
                continue;
            };
            match value.get("t").and_then(|t| t.as_str()) {
                Some("message") => {
                    if let Some(msg) = value.get("message") {
                        if let Ok(msg) = serde_json::from_value::<ApiMessage>(msg.clone()) {
                            on_event(ApiEvent::Message(msg));
                        }
                    }
                }
                Some("typing") => {
                    let channel_id = value.get("channel_id").and_then(|v| v.as_str()).unwrap_or_default();
                    let name = value
                        .get("author")
                        .and_then(|a| a.get("name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("Seseorang");
                    on_event(ApiEvent::Typing { channel_id: channel_id.to_string(), author: name.to_string() });
                }
                Some("presence") => {
                    let name = value
                        .get("user")
                        .and_then(|a| a.get("name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or_default();
                    let online = value.get("online").and_then(|v| v.as_bool()).unwrap_or(false);
                    if !name.is_empty() {
                        on_event(ApiEvent::Presence { name: name.to_string(), online });
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Web/WASM belum punya klien WS: desktop-web tetap memakai polling.
    #[cfg(not(all(feature = "native-net", not(target_arch = "wasm32"))))]
    pub async fn subscribe<F>(&self, _author: ApiAuthor, _on_event: F) -> Result<()>
    where
        F: FnMut(ApiEvent),
    {
        Err(DiscordoError::TransportDisabled)
    }

    /// Kabari server bahwa kita sedang mengetik (disiarkan ke socket lain).
    pub async fn send_typing(&self, channel_id: &str) -> Result<()> {
        http_post(
            &self.url(&format!("/channels/{channel_id}/typing")),
            self.token.as_deref(),
            &serde_json::json!({}),
        )
        .await
        .map(|_| ())
    }

    /// User yang sedang online (punya socket WS terbuka).
    pub async fn presence(&self) -> Result<Vec<ApiAuthor>> {
        let text = http_get(&self.url("/presence"), self.token.as_deref()).await?;
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    /// Kredensial voice untuk channel (server harus punya LiveKit).
    pub async fn voice_token(&self, channel_id: &str) -> Result<ApiVoice> {
        let text = http_get(
            &self.url(&format!("/voice/token?channel={}", urlencode(channel_id))),
            self.token.as_deref(),
        )
        .await?;
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    /// Anggota server + role.
    pub async fn members(&self, server_id: &str) -> Result<Vec<ApiMember>> {
        let text = http_get(
            &self.url(&format!("/servers/{server_id}/members")),
            self.token.as_deref(),
        )
        .await?;
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    /// Tambah/ubah anggota (role admin hanya boleh oleh owner).
    pub async fn add_member(&self, server_id: &str, username: &str, role: &str) -> Result<ApiMember> {
        let text = http_post(
            &self.url(&format!("/servers/{server_id}/members")),
            self.token.as_deref(),
            &serde_json::json!({ "username": username, "role": role }),
        )
        .await?;
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    /// Keluarkan anggota.
    pub async fn remove_member(&self, server_id: &str, username: &str) -> Result<()> {
        http_delete(
            &self.url(&format!("/servers/{server_id}/members/{username}")),
            self.token.as_deref(),
        )
        .await
        .map(|_| ())
    }

    /// Pin/lepas pin pesan di channel.
    pub async fn pin(&self, channel_id: &str, message_id: &str, pinned: bool) -> Result<()> {
        http_post(
            &self.url(&format!("/channels/{channel_id}/pins/{message_id}")),
            self.token.as_deref(),
            &serde_json::json!({ "pinned": pinned }),
        )
        .await
        .map(|_| ())
    }

    /// Id pesan yang di-pin di channel.
    pub async fn pins(&self, channel_id: &str) -> Result<Vec<String>> {
        let text = http_get(
            &self.url(&format!("/channels/{channel_id}/pins")),
            self.token.as_deref(),
        )
        .await?;
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    /// Hapus pesan milik sendiri.
    pub async fn delete_message(&self, channel_id: &str, message_id: &str) -> Result<()> {
        http_delete(
            &self.url(&format!("/channels/{channel_id}/messages/{message_id}")),
            self.token.as_deref(),
        )
        .await
        .map(|_| ())
    }

    /// Cari isi pesan di semua channel.
    pub async fn search(&self, query: &str) -> Result<Vec<ApiMessage>> {
        let text = http_get(
            &self.url(&format!("/search?q={}", urlencode(query))),
            self.token.as_deref(),
        )
        .await?;
        serde_json::from_str(&text).map_err(|e| DiscordoError::Parse(e.to_string()))
    }

    /// Simpan token hasil login untuk panggilan berikutnya.
    pub fn authed(&self, token: &str) -> Self {
        self.clone().with_token(token)
    }
}

fn parse_session(text: &str, fallback_name: &str) -> Result<ApiSession> {
    let ok: AuthOk = serde_json::from_str(text).map_err(|e| DiscordoError::Parse(e.to_string()))?;
    Ok(ApiSession {
        token: ok.token,
        user_id: ok.user.id,
        username: if ok.user.name.is_empty() {
            fallback_name.to_string()
        } else {
            ok.user.name
        },
    })
}

// ---------------- transport: native ----------------
#[cfg(all(feature = "native-net", not(target_arch = "wasm32")))]
async fn http_get(url: &str, token: Option<&str>) -> Result<String> {
    let mut req = reqwest::Client::new().get(url);
    if let Some(t) = token {
        req = req.header("Authorization", format!("Bearer {t}"));
    }
    finish(req.send().await.map_err(|e| DiscordoError::Transport(e.to_string()))?).await
}

#[cfg(all(feature = "native-net", not(target_arch = "wasm32")))]
async fn http_post(url: &str, token: Option<&str>, body: &serde_json::Value) -> Result<String> {
    let mut req = reqwest::Client::new().post(url).json(body);
    if let Some(t) = token {
        req = req.header("Authorization", format!("Bearer {t}"));
    }
    finish(req.send().await.map_err(|e| DiscordoError::Transport(e.to_string()))?).await
}

#[cfg(all(feature = "native-net", not(target_arch = "wasm32")))]
async fn http_delete(url: &str, token: Option<&str>) -> Result<String> {
    let mut req = reqwest::Client::new().delete(url);
    if let Some(t) = token {
        req = req.header("Authorization", format!("Bearer {t}"));
    }
    finish(req.send().await.map_err(|e| DiscordoError::Transport(e.to_string()))?).await
}

#[cfg(all(feature = "native-net", not(target_arch = "wasm32")))]
async fn http_post_file(
    url: &str,
    token: Option<&str>,
    filename: &str,
    mime: &str,
    bytes: Vec<u8>,
) -> Result<String> {
    let mut req = reqwest::Client::new()
        .post(url)
        .header("Content-Type", mime)
        .header("X-Filename", filename)
        .body(bytes);
    if let Some(t) = token {
        req = req.header("Authorization", format!("Bearer {t}"));
    }
    finish(req.send().await.map_err(|e| DiscordoError::Transport(e.to_string()))?).await
}

#[cfg(all(feature = "native-net", not(target_arch = "wasm32")))]
async fn finish(resp: reqwest::Response) -> Result<String> {
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(DiscordoError::Transport(format!("HTTP {status}: {text}")));
    }
    Ok(text)
}

// ---------------- transport: web ----------------
#[cfg(all(feature = "web-net", target_arch = "wasm32"))]
async fn http_get(url: &str, token: Option<&str>) -> Result<String> {
    let mut req = gloo_net::http::Request::get(url);
    if let Some(t) = token {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }
    web_finish(req.send().await.map_err(|e| DiscordoError::Transport(e.to_string()))?).await
}

#[cfg(all(feature = "web-net", target_arch = "wasm32"))]
async fn http_post(url: &str, token: Option<&str>, body: &serde_json::Value) -> Result<String> {
    let payload = serde_json::to_string(body).map_err(|e| DiscordoError::Parse(e.to_string()))?;
    let mut req = gloo_net::http::Request::post(url).header("Content-Type", "application/json");
    if let Some(t) = token {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }
    let resp = req
        .body(payload)
        .map_err(|e| DiscordoError::Transport(e.to_string()))?
        .send()
        .await
        .map_err(|e| DiscordoError::Transport(e.to_string()))?;
    web_finish(resp).await
}

#[cfg(all(feature = "web-net", target_arch = "wasm32"))]
async fn http_delete(url: &str, token: Option<&str>) -> Result<String> {
    let mut req = gloo_net::http::Request::delete(url);
    if let Some(t) = token {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }
    web_finish(req.send().await.map_err(|e| DiscordoError::Transport(e.to_string()))?).await
}

#[cfg(all(feature = "web-net", target_arch = "wasm32"))]
async fn http_post_file(
    url: &str,
    token: Option<&str>,
    filename: &str,
    mime: &str,
    bytes: Vec<u8>,
) -> Result<String> {
    let mut req = gloo_net::http::Request::post(url)
        .header("Content-Type", mime)
        .header("X-Filename", filename);
    if let Some(t) = token {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }
    let resp = req
        .body(bytes)
        .map_err(|e| DiscordoError::Transport(e.to_string()))?
        .send()
        .await
        .map_err(|e| DiscordoError::Transport(e.to_string()))?;
    web_finish(resp).await
}

#[cfg(all(feature = "web-net", target_arch = "wasm32"))]
async fn web_finish(resp: gloo_net::http::Response) -> Result<String> {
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
async fn http_get(_url: &str, _token: Option<&str>) -> Result<String> {
    Err(DiscordoError::TransportDisabled)
}

#[cfg(not(any(
    all(feature = "native-net", not(target_arch = "wasm32")),
    all(feature = "web-net", target_arch = "wasm32")
)))]
async fn http_post(_url: &str, _token: Option<&str>, _body: &serde_json::Value) -> Result<String> {
    Err(DiscordoError::TransportDisabled)
}

#[cfg(not(any(
    all(feature = "native-net", not(target_arch = "wasm32")),
    all(feature = "web-net", target_arch = "wasm32")
)))]
async fn http_delete(_url: &str, _token: Option<&str>) -> Result<String> {
    Err(DiscordoError::TransportDisabled)
}

#[cfg(not(any(
    all(feature = "native-net", not(target_arch = "wasm32")),
    all(feature = "web-net", target_arch = "wasm32")
)))]
async fn http_post_file(
    _url: &str,
    _token: Option<&str>,
    _filename: &str,
    _mime: &str,
    _bytes: Vec<u8>,
) -> Result<String> {
    Err(DiscordoError::TransportDisabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_url_without_scheme() {
        assert!(ServerApi::new("127.0.0.1:8080", None).is_err());
        assert!(ServerApi::new("ftp://x", None).is_err());
    }

    #[test]
    fn trims_trailing_slash_and_blank_token() {
        let api = ServerApi::new(" http://127.0.0.1:8080/ ", Some("  ".into())).unwrap();
        assert_eq!(api.base(), "http://127.0.0.1:8080");
        assert!(api.token.is_none());
    }
}
