<div align="center">

<img src="icons/icon.png" alt="Discordo" width="96" />

# Discordo

**The open-source, lightweight Discord alternative built with 100% Rust.**

**No Electron bloat. No paywalls. Privacy-first with E2EE & offline P2P support.**

[![Latest release](https://img.shields.io/github/v/release/vmp-00/discordo?color=6366F1)](https://github.com/vmp-00/discordo/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-22C55E)](LICENSE)

[Download](https://github.com/vmp-00/discordo/releases/latest) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

</div>

![Discordo on Windows](docs/screenshot-desktop.png)

## Why Discordo?

| | Discordo | Electron chat apps |
|---|---|---|
| Runtime | one native binary, 4.5 MB portable | bundled Chromium and Node, 150 MB+ |
| Memory at idle | tens of MB | hundreds of MB |
| Direct messages | sealed on the client: X25519 + ChaCha20-Poly1305 | server reads everything |
| Working offline | P2P over iroh QUIC, no server and no relay | needs a reachable server |
| Platforms | Windows, Linux, macOS, Android from one `discordo-core` | one webview per platform |
| Account | self-host, or none at all with Guest Demo | vendor account required |

## Download

Grab the build for your platform from [Releases](https://github.com/vmp-00/discordo/releases/latest).
Nothing else needs to be installed.

| Platform | File |
|---|---|
| Windows | `discordo-desktop-windows-x64.exe` (4.5 MB portable) or `Discordo_0.1.0_x64-setup.exe` |
| Android | `app-debug.apk` (9 MB), or the `.aab` for a store upload |
| Server | `discordo-server-windows-x64.exe`, `discordo-server-linux-x64` |

Prefer a terminal? Windows installs the portable build to `%LOCALAPPDATA%\Discordo` and adds
it to your PATH:

```powershell
irm https://raw.githubusercontent.com/vmp-00/discordo/main/install.ps1 | iex
```

Linux pulls the server binary into `~/.local/bin`; name another asset to install something else:

```bash
curl -fsSL https://raw.githubusercontent.com/vmp-00/discordo/main/install.sh | sh
```

Android has no user-facing shell, so the APK goes through the system installer or ADB:

```bash
adb install -r app-debug.apk
```

## Build from source

```bash
cargo run -p discordo-server
```

```bash
cd crates/discordo-desktop && dx serve --platform desktop
```

Toolchain setup, self-hosting, and Android builds are in [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE) · Copyright (c) 2026 vemprs.
