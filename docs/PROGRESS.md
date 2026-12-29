# PROGRESS: Target Harian

Legenda: `▶` aktif (hanya satu) · `✅` selesai · `⬜` belum · `⛔` gerbang tertunda

## Ringkasan

- Bagian aktif: M3.2: aksi maksimal 2 klik dan undo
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

### M2.2: impor CSV dengan pratinjau ✅

Tujuan: alur impor dari UI ke `crates/store` dengan pratinjau dan penolakan baris salah.
Selesai bila: contoh CSV terimpor; tutup lalu buka aplikasi, data utuh.
Catatan sesi:
- 2026-12-29: M2.2 mengikuti `PLAN-M2.2.md` dengan ASUMSI A-UI-LATER (jalur store + tes integrasi, karena `crates/app` belum ada). Tes ditulis lebih dulu dan MERAH: `crates/core/tests/days_text.rs` (8 galat `E0599` "doesn't implement `Display`") dan `crates/store/tests/import.rs` + tambahan `tests/data.rs`/`schema.rs` (`E0432`/`E0599` untuk `ImportPreview`, `preview_import`, `import_templates`, `templates`, `connection_flags`, trigger `event_no_duplicate_id`). Lalu implementasi: `Display` untuk `Days` (teks kanonik `mon;thu`/`2026-12-29`, kosakata hari satu tabel), trigger ketiga `event_no_duplicate_id` (R6, menutup REPLACE sebagai sifat berkas), `Store::templates()`, `Store::preview_import()`, `Store::import_templates(outcome, ids)` dengan id dari pemanggil dan satu transaksi, `StoreError::IdCount`, `Store::connection_flags()`. `cargo test -p core` 60 tes, `cargo test -p store` 28 tes, `check`/`test --workspace` 88 tes, `clippy --workspace --all-targets -- -D warnings`, `fmt --all -- --check` exit 0. Rincian di `docs/planner/REPORT-M2.2.md`; menunggu `DIAG` + `REVIEW`.
- 2026-12-29: `REVIEW-M2.2.md` verdict PASS (semua kriteria lulus, 88 tes hijau, tanpa pelanggaran aturan keras). Bagian ditutup `✅` dan M3.1 dibuka `▶`. Sembilan Celah dicatat; Celah 1 (angka 87 → 88) diperbaiki di laporan ini dan `REPORT-M2.2.md`, Celah 2 (assert `task_harian` kosong setelah impor) dikerjakan di M3.1, Celah 3-9 masuk tabel Temuan.

### M3.1: papan tiga kolom dan kartu ✅

