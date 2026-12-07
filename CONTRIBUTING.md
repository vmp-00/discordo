# Kontribusi ke Discordo

Terima kasih sudah mau ikut. Panduan ini singkat: setup, tes, dan aturan PR.

## 1. Setup lingkungan

| Kebutuhan | Versi | Catatan |
|---|---|---|
| Rust | stable ≥ 1.80 | `rustup default stable` |
| Dioxus CLI | 0.6 | `cargo install dioxus-cli --version 0.6.3` |
| Node.js | 20 | hanya untuk Tailwind (`npm run css`) |
| WebView2 | — | Windows 10/11 sudah ada; Linux: `webkit2gtk-4.1` |
| Android (opsional) | NDK 26 + JDK 17 | `dx bundle --platform android` |

```bash
git clone https://github.com/vmp-00/discordo.git
cd discordo
npm install && npm run css
cargo build -p discordo-core
```

## 2. Menjalankan

```bash
cargo run -p discordo-server                       # backend REST + WS di 127.0.0.1:8080
cd crates/discordo-desktop && dx serve --platform desktop
cd crates/discordo-desktop && dx serve --platform web   # http://127.0.0.1:8080 (port dx)
```

Guest Demo Mode jalan tanpa backend: buka aplikasi, pilih "Coba Guest Demo 1-Klik".

## 3. Tes sebelum PR

```bash
cargo test --workspace          # wajib hijau
cargo clippy --workspace -- -D warnings
cd crates/discordo-desktop && dx build --platform desktop
```

Semua tes harus lulus di tiga target yang tersentuh perubahan: `discordo-core`, `discordo-server`, `discordo-desktop`.

## 4. Aturan kode

- `discordo-core` **tidak boleh** mengimpor `dioxus`, `web-sys`, atau crate UI apa pun.
- Fungsi publik mengembalikan `Result<T, DiscordoError>`; tanpa `.unwrap()` / `panic!` pada jalur I/O dan jaringan.
- Satu fitur = satu PR. Refactor terpisah dari fitur.
- Gaya UI mengikuti token CSS yang ada (`--fg`, `--muted`, `--line`, `--hover`, `--card`); jangan hardcode warna baru tanpa alasan.
- Jangan pernah meng-commit kredensial. Salin `.env.example` menjadi `.env` dan isi lokal.
- Karakter `—` (em dash) tidak dipakai di teks UI maupun dokumen; gunakan `·`.

## 5. Alur Pull Request

1. Fork, buat branch: `feat/nama-fitur`, `fix/nama-bug`, atau `docs/apa-yang-diubah`.
2. Commit kecil dengan pesan jelas (`feat(ui): tambah panel koneksi`, `fix(server): validasi upload`).
3. Buka PR ke `main`, isi template: apa yang berubah, kenapa, cara menguji.
4. Sertakan screenshot/GIF untuk perubahan UI.
5. CI harus hijau. Reviewer bisa meminta perubahan; mohon respons dalam 7 hari.

## 6. Melaporkan bug

Pakai template `Bug report` di Issues. Sertakan versi (`discordo --version` atau tag rilis), OS, target (web/desktop/android), langkah reproduksi, dan log/console.

## 7. Lisensi kontribusi

Dengan mengirim PR, kamu setuju kontribusimu dilisensikan di bawah MIT, sama seperti proyek ini.
