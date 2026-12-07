<div align="center">

<img src="icons/icon.png" alt="Discordo" width="96" />

# Discordo

**The open-source, lightweight Discord alternative built with 100% Rust.**

**No Electron bloat. No paywalls. Privacy-first with E2EE & offline P2P support.**

[![Release](https://github.com/vmp-00/discordo/actions/workflows/release.yml/badge.svg)](https://github.com/vmp-00/discordo/actions/workflows/release.yml)
[![Latest release](https://img.shields.io/github/v/release/vmp-00/discordo?color=6366F1)](https://github.com/vmp-00/discordo/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-22C55E)](LICENSE)

[Demo](https://vmp-00.github.io/discordo/) · [Download](https://github.com/vmp-00/discordo/releases/latest) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

</div>

![Discordo on Windows](docs/screenshot-desktop.png)

## Why Discordo?

| | Discordo | Electron chat apps |
|---|---|---|
| Runtime | one native binary, 4.5 MB portable | bundled Chromium and Node, 150 MB+ |
| Memory at idle | tens of MB | hundreds of MB |
| Direct messages | sealed on the client: X25519 + ChaCha20-Poly1305 | server reads everything |
| Working offline | P2P over iroh QUIC, no server and no relay | needs a reachable server |
| Platforms | web (WASM), Windows, Linux, macOS, Android from one `discordo-core` | one webview per platform |
| Account | self-host, or none at all with Guest Demo | vendor account required |

## Architecture

```mermaid
flowchart LR
  UI["discordo-desktop<br/>Dioxus 0.6 · WASM / WebView / JNI"] --> CORE["discordo-core<br/>state · models · crypto · cache"]
  CORE --> GUEST["Guest Demo<br/>in memory, no backend"]
  CORE --> SRV["discordo-server<br/>Axum · SQLite"] --> DB[("SQLite")]
  CORE --> P2P["iroh QUIC<br/>ALPN discordo/p2p/1"]
  SRV --> VOICE["LiveKit<br/>voice tokens"]
```

`discordo-core` is the single implementation of state, models, crypto, and caching. It is
forbidden from importing `dioxus`, `web-sys`, or any UI crate, which is what lets the same
logic run on WASM, a native WebView, and Android without a second code path. Every public
function returns `Result<T, DiscordoError>`; no `unwrap()` or `panic!` on I/O and network
paths.

## Status & Roadmap

Shipped and used daily:

- Standalone server: Axum + SQLite, REST + WebSocket, Argon2id auth, optional Bearer token
- Server membership with `owner` / `admin` / `member` roles enforced server-side
- End-to-end encrypted DMs with X25519 + ChaCha20-Poly1305 and typing indicators
- Offline P2P over iroh QUIC, no server and no relay
- LiveKit voice tokens issued by the server, simulated voice without credentials
- Three themes (`MidnightOled`, `FrostedGlass`, `SoftNord`), command palette, mobile layout
- Release pipeline publishing Windows installer, portable exe, Android APK and AAB, server
  binaries for Linux and Windows, and the WASM demo

Next:

- [ ] Real voice calls on every target, with LiveKit credentials documented end to end
- [ ] Desktop binaries for Linux (`.AppImage`, `.deb`) and macOS (`.dmg`) in each release
- [ ] Release-signed APK, so updates install over the previous version
- [ ] Plugin API and first-class third-party plugins
- [ ] Headless mode for automation and batch work
- [ ] MCP server, so agents can drive Discordo

## Quickstart

Run the server, then the desktop client:

```bash
cargo run -p discordo-server
```

```bash
cd crates/discordo-desktop && dx serve --platform desktop
```

Prerequisites: Rust stable and the Dioxus CLI 0.6. `npm install && npm run css` is needed
once before the first `dx` run, because Tailwind compiles `assets/styles.css`.

```bash
rustup update stable
cargo install dioxus-cli --version "^0.6" --locked
npm install && npm run css
```

Swap `--platform desktop` for `web` to serve in a browser, or use
`dx bundle --platform android --release` with JDK 17, the SDK, and NDK 26. No backend at
all? Open the app and pick Guest Demo.

## Download

Prebuilt binaries live in [Releases](https://github.com/vmp-00/discordo/releases/latest).
Nothing else needs to be installed: the portable build is 4.5 MB, the APK is 9 MB, and
server binaries are 5 to 9 MB. The Windows installer is 251 MB.

Windows, one line in PowerShell installs the portable build to `%LOCALAPPDATA%\Discordo`
and adds it to your PATH:

```powershell
irm https://raw.githubusercontent.com/vmp-00/discordo/main/install.ps1 | iex
```

Linux, the same script pulls a binary from the latest release into `~/.local/bin`. With no
argument it installs the server; name an asset to install something else:

```bash
curl -fsSL https://raw.githubusercontent.com/vmp-00/discordo/main/install.sh | sh
```

Android has no user-facing shell, so the APK goes through the system installer or ADB:

```bash
curl -fsSL https://raw.githubusercontent.com/vmp-00/discordo/main/install.sh | sh -s app-debug.apk
adb install -r ~/.local/bin/app-debug.apk
```

## Server configuration

The server binds `127.0.0.1:8080` by default.

| Variable | Purpose |
|---|---|
| `DISCORDO_ADDR` | bind address, for example `0.0.0.0:8080` |
| `DISCORDO_DB` | SQLite file path |
| `DISCORDO_TOKEN` | require a Bearer token on every request |
| `DISCORDO_P2P=0` | disable the P2P node |
| `DISCORDO_LIVEKIT_URL`, `_KEY`, `_SECRET` | issue real LiveKit voice tokens |

## Contributing

Issues and pull requests are welcome. Three gates before a PR:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test -p discordo-core -p discordo-server --features p2p
```

Read [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), and
[SECURITY.md](SECURITY.md) before you start.

## License

[MIT](LICENSE) · Copyright (c) 2026 vemprs.
