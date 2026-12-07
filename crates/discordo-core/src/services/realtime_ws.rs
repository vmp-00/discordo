//! Supabase Realtime (Phoenix channels) — `postgres_changes`.
//!
//! Protokolnya sederhana: kirim `phx_join` ke topic `realtime:<schema>`,
//! lalu terima frame `postgres_changes` setiap ada INSERT/UPDATE/DELETE.
//! Heartbeat dikirim tiap 25 detik supaya koneksi tidak diputus.
//!
//! Fungsi payload/parse murni (bisa dites tanpa jaringan). `subscribe` native
//! butuh feature `native-net`; versi web digarap di `discordo-ffi` (Phase 2)
//! karena butuh jembatan JS, bukan `web-sys` di core.

use crate::error::{DiscordoError, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChangeEvent {
    pub event_type: String,
    pub table: String,
    pub new: Option<serde_json::Value>,
    pub old: Option<serde_json::Value>,
}

pub fn realtime_url(base: &str, anon_key: &str) -> String {
    let host = base
        .replace("https://", "wss://")
        .replace("http://", "ws://");
    format!(
        "{}/realtime/v1/websocket?apikey={}&vsn=1.0.0",
        host.trim_end_matches('/'),
        anon_key
    )
}

/// Payload `phx_join` untuk satu tabel.
pub fn join_payload(topic: &str, table: &str, schema: &str) -> serde_json::Value {
    serde_json::json!({
        "topic": topic,
        "event": "phx_join",
        "payload": {
            "config": {
                "broadcast": { "ack": false, "self": false },
                "presence": { "key": "" },
                "postgres_changes": [
                    { "event": "*", "schema": schema, "table": table }
                ]
            },
            "access_token": null
        },
        "ref": null,
        "join_ref": null,
    })
}

pub fn heartbeat_payload(topic: &str, reference: u64) -> serde_json::Value {
    serde_json::json!({
        "topic": topic,
        "event": "heartbeat",
        "payload": {},
        "ref": reference.to_string(),
    })
}

/// Ambil event `postgres_changes` dari frame mentah.
pub fn parse_change(raw: &str) -> Option<ChangeEvent> {
    let v: serde_json::Value = serde_json::from_str(raw).ok()?;
    if v.get("event")?.as_str()? != "postgres_changes" {
        return None;
    }
    let payload = v.get("payload")?;
    Some(ChangeEvent {
        event_type: payload.get("eventType")?.as_str()?.to_string(),
        table: payload.get("table")?.as_str()?.to_string(),
        new: payload.get("new").cloned(),
        old: payload.get("old").cloned(),
    })
}

// ---------------- native: tokio-tungstenite ----------------
#[cfg(all(feature = "native-net", not(target_arch = "wasm32")))]
pub async fn subscribe(
    base: &str,
    anon_key: &str,
    tables: &[&str],
    on_change: impl Fn(ChangeEvent) + Send + 'static,
) -> Result<()> {
    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message;

    let url = realtime_url(base, anon_key);
    let (mut ws, _) = tokio_tungstenite::connect_async(&url)
        .await
        .map_err(|e| DiscordoError::Transport(format!("ws gagal: {e}")))?;

    let mut reference = 1u64;
    for table in tables {
        let topic = format!("realtime:public:{}", table);
        ws.send(Message::Text(join_payload(&topic, table, "public").to_string()))
            .await
            .map_err(|e| DiscordoError::Transport(format!("join gagal: {e}")))?;
        reference += 1;
    }

    let mut ticker = tokio::time::interval(std::time::Duration::from_secs(25));
    loop {
        tokio::select! {
            _ = ticker.tick() => {
                for table in tables {
                    let topic = format!("realtime:public:{}", table);
                    ws.send(Message::Text(
                        heartbeat_payload(&topic, reference).to_string()
                    )).await
                        .map_err(|e| DiscordoError::Transport(format!("heartbeat gagal: {e}")))?;
                    reference += 1;
                }
            }
            msg = ws.next() => {
                match msg {
                    Some(Ok(Message::Text(text))) => {
                        if let Some(change) = parse_change(&text) {
                            on_change(change);
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        let _ = ws.send(Message::Pong(payload)).await;
                    }
                    Some(Ok(Message::Close(_))) | None => return Ok(()),
                    Some(Err(e)) => return Err(DiscordoError::Transport(format!("ws error: {e}"))),
                    _ => {}
                }
            }
        }
    }
}

#[cfg(not(all(feature = "native-net", not(target_arch = "wasm32"))))]
pub async fn subscribe(
    _base: &str,
    _anon_key: &str,
    _tables: &[&str],
    _on_change: impl Fn(ChangeEvent) + Send + 'static,
) -> Result<()> {
    Err(DiscordoError::TransportDisabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_ws_url() {
        assert_eq!(
            realtime_url("https://abc.supabase.co", "key"),
            "wss://abc.supabase.co/realtime/v1/websocket?apikey=key&vsn=1.0.0"
        );
    }

    #[test]
    fn parses_postgres_change() {
        let raw = r#"{"event":"postgres_changes","payload":{"eventType":"INSERT","table":"messages","new":{"id":"1"},"old":{}}}"#;
        let change = parse_change(raw).expect("harus parse");
        assert_eq!(change.table, "messages");
        assert_eq!(change.event_type, "INSERT");
    }

    #[test]
    fn ignores_other_events() {
        assert!(parse_change(r#"{"event":"phx_reply"}"#).is_none());
    }

    #[test]
    fn join_payload_targets_one_table() {
        let p = join_payload("realtime:public:messages", "messages", "public");
        assert_eq!(p["event"], "phx_join");
        assert_eq!(p["payload"]["config"]["postgres_changes"][0]["table"], "messages");
    }
}
