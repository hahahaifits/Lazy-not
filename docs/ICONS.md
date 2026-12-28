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

1. Cari ikon lewat MCP `icons-d2` (sudah terpasang di `opencode.json`):
   - `icons-d2_list_icon_sets`
   - `icons-d2_search_icons` dengan `query`, `set`, `style`
   - `icons-d2_get_icon` dengan `platform: "svg"`, `set`, `style`
2. Ambil SVG dari hasil `get_icon`, simpan ke:
   ```
   assets/icons/<set>/<nama>.svg
   ```
   Contoh: `assets/icons/solar/bell-linear.svg`.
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

## Larangan

- Jangan memakai emoji sebagai ikon UI.
- Jangan menyalin seluruh library; hanya ikon yang dipakai.
- Jangan menggambar ulang ikon sendiri.
- Jangan memakai set di luar daftar tanpa keputusan pemilik.

## Verifikasi

- `cargo check -p app` lulus dan tidak ada aset yang hilang.
- Ikon tampil pada ukuran yang diminta dan ikut warna teks.
- Kredit set yang dipakai ada di `THIRD-PARTY-NOTICES.md`.
