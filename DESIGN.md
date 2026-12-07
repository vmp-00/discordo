# DESIGN.md · Discordo

Direction owner: Wildan Fitrah Amrullah. Request: "UI mirip Discord".
Arah ini eksplisit diminta, jadi R-30 (jangan meniru produk populer) di-override
dengan catatan: struktur dan token ditiru, aset, logo, font, dan ikon Discord tidak.

Dial: ENERGY 1 / RHYTHM 1 / MOTION 1.
Alasan: aplikasi chat dipakai berjam-jam, jadi tenang (ENERGY 1), grid kolom tetap
sehingga mata tidak mencari ulang posisi (RHYTHM 1), dan gerak hanya di hover atau
state change supaya tidak mengganggu percakapan (MOTION 1).

Design Read: aplikasi chat desktop untuk pengguna Discord yang sudah punya kebiasaan
tiga kolom, dalam bahasa visual Discord-dark, dial ENERGY 1 / RHYTHM 1 / MOTION 1.

## Token terukur

Diambil dari Discord web lewat CDP `getComputedStyle` (2026-12-05), bukan dari tebakan.

| Token | Nilai | Sumber |
|---|---|---|
| Rail server | `#1E1F22` | `backgroundColor` rail, 72px |
| Sidebar kanal | `#2B2D31` | panel 302px |
| Permukaan kanal | `#313338` | `main` |
| Brand | `hsl(234.935 85.556% 64.706%)` = `#5865F2` | `--brand-500` |
| Teks normal | `#DBDEE1` | `--text-normal` turunan `neutral-*` |
| Teks muted | `hsl(232.5 3.96% 60.392%)` = `#949BA4` | `--text-muted` |
| Link | `hsl(212.795 82.564% 61.765%)` = `#00A8FC` | `--text-link` |
| Online | `hsl(141.649 44.292% 42.941%)` = `#23A55A` | `--status-positive` |
| Danger | `hsl(357.692 67.826% 54.902%)` = `#F23F43` | `--status-danger` |
| Warning | `hsl(39.505 98.058% 59.608%)` = `#F0B232` | `--status-warning` |
| Radius | `8 / 12 / 16px` | `--radius-sm/md/lg` |
| Spacing | `4 / 8 / 12 / 16 / 24px` | `--space-*` |
| Rail width | `72px` | kotak rail terukur |
| Sidebar width | `240px` | panel kanal terukur |
| Header tinggi | `48px` | `--custom-channel-header-height: 49px` |

Font: stack sistem (`system-ui, Segoe UI, Roboto, Helvetica Neue, Arial`).
Alasan: `gg sans` milik Discord dan tidak boleh didistribusikan; stack sistem paling
dekat metriknya dan tidak menambah unduhan. Inter sengaja tidak dipakai karena itu
pilihan default AI, bukan pilihan yang mencerminkan produk.

## Tema

Tiga tema, semuanya wajib lolos kontras (R-34):
`slate` (default, permukaan Discord), `oled` (hitam murni untuk layar OLED),
`nord` (biru dingin). Tidak ada tema gradient atau glassmorphism.

## Alasan keputusan

- Warna: neutral Discord supaya pengguna lama langsung tahu di mana kanal, chat, dan member.
- Layout: tiga kolom tetap 72/240/flex/240, alasan: satu-satunya susunan yang membuat
  perpindahan kanal dan anggota tidak memindahkan isi chat.
- Tipografi: 14-16px, karena Discord membaca pesan padat, bukan judul besar.
- Spacing: skala 4px, supaya baris pesan dan item kanal punya ritme sama.
- Ikon: glyph inline relevan (hash untuk kanal teks, speaker untuk voice, pin, react),
  bukan sparkle atau bintang.
- Shadow: hanya modal dan drawer (penanda elevasi), tidak di kartu atau tombol.
- Gerak: 150-300ms `cubic-bezier(0.34, 1.56, 0.64, 1)` hanya di hover, buka modal,
  dan pesan baru; mati total saat `prefers-reduced-motion`.

## Batas

Tidak ada aset Discord yang dipakai: logo, ikon, font, avatar, dan teks Discord tidak
disalin. Data server dan anggota adalah demo Guest Demo yang jelas berlabel.

## Override tema: Obsidian (Anti-Slop overhaul)

Tema `slate` diganti palet Obsidian sesuai permintaan eksplisit. Token Discord di atas
tetap sebagai referensi struktur, bukan warna. Token aktif ada di `tailwind.css`
(`[data-theme="slate"]`), dan setiap nilai di bawah adalah sumbernya.

| Tier | Peran | Nilai |
|---|---|---|
| 0 | Server rail | `#060608` |
| 1 | Sidebar kanal & anggota | `#0A0B0E`, garis `rgba(255,255,255,.06)` |
| 2 | Kanvas chat | `#0E1015` + radial glow `rgba(99,102,241,.07)` blur |
| 3 | Kartu, input, toolbar | `#14171F`, inner highlight `inset 0 1px 0 rgba(255,255,255,.06)` |

Aksen `#6366F1`, link `#818CF8`. Tidak ada abu-abu slate campuran: setiap permukaan
memakai salah satu dari empat tier di atas. Tema `oled` dan `nord` tetap ada dan
mendapat `--card` masing-masing agar tier 3 tidak jatuh ke warna yang salah.

Jendela desktop frameless: `with_decorations(false)` + `with_menu(None)`, titlebar
34px buatan sendiri (`src/components/layout/titlebar.rs`) dengan drag via
`drag_window()`, minimize/maximize/close memakai `DesktopService`. Web dan Android
tidak merender titlebar (`AppTitleBar` no-op).
