# PROGRESS: Target Harian

Legenda: `▶` aktif (hanya satu) · `✅` selesai · `⬜` belum · `⛔` gerbang tertunda

## Ringkasan

- Bagian aktif: M2.2: impor CSV dengan pratinjau
- Diperbarui: 2026-12-29
- Terblokir: tidak ada
- Gerbang tertunda (⛔): tidak ada

## Keputusan terkunci (taktis)

Ubah hanya dengan izin eksplisit. Keputusan strategis lintas tahap ada di `ROADMAP.md` §4.

| Topik | Keputusan | Alasan | Tanggal |
|---|---|---|---|
| Loop dua peran | Planner menulis `PLAN-*`/`REVIEW-*`, eksekusi menulis kode/`REPORT-*`; kotak surat `docs/planner/STATE.md`; orkestrator `scripts/ai-loop.ps1` | memisahkan penilai dari penulis kode; giliran dibaca dari berkas, bukan dari chat (ADR-0007) | 2026-12-28 |
| Peran fixer | Agen ketiga `fixer` masuk loop di antara executor dan planner: menjalankan `cargo check` + `cargo test`, memperbaiki maksimal dua putaran, menulis `DIAG-*`; buntu → planner (`phase: decide`) → `PAUSE-*` untuk pemilik | tes selalu jadi gerbang sebelum dinilai; konteks fixer dibatasi agar murah; keputusan fatal tetap di pemilik (ADR-0008) | 2026-12-28 |
| Ikon | Semua ikon UI dari icons-d2, SVG di-vendor di `assets/icons/`, prosedur `docs/ICONS.md` | satu bahasa visual, lisensi jelas, tanpa paket Rust resmi (ADR-0006) | 2026-12-28 |

## Bagian

### M1.1: domain struct + rumus S, E(t), M, Grade ✅

Tujuan: tipe domain dan fungsi murni `snapshot()` di `crates/core` menghitung S, E(t), pace, M, dan Grade sesuai vektor contoh blueprint.
Lingkup (boleh disentuh): `crates/core/src/`, `crates/core/Cargo.toml`
Di luar lingkup: parser CSV, tabel SQLite, UI egui, tray, notifikasi.
Bergantung pada: tidak ada.
Selesai bila:
- [x] Tipe `Task`, `Event`, `Snapshot`, `Action`, `Card`, `Grade` ada; `crates/core` tidak bergantung pada egui, SQLite, atau jam sistem.
- [x] `TaskId` dan `EventId` memakai UUIDv7 (`ROADMAP.md` §4).
- [x] Vektor uji M1 di `AGENTS.md` §5 lulus persis (S, E, pace, grade, M).
- [x] Hari pertama M = S; hari tanpa task tidak mengubah M.
- [x] Verifikasi lulus (`AGENTS.md` §5).
Catatan sesi:
- 2026-12-28: dokumen tata kelola dibuat (AGENTS, ROADMAP, PROGRESS, GLOSSARY, `docs/adr/`); kode belum ada.
- 2026-12-28: peran planner dipisah ke `AGENTS-PLAN.md`; loop lewat `docs/planner/` + `scripts/ai-loop.ps1`; ikon icons-d2 (ADR-0006, ADR-0007); MCP `icons-d2` terpasang di `opencode.json`.
- 2026-12-28: rustup stable 1.101.0 (MSVC) terpasang; agen ketiga `fixer` ditambahkan (tes + diagnosis, konteks minimal, eskalasi ke planner).
- 2026-12-28: M1.1 dieksekusi (pemilik memilih P1-A + P2-A): workspace `crates/core` dengan tipe domain dan `snapshot()` murni. Tes ditulis lebih dulu (merah: `E0432 unresolved imports`), lalu hijau: `cargo test -p core` 21 tes, `cargo check --workspace`, `cargo test --workspace` semua exit 0. Rincian di `docs/planner/REPORT-M1.1.md`; menunggu `DIAG` + `REVIEW`.
- 2026-12-28: `REVIEW-M1.1.md` verdict PASS (semua kriteria lulus, 21 tes hijau, tanpa pelanggaran aturan keras). Bagian ditutup `✅` dan M1.2 dibuka `▶`.

### M1.2: parser CSV ✅

