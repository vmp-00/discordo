//! Cache offline ringan (SQLite) supaya riwayat langsung tampil saat app dibuka.
//!
//! Native-only (feature `cache`): rusqlite memuat SQLite C, tidak untuk wasm.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::{params, Connection};

use crate::error::{DiscordoError, Result};
use crate::models::Message;

pub struct Cache {
    /// rusqlite `Connection` = Send tapi tidak Sync; Mutex membuat `Cache`
    /// aman dipakai dari thread UI dan thread observer sekaligus.
    conn: Mutex<Connection>,
}

impl Cache {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let conn = Connection::open(path).map_err(db)?;
        Self::from_conn(conn)
    }

    /// Dipakai test dan mode "cache sementara".
    pub fn in_memory() -> Result<Self> {
        Self::from_conn(Connection::open_in_memory().map_err(db)?)
    }

    fn from_conn(conn: Connection) -> Result<Self> {
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS messages (
                 id         TEXT PRIMARY KEY,
                 channel_id TEXT NOT NULL,
                 seq        INTEGER NOT NULL,
                 payload    TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_messages_channel ON messages(channel_id, seq);",
        )
        .map_err(db)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> Result<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| DiscordoError::Cache("koneksi cache teracuni".into()))
    }

    /// Simpan/ubah satu pesan (payload = JSON penuh supaya model tetap utuh).
    pub fn save_message(&self, message: &Message) -> Result<()> {
        let payload = serde_json::to_string(message)
            .map_err(|e| DiscordoError::Parse(format!("serialize pesan: {e}")))?;
        // seq = urutan masuk; pesan yang sudah ada mempertahankan posisinya.
        self.conn()?
            .execute(
                "INSERT INTO messages (id, channel_id, seq, payload)
                 VALUES (?1, ?2, (SELECT COALESCE(MAX(seq), 0) + 1 FROM messages), ?3)
                 ON CONFLICT(id) DO UPDATE SET payload = ?3",
                params![message.id, message.channel_id, payload],
            )
            .map_err(db)?;
        Ok(())
    }

    /// Riwayat satu channel, urut kronologis.
    pub fn load_channel(&self, channel_id: &str) -> Result<Vec<Message>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare("SELECT payload FROM messages WHERE channel_id = ?1 ORDER BY seq ASC")
            .map_err(db)?;
        let rows = stmt
            .query_map(params![channel_id], |row| row.get::<_, String>(0))
            .map_err(db)?;
        let mut out = Vec::new();
        for row in rows {
            let payload = row.map_err(db)?;
            let msg: Message = serde_json::from_str(&payload)
                .map_err(|e| DiscordoError::Parse(format!("cache rusak: {e}")))?;
            out.push(msg);
        }
        Ok(out)
    }

    pub fn count(&self) -> Result<u64> {
        let n: i64 = self
            .conn()?
            .query_row("SELECT COUNT(*) FROM messages", [], |r| r.get(0))
            .map_err(db)?;
        Ok(n.max(0) as u64)
    }

    pub fn clear(&self) -> Result<()> {
        self.conn()?
            .execute("DELETE FROM messages", [])
            .map_err(db)?;
        Ok(())
    }
}

fn db(e: rusqlite::Error) -> DiscordoError {
    DiscordoError::Cache(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Message, MessageStatus};

    fn msg(id: &str) -> Message {
        Message {
            id: id.into(),
            channel_id: "c-hq-general".into(),
            author_id: "u-me".into(),
            author_name: "Wildan".into(),
            author_color: "#6366f1".into(),
            content: format!("isi {id}"),
            created_at: "20:41".into(),
            edited: false,
            status: MessageStatus::Sent,
            reactions: Vec::new(),
            reply_to: None,
            attachment: None,
        }
    }

    #[test]
    fn round_trip_preserves_insertion_order() {
        let cache = Cache::in_memory().unwrap();
        cache.save_message(&msg("a")).unwrap();
        cache.save_message(&msg("b")).unwrap();
        let loaded = cache.load_channel("c-hq-general").unwrap();
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].id, "a");
        assert_eq!(loaded[1].content, "isi b");
        assert_eq!(cache.count().unwrap(), 2);
    }

    #[test]
    fn upsert_does_not_duplicate() {
        let cache = Cache::in_memory().unwrap();
        let mut m = msg("x");
        cache.save_message(&m).unwrap();
        m.status = MessageStatus::Sent;
        m.content = "diedit".into();
        cache.save_message(&m).unwrap();
        let loaded = cache.load_channel("c-hq-general").unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].content, "diedit");
    }

    #[test]
    fn clear_empties_table() {
        let cache = Cache::in_memory().unwrap();
        cache.save_message(&msg("a")).unwrap();
        cache.clear().unwrap();
        assert_eq!(cache.count().unwrap(), 0);
    }
}
