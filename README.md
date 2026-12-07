<table>
  <tr>
    <td width="120"><img src="icons/icon.png" alt="Discordo" width="96" /></td>
    <td>
      <h1>Discordo</h1>
      <h3>Klien chat real-time, 100% Rust. Web, desktop, dan Android dari satu codebase.</h3>
    </td>
  </tr>
</table>

[![Release](https://github.com/vmp-00/discordo/actions/workflows/release.yml/badge.svg)](https://github.com/vmp-00/discordo/actions/workflows/release.yml)
[![Rilis](https://img.shields.io/github/v/release/vmp-00/discordo?color=6366F1)](https://github.com/vmp-00/discordo/releases)
[![Demo](https://img.shields.io/badge/demo-live-6366F1)](https://vmp-00.github.io/discordo/)
[![Lisensi: MIT](https://img.shields.io/badge/lisensi-MIT-22C55E)](LICENSE)

**Kecil dan tanpa runtime tambahan** · portable 4,5 MB · RAM idle puluhan MB · tidak ada Electron, tidak ada Node, tidak ada Chromium.

![Discordo di Windows](docs/screenshot-desktop.png)

## Download

Semua biner ada di [rilis terbaru](https://github.com/vmp-00/discordo/releases/latest). Unduh, jalankan, selesai: tidak perlu memasang Rust, Node, atau apa pun.

| Berkas | Ukuran | Untuk |
|---|---|---|
| [`Discordo_0.1.0_x64-setup.exe`](https://github.com/vmp-00/discordo/releases/latest) | 251 MB | Windows 10/11, installer |
| [`discordo-desktop-windows-x64.exe`](https://github.com/vmp-00/discordo/releases/latest) | 4,5 MB | Windows 10/11, portable tanpa install |
| [`app-debug.apk`](https://github.com/vmp-00/discordo/releases/latest) | 9,0 MB | Android 8+ (izinkan sumber tak dikenal) |
| [`discordo-server-linux-x64`](https://github.com/vmp-00/discordo/releases/latest) | 9,4 MB | server mandiri, Linux |
| [`discordo-server-windows-x64.exe`](https://github.com/vmp-00/discordo/releases/latest) | 5,4 MB | server mandiri, Windows |

Tanpa unduh sama sekali: **[demo WASM](https://vmp-00.github.io/discordo/)** jalan di browser.

### Lewat terminal

```powershell
# Windows: unduh portable, taruh di %LOCALAPPDATA%\Discordo, tambah ke PATH
irm https://raw.githubusercontent.com/vmp-00/discordo/main/install.ps1 | iex
```

```bash
# Linux: biner server ke ~/.local/bin (pilih aset lain dengan argumen, mis. app-debug.apk)
curl -fsSL https://raw.githubusercontent.com/vmp-00/discordo/main/install.sh | sh
```

Linux dan macOS belum punya biner desktop di rilis: build sendiri, lihat [CONTRIBUTING.md](CONTRIBUTING.md).

### Android

Tidak ada `curl | sh` untuk Android: tidak ada shell dan biner tidak bisa ditaruh di sistem. Pilih salah satu:

- **Di HP** · unduh `app-debug.apk` dari [rilis](https://github.com/vmp-00/discordo/releases/latest), ketuk, izinkan "Instal dari sumber tidak dikenal".
- **Dari PC lewat ADB** · HP tersambung USB dengan USB debugging aktif:

```bash
curl -fsSL https://raw.githubusercontent.com/vmp-00/discordo/main/install.sh | sh -s app-debug.apk
adb install -r ~/.local/bin/app-debug.apk
```

## Fitur

- **Guest Demo** · 3 server contoh, channel teks dan voice, Markdown, reaction, thread; bot membalas 1,5 detik. Tanpa backend.
- **DM terenkripsi** · X25519 + ChaCha20-Poly1305, plus indikator typing.
- **Role dan keanggotaan** · `owner` / `admin` / `member`, ditegakkan di server.
- **P2P offline** · dua klien bertukar pesan lewat QUIC langsung, tanpa server dan tanpa relay.
- **Voice** · token LiveKit dari server, fallback simulasi tanpa kredensial.
- **3 tema** · `MidnightOled`, `FrostedGlass`, `SoftNord` · Command Palette `Ctrl+K` · responsif sampai mobile.

## Arsitektur

```mermaid
flowchart LR
  UI["discordo-desktop<br/>Dioxus 0.6"] --> CORE["discordo-core<br/>state · models · crypto · cache"]
  CORE --> MEM["Guest Demo<br/>di memori"]
  CORE --> SRV["discordo-server<br/>Axum · SQLite"] --> DB[("SQLite")]
  CORE --> P2P["iroh QUIC<br/>ALPN discordo/p2p/1"]
```

`discordo-core` bebas dari `dioxus`, `web-sys`, dan library UI: satu jalur render untuk Guest, Server, dan P2P. Semua fungsi publik mengembalikan `Result<T, DiscordoError>`.

## Mulai

```bash
cargo run -p discordo-server --features p2p              # server: http://127.0.0.1:8080

npm install && npm run css                               # sekali per perubahan tailwind.css
cd crates/discordo-desktop && dx serve --platform web    # atau: --platform desktop
```

Prasyarat build: Rust stable, `cargo install dioxus-cli --version "^0.6" --locked`, Node 18+.

Tanpa backend? Pilih **Guest Demo** di modal koneksi.

## Server

```bash
DISCORDO_ADDR=0.0.0.0:8080 DISCORDO_DB=data/discordo.db DISCORDO_TOKEN=rahasia \
  cargo run -p discordo-server
```

| Endpoint | Fungsi |
|---|---|
| `GET /health` | status + `last_seq` |
| `GET`/`POST /channels/{id}/messages` | riwayat · kirim pesan |
| `GET`/`POST /servers/{id}/members` | daftar · tambah anggota (role) |
| `DELETE /servers/{id}/members/{username}` | keluarkan anggota |
| `GET /voice/token?channel=` | token LiveKit (503 tanpa kredensial) |
| `GET /ws` · `GET /p2p/ticket` | WebSocket · ticket iroh `id@ip:port` |

Variabel: `DISCORDO_ADDR`, `DISCORDO_DB`, `DISCORDO_TOKEN`, `DISCORDO_P2P=0` (mati), `DISCORDO_LIVEKIT_URL|_KEY|_SECRET`.

## Kontribusi

`cargo fmt --all` · `cargo clippy --all-targets -- -D warnings` · `cargo test -p discordo-core -p discordo-server --features p2p`.

Jaga `discordo-core` bebas `dioxus`/`web-sys`/UI, tanpa `unwrap()` di jalur I/O. Detail: [CONTRIBUTING.md](CONTRIBUTING.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) · [SECURITY.md](SECURITY.md).

## Lisensi

[MIT](LICENSE) · Copyright (c) 2026 vemprs.
