<table>
  <tr>
    <td width="120"><img src="icons/icon.png" alt="Discordo" width="96" /></td>
    <td>
      <h1>Discordo</h1>
      <h3>Klien chat open source, 100% Rust, untuk web, desktop, dan Android.</h3>
    </td>
  </tr>
</table>

[![Release](https://github.com/vmp-00/discordo/actions/workflows/release.yml/badge.svg)](https://github.com/vmp-00/discordo/actions/workflows/release.yml)
[![Rilis](https://img.shields.io/github/v/release/vmp-00/discordo?color=6366F1)](https://github.com/vmp-00/discordo/releases)
[![Demo](https://img.shields.io/badge/demo-live-6366F1)](https://vmp-00.github.io/discordo/)
[![Lisensi: MIT](https://img.shields.io/badge/lisensi-MIT-22C55E)](LICENSE)

![Discordo di Windows](docs/screenshot-desktop.png)

## Status

Discordo dipakai harian dan masih digarap. Yang sudah jalan:

- Satu `discordo-core` untuk web (WASM), Windows, Linux, macOS, dan Android
- Server mandiri: Axum + SQLite, REST + WebSocket, Argon2id
- Keanggotaan server dengan role `owner` / `admin` / `member`
- DM terenkripsi X25519 + ChaCha20-Poly1305 dan indikator typing
- P2P offline lewat iroh QUIC, tanpa server dan tanpa relay
- Token voice LiveKit diterbitkan server

Yang sedang dikerjakan:

- Panggilan suara nyata di semua target
- Biner desktop Linux dan macOS di setiap rilis
- Plugin API, headless mode, dan MCP server untuk agen

## Download

Windows, Android, dan server tersedia di [rilis terbaru](https://github.com/vmp-00/discordo/releases/latest). Tanpa Rust, Node, atau runtime tambahan.

| Berkas | Ukuran | Untuk |
|---|---|---|
| `Discordo_0.1.0_x64-setup.exe` | 251 MB | Windows, installer |
| `discordo-desktop-windows-x64.exe` | 4,5 MB | Windows, portable |
| `app-debug.apk` | 9,0 MB | Android 8+ |
| `discordo-server-*` | 5–9 MB | server mandiri |

Atau lewat terminal:

```powershell
irm https://raw.githubusercontent.com/vmp-00/discordo/main/install.ps1 | iex          # Windows
```

```bash
curl -fsSL https://raw.githubusercontent.com/vmp-00/discordo/main/install.sh | sh     # Linux
curl -fsSL https://raw.githubusercontent.com/vmp-00/discordo/main/install.sh | sh -s app-debug.apk
adb install -r ~/.local/bin/app-debug.apk                                             # Android via ADB
```

Belum ada biner desktop untuk Linux dan macOS: build dari source, lihat [CONTRIBUTING.md](CONTRIBUTING.md).

## Development

Prasyarat: Rust stable, CLI Dioxus 0.6, Node 18+.

```bash
rustup update stable
cargo install dioxus-cli --version "^0.6" --locked     # perintah `dx`

npm install && npm run css                             # tailwind -> assets/styles.css
cd crates/discordo-desktop && dx serve --platform web  # atau --platform desktop
```

Server mandiri, dengan atau tanpa node P2P:

```bash
cargo run -p discordo-server --features p2p            # http://127.0.0.1:8080
```

Build Android: JDK 17 + SDK + NDK 26, lalu `dx bundle --platform android --release`.

## Kontribusi

Issue dan pull request diterima. Sebelum mengirim PR:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test -p discordo-core -p discordo-server --features p2p
```

`discordo-core` wajib bebas dari `dioxus`, `web-sys`, dan library UI. Semua fungsi publik mengembalikan `Result<T, DiscordoError>`; tanpa `unwrap()` atau `panic!` di jalur I/O dan jaringan.

Baca [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), dan [SECURITY.md](SECURITY.md).

## Lisensi

[MIT](LICENSE) · Copyright (c) 2026 vemprs.
