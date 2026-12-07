//! Wire protocol Discordo.
//!
//! Satu jenis frame untuk semua transport: JSON line-delimited
//! (`encode` menambahkan `\n`, `decode_line` menerima satu baris).
//! Dipakai oleh WebSocket (Axum) dan oleh protokol iroh (P2P offline).

use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u16 = 1;
pub const ALPN: &[u8] = b"discordo/p2p/1";

#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("frame kosong")]
    Empty,
    #[error("versi protokol tidak cocok: {0} != {PROTOCOL_VERSION}")]
    Version(u16),
}

pub type Result<T> = std::result::Result<T, ProtocolError>;

/// Permintaan klien. `seq` 0 = minta semua riwayat yang tersimpan.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Request {
    Hello { version: u16, author: Author },
    Fetch { channel_id: String, since: i64 },
    Send { channel_id: String, content: String },
    /// Klien sedang mengetik di channel ini (tidak disimpan).
    Typing { channel_id: String },
    Ping,
}

/// Jawaban/event server.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Response {
    Welcome { version: u16, seq: i64 },
    History { channel_id: String, messages: Vec<WireMessage> },
    Message { message: WireMessage },
    /// Ada yang mengetik; klien menampilkannya sebentar lalu membuang.
    Typing { channel_id: String, author: Author },
    /// Seseorang online/offline (dari socket WS).
    Presence { user: Author, online: bool },
    Pong,
    Error { code: String, message: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Author {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WireMessage {
    pub seq: i64,
    pub id: String,
    pub channel_id: String,
    pub author: Author,
    pub content: String,
    /// Path lampiran relatif server (`/files/x.png`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<String>,
    pub sent_at: i64,
}

pub fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

pub fn decode_line<T: for<'de> Deserialize<'de>>(line: &[u8]) -> Result<T> {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    if line.is_empty() {
        return Err(ProtocolError::Empty);
    }
    Ok(serde_json::from_slice(line)?)
}

impl Request {
    pub fn check_version(&self) -> Result<()> {
        match self {
            Request::Hello { version, .. } if *version != PROTOCOL_VERSION => {
                Err(ProtocolError::Version(*version))
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn author() -> Author {
        Author { id: "u-me".into(), name: "Wildan".into() }
    }

    #[test]
    fn request_roundtrip_is_one_line() {
        let req = Request::Send { channel_id: "c-hq-general".into(), content: "halo\nbaris dua".into() };
        let bytes = encode(&req).unwrap();
        assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 1, "harus tepat satu newline");
        assert_eq!(decode_line::<Request>(&bytes).unwrap(), req);
    }

    #[test]
    fn response_roundtrip() {
        let msg = WireMessage {
            seq: 7,
            id: "m-7".into(),
            channel_id: "c-hq-general".into(),
            author: author(),
            content: "hai".into(),
            attachment: None,
            sent_at: 1_700_000_000_000,
        };
        let res = Response::History { channel_id: "c-hq-general".into(), messages: vec![msg.clone()] };
        assert_eq!(decode_line::<Response>(&encode(&res).unwrap()).unwrap(), res);
        let single = Response::Message { message: msg };
        assert_eq!(decode_line::<Response>(&encode(&single).unwrap()).unwrap(), single);
    }

    #[test]
    fn rejects_empty_and_old_version() {
        assert!(matches!(decode_line::<Request>(b"\n"), Err(ProtocolError::Empty)));
        let hello = Request::Hello { version: 0, author: author() };
        assert!(matches!(hello.check_version(), Err(ProtocolError::Version(0))));
    }
}
