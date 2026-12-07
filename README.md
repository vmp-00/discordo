<table>
  <tr>
    <td width="120"><img src="icons/icon.png" alt="Discordo" width="96" /></td>
    <td>
      <h1>Discordo</h1>
      <h3>An open source chat client for web, desktop, and Android. One codebase, 100% Rust.</h3>
    </td>
  </tr>
</table>

[Demo](https://vmp-00.github.io/discordo/) · [Releases](https://github.com/vmp-00/discordo/releases) · [License: MIT](LICENSE)

![Discordo on Windows](docs/screenshot-desktop.png)

## Status

Discordo is used daily and still under active work. `discordo-core` owns state, models, crypto, and caching for every target: web through WASM, desktop through a WebView, Android through JNI. That layer is not allowed to touch `dioxus`, `web-sys`, or any UI library.

Shipped: a standalone Axum + SQLite server, server membership with `owner` / `admin` / `member` roles, end-to-end encrypted DMs using X25519 + ChaCha20-Poly1305 with typing indicators, offline P2P over iroh QUIC, and LiveKit voice tokens issued by the server.

In progress: real voice calls on every target, Linux and macOS desktop binaries in each release, a plugin API, headless mode, and an MCP server for agents.

## Download

Releases ship the Windows app, an Android APK, and server binaries. No Rust, Node, or extra runtime required: the portable build is 4.5 MB, the APK is 9 MB, servers are 5 to 9 MB. The Windows installer is 251 MB.

On Windows, one line in PowerShell installs the portable build to `%LOCALAPPDATA%\Discordo` and adds it to your PATH:

```powershell
irm https://raw.githubusercontent.com/vmp-00/discordo/main/install.ps1 | iex
```

On Linux the same script pulls a binary from the latest release into `~/.local/bin`. With no argument it installs the server; name an asset to install something else:

```bash
curl -fsSL https://raw.githubusercontent.com/vmp-00/discordo/main/install.sh | sh
```

Android has no user-facing shell, so the APK is installed through the system or over ADB:

```bash
curl -fsSL https://raw.githubusercontent.com/vmp-00/discordo/main/install.sh | sh -s app-debug.apk
adb install -r ~/.local/bin/app-debug.apk
```

There are no desktop binaries for Linux or macOS yet. Build from source, see Development below.

## Development

Install Rust stable and the Dioxus CLI 0.6. `dx` handles serving, building, and bundling all three platforms.

```bash
rustup update stable
cargo install dioxus-cli --version "^0.6" --locked
```

From the repo root, prepare the CSS and start the client:

```bash
npm install && npm run css
cd crates/discordo-desktop && dx serve --platform web
```

Swap `--platform web` for `desktop` to get a native window. Android needs JDK 17, the SDK, and NDK 26, then:

```bash
dx bundle --platform android --release
```

The server runs on its own, without the client:

```bash
cargo run -p discordo-server --features p2p
```

It binds `127.0.0.1:8080` by default. Configure it with `DISCORDO_ADDR`, `DISCORDO_DB`, `DISCORDO_TOKEN`, `DISCORDO_P2P=0` to disable P2P, and `DISCORDO_LIVEKIT_URL` with `_KEY` and `_SECRET` for real voice.

## Contributing

Issues and pull requests are welcome. Run these three gates before sending a PR:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test -p discordo-core -p discordo-server --features p2p
```

Every public function returns `Result<T, DiscordoError>`; no `unwrap()` or `panic!` on I/O and network paths. Read [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), and [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE) · Copyright (c) 2026 vemprs.
