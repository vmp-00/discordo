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

**[Demo](https://vmp-00.github.io/discordo/)** tanpa install · **[Rilis](https://github.com/vmp-00/discordo/releases)** Windows `.exe`/`.msi`, Android `.apk`, server Linux/Windows

![Discordo di Windows](docs/screenshot-desktop.png)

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

Prasyarat: Rust stable, `cargo install dioxus-cli --version "^0.6" --locked`, Node 18+.

Tanpa backend? Pilih **Guest Demo** di modal koneksi.

## Instalasi

| Platform | Cara pasang | Butuh |
|---|---|---|
| Web | [demo](https://vmp-00.github.io/discordo/) | browser modern |
| Windows 10/11 | `setup.exe` atau portable `.exe` di [rilis](https://github.com/vmp-00/discordo/releases/latest) | WebView2 (bawaan Win 11) |
| Android 8+ | `app-debug.apk` di [rilis](https://github.com/vmp-00/discordo/releases/latest) | izin sumber tak dikenal |
| Linux / macOS | build sendiri | webkit2gtk-4.1 · Xcode CLT |
| Server | `discordo-server-linux-x64` / `-windows-x64.exe` | Rust stable |

Build Android: butuh JDK 17 + SDK + NDK 26, lalu `dx bundle --platform android --release` (hasil `.aab` dan `.apk` di `target/dx/discordo/release/android`).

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
