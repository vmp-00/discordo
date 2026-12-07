//! Server Discordo: REST + WebSocket (Axum) di atas SQLite.
//!
//! ```bash
//! DISCORDO_ADDR=127.0.0.1:8080 DISCORDO_DB=discordo.db cargo run -p discordo-server
//! ```
//! Set `DISCORDO_TOKEN` untuk mewajibkan `Authorization: Bearer <token>`.

pub mod auth;
pub mod db;
mod livekit;

#[cfg(feature = "p2p")]
pub mod p2p;

use axum::{
    body::Body,
    extract::{
        ws::{Message as WsMessage, WebSocket, WebSocketUpgrade},
        FromRequest, Multipart, Path, Query, Request as HttpRequest, State,
    },
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use discordo_protocol::{encode, Author, Request, Response as Event, WireMessage};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;

pub use db::{Db, DbError};

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Db>,
    pub events: broadcast::Sender<Event>,
    pub token: Option<String>,
    /// user id -> (nama, jumlah socket terbuka).
    presence: Arc<Mutex<HashMap<String, (String, usize)>>>,
}

impl AppState {
    pub fn new(db: Db, token: Option<String>) -> Self {
        let (events, _) = broadcast::channel(256);
        Self { db: Arc::new(db), events, token, presence: Arc::new(Mutex::new(HashMap::new())) }
    }

    /// Tandai user online/offline; `true` hanya pada socket pertama/terakhir.
    fn set_presence(&self, user: &Author, online: bool) -> bool {
        let mut map = self.presence.lock().unwrap_or_else(|e| e.into_inner());
        if online {
            let slot = map.entry(user.id.clone()).or_insert((user.name.clone(), 0));
            slot.1 += 1;
            slot.1 == 1
        } else {
            match map.get_mut(&user.id) {
                Some(slot) => {
                    slot.1 = slot.1.saturating_sub(1);
                    if slot.1 == 0 {
                        map.remove(&user.id);
                        true
                    } else {
                        false
                    }
                }
                None => false,
            }
        }
    }

    fn online_users(&self) -> Vec<Author> {
        self.presence
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .map(|(id, (name, _))| Author { id: id.clone(), name: name.clone() })
            .collect()
    }

