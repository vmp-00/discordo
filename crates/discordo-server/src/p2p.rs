//! Mode P2P offline: node iroh (QUIC, dial by public key) yang melayani sinkronisasi
//! pesan tanpa server HTTP dan tanpa relay/DNS.
//!
//! Ticket berformat `"<public-key>@<ip>:<port>"`; `ip` adalah alamat yang bisa
//! dijangkau peer (LAN), bukan `0.0.0.0` hasil `bound_sockets()`.

use crate::AppState;
use discordo_protocol::{decode_line, encode, Request, Response as Event};
use iroh::{
    endpoint::{presets, Connection, RelayMode},
    protocol::{AcceptError, ProtocolHandler, Router},
    Endpoint, EndpointAddr, PublicKey,
};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::str::FromStr;
use std::sync::OnceLock;
use tokio::io::{AsyncBufReadExt, BufReader};

static ENDPOINT: OnceLock<Endpoint> = OnceLock::new();
static ROUTER: OnceLock<Router> = OnceLock::new();
static TICKET: OnceLock<String> = OnceLock::new();

/// Endpoint offline: tanpa relay, tanpa address lookup, tanpa DNS.
pub async fn bind() -> Result<Endpoint, Box<dyn std::error::Error>> {
    Ok(Endpoint::builder(presets::Minimal)
        .alpns(vec![discordo_protocol::ALPN.to_vec()])
        .relay_mode(RelayMode::Disabled)
        .bind()
        .await?)
}

pub fn serve(endpoint: Endpoint, state: AppState) -> Router {
    Router::builder(endpoint).accept(discordo_protocol::ALPN, SyncHandler { state }).spawn()
}

/// `id@ip:port`. `bound_sockets()` melaporkan `0.0.0.0`, yang tidak bisa di-dial.
pub fn ticket(endpoint: &Endpoint) -> String {
    let sock = endpoint
        .bound_sockets()
        .into_iter()
        .find(|s| s.is_ipv4())
        .unwrap_or_else(|| SocketAddr::from((Ipv4Addr::LOCALHOST, 0)));
    let ip = if sock.ip().is_unspecified() { IpAddr::V4(Ipv4Addr::LOCALHOST) } else { sock.ip() };
    ticket_with(endpoint, ip)
}

/// Ticket dengan IP tertentu (mis. IP LAN mesin ini, untuk diakses mesin lain).
pub fn ticket_with(endpoint: &Endpoint, ip: IpAddr) -> String {
    let port = endpoint
        .bound_sockets()
        .into_iter()
        .find(|s| s.is_ipv4())
        .map(|s| s.port())
        .unwrap_or(0);
    format!("{}@{}", endpoint.id(), SocketAddr::new(ip, port))
}

fn parse_ticket(ticket: &str) -> Result<EndpointAddr, Box<dyn std::error::Error>> {
    let (id, addr) = ticket.split_once('@').ok_or("ticket harus format id@ip:port")?;
    let id = PublicKey::from_str(id)?;
    let addr: SocketAddr = addr.parse()?;
    Ok(EndpointAddr::new(id).with_ip_addr(addr))
}

/// Jalankan node P2P global; kembalikan ticket untuk dibagikan.
pub async fn spawn(state: AppState) -> Result<String, Box<dyn std::error::Error>> {
    let endpoint = bind().await?;
    let ticket = ticket(&endpoint);
    let router = serve(endpoint.clone(), state);
    let _ = ENDPOINT.set(endpoint);
    let _ = ROUTER.set(router);
    let _ = TICKET.set(ticket.clone());
    Ok(ticket)
}

pub fn local_ticket() -> Option<String> {
    TICKET.get().cloned()
}

struct SyncHandler {
    state: AppState,
}

impl std::fmt::Debug for SyncHandler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SyncHandler")
    }
}

impl ProtocolHandler for SyncHandler {
    async fn accept(&self, connection: Connection) -> Result<(), AcceptError> {
        let (mut send, recv) = connection.accept_bi().await?;
        let mut lines = BufReader::new(recv).lines();

        while let Some(line) = lines.next_line().await? {
            let reply = match decode_line::<Request>(line.as_bytes()) {
                Ok(Request::Ping) => Event::Pong,
                Ok(Request::Fetch { channel_id, since }) => match self.state.db.list(&channel_id, since) {
                    Ok(messages) => Event::History { channel_id, messages },
                    Err(e) => Event::Error { code: "db".into(), message: e.to_string() },
                },
                Ok(Request::Typing { .. }) => Event::Pong,
                Ok(Request::Send { channel_id, content }) => {
                    let who = discordo_protocol::Author { id: "u-p2p".into(), name: "Peer".into() };
                    match self.state.store(&channel_id, &who, &content, None) {
                        Ok(message) => Event::Message { message },
                        Err(e) => Event::Error { code: "store".into(), message: e.to_string() },
                    }
                }
                Ok(Request::Hello { version, .. }) if version != discordo_protocol::PROTOCOL_VERSION => {
                    Event::Error { code: "version".into(), message: "versi protokol beda".into() }
                }
                Ok(Request::Hello { .. }) => Event::Welcome {
                    version: discordo_protocol::PROTOCOL_VERSION,
                    seq: self.state.db.last_seq().unwrap_or(0),
                },
                Err(e) => Event::Error { code: "protocol".into(), message: e.to_string() },
            };
            let Ok(bytes) = encode(&reply) else { break };
            if send.write_all(&bytes).await.is_err() {
                break;
            }
        }
        send.finish()?;
        connection.closed().await;
        Ok(())
    }
}

/// Ambil riwayat dari peer lewat ticket (P2P, tanpa server).
pub async fn fetch_from_ticket(
    ticket: &str,
    channel_id: &str,
    since: i64,
) -> Result<Vec<discordo_protocol::WireMessage>, Box<dyn std::error::Error>> {
    let endpoint = match ENDPOINT.get() {
        Some(ep) => ep.clone(),
        None => {
            let ep = bind().await?;
            let _ = ENDPOINT.set(ep.clone());
            ep
        }
    };
    fetch_with(&endpoint, ticket, channel_id, since).await
}

pub async fn fetch_with(
    endpoint: &Endpoint,
    ticket: &str,
    channel_id: &str,
    since: i64,
) -> Result<Vec<discordo_protocol::WireMessage>, Box<dyn std::error::Error>> {
    let addr = parse_ticket(ticket)?;
    let conn = endpoint.connect(addr, discordo_protocol::ALPN).await?;
    let (mut send, recv) = conn.open_bi().await?;

    let hello = Request::Hello {
        version: discordo_protocol::PROTOCOL_VERSION,
        author: discordo_protocol::Author { id: "u-me".into(), name: "Wildan".into() },
    };
    send.write_all(&encode(&hello)?).await?;
    send.write_all(&encode(&Request::Fetch { channel_id: channel_id.to_string(), since })?).await?;

    let mut lines = BufReader::new(recv).lines();
    let mut out = Vec::new();
    while let Some(line) = lines.next_line().await? {
        match decode_line::<Event>(line.as_bytes())? {
            Event::History { messages, .. } => {
                out = messages;
                break;
            }
            Event::Error { code, message } => return Err(format!("peer error {code}: {message}").into()),
            _ => {}
        }
    }
    conn.close(0u32.into(), b"done");
    Ok(out)
}
