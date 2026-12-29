# Target Harian: Roadmap (2026-12-28)

Status: baseline kerja, bukan spesifikasi final. Status harian di `docs/PROGRESS.md`; keputusan arsitektur panjang di `docs/adr/`.

## 1. Tujuan & non-tujuan

- Tujuan: papan to-do Windows lokal yang membuat check-in maksimal 2 klik dan langsung menggerakkan meteran Progres, Pace, Momentum, serta Grade. v0.1 cukup untuk impor jadwal CSV, mencatat progres sepanjang hari, dan melihat posisi sekilas.
- Penerima/pengguna: Ahmad Afif sebagai pengguna tunggal di Windows; v0.1 menyimpan data hanya di perangkat, sinkronisasi multi-device direncanakan setelah v0.1 (§9).
- Non-tujuan (sengaja tidak dikerjakan di v0.1):
  - Berbagi template rutin.
  - Tombol "Lagi malas", hari minimum, boss task.
  - Heatmap, rekap mingguan, kalibrasi target.
  - Tema game nyata, XP, level, toko reward.
  - Linux, hotkey global, widget mini, cloud, AI.

## 2. Prinsip

1. Check-in maksimal 2 klik; mencatat tidak boleh lebih capek dari mengerjakan.
2. Gagal itu murah: momentum turun pelan, tanpa streak yang hangus jadi nol.
3. Data terpisah dari tampilan: tema baru cukup menggambar ulang `Snapshot` yang sama.
4. Kelola risiko, bukan fitur: teknis, penerima, kapasitas.
5. Tahap selesai karena lulus gerbang keluar, bukan karena kalender; kompleksitas harus membuktikan manfaatnya dengan putusan Adopt / Defer / Reject.

## 3. Peta tahap

| Tahap | Fokus | Gerbang keluar (terukur) |
|---|---|---|
| **M1** ▶ | `crates/core`: rumus S, E(t), M, Grade; parser CSV; event dan undo | `cargo test -p core` lulus vektor 19:09 (angka di `AGENTS.md` §5) |
| **M2** | `crates/store`: skema SQLite, migrasi, impor CSV dengan pratinjau | Contoh CSV terimpor; tutup lalu buka aplikasi, data utuh |
| **M3** | Papan: tiga kolom, kartu, aksi cek/jumlah/durasi, undo | Tiga tipe task tercatat maksimal 2 klik; undo mengembalikan angka sebelumnya |
| **M4** | Meteran dan statistik: HUD, kategori, 7 hari terakhir | Semua angka tampil dari data nyata dan cocok dengan `crates/core` |
| **M5** | Tray, notifikasi, penjadwal | Pengingat muncul saat window tersembunyi, di Windows |
| **M6** | Pakai nyata 7 hari | 7 hari berturut-turut mencatat; setiap gangguan tercatat di `docs/PROGRESS.md`; data utuh |
| **GERBANG KEPUTUSAN** | Lihat §7 | Tanpa lulus, v0.2 tidak dimulai |
| **v0.2** (bersyarat) | Tiga pengaturan timer per task; pelacakan aplikasi dan judul tab | Timer konsisten saat window tersembunyi; segmen tercatat tanpa `timer_tick`; `cargo test --workspace` lulus |
| **v0.3** (bersyarat) | Poin dinamis; tema Kalender slot lalu tema lain; ekstensi browser | Putusan Adopt / Defer / Reject per tema, diuji di Windows |
| **v0.4** (bersyarat) | `Asian Strict` memblokir memakai pemantau yang sama | Blokir dan overlay hanya aktif di mode itu; mode lain tidak terpengaruh |

Jika gerbang keputusan gagal, proyek berhenti pada v0.1 yang tetap bernilai.

## 4. Keputusan terkunci (strategis)

Sumber kebenaran keputusan lintas tahap. Perubahan butuh izin pemilik. Keputusan implementasi per bagian ada di `docs/PROGRESS.md`.