    pub fn store(
        &self,
        channel_id: &str,
        author: &Author,
        content: &str,
        attachment: Option<&str>,
    ) -> Result<WireMessage, ServerError> {
        let content = content.trim();
        if content.is_empty() && attachment.is_none() {
            return Err(ServerError::BadRequest("content kosong"));
        }
        if content.len() > 4_000 {
            return Err(ServerError::BadRequest("content terlalu panjang"));
        }
        let now = now_ms();
        let msg = self.db.insert(channel_id, author, content, attachment, now)?;
        // Tidak ada subscriber = tidak apa-apa.
        let _ = self.events.send(Event::Message { message: msg.clone() });
        Ok(msg)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    #[error("db: {0}")]
    Db(#[from] DbError),
    #[error("{0}")]
    BadRequest(&'static str),
    #[error("unauthorized")]
    Unauthorized,
    #[error("{0}")]
    Conflict(&'static str),
    #[error("tidak ditemukan")]
    NotFound,
    #[error("tidak diizinkan")]
    Forbidden,
    #[error("{0}")]
    Unavailable(&'static str),
    #[error("tidak ada peer P2P aktif")]
    NoP2p,
    #[error("peer: {0}")]
    Peer(String),
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let code = match self {
            ServerError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ServerError::Unauthorized => StatusCode::UNAUTHORIZED,
            ServerError::Conflict(_) => StatusCode::CONFLICT,
            ServerError::NotFound => StatusCode::NOT_FOUND,
            ServerError::Forbidden => StatusCode::FORBIDDEN,
            ServerError::Unavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            ServerError::NoP2p => StatusCode::SERVICE_UNAVAILABLE,
            ServerError::Peer(_) => StatusCode::BAD_GATEWAY,
            ServerError::Db(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (code, Json(serde_json::json!({ "error": self.to_string() }))).into_response()
    }
}

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/servers", get(list_servers).post(create_server))
        .route("/servers/{id}/channels", post(create_channel))
        .route("/servers/{id}/members", get(list_members).post(add_member))
        .route("/servers/{id}/members/{username}", delete(remove_member))
        .route("/upload", post(upload))
        .route("/files/{name}", get(serve_file))
        .route("/channels/{channel_id}/messages", get(list_messages).post(post_message))
        .route("/keys", post(put_key))
        .route("/users/{name}/key", get(get_key))
        .route("/dm", get(list_dms).post(open_dm))
        .route("/channels/{channel_id}/typing", post(typing))
        .route("/channels/{channel_id}/pins", get(list_pins))
        .route("/channels/{channel_id}/pins/{message_id}", post(toggle_pin))
        .route("/channels/{channel_id}/messages/{message_id}", delete(delete_message))
        .route("/presence", get(presence))
        .route("/voice/token", get(voice_token))
        .route("/search", get(search_messages))
        .route("/ws", get(ws_upgrade));

    #[cfg(feature = "p2p")]
    let api = api
        .route("/p2p/ticket", get(p2p_ticket))
        .route("/p2p/join", post(p2p_join));

    api.with_state(state)
}

fn bearer(headers: &HeaderMap) -> &str {
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or_default()
}

fn authorized(state: &AppState, headers: &HeaderMap) -> Result<(), ServerError> {
    let Some(expected) = &state.token else { return Ok(()) };
    let given = bearer(headers);
    if given == expected || state.db.user_by_token(given).ok().flatten().is_some() {
        Ok(())
    } else {
        Err(ServerError::Unauthorized)
    }
}

/// User dari token sesi; kalau server tanpa token, siapa pun boleh (single-user lokal).
fn session_user(state: &AppState, headers: &HeaderMap) -> Result<Option<db::UserRow>, ServerError> {
    let given = bearer(headers);
    if given.is_empty() {
        return match &state.token {
            Some(_) => Err(ServerError::Unauthorized),
            None => Ok(None),
        };
    }
    match state.db.user_by_token(given)? {
        Some(user) => Ok(Some(user)),
        None if state.token.as_deref() == Some(given) => Ok(None),
        None => Err(ServerError::Unauthorized),
    }
}

async fn health(State(state): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "ok": true,
        "protocol": discordo_protocol::PROTOCOL_VERSION,
        "last_seq": state.db.last_seq().unwrap_or(0),
    }))
}

// ------------------------------------------------------------- auth
#[derive(Debug, Deserialize)]
struct Creds {
    username: String,
    password: String,
}

#[derive(Debug, Serialize)]
struct UserOut {
    id: String,
    name: String,
}

#[derive(Debug, Serialize)]
struct AuthOk {
    token: String,
    user: UserOut,
}

fn check_creds(c: &Creds) -> Result<String, ServerError> {
    let name = c.username.trim().to_string();
    let ok_name = (3..=32).contains(&name.len())
        && name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-');
    if !ok_name {
        return Err(ServerError::BadRequest("username 3-32 karakter: huruf, angka, _ atau -"));
    }
    if c.password.len() < 8 {
        return Err(ServerError::BadRequest("password minimal 8 karakter"));
    }
    Ok(name)
}

async fn register(
    State(state): State<AppState>,
    Json(creds): Json<Creds>,
) -> Result<Json<AuthOk>, ServerError> {
    let name = check_creds(&creds)?;
    if state.db.user_by_name(&name)?.is_some() {
        return Err(ServerError::Conflict("username sudah dipakai"));
    }
    let hash = auth::hash(&creds.password).map_err(|_| ServerError::BadRequest("hash gagal"))?;
    let user = state.db.create_user(&name, &hash)?;
    let token = uuid::Uuid::new_v4().to_string();
    state.db.create_session(&token, &user.id)?;
    Ok(Json(AuthOk { token, user: UserOut { id: user.id, name: user.name } }))
}

async fn login(
    State(state): State<AppState>,
    Json(creds): Json<Creds>,
) -> Result<Json<AuthOk>, ServerError> {
    let name = creds.username.trim().to_string();
    let user = state
        .db
        .user_by_name(&name)?
        .ok_or(ServerError::Unauthorized)?;
    if !auth::verify(&creds.password, &user.pass_hash) {
        return Err(ServerError::Unauthorized);
    }
    let token = uuid::Uuid::new_v4().to_string();
    state.db.create_session(&token, &user.id)?;
    Ok(Json(AuthOk { token, user: UserOut { id: user.id, name: user.name } }))
}

// ---------------------------------------------------------- servers
#[derive(Debug, Serialize)]
struct ChannelOut {
    id: String,
    name: String,
    kind: String,
}

#[derive(Debug, Serialize)]
struct ServerOut {
    id: String,
    name: String,
    channels: Vec<ChannelOut>,
}

fn to_out(list: Vec<(db::ServerRow, Vec<db::ChannelRow>)>) -> Vec<ServerOut> {
    list.into_iter()
        .map(|(s, chans)| ServerOut {
            id: s.id,
            name: s.name,
            channels: chans
                .into_iter()
                .map(|c| ChannelOut { id: c.id, name: c.name, kind: c.kind })
                .collect(),
        })
        .collect()
}

async fn list_servers(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<ServerOut>>, ServerError> {
    let user = session_user(&state, &headers)?;
    let owner = user.map(|u| u.id).unwrap_or_else(|| "lokal".to_string());
    Ok(Json(to_out(state.db.servers_for(&owner)?)))
}

#[derive(Debug, Deserialize)]
struct NameBody {
    name: String,
}

async fn create_server(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<NameBody>,
) -> Result<(StatusCode, Json<ServerOut>), ServerError> {
    let user = session_user(&state, &headers)?;
    let name = body.name.trim();
    if name.is_empty() || name.len() > 64 {
        return Err(ServerError::BadRequest("nama server 1-64 karakter"));
    }
    let owner = user.map(|u| u.id).unwrap_or_else(|| "lokal".to_string());
    let server = state.db.create_server(&owner, name)?;
    let list = state.db.servers_for(&owner)?;
    let out = to_out(list).into_iter().find(|s| s.id == server.id);
    match out {
        Some(s) => Ok((StatusCode::CREATED, Json(s))),
        None => Err(ServerError::BadRequest("server hilang setelah dibuat")),
    }
}

/// Role user di server pemilik channel. `Some("owner")` saat auth dimatikan.
fn channel_role(
    state: &AppState,
    headers: &HeaderMap,
    channel_id: &str,
) -> Result<Option<String>, ServerError> {
    let Some(user) = session_user(state, headers)? else {
        return Ok(Some("owner".to_string()));
    };
    match state.db.channel_server(channel_id)? {
        // DM / channel lama: cukup login.
        None => Ok(Some("member".to_string())),
        Some(server_id) => Ok(state.db.member_role(&server_id, &user.id)?),
    }
}

fn is_admin(role: &str) -> bool {
    role == "owner" || role == "admin"
}

#[derive(Debug, Serialize)]
struct MemberOut {
    id: String,
    name: String,
    role: String,
}

#[derive(Debug, Deserialize)]
struct MemberBody {
    username: String,
    role: Option<String>,
}

/// `GET /servers/{id}/members` daftar anggota + role.
async fn list_members(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(server_id): Path<String>,
) -> Result<Json<Vec<MemberOut>>, ServerError> {
    let Some(user) = session_user(&state, &headers)? else {
        return Ok(Json(Vec::new()));
    };
    if state.db.member_role(&server_id, &user.id)?.is_none() {
        return Err(ServerError::Forbidden);
    }
    let list = state
        .db
        .members(&server_id)?
        .into_iter()
        .map(|(id, name, role)| MemberOut { id, name, role })
        .collect();
    Ok(Json(list))
}

/// `POST /servers/{id}/members` tambah anggota (`role` admin butuh owner).
async fn add_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(server_id): Path<String>,
    Json(body): Json<MemberBody>,
) -> Result<(StatusCode, Json<MemberOut>), ServerError> {
    let Some(user) = session_user(&state, &headers)? else {
        return Err(ServerError::Unauthorized);
    };
    let actor = state.db.member_role(&server_id, &user.id)?.unwrap_or_default();
    if !is_admin(&actor) {
        return Err(ServerError::Forbidden);
    }
    let role = body.role.unwrap_or_else(|| "member".to_string());
    if role != "member" && role != "admin" {
        return Err(ServerError::BadRequest("role harus member atau admin"));
    }
    if role == "admin" && actor != "owner" {
        return Err(ServerError::Forbidden);
    }
    let target = state
        .db
        .user_by_name(body.username.trim())?
        .ok_or(ServerError::NotFound)?;
    state.db.add_member(&server_id, &target.id, &role)?;
    Ok((
        StatusCode::CREATED,
        Json(MemberOut { id: target.id, name: target.name, role }),
    ))
}

/// `DELETE /servers/{id}/members/{username}` keluarkan anggota.
async fn remove_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((server_id, username)): Path<(String, String)>,
) -> Result<StatusCode, ServerError> {
    let Some(user) = session_user(&state, &headers)? else {
        return Err(ServerError::Unauthorized);
    };
    let actor = state.db.member_role(&server_id, &user.id)?.unwrap_or_default();
    if !is_admin(&actor) {
        return Err(ServerError::Forbidden);
    }
    let target = state
        .db
        .user_by_name(username.trim())?
        .ok_or(ServerError::NotFound)?;
    if target.id == user.id {
        return Err(ServerError::BadRequest("tidak bisa mengeluarkan diri sendiri"));
    }
    let target_role = state.db.member_role(&server_id, &target.id)?;
    match target_role.as_deref() {
        Some("owner") => Err(ServerError::Forbidden),
        Some("admin") if actor != "owner" => Err(ServerError::Forbidden),
        Some(_) => {
            state.db.remove_member(&server_id, &target.id)?;
            Ok(StatusCode::NO_CONTENT)
        }
        None => Err(ServerError::NotFound),
    }
}

async fn create_channel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(server_id): Path<String>,
    Json(body): Json<NameBody>,
) -> Result<(StatusCode, Json<ChannelOut>), ServerError> {
    let role = match session_user(&state, &headers)? {
        Some(user) => state.db.member_role(&server_id, &user.id)?.unwrap_or_default(),
        None => "owner".to_string(),
    };
    if !is_admin(&role) {
        return Err(ServerError::Forbidden);
    }
    let name = body.name.trim();
    if name.is_empty() || name.len() > 64 {
        return Err(ServerError::BadRequest("nama channel 1-64 karakter"));
    }
    let channel = state.db.create_channel(&server_id, name, "text")?;
    Ok((
        StatusCode::CREATED,
        Json(ChannelOut { id: channel.id, name: channel.name, kind: channel.kind }),
    ))
}