Tujuan: parser CSV di `crates/core` menerima pemisah kolom `,` saja (titik koma hanya pemisah di dalam satu nilai, mis. `days` = `mon;thu`), membuang BOM UTF-8, menolak baris salah dengan nomor baris, dan membaca `days` (rentang, tanggal, daftar `;`).
Selesai bila: contoh CSV blueprint terbaca; baris salah ditolak dengan nomor baris; tes di `crates/core` lulus.
Catatan sesi:
- 2026-12-28: M1.2 dieksekusi mengikuti KEPUTUSAN pemilik P-CSV-A: modul `crates/core/src/import.rs` (`import_csv`, `ImportRow`, `Days`, `DayEntry`, `ImportError`, `ImportOutcome`) dan 13 tes di `crates/core/tests/csv_import.rs`, ditulis tes-dulu (merah `E0432`), lalu hijau. `crates/core/Cargo.toml` menambah `csv = "1.4.0"`; `cargo tree -p core -e normal` = `csv` 1.4.0 + `csv-core`/`memchr`/`itoa`/`ryu`/`serde_core`. Rincian di `docs/planner/REPORT-M1.2.md`; menunggu `DIAG` + `REVIEW`.
- 2026-12-28: `REVIEW-M1.2.md` verdict REWORK (nomor baris galat bukan baris fisik untuk CRLF dan baris kosong). Perbaikan mengikuti bagian "Revisi REWORK" `PLAN-M1.2.md`: `physical_line()` di `import.rs` menghitung baris dari teks asli (offset `csv` dimajukan melewati terminator, `\r\n`/`\n`/`\r` = satu pemisah), empat tes nomor baris ditulis lebih dulu (merah: 2→3, 3→5, 5→6, 1→2), lalu hijau. Ditambah assert `kind` pada contoh Blueprint, kasus `target` kosong/`0` untuk `duration`, dan tes baris salah setelah nilai berkutip multi-baris. `cargo test -p core` 39 tes, `check`/`test --workspace`, `clippy -D warnings`, `fmt --check` exit 0. Rincian di `docs/planner/REPORT-M1.2.md`.
- 2026-12-28: `REVIEW-M1.2.md` verdict PASS (semua kriteria lulus, 39 tes hijau, tanpa pelanggaran aturan keras; nomor baris fisik diverifikasi planner dengan 20 input adversarial). Bagian ditutup `✅` dan M1.3 dibuka `▶`.

### M1.3: event dan undo ✅

Tujuan: `event` progres/mulai/jeda/koreksi di `crates/core`; undo sebagai koreksi negatif.
Selesai bila: undo mengembalikan angka sebelumnya; tidak ada jalur ubah/hapus event; tes lulus.
Catatan sesi:
- 2026-12-28: M1.3 mengikuti `PLAN-M1.3.md` dan asumsi A-UNDO-1..4 di dalamnya. Tes ditulis lebih dulu di `crates/core/tests/actions.rs` (9 tes) dan MERAH (exit 1: `E0432` untuk `core::record_action`/`core::ActionError`, tiga `E0599` untuk `EventKind::Correction`), lalu implementasi: `EventKind::Correction(i64)` sebagai jenis keempat, modul `crates/core/src/action.rs` (`record_action`, `ActionError`), `Action::task_id()` internal, dan `achieved_amount` di `score.rs` kini menjumlah dulu (`progress + menit timer + koreksi`) baru menjepit 0..target. `cargo test -p core` 48 tes (0+9+5+18+5+11); 21 tes M1.1 dan 18 tes M1.2 hijau tanpa diubah. `check`/`test --workspace`, `clippy -D warnings`, `fmt --check` exit 0. Rincian dan deviasi di `docs/planner/REPORT-M1.3.md`; menunggu `DIAG` + `REVIEW`.
- 2026-12-29: `REVIEW-M1.3.md` verdict PASS (semua kriteria lulus, tanpa pelanggaran aturan keras; 8 Celah dicatat untuk bagian lain). Bagian ditutup `✅` dan M2.1 dibuka `▶`.

### M2.1: skema SQLite dan migrasi ✅

