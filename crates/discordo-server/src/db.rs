//! Penyimpanan pesan (SQLite). Satu `Connection` dibungkus `Mutex` agar `Send + Sync`.

use discordo_protocol::{Author, WireMessage};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

pub struct Db {
    conn: Mutex<Connection>,
}

impl Db {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DbError> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_memory() -> Result<Self, DbError> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self, DbError> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS messages (
                 seq         INTEGER PRIMARY KEY AUTOINCREMENT,
                 id          TEXT NOT NULL UNIQUE,
                 channel_id  TEXT NOT NULL,
                 author_id   TEXT NOT NULL,
                 author_name TEXT NOT NULL,
                 content     TEXT NOT NULL,
                 sent_at     INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_messages_channel ON messages(channel_id, seq);",
        )?;
        Ok(Self { conn: Mutex::new(conn) })
    }

    pub fn insert(
        &self,
        channel_id: &str,
        author: &Author,
        content: &str,
        sent_at: i64,
    ) -> Result<WireMessage, DbError> {
        let id = uuid::Uuid::new_v4().to_string();
        let conn = self.conn.lock().expect("db lock");
        conn.execute(
            "INSERT INTO messages (id, channel_id, author_id, author_name, content, sent_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, channel_id, author.id, author.name, content, sent_at],
        )?;
        Ok(WireMessage {
            seq: conn.last_insert_rowid(),
            id,
            channel_id: channel_id.to_string(),
            author: author.clone(),
            content: content.to_string(),
            sent_at,
        })
    }

    pub fn list(&self, channel_id: &str, since: i64) -> Result<Vec<WireMessage>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        let mut stmt = conn.prepare(
            "SELECT seq, id, channel_id, author_id, author_name, content, sent_at
             FROM messages WHERE channel_id = ?1 AND seq > ?2 ORDER BY seq",
        )?;
        let rows = stmt.query_map(params![channel_id, since], |row| {
            Ok(WireMessage {
                seq: row.get(0)?,
                id: row.get(1)?,
                channel_id: row.get(2)?,
                author: Author { id: row.get(3)?, name: row.get(4)? },
                content: row.get(5)?,
                sent_at: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn last_seq(&self) -> Result<i64, DbError> {
        let conn = self.conn.lock().expect("db lock");
        let seq: Option<i64> = conn.query_row("SELECT MAX(seq) FROM messages", [], |r| r.get(0)).optional()?;
        Ok(seq.unwrap_or(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn author() -> Author {
        Author { id: "u-me".into(), name: "Wildan".into() }
    }

    #[test]
    fn insert_then_list_since() {
        let db = Db::open_memory().unwrap();
        let first = db.insert("c-1", &author(), "satu", 1).unwrap();
        let second = db.insert("c-1", &author(), "dua", 2).unwrap();
        db.insert("c-2", &author(), "lain", 3).unwrap();
        assert_eq!(first.seq + 1, second.seq);
        assert_eq!(db.list("c-1", 0).unwrap().len(), 2);
        let tail = db.list("c-1", first.seq).unwrap();
        assert_eq!(tail, vec![second]);
        assert_eq!(db.last_seq().unwrap(), 3);
    }
}
