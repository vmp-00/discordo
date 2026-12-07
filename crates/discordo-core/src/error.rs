//! Satu tipe error untuk seluruh core — tidak ada `panic!`/`unwrap` di jalur I/O.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscordoError {
    /// `SUPABASE_URL` / `SUPABASE_ANON_KEY` belum diisi.
    NotConfigured,
    /// Transport dimatikan (feature `native-net` / `web-net` tidak aktif).
    TransportDisabled,
    /// Kanal/pesan/profil tidak ada.
    NotFound(String),
    /// Input ditolak sebelum menyentuh jaringan.
    InvalidInput(String),
    /// Jaringan atau HTTP gagal.
    Transport(String),
    /// Payload backend tidak bisa dibaca.
    Parse(String),
    /// Lock state teracuni (panic di thread lain).
    Poisoned,
    /// Enkripsi/dekripsi DM gagal (kunci salah, ciphertext rusak).
    Crypto(String),
    /// Cache SQLite gagal dibuka/ditulis.
    Cache(String),
}

impl fmt::Display for DiscordoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured => f.write_str("backend belum dikonfigurasi (SUPABASE_URL/ANON_KEY kosong)"),
            Self::TransportDisabled => f.write_str("transport jaringan tidak aktif di build ini"),
            Self::NotFound(what) => write!(f, "tidak ditemukan: {what}"),
            Self::InvalidInput(why) => write!(f, "input tidak valid: {why}"),
            Self::Transport(msg) => write!(f, "koneksi gagal: {msg}"),
            Self::Parse(msg) => write!(f, "respons tidak valid: {msg}"),
            Self::Poisoned => f.write_str("state lock rusak"),
            Self::Crypto(msg) => write!(f, "kripto gagal: {msg}"),
            Self::Cache(msg) => write!(f, "cache gagal: {msg}"),
        }
    }
}

impl std::error::Error for DiscordoError {}

pub type Result<T> = std::result::Result<T, DiscordoError>;
