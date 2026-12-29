PAUSE
Bagian     : M3.1
Sebab      : Papan tiga kolom menampilkan ikon status/tombol dari `assets/icons/`, dan cara memuat SVG di egui adalah dependensi baru yang menurut `ROADMAP.md:100` harus dikonfirmasi pemilik sebelum M3.1.
Fakta      : - `docs/PROGRESS.md` M3.1: kartu menampilkan tipe, kategori, target, dan label "telat"; pindah kolom mengikuti progres; ikon status/tombol dari `assets/icons/` (icons-d2).
             - `crates/app` belum ada; workspace baru berisi `crates/core` dan `crates/store`. `assets/` juga belum ada; ikon akan di-vendor ke `assets/icons/solar/*.svg` lewat MCP `icons-d2` (`docs/ICONS.md:16-31`).
             - `ROADMAP.md:100`: "Pemuatan ikon: `egui_extras` fitur `svg` sebagai dependensi baru, atau rasterisasi SVG saat build — perlu konfirmasi sebelum M3.1."
             - `docs/ICONS.md:33-65` sudah menulis jalur `egui_extras = "0.38.1"` fitur `svg`, `install_image_loaders(ctx)`, dan `include_image!`, dengan catatan API "diverifikasi untuk egui/eframe 0.38.1"; baris 35 menegaskan dependensi itu butuh konfirmasi pemilik.
             - `docs/adr/0006`: `egui_extras` versi 0.38.1 (fitur `svg`) menjadi dependensi baru dan butuh konfirmasi; Solar CC BY 4.0 wajib dikreditkan. Kredit Solar sudah ada di `THIRD-PARTY-NOTICES.md`, dan rencana hanya memakai Solar Linear, jadi tidak perlu mengubah kredit. `THIRD-PARTY-NOTICES.md` dan `docs/ICONS.md` tidak ada di daftar berkas yang boleh ditulis executor/planner.
             - `eframe` 0.38.1 sudah keputusan terkunci `ROADMAP.md` §4; PAUSE ini tidak mempertanyakannya.
             - Versi dependensi transitif opsi mana pun **perlu dicek** dengan `cargo tree` saat disetujui, bukan dikarang di sini.

Opsi P-ICON:
- P-ICON-A "egui_extras 0.38.1 fitur svg" — Langkah: tambah `egui_extras` ke `crates/app/Cargo.toml`, panggil `install_image_loaders` sekali saat startup, gambar ikon dengan `egui::include_image!` lalu `Image::tint` warna teks. Dampak: sesuai `docs/ICONS.md`/ADR-0006, SVG tetap tajam dan ikut `currentColor`, tanpa langkah build tambahan. Biaya: satu dependensi baru + transitifnya; binary dan waktu build sedikit bertambah. Risiko: harus sejalur versi dengan egui 0.38.1; API loader SVG sudah diverifikasi di dokumen.
- P-ICON-B "rasterisasi saat build" — Langkah: build script merasterisasi SVG menjadi PNG/atlas di `OUT_DIR` memakai pustaka rasterizer (dependensi build baru; nama/versi perlu dicek). Dampak: tanpa `egui_extras` saat runtime. Biaya: build script, dependensi baru lagi, glyph harus putih agar bisa di-tint, dan `docs/ICONS.md` harus ditulis ulang oleh pemilik. Risiko: kode khusus lebih banyak; setiap ikon baru menuntut pipeline build; hasil tint/anti-alias bisa berbeda.
- P-ICON-C "PNG praraster di repo" — Langkah: rasterisasi ikon sekali di luar aplikasi, simpan PNG di `assets/icons/`, gambar dengan dukungan PNG bawaan egui. Dampak: tanpa dependensi Rust baru. Biaya: langkah manual per ikon, aset ganda, glyph harus putih untuk tint, `docs/ICONS.md` jadi tidak akurat (pemilik harus menyunting). Risiko: aset menyimpang dari sumber, kehilangan `currentColor`, manual error.

Opsi P-DAYS (kecil, sekalian):
- P-DAYS-A "`days` kosong = setiap Hari" — template tanpa jadwal muncul sebagai kartu setiap Hari. Dampak: perilaku bawaan paling sederhana; task yang tidak ingin muncul harian memakai tanggal/hari tertentu. Risiko: template tanpa `days` yang dimaksud "manual" ikut muncul.
- P-DAYS-B "`days` kosong = tidak dijadwalkan" — hanya template dengan hari/tanggal yang cocok hari ini yang muncul. Dampak: kendali lebih ketat. Risiko: template hasil impor tanpa kolom `days` tidak pernah tampil, padahal CSV Blueprint menganggap `days` opsional (`Blueprint…:112-114`).

Rekomendasi: P-ICON-A + P-DAYS-A. Alasan: P-ICON-A adalah jalur yang sudah ditulis dan diverifikasi di `docs/ICONS.md` serta ADR-0006, menjaga SVG sebagai satu sumber aset dan tint mengikuti tema; P-DAYS-A adalah arti paling wajar untuk template rutin dan menjaga impor CSV tanpa `days` tetap berguna. Untuk P-ICON-A, `cargo tree` saat persetujuan menentukan daftar transitif yang sebenarnya.

Catatan    : 1. `PLAN-M3.1.md` akan membawa ASUMSI: batas Hari 04:00 (keputusan terkunci), hanya Hari ini yang diwujudkan menjadi `task_harian` pada M3.1 (Hari yang terlewat tidak diisi ulang), hanya set Solar Linear, dan `eframe` 0.38.1; koreksi pemilik bisa ditulis saat menjawab PAUSE ini.
             2. M2.2 sudah PASS (`REVIEW-M2.2.md`). Executor berikutnya menutup M2.2 (`✅`) dan membuka M3.1 (`▶`) sebelum menjalankan brief M3.1.
Butuh      : ya — pilih P-ICON (A/B/C) dan P-DAYS (A/B). Pemilik cukup mengubah `docs/planner/STATE.md` (`note:` berisi pilihan, mis. `note: P-ICON-A + P-DAYS-A`, dan `actor: planner, phase: plan`) atau mengedit berkas ini. Setelah itu planner menulis `PLAN-M3.1.md`.

KEPUTUSAN  : pemilik memilih **P-ICON-A + P-DAYS-A** pada 2026-12-29. `egui_extras` 0.38.1 fitur `svg` disetujui sebagai dependensi baru `crates/app`; template dengan `days` kosong tampil setiap Hari. Pemilik juga menyetujui penyelarasan `Blueprint aplikasi target harian.md:115` (pemisah kolom hanya `,`) dan baris itu sudah diperbarui.
Catatan izin: pemilik hanya memberi izin menyunting Blueprint baris 115 dan `ROADMAP.md` baris 48 + catatan zona waktu. `ROADMAP.md:100` (baris ikon) belum disunting dan masih berbunyi "perlu konfirmasi sebelum M3.1"; keputusan P-ICON-A tercatat di sini sampai pemilik mengizinkan penyelarasan.
Batas bukti : `egui_extras` 0.38.1 belum diuji di mesin ini; daftar dependensi transitif harus dicek dengan `cargo tree` saat executor menambahnya, dan angka versi tidak boleh dikarang.