Tujuan: `crates/store` membuat tabel `template`, `task_harian`, `event`, `setting` beserta migrasi versi.
Selesai bila: database baru terbuat; migrasi berjalan; API store menolak `UPDATE`/`DELETE` pada `event`.
Catatan sesi:
- 2026-12-29: M2.1 mengikuti `PLAN-M2.1.md` dan KEPUTUSAN pemilik P-SQL-A + P-TZ-A (`PAUSE-M2.1.md`). Crate baru `crates/store` (paket `store`): skema versi 1 (empat tabel + dua trigger `RAISE(ABORT)`), migrasi ber-transaksi dan idempoten lewat `PRAGMA user_version`, `StoreError` bertipe, `Store::day_data` sebagai satu himpunan konsisten untuk `snapshot()`. Perubahan core satu-satunya: `FromStr` untuk `TaskId`/`EventId` (R9), tes ditulis lebih dulu di `crates/core/tests/id_text.rs` (MERAH: 8 galat `E0277` "the trait bound `TaskId: FromStr` is not satisfied"), lalu hijau. `cargo test -p core` 53 tes (48 lama hijau tanpa diubah + 5 `id_text`), `cargo test -p store` 11 tes, `check`/`test --workspace`, `clippy --workspace --all-targets -- -D warnings`, `fmt --all -- --check` exit 0. Rincian, deviasi, dan temuan di `docs/planner/REPORT-M2.1.md`; menunggu `DIAG` + `REVIEW`.
- 2026-12-29: `REVIEW-M2.1.md` verdict PASS (semua kriteria lulus, 11 tes store + 53 tes core hijau, tanpa pelanggaran aturan keras). Bagian ditutup `✅` dan M2.2 dibuka `▶`. Sembilan Celah dicatat untuk bagian lain (Celah 1/2 → R6/R9 M2.2, Celah 8 kerapian `ROADMAP.md`, Celah 9 → M3.1).

### M2.2: impor CSV dengan pratinjau ▶

Tujuan: alur impor dari UI ke `crates/store` dengan pratinjau dan penolakan baris salah.
Selesai bila: contoh CSV terimpor; tutup lalu buka aplikasi, data utuh.
Catatan sesi:
- 2026-12-29: M2.2 mengikuti `PLAN-M2.2.md` dengan ASUMSI A-UI-LATER (jalur store + tes integrasi, karena `crates/app` belum ada). Tes ditulis lebih dulu dan MERAH: `crates/core/tests/days_text.rs` (8 galat `E0599` "doesn't implement `Display`") dan `crates/store/tests/import.rs` + tambahan `tests/data.rs`/`schema.rs` (`E0432`/`E0599` untuk `ImportPreview`, `preview_import`, `import_templates`, `templates`, `connection_flags`, trigger `event_no_duplicate_id`). Lalu implementasi: `Display` untuk `Days` (teks kanonik `mon;thu`/`2026-12-29`, kosakata hari satu tabel), trigger ketiga `event_no_duplicate_id` (R6, menutup REPLACE sebagai sifat berkas), `Store::templates()`, `Store::preview_import()`, `Store::import_templates(outcome, ids)` dengan id dari pemanggil dan satu transaksi, `StoreError::IdCount`, `Store::connection_flags()`. `cargo test -p core` 60 tes, `cargo test -p store` 28 tes, `check`/`test --workspace` 87 tes, `clippy --workspace --all-targets -- -D warnings`, `fmt --all -- --check` exit 0. Rincian di `docs/planner/REPORT-M2.2.md`; menunggu `DIAG` + `REVIEW`.

### M3.1: papan tiga kolom dan kartu ⬜

Tujuan: papan "Belum / Jalan / Selesai" dengan kartu yang berpindah kolom sesuai status.
Selesai bila: kartu menampilkan tipe, kategori, target, dan label "telat"; pindah kolom mengikuti progres; ikon status/tombol berasal dari `assets/icons/` (icons-d2).

### M3.2: aksi maksimal 2 klik dan undo ⬜

Tujuan: aksi cek, jumlah (+1 / +5 / isi angka), dan durasi (mulai, jeda) tercatat maksimal 2 klik, plus tambah/edit task.
Selesai bila: tiga tipe task tercatat maksimal 2 klik; undo mengembalikan `Snapshot` sebelumnya; edit `template` tidak mengubah riwayat.

### M4.1: HUD meteran ⬜

