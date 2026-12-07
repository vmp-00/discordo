//! Server Discordo: REST + WebSocket (Axum) di atas SQLite.
//!
//! ```bash
//! DISCORDO_ADDR=127.0.0.1:8080 DISCORDO_DB=discordo.db cargo run -p discordo-server
//! ```
//! Set `DISCORDO_TOKEN` untuk mewajibkan `Authorization: Bearer <token>`.

pub mod db;

#[cfg(feature = "p2p")]
pub mod p2p;

use axum::{
    extract::{
        ws::{Message as WsMessage, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use discordo_protocol::{encode, Author, Request, Response as Event, WireMessage};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;

pub use db::{Db, DbError};

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Db>,
    pub events: broadcast::Sender<Event>,
    pub token: Option<String>,
}

impl AppState {
    pub fn new(db: Db, token: Option<String>) -> Self {
        let (events, _) = broadcast::channel(256);
        Self { db: Arc::new(db), events, token }
    }

    pub fn store(&self, channel_id: &str, author: &Author, content: &str) -> Result<WireMessage, ServerError> {
        let content = content.trim();
        if content.is_empty() {
            return Err(ServerError::BadRequest("content kosong"));
        }
        if content.len() > 4_000 {
            return Err(ServerError::BadRequest("content terlalu panjang"));
        }
        let now = now_ms();
        let msg = self.db.insert(channel_id, author, content, now)?;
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
    #[error("tidak ada peer P2P aktif")]
    NoP2p,
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let code = match self {
            ServerError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ServerError::Unauthorized => StatusCode::UNAUTHORIZED,
            ServerError::NoP2p => StatusCode::SERVICE_UNAVAILABLE,
            ServerError::Db(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (code, Json(serde_json::json!({ "error": self.to_string() }))).into_response()
    }
}

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .route("/channels/{channel_id}/messages", get(list_messages).post(post_message))
        .route("/ws", get(ws_upgrade));

    #[cfg(feature = "p2p")]
    let api = api.route("/p2p/ticket", get(p2p_ticket));

    api.with_state(state)
}

fn authorized(state: &AppState, headers: &HeaderMap) -> Result<(), ServerError> {
    let Some(expected) = &state.token else { return Ok(()) };
    let given = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or_default();
    if given == expected {
        Ok(())
    } else {
        Err(ServerError::Unauthorized)
    }
}

async fn health(State(state): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "ok": true,
        "protocol": discordo_protocol::PROTOCOL_VERSION,
        "last_seq": state.db.last_seq().unwrap_or(0),
    }))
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
    content: String,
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
    let author = body.author.unwrap_or(Author { id: "u-anon".into(), name: "Anonim".into() });
    let message = state.store(&channel_id, &author, &body.content)?;
    Ok((StatusCode::CREATED, Json(PostResponse { message })))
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
                                author = Some(who);
                                Event::Welcome { version: discordo_protocol::PROTOCOL_VERSION, seq: state.db.last_seq().unwrap_or(0) }
                            }
                        }
                        Request::Ping => Event::Pong,
                        Request::Fetch { channel_id, since } => match state.db.list(&channel_id, since) {
                            Ok(messages) => Event::History { channel_id, messages },
                            Err(e) => Event::Error { code: "db".into(), message: e.to_string() },
                        },
                        Request::Send { channel_id, content } => {
                            let who = author.clone().unwrap_or(Author { id: "u-anon".into(), name: "Anonim".into() });
                            match state.store(&channel_id, &who, &content) {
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
}

#[cfg(feature = "p2p")]
async fn p2p_ticket() -> Result<Json<serde_json::Value>, ServerError> {
    let ticket = p2p::local_ticket().ok_or(ServerError::NoP2p)?;
    Ok(Json(serde_json::json!({ "ticket": ticket })))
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