| Topik | Keputusan | Alasan | Tanggal |
|---|---|---|---|
| Hari dimulai | `day_start_hour` bawaan 04:00; batas hari bukan tengah malam | mengikuti jam tidur pengguna; semua hitungan "hari ini" memakai batas ini | 2026-12-28 |
| Impor CSV | Pemisah kolom hanya `,`; `;` hanya pemisah di dalam satu nilai (mis. `days` = `mon;thu`); BOM UTF-8 dibuang; baris salah ditolak dengan nomor baris | Excel regional Indonesia menyimpan CSV dengan `;`, jadi berkas berpemisah `;` harus disimpan ulang sebagai koma; daftar `days` di Blueprint memakai `;` | 2026-12-28 |
| Momentum | `M = αS + (1−α)M` kemarin; α = 0,1 / 0,2 / 0,3 / 0,4, bawaan 0,2; hari tanpa task tidak mengubah M | menggantikan penalti idle 2–15 poin per jam yang menghabiskan nilai 100 (ADR-0004) | 2026-12-28 |
| ID | `TaskId` dan `EventId` memakai UUIDv7 kanonik, dibuat lokal tanpa koordinasi | rencana multi-device + cloud: ID harus unik saat data digabung (ADR-0005) | 2026-12-28 |
| Sumber data | Tabel `event` append-only; skor dihitung ulang dari event, tidak disimpan | undo dan hitung ulang berlaku surut (ADR-0001) | 2026-12-28 |
| eframe 0.38.1 | Tampilan di `App::ui`, pekerjaan latar di `App::logic`; `App::update` tidak dipakai | `App::logic` tetap dipanggil saat window tersembunyi dengan `request_repaint` (ADR-0003) | 2026-12-28 |
| Pemantau jendela | Mengamati di semua mode (opt-in per task); memblokir hanya di `Asian Strict`; `windows` masuk build bawaan mulai M5.1 (P-WIN32-B, 2026-12-29), overlay/minimize di balik feature `asian-strict` | pelacakan aplikasi v0.2 membutuhkan pemantau di semua mode (ADR-0002); tray M5.1 tidak mungkin tanpa Win32 | 2026-12-28 |
| Tema | `trait Skin` ditunda sampai tema ke-2 (Kalender slot, v0.3) | satu tema belum membuktikan seam yang benar | 2026-12-28 |
| Ikon | Semua ikon UI dari icons-d2; SVG di-vendor di `assets/icons/`, kredit di `THIRD-PARTY-NOTICES.md` | satu bahasa visual dan lisensi jelas; tidak ada paket Rust resmi (ADR-0006) | 2026-12-28 |

## 5. Risiko

| Risiko | Jenis | Kemungkinan / dampak | Pencegahan atau pemicu mitigasi |
|---|---|---|---|
| Pengingat tidak muncul saat window tersembunyi | teknis | tinggi / tinggi | Thread penjadwal sendiri yang mengirim toast; diuji di M5 |
| Klik tray tidak direspons | teknis | sedang / tinggi | Ikon dibuat di thread utama; handler memanggil `ctx.request_repaint()`, aksi diproses di `logic` |
| Tombol tutup mematikan aplikasi | teknis | sedang / tinggi | Kirim `CancelClose`, lalu sembunyikan window; diuji di M5 |
| Toast tanpa identitas aplikasi | teknis/eksternal | sedang / sedang | Daftarkan AppUserModelID lewat installer; saat uji pakai ID PowerShell |
| Laptop sleep saat timer berjalan | teknis | sedang / sedang | Deteksi lompatan waktu, lalu jeda otomatis; diuji di M5 |
| Lingkup v0.1 membengkak (tema, poin, timer rules) | kapasitas | tinggi / sedang | Non-tujuan §1; fitur v0.2 hanya setelah gerbang §7 |

## 6. Jalur R&D: Adopt / Defer / Reject