Tujuan: HUD Progres, Pace, Momentum, dan Grade menggambar `Snapshot` nyata.
Selesai bila: angka HUD cocok dengan `crates/core`; tidak ada query SQLite per frame.

### M4.2: statistik ⬜

Tujuan: ringkasan kategori hari ini, 7 hari terakhir, menit fokus, dan rekor pribadi.
Selesai bila: angka di layar berasal dari data nyata dan cocok dengan perhitungan `crates/core`.

### M5.1: tray dan siklus hidup window ⬜

Tujuan: ikon tray, `CancelClose` yang menyembunyikan window, satu instance, dan autostart.
Selesai bila: tombol tutup menyembunyikan window; klik tray membangunkan window; instance kedua tidak membuka proses baru.

### M5.2: penjadwal dan toast Windows ⬜

Tujuan: thread penjadwal mengirim toast pengingat tanpa bergantung pada UI.
Selesai bila: pengingat muncul saat window tersembunyi; toast memakai identitas aplikasi.

### M6.1: uji pakai 7 hari ⬜

Tujuan: memakai v0.1 selama 7 hari berturut-turut dan mencatat setiap gangguan.
Selesai bila: 7 hari tercatat; tidak ada kehilangan data; daftar gangguan menjadi masukan pemilihan fitur v0.2 (gerbang `ROADMAP.md` §7).

## Temuan

Masalah di luar bagian aktif. Dicatat di sini, jangan diperbaiki sekarang.

