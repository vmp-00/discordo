<table>
  <tr>
    <td width="120"><img src="icons/icon.png" alt="Discordo" width="96" /></td>
    <td>
      <h1>Discordo</h1>
      <h3>Klien chat open source untuk web, desktop, dan Android. Satu codebase, 100% Rust.</h3>
    </td>
  </tr>
</table>

[Demo](https://vmp-00.github.io/discordo/) · [Rilis](https://github.com/vmp-00/discordo/releases) · [Lisensi: MIT](LICENSE)

![Discordo di Windows](docs/screenshot-desktop.png)

## Status

Discordo sudah dipakai harian dan masih digarap. `discordo-core` menangani state, model, kripto, dan cache untuk semua target: web lewat WASM, desktop lewat WebView, Android lewat JNI. Lapisan itu tidak boleh menyentuh `dioxus`, `web-sys`, atau library UI.

Sudah jalan: server mandiri Axum + SQLite, keanggotaan dengan role `owner` / `admin` / `member`, DM terenkripsi X25519 + ChaCha20-Poly1305 dengan indikator typing, P2P offline lewat iroh QUIC, token voice LiveKit.

Sedang dikerjakan: panggilan suara nyata di semua target, biner desktop Linux dan macOS di setiap rilis, plugin API, headless mode, dan MCP server untuk agen.

## Download

Rilis memuat aplikasi Windows, APK Android, dan biner server. Tidak perlu Rust, Node, atau runtime tambahan: portable 4,5 MB, APK 9 MB, server 5 sampai 9 MB. Installer Windows 251 MB.

Di Windows, satu baris di PowerShell memasang versi portable ke `%LOCALAPPDATA%\Discordo` dan menambahkannya ke PATH:

```powershell
irm https://raw.githubusercontent.com/vmp-00/discordo/main/install.ps1 | iex
```

Di Linux, skrip yang sama mengambil biner dari rilis ke `~/.local/bin`. Tanpa argumen ia memasang server; sebut nama aset untuk yang lain:

```bash
curl -fsSL https://raw.githubusercontent.com/vmp-00/discordo/main/install.sh | sh
```

Android tidak punya shell untuk pengguna, jadi APK dipasang lewat sistem atau ADB:

```bash
curl -fsSL https://raw.githubusercontent.com/vmp-00/discordo/main/install.sh | sh -s app-debug.apk
adb install -r ~/.local/bin/app-debug.apk
```

Belum ada biner desktop untuk Linux dan macOS. Build dari source, lihat bagian Development.

## Development

Pasang Rust stable dan CLI Dioxus 0.6. `dx` dipakai untuk serve, build, dan bundle ketiga platform.

```bash
rustup update stable
cargo install dioxus-cli --version "^0.6" --locked
```

Dari root repo, siapkan CSS lalu jalankan klien:

```bash
npm install && npm run css
cd crates/discordo-desktop && dx serve --platform web
```

Ganti `--platform web` dengan `desktop` untuk jendela native. Untuk Android butuh JDK 17, SDK, dan NDK 26, lalu:

```bash
dx bundle --platform android --release
```

Server mandiri berjalan tanpa klien:

```bash
cargo run -p discordo-server --features p2p
```

Bawaannya `127.0.0.1:8080`. Atur lewat `DISCORDO_ADDR`, `DISCORDO_DB`, `DISCORDO_TOKEN`, `DISCORDO_P2P=0` untuk mematikan P2P, dan `DISCORDO_LIVEKIT_URL` beserta `_KEY` dan `_SECRET` untuk voice sungguhan.

## Kontribusi

Issue dan pull request diterima. Jalankan tiga gate ini sebelum mengirim PR:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test -p discordo-core -p discordo-server --features p2p
```

Semua fungsi publik mengembalikan `Result<T, DiscordoError>`; tanpa `unwrap()` atau `panic!` di jalur I/O dan jaringan. Baca [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), dan [SECURITY.md](SECURITY.md).

## Lisensi

[MIT](LICENSE) · Copyright (c) 2026 vemprs.