| Kandidat | Putusan awal | Target |
|---|---|---|
| Pelacakan aplikasi dan judul tab (`GetForegroundWindow`) | Defer | v0.2 |
| Sinkronisasi cloud multi-device | Defer | setelah v0.4 |
| Animasi ikon icons-d2 | Defer | setelah v0.2 |
| Poin dinamis `P` | Defer | v0.3 |
| Tema Kalender slot (`trait Skin`) | Defer | v0.3 |
| Ekstensi browser untuk mencocokkan URL | Defer | v0.3 |

Tiap kandidat ditulis satu halaman sebelum kerja: hipotesis, spike berbatas waktu, kriteria gagal, metrik sukses.

## 7. Gerbang keputusan eksternal

Varian uji pakai (pribadi): sebelum v0.2, pemilik memakai v0.1 selama 7 hari berturut-turut. Setiap gangguan dicatat di "Temuan" `docs/PROGRESS.md`. Lulus bila 7 hari tercatat dan tidak ada kehilangan data setelah tutup/buka atau restart. Gagal → perbaiki v0.1 lebih dulu dan tunda v0.2.

## 8. Gerbang mutu per tahap

Dimensi yang diperiksa: fungsional · keandalan · keamanan · performa · kompatibilitas. Angka batas dikunci setelah pengukuran langsung di Windows uji (versi menyusul, §9).

- Fungsional: `cargo test --workspace` lulus; vektor M1 di `AGENTS.md` §5 cocok persis.
- Keandalan: data utuh setelah tutup/buka; baris CSV salah ditolak dengan nomor baris; input rusak tidak membuat panic.
- Keamanan: tidak ada rahasia/token di repo, log, atau pesan error; v0.1 tidak membuka koneksi jaringan.
- Performa: tidak ada query SQLite per frame; `Snapshot` dihitung saat ada `event` atau tiap detik selama timer berjalan.
- Kompatibilitas: build Windows dengan eframe 0.38.1; `egui_plot` memakai versi egui yang sama.

## 9. Terbuka

Catatan keputusan 2026-12-28: paket `crates/core` tetap bernama `core`, dan dependensi `uuid` (fitur `v7`, `std`) + `chrono` (tanpa fitur `clock`) disetujui untuk M1.1. Rincian dan buktinya di `docs/planner/archive/M1.1/PAUSE-M1.1.md` bagian KEPUTUSAN. Catatan keputusan 2026-12-29: penyimpanan `crates/store` memakai `rusqlite` fitur `bundled`, dan zona waktu `event` disimpan sebagai waktu lokal tanpa zona (`YYYY-MM-DD HH:MM:SS`); rincian di `docs/planner/archive/M2.1/PAUSE-M2.1.md` bagian KEPUTUSAN. Daftar di bawah hanya berisi yang masih terbuka.

- Desain sinkronisasi cloud (konflik `event`, auth, enkripsi, identitas perangkat) — butuh ADR baru sebelum tahap cloud dimulai.
- Pemuatan ikon: `egui_extras` fitur `svg` sebagai dependensi baru, atau rasterisasi SVG saat build — perlu konfirmasi sebelum M3.1.
- Versi minimum Windows: Windows 10 21H2 (10.0.19044) dan Windows 11 (P-MINWIN-A, 2026-12-29). Mesin uji: 10.0.19044; Windows 11 belum teruji di mesin mana pun.
- Nama produk/repo final (sekarang "Target Harian"; folder kerja `Project_LazyNot`).
- Apakah `Blueprint aplikasi target harian.md` tetap di root sebagai acuan atau dipindah ke `docs/` setelah v0.1.

## 10. Langkah terdekat

1. Selesaikan M1.1: struct domain + rumus S, E(t), M, Grade di `crates/core` (cocok dengan `▶` di `docs/PROGRESS.md`).
2. Konfirmasi nama paket `core` dan crate `uuid` (§9) agar `cargo test -p core` bisa dijalankan.
3. Setelah M1.1 ✅, lanjut M1.2 parser CSV.
