# Security Policy

## Supported versions

Security fixes land on the latest `0.1.x` release. Older tags and unreleased commits do not
receive backports.

| Version | Supported |
|---|---|
| `0.1.x` (latest) | yes |
| `< 0.1.0` and unreleased commits | no |

## Reporting a vulnerability

Do not open a public issue, pull request, or discussion for a security problem. Use
[GitHub Private Vulnerability Reporting](https://github.com/vmp-00/discordo/security/advisories/new)
instead: it keeps the report private between you and the maintainer until a fix ships.

A useful report contains:

- Affected version or commit, and the target (web, desktop, Android, server)
- Reproduction steps or a proof of concept
- Impact: what an attacker gains, and what preconditions they need
- Any suggested fix, if you have one

We acknowledge within 7 days, keep you updated while a fix is prepared, and credit you in
the advisory unless you ask otherwise. Please give us 90 days before public disclosure.

## Scope

| Component | What we care about |
|---|---|
| `discordo-core` crypto | E2EE DMs built on X25519 key agreement and ChaCha20-Poly1305 authenticated encryption; key handling, nonce reuse, and message sealing |
| `discordo-core` state | Cache and local storage of message history, identities, and settings |
| `discordo-server` auth | Argon2id password hashing, session and token handling, optional Bearer token for self-hosted instances |
| `discordo-server` API | Axum HTTP and WebSocket surface: authorization on channels, servers, membership, and role changes |
| `discordo-server` P2P | iroh QUIC transport, ticket handling, ALPN `discordo/p2p/1`, and what a peer can read without a server |
| Release pipeline | Build and signing steps, published artifacts, and their provenance |

Out of scope: third-party server instances you do not control, bugs inside Dioxus, iroh,
Axum, or other upstream dependencies (report those upstream), and physical access to an
unlocked device.

## Hardening already in place

- DMs are sealed on the client; the server never receives plaintext for them
- Passwords are hashed with Argon2id, never stored or logged in clear
- Optional Bearer token for self-hosted servers; no default credentials
- P2P mode works without any server or relay
- No credentials in the repository; only `.env.example`