// ------------------------------------------------------- E2EE keys & DM
#[derive(Debug, Deserialize)]
struct KeyBody {
    public_key: String,
}

#[derive(Debug, Deserialize)]
struct DmBody {
    username: String,
}

#[derive(Debug, Serialize)]
struct DmOut {
    id: String,
    peer: UserOut,
    #[serde(skip_serializing_if = "Option::is_none")]
    public_key: Option<String>,
}

/// `POST /keys` simpan public key X25519 milik user yang login.
async fn put_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<KeyBody>,
) -> Result<StatusCode, ServerError> {
    let user = session_user(&state, &headers)?.ok_or(ServerError::Unauthorized)?;
    let key = body.public_key.trim().to_ascii_lowercase();
    if key.len() != 64 || !key.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(ServerError::BadRequest("public key harus 64 karakter hex"));
    }
    state.db.set_key(&user.id, &key)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /users/{name}/key` public key lawan bicara (untuk segel DM).
async fn get_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Result<Json<serde_json::Value>, ServerError> {
    authorized(&state, &headers)?;
    let user = state
        .db
        .user_by_name(name.trim())?
        .ok_or(ServerError::BadRequest("user tidak ada"))?;
    let key = state
        .db
        .key_of(&user.id)?
        .ok_or(ServerError::BadRequest("user belum punya public key"))?;
    Ok(Json(serde_json::json!({ "username": user.name, "public_key": key })))
}

fn dm_out(state: &AppState, id: String, peer: db::UserRow) -> DmOut {
    DmOut {
        id,
        public_key: state.db.key_of(&peer.id).ok().flatten(),
        peer: UserOut { id: peer.id, name: peer.name },
    }
}

/// `POST /dm` buka (atau ambil) DM dengan username lain.
async fn open_dm(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<DmBody>,
) -> Result<(StatusCode, Json<DmOut>), ServerError> {
    let me = session_user(&state, &headers)?.ok_or(ServerError::Unauthorized)?;
    let peer = state
        .db
        .user_by_name(body.username.trim())?
        .ok_or(ServerError::BadRequest("user tidak ada"))?;
    if peer.id == me.id {
        return Err(ServerError::BadRequest("tidak bisa DM diri sendiri"));
    }
    let id = state.db.open_dm(&me.id, &peer.id)?;
    Ok((StatusCode::CREATED, Json(dm_out(&state, id, peer))))
}

/// `GET /dm` daftar DM milik user yang login.
async fn list_dms(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<DmOut>>, ServerError> {
    let me = session_user(&state, &headers)?.ok_or(ServerError::Unauthorized)?;
    let rows = state.db.dms_for(&me.id)?;
    Ok(Json(rows.into_iter().map(|(id, peer)| dm_out(&state, id, peer)).collect()))
}

// ------------------------------------------------------------ upload
fn store_upload(
    state: &AppState,
    original: &str,
    mime: &str,
    body: &[u8],
) -> Result<Json<serde_json::Value>, ServerError> {
    if body.is_empty() || body.len() > 8 * 1024 * 1024 {
        return Err(ServerError::BadRequest("ukuran file 1 B - 8 MB"));
    }
    let ext: String = original
        .rsplit('.')
        .next()
        .filter(|e| e.len() <= 8 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or("bin")
        .to_lowercase();
    let name = format!("{}.{}", uuid::Uuid::new_v4().simple(), ext);
    state.db.save_file(&name, mime, body)?;
    Ok(Json(serde_json::json!({
        "url": format!("/files/{name}"),
        "mime": mime,
        "size": body.len(),
    })))
}

/// Menerima `multipart/form-data` (field `file`) atau badan mentah +
/// `X-Filename` (klien Rust memakai jalur kedua: tanpa boundary).
async fn upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    req: HttpRequest,
) -> Result<Json<serde_json::Value>, ServerError> {
    authorized(&state, &headers)?;
    let mime = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();

    if mime.starts_with("multipart/form-data") {
        let mut multipart = Multipart::from_request(req, &state)
            .await
            .map_err(|_| ServerError::BadRequest("multipart rusak"))?;
        while let Some(field) = multipart
            .next_field()
            .await
            .map_err(|_| ServerError::BadRequest("multipart rusak"))?
        {
            if field.name() != Some("file") {
                continue;
            }
            let field_mime = field
                .content_type()
                .map(|m| m.to_string())
                .unwrap_or_else(|| "application/octet-stream".to_string());
            let original = field.file_name().unwrap_or("file").to_string();
            let body = field
                .bytes()
                .await
                .map_err(|_| ServerError::BadRequest("gagal baca file"))?;
            return store_upload(&state, &original, &field_mime, &body);
        }
        return Err(ServerError::BadRequest("field 'file' tidak ditemukan"));
    }

    let original = headers
        .get("x-filename")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("file")
        .to_string();
    let body = axum::body::to_bytes(req.into_body(), 8 * 1024 * 1024)
        .await
        .map_err(|_| ServerError::BadRequest("gagal baca file"))?;
    store_upload(&state, &original, &mime, &body)
}

async fn serve_file(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<Response, ServerError> {
    match state.db.get_file(&name)? {
        Some((mime, body)) => Ok(Response::builder()
            .header(header::CONTENT_TYPE, mime)
            .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
            .body(Body::from(body))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())),
        None => Err(ServerError::BadRequest("file tidak ada")),
    }
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    #[serde(default)]
    since: i64,
}

async fn list_messages(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(channel_id): Path<String>,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<WireMessage>>, ServerError> {
    authorized(&state, &headers)?;
    Ok(Json(state.db.list(&channel_id, q.since)?))
}

#[derive(Debug, Deserialize)]
struct PostBody {
    #[serde(default)]
    content: String,
    /// Path hasil `POST /upload` (`/files/x.png`).
    #[serde(default)]
    attachment: Option<String>,
    #[serde(default)]
    author: Option<Author>,
}

#[derive(Debug, Serialize)]
struct PostResponse {
    message: WireMessage,
}

async fn post_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(channel_id): Path<String>,
    Json(body): Json<PostBody>,
) -> Result<(StatusCode, Json<PostResponse>), ServerError> {
    authorized(&state, &headers)?;
    // Penulis = user sesi; body.author hanya untuk klien tanpa login.
    let author = match session_user(&state, &headers)? {
        Some(u) => Author { id: u.id, name: u.name },
        None => body.author.unwrap_or(Author { id: "u-anon".into(), name: "Anonim".into() }),
    };
    let attachment = body.attachment.as_deref().map(str::trim).filter(|a| {
        a.starts_with("/files/") && a.len() <= 256 && !a.contains("..")
    });
    let message = state.store(&channel_id, &author, &body.content, attachment)?;
    Ok((StatusCode::CREATED, Json(PostResponse { message })))
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
    #[serde(default)]
    limit: Option<usize>,
}

/// `GET /search?q=halo` cari isi pesan di semua channel.
async fn search_messages(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<SearchQuery>,
) -> Result<Json<Vec<WireMessage>>, ServerError> {
    authorized(&state, &headers)?;
    let q = params.q.trim();
    if q.len() < 2 {
        return Ok(Json(Vec::new()));
    }
    let limit = params.limit.unwrap_or(50).clamp(1, 100);
    Ok(Json(state.db.search(q, limit)?))
}

/// `POST /channels/{id}/typing` menyiarkan indikator "sedang mengetik".
async fn typing(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(channel_id): Path<String>,
) -> Result<StatusCode, ServerError> {
    authorized(&state, &headers)?;
    let who = match session_user(&state, &headers)? {
        Some(u) => Author { id: u.id, name: u.name },
        None => Author { id: "u-anon".into(), name: "Anonim".into() },
    };
    let _ = state.events.send(Event::Typing { channel_id, author: who });
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /channels/{id}/pins` id pesan yang di-pin.
async fn list_pins(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(channel_id): Path<String>,
) -> Result<Json<Vec<String>>, ServerError> {
    authorized(&state, &headers)?;
    Ok(Json(state.db.pins(&channel_id)?))
}