Tujuan: papan "Belum / Jalan / Selesai" dengan kartu yang berpindah kolom sesuai status.
Selesai bila: kartu menampilkan tipe, kategori, target, dan label "telat"; pindah kolom mengikuti progres; ikon status/tombol berasal dari `assets/icons/` (icons-d2).
Catatan sesi:
- 2026-12-29: M3.1 mengikuti `PLAN-M3.1.md` dengan KEPUTUSAN P-ICON-A + P-DAYS-A (`PAUSE-M3.1.md`). Tes ditulis lebih dulu dan MERAH: `crates/core/tests/day_rule.rs` (`E0432` untuk `day_of`/`parse_days_text`) dan `crates/store/tests/materialize.rs` (`E0432`/`E0599` untuk `NewDayTask`/`materialize_day`). Lalu implementasi: core `day_of(now, day_start_hour)` (batas 04:00, `assert!` 0–23) + `parse_days_text`/`Days::includes` (teks kosong = setiap Hari, teks rusak = `DaysTextError`); store `Store::materialize_day(day, &[NewDayTask])` (satu transaksi, id dari pemanggil, `INSERT OR IGNORE` atas `UNIQUE (template_id, day)`, menyalin `unit`, `StoreError::MissingTemplate`); crate baru `crates/app` (lib + bin, `app.rs`/`board.rs`/`icons.rs`) dengan `ui` + `logic` tanpa `update`, `snapshot` dihitung ulang dari cache dan `request_repaint_after` 30 detik; tujuh SVG Solar Linear di `assets/icons/solar/`. `cargo test -p core` 70 tes, `-p store` 33 tes, `-p app` 10 tes, `--workspace` 113 tes, `check`/`clippy -D warnings`/`fmt --check` exit 0. `cargo run -p app` (backend bawaan) gagal `STATUS_ACCESS_VIOLATION` sebelum frame pertama; dengan `WGPU_BACKEND=dx12` jendela "Target Harian" terbuka dan ditutup rapi (exit 0) — dicatat sebagai Temuan, bukan gerbang. Rincian di `docs/planner/REPORT-M3.1.md`; menunggu `DIAG` + `REVIEW`.
- 2026-12-29: `REVIEW-M3.1.md` verdict REWORK (label tipe hanya di tooltip, `window_smoke` bergantung hari nyata, id dari jam lokal yang ditempel UTC). Revisi mengikuti bagian "Revisi REWORK" `PLAN-M3.1.md`: R-1 `board::detail_line` kini digambar sebagai baris kedua kartu (`Akademik · Jumlah · 5/10`, `Rumah · Cek`), tes ditulis lebih dulu (merah `E0425`) lalu hijau; R-2 harapan `window_smoke` diturunkan dari fixture (`Store::templates()` + `parse_days_text(...).includes(day_of(now, 4))`, aturan yang sama dengan `load_day`) sehingga Senin/Kamis tidak lagi merah; R-3 `millis_from` diganti `unix_millis(DateTime<Local>)` (`timestamp_millis`, jepit >= 0) dan `logic` membaca `Local::now()` sekali, dengan tes bahwa timestamp id baru berjarak < 60 detik dari `Local::now().timestamp_millis()` (tes MERAH saat kode lama dikembalikan sementara: selisih 25.199.929 ms ± 7 jam). `cargo test -p core` 70, `-p store` 33, `-p app` 11, `--workspace -j 1` 114 tes, `check`/`clippy -D warnings`/`fmt --check` exit 0. Rincian di `REPORT-M3.1.md` bagian "Revisi REWORK"; M3.1 tetap `▶`, menunggu `DIAG` + `REVIEW` berikutnya.
- 2026-12-29: `REVIEW-M3.1.md` verdict REWORK kedua kali: R-1 dan R-2 lulus, R-3 baru lulus untuk pass pertama. Revisi siklus 17 mengerjakan R-4: `IdMaker::advance_to(now_millis)` (hanya maju; millis lebih besar memulai counter 0, instan sama/lebih awal diabaikan) dipanggil di awal setiap `refresh`, dan reset `IdMaker::new` di cabang buka-berkas dihapus, jadi `task_harian` Hari berikutnya distempel instan penulisan itu, bukan milidetik peluncuran aplikasi. Tes ditulis lebih dulu dan MERAH pada perilaku (bukan galat kompilasi): `the id clock stayed at 1000000 ms while the pass ran at 4600000 ms`; sesudah perbaikan hijau. Ditambah tes monoton `the_id_clock_never_moves_backwards`; tes timestamp `window_smoke` tetap. `cargo test -p app` 13 tes, `cargo test --workspace -j 1` 116 tes (app 13 + core 70 + store 33), `check`/`clippy -D warnings`/`fmt --check` exit 0. Klaim non-ASCII REPORT dikoreksi (em dash di komentar `window_smoke.rs` dan `board.rs`, Celah 17). M3.1 tetap `▶`, menunggu `DIAG` + `REVIEW` berikutnya.
- 2026-12-29: `REVIEW-M3.1.md` verdict PASS (review ketiga; gerbang R-4 lulus, 116 tes hijau, `check`/`clippy`/`fmt` exit 0, tanpa pelanggaran keras). Bagian ditutup `✅` dan M3.2 dibuka `▶`. Celah 23-26 dicatat di tabel Temuan, tidak diperbaiki di M3.2.

### M3.2: aksi maksimal 2 klik dan undo ▶

