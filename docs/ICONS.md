# Ikon: icons-d2

Sumber tunggal ikon UI: [icons-d2](https://github.com/godwin159/icons-d2). Tidak ada crate Rust resmi; yang dipakai adalah paket SVG dan MCP server-nya, lalu SVG di-vendor ke repo.

## Set dan lisensi

| Set | Gaya | Lisensi | Catatan |
|---|---|---|---|
| Solar | Linear, Bold, Outline, Bold Duotone, dll. | CC BY 4.0 | **Bawaan**. Wajib kredit 480 Design. |
| Pixelarticons | Pixel | MIT | Untuk tema pixel nanti. |
| withicons Sticker | Multicolor | MIT | Tidak bisa di-tint. |
| Vadivam | Linear | MIT | Alternatif. |

Aturan: satu layar memakai satu set dan satu gaya. Jangan mencampur Solar Linear dengan Pixelarticons dalam satu papan. Kredit Solar ada di `THIRD-PARTY-NOTICES.md`.

## Menambah ikon

1. Cari ikon lewat MCP `icons-d2`:
   - `icons-d2_list_icon_sets`
   - `icons-d2_search_icons` dengan `query`, `set`, `style`
   - `icons-d2_get_icon` dengan `platform: "svg"`, `set`, `style`

   MCP-nya **mati secara bawaan** di `opencode.json` (`"mcp.servers.icons-d2.disabled": true`) agar tiap giliran `scripts/ai-loop.ps1` tidak membayar proses `npx` dan tool peramban. Saat mulai pekerjaan UI, ubah nilainya menjadi `false` lalu buka sesi baru; matikan lagi (`true`) bila bagian UI selesai. Bila MCP tidak tersedia, pakai jalur `npm pack` di bawah.
2. Ambil SVG dari hasil `get_icon`, simpan ke:
   ```
   assets/icons/<set>/<nama>.svg
   ```
   Contoh: `assets/icons/solar/alarm-linear.svg`.
3. Jangan mengedit isi SVG. Biarkan `currentColor` dan stroke 1.5 dari sumber.
4. Tidak ada manifest: `egui::include_image!` meng-embed SVG saat kompilasi.
5. Bila set baru dipakai, tambahkan kreditnya ke `THIRD-PARTY-NOTICES.md` pada perubahan yang sama.

Alternatif tanpa MCP: `npm pack @icons-d2/svg`, lalu salin dari `svg/<nama>.svg` (Solar) atau `pixelarticons/svg/<nama>.svg`. Jangan menambah `@icons-d2/*` sebagai dependensi runtime aplikasi; yang masuk repo hanya berkas SVG yang dipakai.

## Memakai di egui

Dependensi (butuh konfirmasi pemilik sebelum ditambahkan):

```toml
# crates/app/Cargo.toml
egui_extras = { version = "0.38.1", features = ["svg"] }
```

Sekali saat startup:

```rust
egui_extras::install_image_loaders(ctx);
```

Lalu di mana pun:

```rust
let icon = egui::Image::new(egui::include_image!(
    "../../../assets/icons/solar/bell-linear.svg"
))
.tint(ui.visuals().text_color())
.fit_to_exact_size(egui::vec2(16.0, 16.0));

ui.add(icon);
```

Catatan API (diverifikasi untuk egui/eframe 0.38.1):

- `include_image!` meng-embed bytes dan memakai URI `bytes://...`; ekstensi `.svg` membuat loader SVG yang aktif.
- Fitur `svg` pada `egui_extras` cukup untuk aset embedded; fitur `file`/`image` tidak diperlukan.
- `Image::tint` hanya untuk ikon monokrom (`currentColor`). Jangan men-tint Sticker multicolor.
- Path `include_image!` relatif terhadap berkas `.rs` yang memakainya.

## Aturan ukuran dan warna

- 16 px: ikon inline di teks/label.
- 20 px: tombol dan aksi kartu.
- 24 px: navigasi dan HUD.
- Warna mengikuti `ui.visuals()`; jangan hard-code warna hex di kode UI.
- Stroke tetap 1.5; jangan mengubah stroke per pemakaian.
- Setiap tombol ikon punya tooltip atau label teks.

## Ikon tray

Ikon notification area adalah satu-satunya ikon biner di repo; ia diturunkan dari SVG Solar yang sudah di-vendor, bukan digambar ulang.

| Hal | Nilai |
|---|---|
| Berkas | `assets/icons/tray/target-harian.ico` |
| SVG sumber | `assets/icons/solar/checklist-linear.svg` (Solar Linear, tidak disunting) |
| Warna rasterisasi | `#3B82F6` (satu warna solid, terbaca di taskbar terang dan gelap) |
| Ukuran | 16 px dan 32 px, dua entri 32-bit BMP dalam satu ICO |
| Tanggal | 2026-12-29 |

Prosedur (tanpa alat konversi, tanpa dependensi baru, tanpa build script):

```
cargo run -p app --example tray_icon
```

`crates/app/examples/tray_icon.rs` membaca SVG sumber, mengganti `currentColor` dengan warna di atas (berkas SVG tidak berubah), merasterisasi lewat `egui_extras::image::load_svg_bytes_with_size` pada `egui::SizeHint::Width(16|32)`, lalu menulis ICO. Setiap kanal ditulis sebagai alpha **straight**, bukan premultiplied seperti yang disimpan `egui::Color32`, karena BMP 32-bit di dalam ICO tidak menerima alpha premultiplied; `crates/app/tests/tray_icon.rs` memaku bahwa piksel paling opak entri 16 px berwarna `#3B82F6` +-2 per kanal. Aplikasi meng-embed hasilnya dengan `include_bytes!` dan memilih entri terdekat dengan `GetSystemMetrics(SM_CXSMICON)`, jadi ikon tetap ada bila `.exe` disalin keluar dari repo. Jangan menjalankan generator sebagai bagian build.

## Larangan

Aturan wajib lintas peran (sumber tunggal icons-d2, larangan emoji sebagai ikon) ada di `AGENTS.md` §3 dan tidak diulang di sini. Rincian prosedur:

- Jangan menyalin seluruh library; hanya ikon yang dipakai.
- Jangan menggambar ulang ikon sendiri.
- Jangan memakai set di luar daftar tanpa keputusan pemilik.

## Verifikasi

- `cargo check -p app` lulus dan tidak ada aset yang hilang.
- Ikon tampil pada ukuran yang diminta dan ikut warna teks.
- Kredit set yang dipakai ada di `THIRD-PARTY-NOTICES.md`.