| Tanggal | Bagian asal | Temuan | Dampak | Ditangani di |
|---|---|---|---|---|
| 2026-12-28 | M1.1 | Nama paket `core` berpotensi bentrok dengan crate inti Rust; perlu dikonfirmasi sebelum `cargo test -p core` | sedang | ROADMAP §9 |
| 2026-12-28 | M1.1 | `egui_extras` fitur `svg` (untuk ikon) adalah dependensi baru; perlu konfirmasi pemilik sebelum M3.1 | sedang | ROADMAP §9 |
| 2026-12-28 | M1.1 | Usul ADR-0008 (peran fixer dalam loop) sudah ditulis setelah pemilik memberi izin: `docs/adr/0008-peran-fixer.md` | selesai | — |
| 2026-12-28 | M1.1 | Skrip `.ps1` dibaca PowerShell 5.1 sebagai ANSI bila tanpa BOM; em dash merusak parsing. Semua `scripts/**` ditulis ASCII | rendah | sudah ditangani di `scripts/ai-loop.ps1` |
| 2026-12-28 | M1.1 | `cargo`/`rustc` belum terpasang saat M1.1 disiapkan; sudah dipasang rustup 1.101.0 (MSVC, profil default) dan diuji `cargo new/build/test` di direktori temp | selesai | — |
| 2026-12-28 | M1.1 | `Cargo.lock` memuat entri wasm (`js-sys`, `wasm-bindgen`, `bumpalo`, `futures-*`) dari dependensi opsional `uuid` yang tidak diaktifkan; graf build nyata hanya chrono/num-traits/uuid/getrandom/cfg-if | rendah | tidak perlu tindakan |
| 2026-12-28 | M1.1 | Baris "Lingkup (boleh disentuh)" M1.1 belum menyebut `Cargo.toml` root dan `Cargo.lock` padahal `cargo check --workspace` menuntutnya (ASUMSI A0 di PLAN) | rendah | pemilik/planner merapikan baris itu |
| 2026-12-28 | M1.2 | `ROADMAP.md` §4 baris "Impor CSV" masih menyebut "menerima pemisah `,` dan `;`", bertentangan dengan KEPUTUSAN pemilik 2026-12-28 (pemisah kolom hanya `,`). Executor tidak boleh mengedit `ROADMAP.md`. Parser mengikuti keputusan pemilik, bukan baris basi itu | rendah | pemilik memperbarui `ROADMAP.md` §4 |
| 2026-12-28 | M1.1 | Dua giliran `executor` berjalan bersamaan (sesi loop dan sesi manual) sehingga sesi kedua menimpa `crates/core/tests/ids.rs` dan menambah `tests/snapshot.rs` saat sesi pertama menulis REPORT. Berkas dipulihkan persis dari snapshot (`ids.rs` = blob `7326fe7`), berkas tambahan dipindahkan ke temp; `cargo test -p core` 21 tes hijau dan `cargo check --workspace` exit 0 setelah pemulihan | sedang | perlu aturan orkestrator: satu giliran per bagian (keputusan pemilik) |
| 2026-12-28 | M1.2 | `TaskId::new`/`EventId::new` tidak deterministik: `Uuid::new_v7` (uuid 1.30.0) mengisi bit sisa dengan RNG OS, padahal doc `crates/core/src/id.rs:3-4` menyatakan tidak ada sumber acak dan entropi disuntikkan pemanggil. Tidak melanggar keputusan terkunci (ID tetap UUIDv7 lokal), tetapi doc menyesatkan; tes tidak boleh mengandalkan ID dari `(millis, entropy)` dan sudah mengikuti batasan itu di M1.3 | rendah | `id.rs` diperbaiki di bagian lain (bukan lingkup M1.3) |
| 2026-12-28 | M1.2 | Nilai `days` berkutip (`"mon;thu"`) diterima dan terbaca sebagai dua entri, padahal `PLAN-M1.2.md` menulis nilai `days` tidak boleh dikutip. Aturan 9 brief menyerahkan kutipan ke crate `csv`, jadi perilaku ini dianggap benar; butuh kalimat tegas di brief impor berikutnya bila kutipan harus ditolak | rendah | brief M2.2 (impor dengan pratinjau) |
| 2026-12-29 | M2.1 | Butir "Selesai bila" `PLAN-M2.1.md` meminta `cargo tree -p store -e normal` tanpa `uuid`, tetapi `core` (dependensi store) memang memakai `uuid` sejak M1.1, sehingga `uuid` tetap muncul di subtree `core`. Store tidak bergantung langsung pada `uuid`. Kriteria perlu dirumuskan "tanpa `uuid` langsung"/"bukan dependensi store" | rendah | planner merapikan rumusan kriteria |
| 2026-12-29 | M2.1 | Penjagaan `INSERT OR REPLACE` pada `event` bergantung pada `PRAGMA recursive_triggers = ON`: SQLite hanya menjalankan trigger `BEFORE DELETE` untuk penghapusan akibat REPLACE bila pragma itu aktif. `Store` menyalakannya di setiap koneksi (`prepare()`), tetapi koneksi mentah alat luar tanpa pragma itu masih bisa menimpa baris. Untuk aplikasi sendiri, append-only tetap dua lapis (API + trigger) | sedang | M2.2 R6: trigger `event_no_duplicate_id` menutup jalur ini sebagai sifat berkas |
| 2026-12-29 | M2.1 | `task_harian.unit` selalu `NULL` untuk baris tulisan `Store::insert_task`, karena `core::Task` tidak punya medan `unit`; `template.unit` tetap menyimpan nilainya. Impor CSV (M2.2) harus memutuskan apakah `unit` perlu disalin ke `task_harian` | rendah | M3.1 |
| 2026-12-29 | M2.1 | `template.id` dan `task_harian.template_id` memakai `TaskId`; belum ada tipe `TemplateId` (ASUMSI A-ID-BRIDGE di `PLAN-M2.1.md`). Cukup sampai ada pemanggil yang perlu membedakan kedua jenis id | rendah | M2.2 atau saat pemanggil membutuhkannya |
| 2026-12-29 | M2.1 | `StoreError::Database { message }` memuat teks galat SQLite apa adanya, jadi pesan trigger `event is append-only` berbahasa Inggris di dalam bingkai `Display` berbahasa Indonesia. Perlu keputusan gaya pesan sebelum galat store tampil di UI (M3.2) | rendah | M3.2 |
| 2026-12-29 | M2.1 | Catatan doc-debt `REVIEW-M2.1.md` Celah 8: `ROADMAP.md:100` masih mendaftar zona waktu `event` sebagai hal yang perlu diputuskan "sebelum M2", padahal P-TZ-A sudah memutuskan waktu tanpa zona. Executor tidak boleh mengedit `ROADMAP.md` | rendah | pemilik memperbarui `ROADMAP.md:100` |
| 2026-12-29 | M2.1 | `REVIEW-M2.1.md` Celah 9: temuan `task_harian.unit` selalu `NULL` pindah ke M3.1, bukan M2.2, karena brief M2.2 sengaja tidak menulis baris `task_harian` (R4) | rendah | M3.1 |
