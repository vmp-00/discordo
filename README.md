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
[![Rilis terbaru](https://img.shields.io/github/v/release/vmp-00/discordo?color=6366F1)](https://github.com/vmp-00/discordo/releases)
[![Demo](https://img.shields.io/badge/demo-live-6366F1)](https://vmp-00.github.io/discordo/)
[![Lisensi: MIT](https://img.shields.io/badge/lisensi-MIT-22C55E)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.80%2B-orange)](https://www.rust-lang.org)

**[Demo langsung](https://vmp-00.github.io/discordo/)** · tanpa install, tanpa backend · **[Rilis](https://github.com/vmp-00/discordo/releases)** · Windows `.exe`/`.msi`, Android `.apk`, server Linux/Windows.

![Discordo di Windows](docs/screenshot-desktop.png)

## Status

Discordo sudah bisa dipakai harian, dan masih terus digarap. Yang sudah jalan:

- Server mandiri: Axum + SQLite, REST + WebSocket, token Bearer opsional, password Argon2id
- Keanggotaan server dan role `owner` / `admin` / `member`
- DM terenkripsi end-to-end (X25519 + ChaCha20-Poly1305) dan indikator typing
- Mode P2P offline lewat iroh QUIC, tanpa server dan tanpa relay
- Token voice LiveKit diterbitkan server (JWT HS256), fallback simulasi tanpa kredensial
- Satu biner untuk Web (WASM), Windows, Linux, macOS, dan Android

Yang sedang dikerjakan:

- Panggilan suara nyata di semua target
- Sinkronisasi riwayat lintas perangkat
- Plugin API dan headless mode untuk otomasi

## Kenapa Rust

| | Discordo | Klien Electron sejenis |
|---|---|---|
| Biner Windows | ~4 MB portable · 1,4 MB installer | 80–150 MB |
| RAM idle | puluhan MB | 200–400 MB |
| Runtime | tidak ada (WebView2 native) | Chromium + Node ditanam |
| State | `GlobalSignal<T>` · dicek compiler | konvensi JS, error saat runtime |
| Target | satu `discordo-core` untuk WASM · desktop · Android | web dan desktop biasanya terpisah |

Tanpa `unsafe`, tanpa framework JS, tanpa bundler: `rsx!` di-compile langsung ke renderer DOM/native.

## Fitur

- **Guest Demo 1 klik** · 3 server contoh, channel teks dan voice, Markdown, reaction, thread; bot membalas 1,5 detik. Tanpa backend, semua di memori.
- **DM terenkripsi** · identitas X25519 per pengguna, isi pesan disegel ChaCha20-Poly1305 di klien.
- **Role dan keanggotaan** · `owner` / `admin` / `member`, ditegakkan di server, bukan di UI.
- **P2P offline** · dua klien bertukar pesan lewat QUIC langsung, tanpa server dan tanpa DNS.
- **Voice** · token LiveKit dari server; tanpa kredensial, stage peserta tetap bisa dipakai sebagai simulasi.
- **Optimistic UI** · pesan tampil `0 ms` dengan `opacity-75`, jadi solid setelah dikonfirmasi server.
- **Markdown Rust-native** · `pulldown-cmark`: tabel, tasklist, strikethrough, spoiler `||teks||`.
- **3 tema** · `MidnightOled` (default), `FrostedGlass`, `SoftNord`.
- **Command Palette** `Ctrl+K` · cari channel, ganti tema, buka aksi.
- **Responsif** · 3 kolom di desktop, drawer kiri/kanan di mobile, aman `safe-area-inset`.

## Arsitektur

```mermaid
flowchart TB
  subgraph Klien
    UI["discordo-desktop<br/>Dioxus 0.6 rsx!"]
    CORE["discordo-core<br/>state · models · crypto · cache"]
    UI --> CORE
  end

  CORE -->|"Guest Demo"| MEM["state di memori<br/>tanpa jaringan"]
  CORE -->|"Server mode · REST + WS"| SRV["discordo-server<br/>Axum 0.8 · SQLite · Argon2id"]
  CORE -->|"P2P · ALPN discordo/p2p/1"| P2P["iroh endpoint<br/>QUIC langsung antar-peer"]

  SRV --> DB[("SQLite<br/>users · servers · channels<br/>messages · files · members")]
  SRV -->|"/p2p/join"| P2P

  CORE --> E2EE["chacha20poly1305<br/>x25519 key exchange"]
```

`discordo-core` tidak tahu apa pun soal UI: tidak ada impor `dioxus`, `web-sys`, atau library tampilan di dalamnya. UI membaca snapshot lewat adapter `state/data.rs`, jadi Guest, Server, dan P2P berbagi satu jalur render. Semua fungsi publik mengembalikan `Result<T, DiscordoError>`, tanpa `unwrap()` di jalur I/O.

## Quickstart

**Server mandiri:**

```bash
cargo run -p discordo-server --features p2p     # http://127.0.0.1:8080
```

**Aplikasi desktop:**

```bash
npm install && npm run css
cd crates/discordo-desktop && dx serve --platform desktop
```

**Web (WASM):**

```bash
npm install && npm run css
cd crates/discordo-desktop && dx serve --platform web     # http://localhost:8080
```

Tanpa backend? Buka aplikasi, pilih **Guest Demo** di modal koneksi. Semua jalan lokal.

## Instalasi

| Platform | Cara pasang | Butuh |
|---|---|---|
| **Web** | buka [demo](https://vmp-00.github.io/discordo/) | browser modern |
| **Windows 10/11** | `setup.exe` atau portable `.exe` di [rilis terbaru](https://github.com/vmp-00/discordo/releases/latest) | WebView2 (bawaan Win 11) |
| **Android 8+** | `app-debug.apk` di [rilis terbaru](https://github.com/vmp-00/discordo/releases/latest) | izin pasang dari sumber tak dikenal |
| **Linux** | build sendiri: `.deb` / `.rpm` / AppImage | webkit2gtk-4.1, GTK 3 |
| **macOS** | build sendiri: `.app` / `.dmg` | Xcode Command Line Tools |
| **Server** | `discordo-server-linux-x64` / `-windows-x64.exe` | Rust stable |

CI membangun kelima target setiap tag `v*` dan menerbitkan asetnya di halaman rilis.

## Development

Prasyarat: Rust stable lewat `rustup`, CLI Dioxus 0.6, Node 18+ untuk Tailwind.

```bash
rustup update stable
cargo install dioxus-cli --version "^0.6" --locked     # perintah `dx`
```

Dari root repo:

```bash
npm install
npm run css        # tailwind.css -> crates/discordo-desktop/assets/styles.css
```

`assets/styles.css` di-inline ke biner lewat `include_str!`, jadi jalankan `npm run css` setiap kali `tailwind.css` berubah.

### Windows

Butuh Visual Studio Build Tools (workload C++) untuk `libsqlite3-sys`.

```bash
cd crates/discordo-desktop
dx bundle --platform desktop --release
# bundle/windows/bundle/nsis/Discordo_0.1.0_x64-setup.exe
# bundle/windows/bundle/msi/Discordo_0.1.0_x64_en-US.msi
```

### Linux (Debian/Ubuntu)

```bash
sudo apt install -y build-essential pkg-config libssl-dev libwebkit2gtk-4.1-dev \
  libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
cd crates/discordo-desktop && dx bundle --platform desktop --release
```

### macOS

```bash
xcode-select --install
cd crates/discordo-desktop && dx bundle --platform desktop --release
```

Jalur output bundler Linux dan macOS mengikuti bundler Dioxus 0.6 dan belum diuji di mesin pengembang (Windows).

### Android

Butuh JDK 17, Android SDK, NDK 26, dan target Rust Android.

```bash
export JAVA_HOME="$HOME/jdk-17"                 # Windows: "C:/Program Files/Microsoft/jdk-17"
export ANDROID_HOME="$HOME/Android/Sdk"          # Windows: "D:/Android/Sdk"
export NDK_HOME="$ANDROID_HOME/ndk/26.3.11579264"
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android

cd crates/discordo-desktop
dx bundle --platform android --release           # .aab dan .apk di target/dx/discordo/release/android
adb install -r <path-apk>
```

### Web (deploy sendiri)

```bash
cd crates/discordo-desktop && dx build --platform web --release
# salin target/dx/discordo/release/web/public, ubah "/./assets/" -> "./assets/" di index.html,
# lalu push isi folder itu ke branch gh-pages
```

## Tes

```bash
cargo test -p discordo-core                     # state, optimistic UI, cache, observer
cargo test -p discordo-server --features p2p    # HTTP, WS, dua klien (DM + typing + role), P2P
```

## Struktur repo

```
crates/
  discordo-core/       Rust murni: models, state, crypto E2EE, cache SQLite, voice
  discordo-protocol/   tipe wire bersama (Request/Response JSON line-delimited)
  discordo-server/     Axum + SQLite (REST/WS) + node P2P iroh
  discordo-desktop/    lapisan tampilan Dioxus 0.6 (web · Windows · Android)
  discordo-ffi/        UniFFI (Kotlin · Swift) + wasm-bindgen (Web)
supabase/              schema.sql, seed.sql
docs/                  screenshot
bindings/              hasil generate UniFFI
```

`discordo-desktop` tidak menyimpan state sendiri: `state/bridge.rs` membuat satu `DiscordoClient` dan meneruskan `StateObserver` ke `GlobalSignal`, jadi feed chat, optimistic UI, balasan bot, dan kontrol voice semuanya berasal dari core.

## Server sendiri + P2P offline

```bash
cargo run -p discordo-server                    # http://127.0.0.1:8080, db discordo.db
DISCORDO_ADDR=0.0.0.0:8080 DISCORDO_DB=data/discordo.db DISCORDO_TOKEN=rahasia \
  cargo run -p discordo-server                  # wajib Authorization: Bearer <token>
```

| Endpoint | Fungsi |
|---|---|
| `GET /health` | status + `last_seq` |
| `GET /channels/{id}/messages?since=<seq>` | riwayat pesan |
| `POST /channels/{id}/messages` | kirim pesan |
| `GET /servers/{id}/members` | daftar anggota dan role |
| `POST /servers/{id}/members` | tambah anggota |
| `DELETE /servers/{id}/members/{username}` | keluarkan anggota |
| `GET /voice/token?channel=<id>` | token LiveKit (503 bila kredensial kosong) |
| `GET /ws` | WebSocket: `Request`/`Response` JSON line-delimited |
| `GET /p2p/ticket` | ticket node iroh (`id@ip:port`) |

Wire protocol ada di `crates/discordo-protocol`: satu sumber tipe untuk HTTP, WS, dan QUIC.

Mode P2P: node iroh (`presets::Minimal` + `RelayMode::Disabled`, ALPN `discordo/p2p/1`) melayani sinkronisasi pesan tanpa server, tanpa DNS, dan tanpa relay. Ticket berformat `id@ip:port`; ganti `127.0.0.1` dengan IP LAN agar bisa di-dial peer.

```bash
DISCORDO_P2P=0 cargo run -p discordo-server     # matikan node P2P
```

| Variabel | Fungsi |
|---|---|
| `DISCORDO_ADDR` | alamat bind (default `127.0.0.1:8080`) |
| `DISCORDO_DB` | path SQLite (default `discordo.db`) |
| `DISCORDO_TOKEN` | bila diisi, semua request wajib Bearer token |
| `DISCORDO_P2P` | `0` mematikan node P2P |
| `DISCORDO_LIVEKIT_URL` / `_KEY` / `_SECRET` | kredensial LiveKit untuk voice |

## Bindings FFI

`crates/discordo-ffi` mengekspor `FfiClient`, `FfiObserver`, dan helper E2EE (`generate_identity`, `identity_public`, `seal_dm`, `open_dm`). Semua event lintas bahasa berbentuk JSON string.

```bash
cargo build -p discordo-ffi --release
cargo run -p discordo-ffi --bin uniffi-bindgen -- generate \
  --library target/release/discordo_ffi.dll \
  --language kotlin --out-dir bindings/kotlin

rustup target add wasm32-unknown-unknown
wasm-pack build crates/discordo-ffi --no-default-features --features web --target web
```

## Keyboard

| Tombol | Aksi |
|---|---|
| `Ctrl/Cmd + K` | Command Palette |
| `Enter` | Kirim pesan |
| `Shift + Enter` | Baris baru |
| `Esc` | Tutup modal / palette |

## Kontribusi

Issue dan pull request diterima. Sebelum mengirim PR:

1. `cargo fmt --all` dan `cargo clippy --all-targets -- -D warnings`
2. `cargo test -p discordo-core -p discordo-server --features p2p`
3. Jaga `discordo-core` bebas dari `dioxus`, `web-sys`, dan library UI
4. Tanpa `unwrap()` atau `panic!` di jalur I/O dan jaringan

Baca [CONTRIBUTING.md](CONTRIBUTING.md) dan [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) untuk alur review.

## Keamanan

Menemukan celah? Jangan buka issue publik. Laporkan lewat [Security advisory](https://github.com/vmp-00/discordo/security/advisories/new) atau email ke `vemprs@users.noreply.github.com`. Kami balas dalam 7 hari.

Yang sudah ada hari ini: DM terenkripsi di klien, password Argon2id, token Bearer opsional untuk server, dan tidak ada kredensial yang disimpan di repo.

## Lisensi

[MIT](LICENSE) · Copyright (c) 2026 vemprs.
