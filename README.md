# Discordo

Chat ala Discord, **100% Rust** (Dioxus 0.6) · satu codebase untuk Web (WASM), Windows (`.exe`/`.msi`), Linux, macOS dan Android (`.apk`).

[![CI](https://github.com/vmp-00/discordo/actions/workflows/release.yml/badge.svg)](https://github.com/vmp-00/discordo/actions/workflows/release.yml) [![Lisensi MIT](https://img.shields.io/badge/lisensi-MIT-22C55E)](LICENSE) [![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange)](https://www.rust-lang.org) [![Demo](https://img.shields.io/badge/demo-live-6366F1)](https://vmp-00.github.io/discordo/) [![Rilis](https://img.shields.io/github/v/release/vmp-00/discordo)](https://github.com/vmp-00/discordo/releases)

**[Demo langsung (WASM)](https://vmp-00.github.io/discordo/)** · tanpa install, tanpa backend.
**[Unduh rilis v0.1.0](https://github.com/vmp-00/discordo/releases/tag/v0.1.0)** · installer Windows (`.exe`, `.msi`) + portable.

![Discordo di Windows](docs/screenshot-desktop.png)

## Kenapa Rust

| | Discordo (Rust + Dioxus) | Klien Electron sejenis |
|---|---|---|
| Biner Windows | ~4 MB (`.exe`), 1,4 MB installer | 80–150 MB |
| RAM idle | puluhan MB | 200–400 MB |
| Runtime | tidak ada (native WebView2) | Chromium + Node ditanam |
| State | `GlobalSignal<T>` · tipe dicek compiler | konvensi JS, error saat runtime |
| Target | `discordo-core` murni + `discordo-desktop`, tiga target: WASM · Windows · Android | biasanya web/desktop terpisah |

Tanpa `unsafe`, tanpa framework JS, tanpa bundler: Dioxus meng-compile `rsx!` langsung jadi renderer DOM/native.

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

  SRV --> DB[("SQLite<br/>users · servers · channels<br/>messages · files")]
  SRV -->|"/p2p/join"| P2P

  CORE --> E2EE["chacha20poly1305<br/>x25519 key exchange"]
```

Satu `discordo-core` dipakai semua target: WASM, desktop, Android. UI hanya membaca snapshot state lewat adapter `state/data.rs`, jadi Guest, Server, dan P2P berbagi satu jalur render.

## Quickstart

**1 perintah untuk server mandiri:**

```bash
cargo run -p discordo-server --features p2p     # http://127.0.0.1:8080
```

**Aplikasi desktop:**

```bash
cd crates/discordo-desktop && dx serve --platform desktop
```

**Web (WASM):**

```bash
npm install && npm run css
cd crates/discordo-desktop && dx serve --platform web
```

Tanpa backend? Buka aplikasi, klik **Guest Demo** di modal koneksi. Semua jalan lokal.

## Fitur

- **Guest Demo 1-klik** · 3 server contoh, channel teks & voice, pesan Markdown, reaction, thread; bot membalas 1,5 detik. Tanpa backend, semua di memori.
- **3 tema** · `MidnightOled` (default), `FrostedGlass`, `SoftNord`; ganti langsung dari Settings.
- **Command Palette** `Ctrl+K` · cari channel, tema, aksi.
- **Markdown Rust-native** · `pulldown-cmark` (tabel, tasklist, strikethrough, spoiler `||teks||`).
- **Optimistic UI** · pesan tampil `0ms` dengan `opacity-75`, jadi solid setelah "terkonfirmasi".
- **Voice Stage** · simulasi peserta + indikator bicara; LiveKit via `assets/livekit-bridge.js` bila key tersedia.
- **Supabase** · Auth, PostgREST, Realtime `postgres_changes`, RLS membership (`supabase/schema.sql`).
- **Responsif** · 3 kolom di desktop, drawer kiri/kanan di mobile, aman `safe-area-inset`.

## Struktur

```
crates/
  discordo-core/       Rust murni: models, state, crypto E2EE, cache SQLite, voice
    src/{lib,error,state,client,crypto,cache,voice}.rs
    src/models/schema.rs
    src/services/{supabase_client,realtime_ws}.rs
    src/mock_data.rs
    tests/{guest_mode,cache_persistence}.rs
  discordo-ffi/        UniFFI (Kotlin Android .so · Swift iOS) + wasm-bindgen (Web)
    src/lib.rs, src/web.rs, src/bin/uniffi-bindgen.rs
  discordo-protocol/   tipe wire bersama (Request/Response JSON line-delimited)
  discordo-server/     Axum + SQLite (REST/WS) + node P2P iroh
    src/{lib,db,p2p,main}.rs, tests/{http,p2p}.rs
  discordo-desktop/    lapisan tampilan Dioxus 0.6 (web · Windows · Android)
    src/main.rs, src/state/{app_state,bridge}.rs
    src/components/{layout,chat,voice,modals}/
    assets/, index.html, Dioxus.toml
supabase/              schema.sql, seed.sql
```

`discordo-desktop` tidak menyimpan state sendiri lagi: `state/bridge.rs` membuat satu
`DiscordoClient` (Guest Demo Mode) dan meneruskan `StateObserver` ke `GlobalSignal`,
jadi feed chat, optimistic UI, balasan bot, dan kontrol voice semuanya berasal dari core.

## Instalasi

| Platform | Cara pasang | Butuh |
|---|---|---|
| **Web** | buka [demo](https://vmp-00.github.io/discordo/) · tanpa install | browser modern |
| **Windows 10/11** | [installer `.exe`](https://github.com/vmp-00/discordo/releases/download/v0.1.0/Discordo_0.1.0_x64-setup.exe) · [`.msi`](https://github.com/vmp-00/discordo/releases/download/v0.1.0/Discordo_0.1.0_x64_en-US.msi) · [portable `.exe`](https://github.com/vmp-00/discordo/releases/download/v0.1.0/discordo.exe) | WebView2 (bawaan Win 11) |
| **Linux** | build sendiri · `.deb` / AppImage | webkit2gtk-4.1, GTK 3 |
| **macOS** | build sendiri · `.app` / `.dmg` | Xcode Command Line Tools |
| **Android 8+** | build sendiri · APK | JDK 17, Android SDK + NDK 26 |
| **Server** | `cargo run -p discordo-server` | Rust stable |

Prasyarat build (semua platform): Rust stable lewat `rustup`, CLI Dioxus 0.6, Node 18+ untuk Tailwind.

```bash
rustup update stable
cargo install dioxus-cli --version "^0.6" --locked     # perintah `dx`
```

### Windows

Butuh Visual Studio Build Tools (C++ workload) untuk `libsqlite3-sys`.

Unduh dari [Releases](https://github.com/vmp-00/discordo/releases/tag/v0.1.0), atau build sendiri:

```bash
npm install
npm run css                      # tailwind.css -> crates/discordo-desktop/assets/styles.css

cd crates/discordo-desktop
dx bundle --platform desktop --release
# hasil terverifikasi:
#   bundle/windows/bundle/nsis/Discordo_0.1.0_x64-setup.exe   1,4 MB
#   bundle/windows/bundle/msi/Discordo_0.1.0_x64_en-US.msi    1,9 MB
```

Portable tanpa installer: `target/dx/discordo/release/windows/app/discordo.exe` (4,1 MB).

### Linux (Debian/Ubuntu)

```bash
sudo apt install -y build-essential pkg-config libssl-dev libwebkit2gtk-4.1-dev \
  libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev

npm install && npm run css
cd crates/discordo-desktop
dx bundle --platform desktop --release
# hasil: target/dx/discordo/bundle/linux/ (.deb, .rpm, .AppImage)
```

### macOS

```bash
xcode-select --install
npm install && npm run css
cd crates/discordo-desktop
dx bundle --platform desktop --release
# hasil: target/dx/discordo/bundle/macos/ (.app, .dmg)
```

Catatan: jalur output bundler Linux/macOS belum diuji di mesin pengembang (Windows); formatnya mengikuti bundler Dioxus 0.6.

### Android

Butuh JDK 17, Android SDK, NDK 26, dan target Rust Android.

```bash
export JAVA_HOME="$HOME/jdk-17"                 # Windows: "C:/Program Files/Microsoft/jdk-17"
export ANDROID_HOME="$HOME/Android/Sdk"          # Windows: "D:/Android/Sdk"
export NDK_HOME="$ANDROID_HOME/ndk/26.3.11579264"
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android

npm install && npm run css
dx build --platform android --release            # path APK dicetak dx di akhir build
adb install -r <path-apk>                        # pasang ke HP/emulator yang terhubung
```

### Web (deploy sendiri)

```bash
dx build --platform web --release
# salin target/dx/discordo/release/web/public, ubah "/./assets/" -> "./assets/" di index.html,
# lalu push isi folder itu ke branch gh-pages
```

## Jalankan dari source (dev)

```bash
npm install
npm run css

cd crates/discordo-desktop
dx serve --platform web         # http://localhost:8080
dx serve --platform desktop     # jendela native (WebView2 / webkit2gtk)
cargo test -p discordo-core     # 21 test core (Guest Mode, optimistic UI, cache, observer)
```

Catatan: `assets/styles.css` di-inline ke biner lewat `include_str!`, jadi file CSS tidak perlu ikut ke installer. Jalankan `npm run css` setiap kali `tailwind.css` berubah.

## FFI & bindings (Phase 2)

`crates/discordo-ffi` mengekspor `FfiClient` (UniFFI object), `FfiObserver`
(callback interface), serta helper E2EE `generate_identity` / `identity_public` /
`seal_dm` / `open_dm`. Semua event lintas bahasa berbentuk JSON string.

```bash
# Kotlin (Android) + Swift (iOS) dari satu build cdylib
cargo build -p discordo-ffi --release
cargo run -p discordo-ffi --bin uniffi-bindgen -- generate \
  --library target/release/discordo_ffi.dll \
  --language kotlin --out-dir bindings/kotlin
cargo run -p discordo-ffi --bin uniffi-bindgen -- generate \
  --library target/release/discordo_ffi.dll \
  --language swift --out-dir bindings/swift

# Android aarch64 (.so) · NDK 26
rustup target add aarch64-linux-android
cargo build -p discordo-ffi --release --target aarch64-linux-android \
  --config 'target.aarch64-linux-android.linker="D:/Android/Sdk/ndk/26.3.11579264/toolchains/llvm/prebuilt/windows-x86_64/bin/aarch64-linux-android24-clang.cmd"'
```

Web (`wasm-bindgen`, tanpa SQLite):

```bash
rustup target add wasm32-unknown-unknown
cargo check -p discordo-ffi --no-default-features --features web --target wasm32-unknown-unknown
wasm-pack build crates/discordo-ffi --no-default-features --features web --target web
```

## Server sendiri + P2P offline (Phase 4)

`crates/discordo-server` = backend mandiri: Axum + SQLite, tanpa Supabase.

```bash
cargo run -p discordo-server                 # http://127.0.0.1:8080, db discordo.db
DISCORDO_ADDR=0.0.0.0:8080 DISCORDO_DB=data/discordo.db DISCORDO_TOKEN=rahasia \
  cargo run -p discordo-server               # wajib Authorization: Bearer <token>
```

| Endpoint | Fungsi |
|---|---|
| `GET /health` | status + `last_seq` |
| `GET /channels/{id}/messages?since=<seq>` | riwayat pesan |
| `POST /channels/{id}/messages` | kirim pesan (`{"content": "...", "author": {...}}`) |
| `GET /ws` | WebSocket: `Request`/`Response` JSON line-delimited |
| `GET /p2p/ticket` | ticket node iroh (string `id@ip:port`) |

Wire protocol ada di `crates/discordo-protocol` (satu sumber tipe untuk HTTP, WS, dan QUIC).

Mode P2P offline: node iroh (`presets::Minimal` + `RelayMode::Disabled`, ALPN
`discordo/p2p/1`) melayani sinkronisasi pesan tanpa server dan tanpa DNS/relay.
Ticket berformat `id@ip:port`; ganti `127.0.0.1` dengan IP LAN agar bisa di-dial peer.

```bash
DISCORDO_P2P=0 cargo run -p discordo-server  # matikan node P2P
```

## Konfigurasi backend (opsional)

```bash
cp .env.example .env
```

| Variabel | Fungsi |
|---|---|
| `SUPABASE_URL` | URL project Supabase |
| `SUPABASE_ANON_KEY` | anon/public key |
| `LIVEKIT_URL` | endpoint LiveKit (voice/video) |

Tanpa variabel ini app tetap jalan penuh dalam **Guest Demo Mode**.

Setup database: jalankan `supabase/schema.sql` lalu `supabase/seed.sql` di SQL editor Supabase.

## Keyboard

| Tombol | Aksi |
|---|---|
| `Ctrl/Cmd + K` | Command Palette |
| `Enter` | Kirim pesan |
| `Shift + Enter` | Baris baru |
| `Esc` | Tutup modal / palette |

## Lisensi

MIT · lihat [LICENSE](LICENSE).
