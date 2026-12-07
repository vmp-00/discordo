# Kebijakan Keamanan

## Melaporkan celah

Jangan buka issue publik untuk masalah keamanan.

- [Security advisory](https://github.com/vmp-00/discordo/security/advisories/new) (disarankan, privat)
- atau email ke `vemprs@users.noreply.github.com`

Sertakan: versi, platform, langkah reproduksi, dan dampak. Kami balas dalam 7 hari dan memberi kredit bila diminta.

## Cakupan

| Masuk cakupan | Di luar cakupan |
|---|---|
| `discordo-core` (kripto, state, cache) | Instance server pihak ketiga |
| `discordo-server` (HTTP, WS, P2P, auth) | Bug di Dioxus, iroh, atau dependensi upstream |
| Build dan workflow rilis | Serangan fisik pada perangkat pengguna |

## Yang sudah ada

- DM disegel di klien: X25519 + ChaCha20-Poly1305
- Password server di-hash Argon2id
- Token Bearer opsional untuk server mandiri
- Tidak ada kredensial yang disimpan di repo; hanya `.env.example`
