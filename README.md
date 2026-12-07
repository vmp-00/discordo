# Discordo

Chat ala Discord, **100% Rust** (Dioxus 0.6) · satu codebase untuk Web (WASM), Windows (`.exe`) dan Android (`.apk`).

![Rust](https://img.shields.io/badge/Rust-2021-orange) ![Dioxus](https://img.shields.io/badge/Dioxus-0.6-6366F1) ![Tailwind](https://img.shields.io/badge/Tailwind-4-22D3EE) ![lisensi](https://img.shields.io/badge/lisensi-MIT-22C55E)

**[Demo langsung (WASM)](https://wildanfitrah3009-ux.github.io/discordo/)** · tanpa install, tanpa backend.

![Discordo di Windows](docs/screenshot-desktop.png)

## Kenapa Rust

| | Discordo (Rust + Dioxus) | Klien Electron sejenis |
|---|---|---|
| Biner Windows | ~4 MB (`.exe`), 1,4 MB installer | 80–150 MB |
| RAM idle | puluhan MB | 200–400 MB |
| Runtime | tidak ada (native WebView2) | Chromium + Node ditanam |
| State | `GlobalSignal<T>` — tipe dicek compiler | konvensi JS, error saat runtime |
| Target | satu `src/`, tiga target: WASM · Windows · Android | biasanya web/desktop terpisah |

Tanpa `unsafe`, tanpa framework JS, tanpa bundler: Dioxus meng-compile `rsx!` langsung jadi renderer DOM/native.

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
src/
  main.rs            entry + shortcut global
  models/schema.rs   struct Rust untuk semua tabel
  state/             app_state.rs (GlobalSignal) + mock_data.rs (Guest Demo)
  services/          supabase_client.rs, realtime_ws.rs
  components/
    layout/          app_shell, server_sidebar, channel_sidebar, member_sidebar
    chat/            chat_area, message_item, message_input, thread_drawer
    voice/           voice_stage, voice_control_bar
    modals/          command_palette, auth_modal, create_server_modal, settings_modal
supabase/            schema.sql, seed.sql
assets/              logo.svg, livekit-bridge.js, styles.css (hasil build)
```

## Jalankan

Prasyarat: Rust (stable), `dx` 0.6, Node 18+ (untuk Tailwind).

```bash
npm install
npm run css                     # tailwind.css -> assets/styles.css

dx serve --platform web         # http://localhost:8080
dx serve --platform desktop     # jendela native (WebView2)
```

Build rilis:

```bash
dx bundle --platform desktop --release   # MSI + NSIS installer di target/dx/discordo/bundle/windows/bundle/
```

Deploy demo web (GitHub Pages, branch `gh-pages`):

```bash
dx build --platform web --release
# salin target/dx/discordo/release/web/public, ubah "/./assets/" -> "./assets/" di index.html,
# lalu push isi folder itu ke branch gh-pages
```

Catatan: `assets/styles.css` di-inline ke biner lewat `include_str!`, jadi file CSS tidak perlu ikut di installer. Jalankan `npm run css` sebelum build setiap kali `tailwind.css` berubah.

Android (JDK 17, Android SDK + NDK 26, `rustup target add aarch64-linux-android`):

```bash
export JAVA_HOME="C:/Program Files/Microsoft/jdk-17"
export ANDROID_HOME="D:/Android/Sdk" NDK_HOME="$ANDROID_HOME/ndk/26.3.11579264"
dx build --platform android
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
