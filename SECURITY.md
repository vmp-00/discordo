# Security Policy

## Reporting a vulnerability

Please do not open a public issue for security problems.

- [Security advisory](https://github.com/vmp-00/discordo/security/advisories/new) (preferred, private)
- or email `vemprs@users.noreply.github.com`

Include the version, platform, reproduction steps, and impact. We reply within 7 days and credit you on request.

## Scope

| In scope | Out of scope |
|---|---|
| `discordo-core` (crypto, state, cache) | Third-party server instances |
| `discordo-server` (HTTP, WS, P2P, auth) | Bugs in Dioxus, iroh, or other upstream dependencies |
| Build and release workflows | Physical attacks on a user's device |

## What already exists

- DMs are sealed client-side: X25519 + ChaCha20-Poly1305
- Server passwords are hashed with Argon2id
- Optional Bearer token for self-hosted servers
- No credentials in the repo; only `.env.example`