Tujuan: aksi cek, jumlah (+1 / +5 / isi angka), dan durasi (mulai, jeda) tercatat maksimal 2 klik, plus tambah/edit task.
Selesai bila: tiga tipe task tercatat maksimal 2 klik; undo mengembalikan `Snapshot` sebelumnya; edit `template` tidak mengubah riwayat.
Catatan sesi:
- 2026-12-29: M3.2 mengikuti `PLAN-M3.2.md`. Tes ditulis lebih dulu dan MERAH: `crates/core/tests/card_timer.rs` gagal `E0609` (medan `timer_running` belum ada), `crates/store/tests/template_edit.rs` gagal `E0599` (`update_template`/`UnknownTemplate` belum ada), lalu hijau. Implementasi: core `Card.timer_running` diisi dari `tally.running` (A-TIMER-VISIBLE; `Card` hanya dikonstruksi di `score.rs`, tes lama tidak diubah); store `Store::update_template(&TemplateRecord)` + `StoreError::UnknownTemplate` (satu `UPDATE template`; 0 baris = galat, tanpa menyentuh `task_harian`/`event`); crate `app` dapat `controls.rs` (pemetaan `Card` -> `Control::{OneClick, Amount}` di fungsi murni, plus `add_amount_action` untuk kotak angka), `form.rs` (`TaskForm`, `validate` dengan aturan impor, `schedule_panel`, `draw_form`), `board::draw` menerima `Amounts` + `Intents` (klik hanya mengantre `Action`, bukan menulis), dan `app.rs` dengan antrean `Action`, `notice`, form, `templates`, penghitung `day_loads`, `repaint_after` (1 detik saat timer jalan, 30 detik saat tidak), serta `pass_at(now, now_millis)` untuk tes. `EventId` kini dibuat `IdMaker` yang sama dengan `TaskId`; event di cache dipotong ke detik penuh seperti yang ditulis `append_event`, jadi aksi berikutnya dalam pass yang sama membaca log yang sama dengan pass berikutnya. Tiga SVG Solar Linear baru diambil lewat MCP icons-d2 dan disimpan verbatim: `add-linear.svg`, `pause-linear.svg`, `undo-left-linear.svg` (`Icon::ALL` 8 -> 11, `ACTION_SIZE` 20 px, setiap tombol berlabel + tooltip). `cargo test -p core` 73 tes (70 + 3), `-p store` 35 (33 + 2), `-p app` 27 (13 + 14), `cargo test --workspace -j 1` 135 tes, `check`/`clippy --workspace --all-targets -D warnings`/`fmt --all -- --check` exit 0; `cargo tree -p app -e normal --depth 1` tetap enam baris (root + lima dependensi langsung) tanpa crate terlarang, `rg "fn update\(" crates/app/src` = 0, `rg "rusqlite" crates/app` = 0, `rg "UPDATE event|DELETE FROM event" crates -g "*/src/**"` = 0 (dua perintah yang sama tetap ada di `crates/store/tests/data.rs` sebagai tes negatif trigger), `git diff --stat -- crates/store/src/schema.rs` kosong (`SCHEMA_VERSION` tetap 1). `cargo run -p app` TIDAK dijalankan giliran ini (bukan gerbang; menjalankan proses jendela ditolak lapisan izin alat shell). Rincian di `docs/planner/REPORT-M3.2.md`; menunggu `DIAG` + `REVIEW`.
- 2026-12-29: `REVIEW-M3.2.md` verdict REWORK (gerbang fungsional hijau, tetapi tiga bukti kurang dan satu aturan R8 dilanggar diam-diam). Revisi siklus 22 mengerjakan R-1..R-4 bagian "Revisi REWORK" `PLAN-M3.2.md`: R-1 `tests/actions.rs` mengambil jumlah baris `event` SEBELUM klik `Start` kedua (dibuktikan menangkap perilaku lama dengan menonaktifkan penjagaan `TimerRunning` sementara: exit 101, `a start while the timer runs writes no row`); R-2 `form::validate` membaca `target` untuk semua jenis (kosong = 0, batas `>= 1` hanya Jumlah/Durasi, nilai non-numerik pada Cek tetap 0 supaya tes lama `a_check_task_needs_no_target` tidak berubah) dan baris Target kini selalu digambar dengan hint "kosong untuk Cek"; tes baru `a_check_form_keeps_a_target_it_was_given` plus jalur `logic` Cek target 3 yang tetap 3 setelah judulnya diedit (dibuktikan dengan mengembalikan `Check => 0` sementara: exit 101); R-3 tiga kelas input tidak sah (`weight` 0, `target` 0 pada Jumlah, `days` "funday") kini dibuktikan nol tulisan di jalur `logic`, diperiksa pada cache `app.templates()` dan pada berkas `Store::templates()`; R-4 klaim REPORT dikoreksi (`PLAN-M3.3.md` belum ada; `cargo tree` enam baris; tes app 28, workspace 136; klaim tanpa emoji dibuat presisi) dan dua Temuan dicatat. `cargo test -p core` 73, `-p store` 35, `-p app` 28, `--workspace -j 1` 136 tes, `check`/`clippy -D warnings`/`fmt --check` exit 0; `crates/core` dan `crates/store` tidak berubah dan berkas tes lama tidak disentuh. Rincian di `REPORT-M3.2.md` bagian "Revisi REWORK"; M3.2 tetap `▶`, menunggu `DIAG` + `REVIEW` berikutnya.
- 2026-12-29: `REVIEW-M3.2.md` verdict REWORK siklus 23: R-1..R-4 lulus dan seluruh kriteria kode lulus, tetapi R-5 (klaim `cargo tree` di catatan sesi pertama), R-6 (Cek dengan `target` non-numerik tersimpan 0 tanpa pesan), dan R-7 (pesan kotak angka tidak pernah tergambar) belum tuntas. Revisi mengikuti bagian "Revisi REWORK (siklus 23)" + tambahan Spec `PLAN-M3.2.md`: R-5 frasa `docs/PROGRESS.md:91` dibetulkan menjadi "enam baris (root + lima dependensi langsung)"; R-6 cabang `Err(_) if kind == Check => 0` dibuang dari `form::validate` (target kosong tetap 0 untuk Cek, teks non-numerik kini galat "`target` bukan angka" untuk semua jenis, sama seperti impor) dan `a_check_task_needs_no_target` (tes buatan M3.2) memakai kotak kosong plus dua kasus teks sampah; R-7 `refresh` tidak lagi mengosongkan `notice`, `draw` mengambilnya tepat saat menggambar lewat `apply_intents`, dan tes tanpa jendela membuktikan pesan jalur gambar bertahan melewati `logic` berikutnya lalu hilang sesudah satu `ui`. `crates/core`/`crates/store` tidak berubah; tes app tetap 28 (satu tes diperluas, bukan ditambah). Rincian di `REPORT-M3.2.md` bagian "Revisi REWORK (siklus 23)"; M3.2 tetap `▶`, menunggu `DIAG` + `REVIEW` berikutnya.

