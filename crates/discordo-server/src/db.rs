//! Penyimpanan (SQLite): pesan, user/sesi, server/channel, file lampiran.
//! Satu `Connection` dibungkus `Mutex` agar `Send + Sync`.

use discordo_protocol::{Author, WireMessage};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserRow {
    pub id: String,
    pub name: String,
    pub pass_hash: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerRow {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelRow {
    pub id: String,
    pub server_id: String,
    pub name: String,
    pub kind: String,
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
                 attachment  TEXT,
                 sent_at     INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_messages_channel ON messages(channel_id, seq);
             CREATE TABLE IF NOT EXISTS pins (
                 channel_id TEXT NOT NULL,
                 message_id TEXT NOT NULL,
                 PRIMARY KEY (channel_id, message_id)
             );
             CREATE TABLE IF NOT EXISTS users (
                 id        TEXT PRIMARY KEY,
                 name      TEXT NOT NULL UNIQUE,
                 pass_hash TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS sessions (
                 token   TEXT PRIMARY KEY,
                 user_id TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS servers (
                 id    TEXT PRIMARY KEY,
                 name  TEXT NOT NULL,
                 owner TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS channels (
                 id        TEXT PRIMARY KEY,
                 server_id TEXT NOT NULL,
                 name      TEXT NOT NULL,
                 kind      TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS members (
                 server_id TEXT NOT NULL,
                 user_id   TEXT NOT NULL,
                 role      TEXT NOT NULL,
                 PRIMARY KEY (server_id, user_id)
             );
             CREATE TABLE IF NOT EXISTS files (
                 name TEXT PRIMARY KEY,
                 mime TEXT NOT NULL,
                 body BLOB NOT NULL
             );
             CREATE TABLE IF NOT EXISTS keys (
                 user_id    TEXT PRIMARY KEY,
                 public_key TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS dm (
                 id      TEXT PRIMARY KEY,
                 a       TEXT NOT NULL,
                 b       TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_dm_a ON dm(a);
             CREATE INDEX IF NOT EXISTS idx_dm_b ON dm(b);",
        )?;
        // Migrasi: DB lama belum punya kolom `attachment`.
        let _ = conn.execute("ALTER TABLE messages ADD COLUMN attachment TEXT", []);
        Ok(Self { conn: Mutex::new(conn) })
    }

    pub fn insert(
        &self,
        channel_id: &str,
        author: &Author,
        content: &str,
        attachment: Option<&str>,
        sent_at: i64,
    ) -> Result<WireMessage, DbError> {
        let id = uuid::Uuid::new_v4().to_string();
        let conn = self.conn.lock().expect("db lock");
        conn.execute(
            "INSERT INTO messages (id, channel_id, author_id, author_name, content, attachment, sent_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, channel_id, author.id, author.name, content, attachment, sent_at],
        )?;
        Ok(WireMessage {
            seq: conn.last_insert_rowid(),
            id,
            channel_id: channel_id.to_string(),
            author: author.clone(),
            content: content.to_string(),
            attachment: attachment.map(|a| a.to_string()),
            sent_at,
        })
    }

    pub fn list(&self, channel_id: &str, since: i64) -> Result<Vec<WireMessage>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        let mut stmt = conn.prepare(
            "SELECT seq, id, channel_id, author_id, author_name, content, attachment, sent_at
             FROM messages WHERE channel_id = ?1 AND seq > ?2 ORDER BY seq",
        )?;
        let rows = stmt.query_map(params![channel_id, since], |row| {
            Ok(WireMessage {
                seq: row.get(0)?,
                id: row.get(1)?,
                channel_id: row.get(2)?,
                author: Author { id: row.get(3)?, name: row.get(4)? },
                content: row.get(5)?,
                attachment: row.get(6)?,
                sent_at: row.get(7)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Tandai/lepas pin. `false` kalau pesan tidak ada di channel itu.
    pub fn set_pinned(&self, channel_id: &str, message_id: &str, pinned: bool) -> Result<bool, DbError> {
        let conn = self.conn.lock().expect("db lock");
        if pinned {
            let exists: i64 = conn.query_row(
                "SELECT COUNT(*) FROM messages WHERE channel_id = ?1 AND id = ?2",
                params![channel_id, message_id],
                |row| row.get(0),
            )?;
            if exists == 0 {
                return Ok(false);
            }
            conn.execute(
                "INSERT OR IGNORE INTO pins (channel_id, message_id) VALUES (?1, ?2)",
                params![channel_id, message_id],
            )?;
        } else {
            conn.execute(
                "DELETE FROM pins WHERE channel_id = ?1 AND message_id = ?2",
                params![channel_id, message_id],
            )?;
        }
        Ok(true)
    }

    /// Id pesan yang di-pin di satu channel, urut terbaru dulu.
    pub fn pins(&self, channel_id: &str) -> Result<Vec<String>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        let mut stmt = conn.prepare(
            "SELECT p.message_id FROM pins p
             JOIN messages m ON m.id = p.message_id
             WHERE p.channel_id = ?1 ORDER BY m.seq DESC",
        )?;
        let rows = stmt.query_map(params![channel_id], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Penulis pesan (`None` kalau pesan tak ada).
    pub fn message_author(&self, channel_id: &str, message_id: &str) -> Result<Option<String>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        Ok(conn
            .query_row(
                "SELECT author_id FROM messages WHERE channel_id = ?1 AND id = ?2",
                params![channel_id, message_id],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Hapus pesan apa pun (izin dicek pemanggil). `false` kalau tak ada.
    pub fn delete_message(&self, channel_id: &str, message_id: &str) -> Result<bool, DbError> {
        let conn = self.conn.lock().expect("db lock");
        let removed = conn.execute(
            "DELETE FROM messages WHERE channel_id = ?1 AND id = ?2",
            params![channel_id, message_id],
        )?;
        if removed > 0 {
            let _ = conn.execute(
                "DELETE FROM pins WHERE channel_id = ?1 AND message_id = ?2",
                params![channel_id, message_id],
            );
        }
        Ok(removed > 0)
    }

    /// Cari isi pesan (LIKE, tanpa case untuk ASCII) di semua channel.
    pub fn search(&self, q: &str, limit: usize) -> Result<Vec<WireMessage>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        let mut stmt = conn.prepare(
            "SELECT seq, id, channel_id, author_id, author_name, content, attachment, sent_at
             FROM messages WHERE content LIKE ?1 ORDER BY seq DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![format!("%{q}%"), limit as i64], |row| {
            Ok(WireMessage {
                seq: row.get(0)?,
                id: row.get(1)?,
                channel_id: row.get(2)?,
                author: Author { id: row.get(3)?, name: row.get(4)? },
                content: row.get(5)?,
                attachment: row.get(6)?,
                sent_at: row.get(7)?,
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

    // ---------------------------------------------------------------- users
    pub fn create_user(&self, name: &str, pass_hash: &str) -> Result<UserRow, DbError> {
        let id = uuid::Uuid::new_v4().to_string();
        let conn = self.conn.lock().expect("db lock");
        conn.execute(
            "INSERT INTO users (id, name, pass_hash) VALUES (?1, ?2, ?3)",
            params![id, name, pass_hash],
        )?;
        Ok(UserRow { id, name: name.to_string(), pass_hash: pass_hash.to_string() })
    }

    pub fn user_by_name(&self, name: &str) -> Result<Option<UserRow>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        Ok(conn
            .query_row("SELECT id, name, pass_hash FROM users WHERE name = ?1", params![name], |r| {
                Ok(UserRow { id: r.get(0)?, name: r.get(1)?, pass_hash: r.get(2)? })
            })
            .optional()?)
    }

    pub fn create_session(&self, token: &str, user_id: &str) -> Result<(), DbError> {
        let conn = self.conn.lock().expect("db lock");
        conn.execute(
            "INSERT INTO sessions (token, user_id) VALUES (?1, ?2)",
            params![token, user_id],
        )?;
        Ok(())
    }

    pub fn user_by_token(&self, token: &str) -> Result<Option<UserRow>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        Ok(conn
            .query_row(
                "SELECT u.id, u.name, u.pass_hash FROM sessions s
                 JOIN users u ON u.id = s.user_id WHERE s.token = ?1",
                params![token],
                |r| Ok(UserRow { id: r.get(0)?, name: r.get(1)?, pass_hash: r.get(2)? }),
            )
            .optional()?)
    }

    // -------------------------------------------------------------- servers
    pub fn create_server(&self, owner: &str, name: &str) -> Result<ServerRow, DbError> {
        let id = format!("s-{}", uuid::Uuid::new_v4().simple());
        {
            let conn = self.conn.lock().expect("db lock");
            conn.execute(
                "INSERT INTO servers (id, name, owner) VALUES (?1, ?2, ?3)",
                params![id, name, owner],
            )?;
            conn.execute(
                "INSERT INTO channels (id, server_id, name, kind) VALUES (?1, ?2, 'general', 'text')",
                params![format!("{id}-general"), id],
            )?;
            conn.execute(
                "INSERT INTO members (server_id, user_id, role) VALUES (?1, ?2, 'owner')",
                params![id, owner],
            )?;
        }
        Ok(ServerRow { id, name: name.to_string() })
    }

    /// Server milik `owner` + channel-nya.
    pub fn servers_for(&self, owner: &str) -> Result<Vec<(ServerRow, Vec<ChannelRow>)>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        let mut servers = Vec::new();
        {
            let mut stmt = conn.prepare(
                "SELECT DISTINCT s.id, s.name FROM servers s
                 LEFT JOIN members m ON m.server_id = s.id AND m.user_id = ?1
                 WHERE s.owner = ?1 OR m.user_id IS NOT NULL ORDER BY s.rowid",
            )?;
            let rows = stmt.query_map(params![owner], |r| {
                Ok(ServerRow { id: r.get(0)?, name: r.get(1)? })
            })?;
            for row in rows {
                servers.push(row?);
            }
        }
        let mut out = Vec::new();
        for server in servers {
            let mut stmt = conn.prepare(
                "SELECT id, server_id, name, kind FROM channels WHERE server_id = ?1 ORDER BY rowid",
            )?;
            let rows = stmt.query_map(params![server.id], |r| {
                Ok(ChannelRow {
                    id: r.get(0)?,
                    server_id: r.get(1)?,
                    name: r.get(2)?,
                    kind: r.get(3)?,
                })
            })?;
            let mut channels = Vec::new();
            for row in rows {
                channels.push(row?);
            }
            out.push((server, channels));
        }
        Ok(out)
    }

    /// Role user di server (`owner`/`admin`/`member`), `None` kalau bukan anggota.
    pub fn member_role(&self, server_id: &str, user_id: &str) -> Result<Option<String>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        Ok(conn
            .query_row(
                "SELECT role FROM members WHERE server_id = ?1 AND user_id = ?2",
                params![server_id, user_id],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Tambah/ubah anggota (role dianggap valid oleh pemanggil).
    pub fn add_member(&self, server_id: &str, user_id: &str, role: &str) -> Result<(), DbError> {
        let conn = self.conn.lock().expect("db lock");
        conn.execute(
            "INSERT INTO members (server_id, user_id, role) VALUES (?1, ?2, ?3)
             ON CONFLICT(server_id, user_id) DO UPDATE SET role = excluded.role",
            params![server_id, user_id, role],
        )?;
        Ok(())
    }

    /// Buang anggota; `false` kalau bukan anggota.
    pub fn remove_member(&self, server_id: &str, user_id: &str) -> Result<bool, DbError> {
        let conn = self.conn.lock().expect("db lock");
        let removed = conn.execute(
            "DELETE FROM members WHERE server_id = ?1 AND user_id = ?2 AND role != 'owner'",
            params![server_id, user_id],
        )?;
        Ok(removed > 0)
    }

    /// Daftar anggota: (user_id, nama, role).
    pub fn members(&self, server_id: &str) -> Result<Vec<(String, String, String)>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        let mut stmt = conn.prepare(
            "SELECT m.user_id, u.name, m.role FROM members m
             JOIN users u ON u.id = m.user_id
             WHERE m.server_id = ?1
             ORDER BY CASE m.role WHEN 'owner' THEN 0 WHEN 'admin' THEN 1 ELSE 2 END, u.name",
        )?;
        let rows = stmt.query_map(params![server_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Server pemilik channel (None untuk channel DM / tak dikenal).
    pub fn channel_server(&self, channel_id: &str) -> Result<Option<String>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        Ok(conn
            .query_row(
                "SELECT server_id FROM channels WHERE id = ?1",
                params![channel_id],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn create_channel(&self, server_id: &str, name: &str, kind: &str) -> Result<ChannelRow, DbError> {
        let id = format!("c-{}", uuid::Uuid::new_v4().simple());
        let conn = self.conn.lock().expect("db lock");
        conn.execute(
            "INSERT INTO channels (id, server_id, name, kind) VALUES (?1, ?2, ?3, ?4)",
            params![id, server_id, name, kind],
        )?;
        Ok(ChannelRow { id, server_id: server_id.to_string(), name: name.to_string(), kind: kind.to_string() })
    }

    // ------------------------------------------------------------ keys / dm
    /// Simpan/ubah public key E2EE milik user.
    pub fn set_key(&self, user_id: &str, public_key: &str) -> Result<(), DbError> {
        let conn = self.conn.lock().expect("db lock");
        conn.execute(
            "INSERT INTO keys (user_id, public_key) VALUES (?1, ?2)
             ON CONFLICT(user_id) DO UPDATE SET public_key = excluded.public_key",
            params![user_id, public_key],
        )?;
        Ok(())
    }

    pub fn key_of(&self, user_id: &str) -> Result<Option<String>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        Ok(conn
            .query_row("SELECT public_key FROM keys WHERE user_id = ?1", params![user_id], |r| r.get(0))
            .optional()?)
    }

    /// Channel DM antara dua user (dibuat sekali, id deterministik).
    pub fn open_dm(&self, a: &str, b: &str) -> Result<String, DbError> {
        let (low, high) = if a <= b { (a, b) } else { (b, a) };
        let id = format!("dm-{low}-{high}");
        let conn = self.conn.lock().expect("db lock");
        conn.execute(
            "INSERT OR IGNORE INTO dm (id, a, b) VALUES (?1, ?2, ?3)",
            params![id, low, high],
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO channels (id, server_id, name, kind) VALUES (?1, 'dm', ?2, 'dm')",
            params![id, high],
        )?;
        Ok(id)
    }

    /// Semua DM milik user: (channel_id, user lawan bicara).
    pub fn dms_for(&self, user_id: &str) -> Result<Vec<(String, UserRow)>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        let mut stmt = conn.prepare(
            "SELECT dm.id, u.id, u.name, u.pass_hash FROM dm
             JOIN users u ON u.id = CASE WHEN dm.a = ?1 THEN dm.b ELSE dm.a END
             WHERE dm.a = ?1 OR dm.b = ?1 ORDER BY dm.rowid",
        )?;
        let rows = stmt.query_map(params![user_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                UserRow { id: r.get(1)?, name: r.get(2)?, pass_hash: r.get(3)? },
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    // ---------------------------------------------------------------- files
    pub fn save_file(&self, name: &str, mime: &str, body: &[u8]) -> Result<(), DbError> {
        let conn = self.conn.lock().expect("db lock");
        conn.execute(
            "INSERT INTO files (name, mime, body) VALUES (?1, ?2, ?3)",
            params![name, mime, body],
        )?;
        Ok(())
    }

    pub fn get_file(&self, name: &str) -> Result<Option<(String, Vec<u8>)>, DbError> {
        let conn = self.conn.lock().expect("db lock");
        Ok(conn
            .query_row("SELECT mime, body FROM files WHERE name = ?1", params![name], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
            })
            .optional()?)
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
        let first = db.insert("c-1", &author(), "satu", None, 1).unwrap();
        let second = db.insert("c-1", &author(), "dua", None, 2).unwrap();
        db.insert("c-2", &author(), "lain", None, 3).unwrap();
        assert_eq!(first.seq + 1, second.seq);
        assert_eq!(db.list("c-1", 0).unwrap().len(), 2);
        let tail = db.list("c-1", first.seq).unwrap();
        assert_eq!(tail, vec![second]);
        assert_eq!(db.last_seq().unwrap(), 3);
    }

    #[test]
    fn servers_channels_and_session_roundtrip() {
        let db = Db::open_memory().unwrap();
        let user = db.create_user("wildan", "hash").unwrap();
        db.create_session("tok", &user.id).unwrap();
        assert_eq!(db.user_by_token("tok").unwrap().unwrap().name, "wildan");

        let server = db.create_server(&user.id, "Rust Sidoarjo").unwrap();
        let channel = db.create_channel(&server.id, "off-topic", "text").unwrap();
        let list = db.servers_for(&user.id).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].0.name, "Rust Sidoarjo");
        // general (dibuat otomatis) + off-topic
        assert_eq!(list[0].1.len(), 2);
        assert!(list[0].1.iter().any(|c| c.id == channel.id));
    }

    #[test]
    fn dm_is_deterministic_and_lists_peer() {
        let db = Db::open_memory().unwrap();
        let a = db.create_user("alice", "h").unwrap();
        let b = db.create_user("bob", "h").unwrap();
        let one = db.open_dm(&a.id, &b.id).unwrap();
        let two = db.open_dm(&b.id, &a.id).unwrap();
        assert_eq!(one, two, "id DM harus sama dari kedua sisi");
        let mine = db.dms_for(&a.id).unwrap();
        assert_eq!(mine.len(), 1);
        assert_eq!(mine[0].1.name, "bob");
        assert_eq!(db.dms_for(&b.id).unwrap()[0].1.name, "alice");
        db.set_key(&b.id, "ab").unwrap();
        assert_eq!(db.key_of(&b.id).unwrap().unwrap(), "ab");
        assert!(db.key_of(&a.id).unwrap().is_none());
    }

    #[test]
    fn files_roundtrip() {
        let db = Db::open_memory().unwrap();
        db.save_file("a.png", "image/png", b"png").unwrap();
        let (mime, body) = db.get_file("a.png").unwrap().unwrap();
        assert_eq!(mime, "image/png");
        assert_eq!(body, b"png");
    }
}