/// `POST /channels/{id}/pins/{msg}` pin/lepas pin (`{"pinned":false}` untuk lepas).
async fn toggle_pin(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((channel_id, message_id)): Path<(String, String)>,
    body: Option<Json<serde_json::Value>>,
) -> Result<StatusCode, ServerError> {
    authorized(&state, &headers)?;
    if channel_role(&state, &headers, &channel_id)?.is_none() {
        return Err(ServerError::Forbidden);
    }
    let pinned = body
        .and_then(|Json(value)| value.get("pinned").and_then(|v| v.as_bool()))
        .unwrap_or(true);
    if !state.db.set_pinned(&channel_id, &message_id, pinned)? {
        return Err(ServerError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /channels/{id}/messages/{msg}` hapus pesan milik sendiri.
async fn delete_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((channel_id, message_id)): Path<(String, String)>,
) -> Result<StatusCode, ServerError> {
    authorized(&state, &headers)?;
    let Some(user) = session_user(&state, &headers)? else {
        return Err(ServerError::Unauthorized);
    };
    let author = state
        .db
        .message_author(&channel_id, &message_id)?
        .ok_or(ServerError::NotFound)?;
    if author != user.id {
        let role = channel_role(&state, &headers, &channel_id)?.unwrap_or_default();
        if !is_admin(&role) {
            return Err(ServerError::Forbidden);
        }
    }
    if state.db.delete_message(&channel_id, &message_id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ServerError::NotFound)
    }
}

#[derive(serde::Deserialize)]
struct VoiceQuery {
    channel: String,
}

/// `GET /voice/token?channel=` kredensial LiveKit; 503 kalau belum disetel.
async fn voice_token(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<VoiceQuery>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let Some(user) = session_user(&state, &headers)? else {
        return Err(ServerError::Unauthorized);
    };
    let room = query.channel.trim();
    if room.is_empty() {
        return Err(ServerError::BadRequest("channel wajib diisi"));
    }
    let Some(livekit) = livekit::LiveKit::from_env() else {
        return Err(ServerError::Unavailable(
            "voice belum dikonfigurasi di server (DISCORDO_LIVEKIT_*)",
        ));
    };
    let token = livekit.token(room, &user.name, 3600)?;
    Ok(Json(serde_json::json!({ "url": livekit.url, "token": token })))
}

/// `GET /presence` daftar user dengan socket WS terbuka.
async fn presence(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Author>>, ServerError> {
    authorized(&state, &headers)?;
    Ok(Json(state.online_users()))
}

async fn ws_upgrade(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let mut events = state.events.subscribe();
    let (mut sink, mut stream) = socket.split();
    let mut author: Option<Author> = None;

    loop {
        tokio::select! {
            incoming = stream.next() => {
                let Some(Ok(frame)) = incoming else { break };
                let text = match frame {
                    WsMessage::Text(t) => t,
                    WsMessage::Close(_) => break,
                    _ => continue,
                };
                let reply = match discordo_protocol::decode_line::<Request>(text.as_bytes()) {
                    Ok(req) => match req {
                        Request::Hello { version, author: who } => {
                            if version != discordo_protocol::PROTOCOL_VERSION {
                                Event::Error {
                                    code: "version".into(),
                                    message: format!("butuh versi {}", discordo_protocol::PROTOCOL_VERSION),
                                }
                            } else {
                                if state.set_presence(&who, true) {
                                    let _ = state.events.send(Event::Presence { user: who.clone(), online: true });
                                }
                                author = Some(who);
                                Event::Welcome { version: discordo_protocol::PROTOCOL_VERSION, seq: state.db.last_seq().unwrap_or(0) }
                            }
                        }
                        Request::Ping => Event::Pong,
                        Request::Fetch { channel_id, since } => match state.db.list(&channel_id, since) {
                            Ok(messages) => Event::History { channel_id, messages },
                            Err(e) => Event::Error { code: "db".into(), message: e.to_string() },
                        },
                        Request::Typing { channel_id } => {
                            let who = author.clone().unwrap_or(Author { id: "u-anon".into(), name: "Anonim".into() });
                            let _ = state.events.send(Event::Typing { channel_id, author: who });
                            Event::Pong
                        }
                        Request::Send { channel_id, content } => {
                            let who = author.clone().unwrap_or(Author { id: "u-anon".into(), name: "Anonim".into() });
                            match state.store(&channel_id, &who, &content, None) {
                                // Broadcast sudah mengirim `Message` ke semua klien; balas ack ringan.
                                Ok(_) => Event::Pong,
                                Err(e) => Event::Error { code: "store".into(), message: e.to_string() },
                            }
                        }
                    },
                    Err(e) => Event::Error { code: "protocol".into(), message: e.to_string() },
                };
                if let Ok(bytes) = encode(&reply) {
                    if sink.send(WsMessage::Text(String::from_utf8_lossy(&bytes).to_string().into())).await.is_err() {
                        break;
                    }
                }
            }
            event = events.recv() => {
                let Ok(event) = event else { continue };
                if let Ok(bytes) = encode(&event) {
                    if sink.send(WsMessage::Text(String::from_utf8_lossy(&bytes).to_string().into())).await.is_err() {
                        break;
                    }
                }
            }
        }
    }

    // Socket tertutup: lepas presence kalau ini socket terakhir milik user.
    if let Some(who) = author {
        if state.set_presence(&who, false) {
            let _ = state.events.send(Event::Presence { user: who, online: false });
        }
    }
}

#[cfg(feature = "p2p")]
async fn p2p_ticket() -> Result<Json<serde_json::Value>, ServerError> {
    let ticket = p2p::local_ticket().ok_or(ServerError::NoP2p)?;
    Ok(Json(serde_json::json!({ "ticket": ticket })))
}

#[derive(Deserialize)]
struct JoinBody {
    ticket: String,
    channel_id: String,
    #[serde(default)]
    since: i64,
}

/// Ambil riwayat dari peer lewat ticket; klien yang menggabungkan ke state-nya.
#[cfg(feature = "p2p")]
async fn p2p_join(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<JoinBody>,
) -> Result<Json<serde_json::Value>, ServerError> {
    authorized(&state, &headers)?;
    let messages = p2p::fetch_from_ticket(&body.ticket, &body.channel_id, body.since)
        .await
        .map_err(|e| ServerError::Peer(e.to_string()))?;
    Ok(Json(serde_json::json!({
        "channel_id": body.channel_id,
        "count": messages.len(),
        "messages": messages,
    })))
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Jalankan server HTTP/WS sampai `shutdown` selesai.
pub async fn serve(addr: &str, state: AppState) -> Result<(), Box<dyn std::error::Error>> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let app = router(state);
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
