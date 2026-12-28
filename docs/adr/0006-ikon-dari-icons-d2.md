# Ikon dari icons-d2, SVG di-vendor ke repo

Target Harian membutuhkan ikon UI, dan icons-d2 menyediakan 14.263 ikon dalam 12 gaya. Tidak ada crate Rust resmi, jadi jalur yang dipakai adalah paket SVG (`@icons-d2/svg`) yang di-vendor ke `assets/icons/` dan digambar egui lewat `egui_extras` fitur `svg`.

**Considered Options**: crate ikon Rust lain (sedikit pilihan, gaya tidak konsisten); font ikon (butuh glyph map dan sulit di-tint per ikon); SVG dari sumber terpisah per ikon (lisensi dan gaya bercampur). Paket React/Flutter/Swift tidak relevan untuk aplikasi Rust.

**Consequences**: aset ikon ikut masuk binary lewat `include_image!`; `egui_extras` versi 0.38.1 (fitur `svg`) menjadi dependensi baru dan butuh konfirmasi; Solar berlisensi CC BY 4.0 sehingga `THIRD-PARTY-NOTICES.md` wajib ikut; hanya ikon yang dipakai yang di-vendor agar repo tidak membengkak. Prosedur penambahan ikon ada di `docs/ICONS.md`.