### M3.3: layar impor CSV ⬜

Tujuan: jendela aplikasi memakai jalur impor CSV yang sudah ada di `crates/store` (pratinjau, penolakan baris salah, lalu simpan).
Selesai bila: kriteria ditulis planner di `PLAN-M3.3.md` (keputusan pemilik 2026-12-29: UI impor CSV menjadi bagian baru setelah M3.2).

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
| 2026-12-29 | M2.2 | `REVIEW-M2.2.md` Celah 3: `weekday_text` (`crates/core/src/import.rs:372-377`) memakai `map_or("", ...)`, jadi fallback senyap bila tabel 7 entri kelak disunting; indeks langsung lebih jujur | rendah | bagian yang menyentuh `import.rs` berikutnya |
| 2026-12-29 | M2.2 | `REVIEW-M2.2.md` Celah 4: `skipped` (`crates/store/src/store.rs:73-74,272-276`) juga menghitung baris kembar di dalam satu teks CSV, sedangkan pratinjau menandainya `already_stored: false`; perilaku wajar di bawah R3, tetapi belum diuji dan doc `skipped` kurang tepat | rendah | bagian yang menyentuh impor berikutnya |
| 2026-12-29 | M2.2 | `REVIEW-M2.2.md` Celah 5: daftar 9 kolom `template` ditulis dua kali (`crates/store/src/store.rs:164-176` vs `:278-291`) dan dibaca tiga kali; satu kolom baru menuntut banyak suntingan (calon `TemplateKey`/konstanta SQL) | rendah | bagian yang menyentuh `template` berikutnya |
| 2026-12-29 | M2.2 | `REVIEW-M2.2.md` Celah 6: `Store` 617 baris untuk setting, template, hari, event, dan impor; blok impor (`:56-78,227-299`) calon modul sendiri | rendah | bagian yang menyentuh `store.rs` berikutnya |
| 2026-12-29 | M2.2 | `REVIEW-M2.2.md` Celah 7: `PreviewRow.row` membuat pemanggil menulis `preview.rows[i].row.title`; nama medan `import_row` lebih jelas | rendah | bagian yang menyentuh pratinjau impor berikutnya |
| 2026-12-29 | M2.2 | `REVIEW-M2.2.md` Celah 8: `already_stored` membandingkan kunci tersimpan tanpa trim (`crates/store/src/store.rs:235,489-491`); benar selama penulis tunggal adalah importer, tetapi `insert_template` bisa membuat kembar semu | rendah | bagian yang menyentuh impor berikutnya |
| 2026-12-29 | M2.2 | `REVIEW-M2.2.md` Celah 9: A-SCHEMA-V1 masih berlaku — berkas v1 buatan kode M2.1 lolos migrasi tanpa trigger `event_no_duplicate_id`. Tidak ada berkas seperti itu (0 `*.sqlite` di luar `target/` dan 0 di `%TEMP%`); catat bila nanti ada database nyata | rendah | dicatat saat database nyata pertama muncul |
| 2026-12-29 | M3.1 | `docs/ICONS.md:35` dan `ROADMAP.md:100` masih menulis `egui_extras` "butuh konfirmasi pemilik" padahal P-ICON-A sudah memutuskan (2026-12-29); doc-debt milik pemilik, bukan hambatan M3.1 | rendah | pemilik memperbarui `docs/ICONS.md:35` dan `ROADMAP.md:100` |
| 2026-12-29 | M3.1 | `unit` belum bisa tampil di kartu karena `core::Task`/`Card` belum punya medan itu; `template.unit` dan `task_harian.unit` tetap tersimpan | rendah | bagian yang menambah medan `Card` (M4.x) |
| 2026-12-29 | M3.1 | Folder data aplikasi belum disetujui (`directories` ditunda), jadi jalur database diambil dari env `TARGET_HARIAN_DB` dengan jatuhan ke folder executable | sedang | M5 (tray dan siklus hidup) |
| 2026-12-29 | M2.2 | `Store::parse_kind` (`crates/store/src/store.rs:546-556`) masih melabeli baris `template` sebagai `what: "kind task"` (`REPORT-M2.2.md` Temuan); pesan galat menyesatkan untuk `template` | rendah | bagian yang menyentuh pembacaan template berikutnya |
| 2026-12-29 | M3.1 | `cargo run -p app` dengan backend wgpu bawaan berhenti `STATUS_ACCESS_VIOLATION` (0xc0000005) sebelum `logic` pertama: berkas database belum terbentuk, jadi bukan jalur data. `WGPU_BACKEND=vulkan` jatuh sama; `WGPU_BACKEND=dx12` membuka jendela "Target Harian" dan menutup rapi (exit 0). Penyebab di sisi driver wgpu mesin ini, bukan kode aplikasi | sedang | M5.1 (pilih backend/renderer di `NativeOptions` atau perbaiki runtime Vulkan) |
| 2026-12-29 | M3.1 | Kriteria verifikasi `PLAN-M3.1.md:45` meminta `rg "UPDATE event|DELETE FROM event" crates` = 0, tetapi `crates/store/tests/data.rs:209,219` (berkas tes lama yang tidak boleh diubah) memang memuat kedua perintah itu sebagai bukti trigger menolaknya. Hasil yang benar: 0 di `crates/*/src`, 2 di satu berkas tes negatif | rendah | planner merumuskan ulang kriteria (batasi ke `src/`) |
| 2026-12-29 | M3.1 | Nama modul `app::app` membuat pemanggil menulis `app::app::DB_ENV`; nama modul `window`/`target` lebih jelas, tetapi penggantian nama menyentuh semua berkas crate baru | rendah | bagian yang menyentuh `crates/app` berikutnya |
| 2026-12-29 | M3.1 | `cargo test --workspace` dengan paralelisme bawaan gagal berulang di mesin ini (`memory allocation of 49152 bytes failed`, `error[E0463] can't find crate for app`, satu ICE rustc) saat mengompilasi ulang `app` + pohon eframe/wgpu; RAM bebas ±5 GB dari 16 GB. `cargo test --workspace -j 1` hijau (114 tes). Bukan kegagalan kode, tetapi verifikasi perlu `-j 1` di mesin ini | rendah | fixer/planner memakai `-j 1` di mesin ini; dicatat di `REPORT-M3.1.md` |
| 2026-12-29 | M3.1 | `REVIEW-M3.1.md` Celah 23: tes R-4 hanya menuntut `app.ids.millis > base`; varian terlarang "reset dengan `IdMaker::new(second_millis)` saat Hari berganti" juga akan memenuhi itu, dan tidak ada tes yang memeriksa timestamp id `task_harian` Hari kedua. Fixture memakai `1_000_000`/`4_600_000` ms dengan tanggal 2026-12-28/29, jadi membuktikan mekanisme, bukan waktu nyata | rendah | bagian yang menyentuh `IdMaker`/tes R-4 berikutnya |
| 2026-12-29 | M3.1 | `REVIEW-M3.1.md` Celah 24: fixture kembar bertambah — `crates/app/src/app.rs` (`temp_db`/`remove_db`/`seed`) mengulang `tests/window_smoke.rs` dan `tests/board.rs`. Ekstraksi ditunda karena revisi R-2 melarang mengubah `tests/board.rs` | rendah | bagian yang boleh menyatukan fixture tes app |
| 2026-12-29 | M3.1 | `REVIEW-M3.1.md` Celah 25: koreksi REPORT (Celah 17) tidak tepat — `crates/app/src/board.rs:100` hanya memuat `·` (U+00B7), bukan em dash; em dash hanya di komentar `crates/app/tests/window_smoke.rs:3,63,118,193`. Catatan sesi `docs/PROGRESS.md` mengulang klaim itu | rendah | koreksi laporan pada bagian yang menyentuh `board.rs`/laporan |
| 2026-12-29 | M3.1 | `REVIEW-M3.1.md` Celah 26: tegangan GLOSSARY — pesan `StoreError::MissingTemplate` (`crates/store/src/error.rs:42`) menyebut "task", sedangkan GLOSSARY meminta **template**/**task_harian**; string papan "Belum ada task untuk hari ini." memang diamanatkan PLAN R6 M3.1. Perlu keputusan istilah UI sebelum teks tombol bertambah | rendah | pemilik/planner memutuskan istilah UI |
| 2026-12-29 | M3.2 | Menyimpan form task baru menulis `template` lalu mematerialisasi Hari ini sebagai dua panggilan terpisah (`save_form` + `load_day`), bukan satu transaksi; bila pass terhenti di antaranya, template ada tanpa `task_harian` Hari ini sampai pass berikutnya. PLAN menyerahkan bentuk ini ke agen, dan `materialize_day` memakai `INSERT OR IGNORE` sehingga percobaan ulang menutup celahnya | rendah | bagian yang menyentuh tambah-template/materialisasi berikutnya |
| 2026-12-29 | M3.2 | `crates/app/src/form.rs` menyalin aturan `due_time` ketat `HH:MM` dari `crates/core/src/import.rs:parse_clock` (fungsi privat), jadi satu aturan kini punya dua salinan dan dua tempat yang harus disunting bila aturan berubah; menyatukannya menuntut mengekspos fungsi core | rendah | bagian yang menyentuh `import.rs` berikutnya |
| 2026-12-29 | M3.2 | `notice` kini tidak dikosongkan oleh `refresh`: pesan diset di `logic` (penolakan `Action`) atau di jalur gambar (kotak angka), lalu digambar satu kali oleh `ui` dan langsung diambil (`app.rs`), jadi pesan kotak angka akhirnya tampil. Konsekuensi yang tersisa: pesan hanya menempati satu pass gambar, sehingga pesan penolakan aksi terlihat sampai repaint berikutnya (30 detik saat diam, 1 detik bila timer durasi berjalan) | rendah | M3.2 R-7 (perilaku diperbarui; bagian UX berikutnya bila pesan perlu bertahan lebih lama) |
| 2026-12-29 | M3.2 | `REVIEW-M3.2.md` Celah 32: `cargo run -p app` tidak dijalankan pada giliran M3.2 maupun revisinya, padahal `docs/PROGRESS.md` mencatat sesi desktop mesin ini bisa membuka jendela (`WGPU_BACKEND=dx12`, M3.1) dan PLAN menandainya bukan gerbang. Bukti jalur UI hanya lewat `eframe::App::logic` + `App::ui` tanpa jendela (`window_smoke`, `tests/actions.rs` fase 2) | rendah | fixer/planner memutuskan apakah `cargo run` wajib di tiap bagian yang menyentuh UI |
| 2026-12-29 | M3.2 | `REVIEW-M3.2.md` Celah 26/31: istilah UI "task" untuk **template** bertambah empat string di M3.2 ("Tambah task", "Ubah task", "Daftar task", "Belum ada task tersimpan.", plus tipe `TaskForm`), sedangkan `GLOSSARY.md` mencantumkan `task` sebagai _Avoid_ untuk **template**. `GLOSSARY.md` terlindungi, jadi pemilik/planner yang memutuskan istilahnya dan menyelaraskan string lama "Belum ada task untuk hari ini." | rendah | pemilik/planner memutuskan istilah UI |
