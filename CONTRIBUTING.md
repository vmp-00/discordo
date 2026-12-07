# Contributing to Discordo

Thanks for wanting to help. This guide is short: setup, tests, and PR rules.

## 1. Environment setup

| Requirement | Version | Note |
|---|---|---|
| Rust | stable ≥ 1.80 | `rustup default stable` |
| Dioxus CLI | 0.6 | `cargo install dioxus-cli --version 0.6.3` |
| Node.js | 20 | only for Tailwind (`npm run css`) |
| WebView2 | n/a | bundled on Windows 10/11; Linux: `webkit2gtk-4.1` |
| Android (optional) | NDK 26 + JDK 17 | `dx bundle --platform android` |

```bash
git clone https://github.com/vmp-00/discordo.git
cd discordo
npm install && npm run css
cargo build -p discordo-core
```

## 2. Running

```bash
cargo run -p discordo-server                            # REST + WS backend on 127.0.0.1:8080
cd crates/discordo-desktop && dx serve --platform desktop
cd crates/discordo-desktop && dx serve --platform web    # http://127.0.0.1:8080 (dx port)
```

Guest Demo Mode runs without a backend: open the app and pick "Coba Guest Demo 1-Klik".

## 3. Tests before a PR

```bash
cargo test --workspace          # must be green
cargo clippy --workspace -- -D warnings
cd crates/discordo-desktop && dx build --platform desktop
```

All tests must pass on the three targets touched by your change: `discordo-core`, `discordo-server`, `discordo-desktop`.

## 4. Code rules

- `discordo-core` **must not** import `dioxus`, `web-sys`, or any UI crate.
- Public functions return `Result<T, DiscordoError>`; no `.unwrap()` / `panic!` on I/O and network paths.
- One feature = one PR. Keep refactors separate from features.
- Follow the existing CSS tokens (`--fg`, `--muted`, `--line`, `--hover`, `--card`); do not hardcode new colors without a reason.
- Never commit credentials. Copy `.env.example` to `.env` and fill it locally.
- The `—` character (em dash) is not used in UI copy or docs; use `·`.

## 5. Pull request flow

1. Fork, then branch: `feat/feature-name`, `fix/bug-name`, or `docs/what-changed`.
2. Small commits with clear messages (`feat(ui): add connection panel`, `fix(server): validate upload`).
3. Open the PR against `main` and fill the template: what changed, why, how to test.
4. Include a screenshot or GIF for UI changes.
5. CI must be green. Reviewers may ask for changes; please respond within 7 days.

## 6. Reporting bugs

Use the `Bug report` template in Issues. Include the version (`discordo --version` or the release tag), OS, target (web/desktop/android), reproduction steps, and logs or console output.

## 7. Contribution license

By opening a PR you agree that your contribution is licensed under MIT, the same as this project.
