PLAN
Bagian          : M1.3
Tujuan          : `crates/core` membuat satu `event` append-only dari setiap `Action`, dan undo sebagai satu `event` koreksi bernilai negatif, sehingga angka `Card`/`Snapshot` kembali ke nilai sebelum aksi tanpa jalur ubah/hapus event.
Prasyarat       : `REVIEW-M1.2.md` PASS. Sebelum mulai, executor menutup M1.2 (`✅`) dan membuka M1.3 (`▶`) di `docs/PROGRESS.md`.
Boleh disentuh  : `crates/core/src/**`, `crates/core/tests/**`, `docs/PROGRESS.md`, `docs/planner/REPORT-M1.3.md`, `docs/planner/STATE.md`. `crates/core/Cargo.toml` hanya bila benar-benar perlu dan disetujui pemilik; `Cargo.lock` bila cargo mengubahnya.
Di luar lingkup : `crates/store/**`, `crates/app/**`, UI/egui/ikon, SQLite dan migrasi, memilih Hari (`day_start_hour`), mengubah parser CSV, mengubah rumus S/E(t)/M/Grade, memperbaiki `id.rs` (lihat Temuan C7 di `REVIEW-M1.2.md`), membatalkan lebih dari satu langkah (undo berantai), timer per task v0.2, dan dependensi baru.

Konteks         : `crates/core/src/model.rs:33-49` (`EventKind::Progress(i64)`, `Start`, `Pause`, `Event`), `model.rs:105-113` (`Action`), `score.rs:128-184` (`tally_progress`, `achieved_amount`, `completion_ratio`, `card_status`), `score.rs:131` (event dengan `at > now` diabaikan), `id.rs:23-50`. Dokumen: `docs/PROGRESS.md` M1.3, `GLOSSARY.md` (event, koreksi, segmen), `docs/adr/0001`, `Blueprint` baris 66, 122, 125, 157, `ROADMAP.md` §6 §8.
Fakta terverifikasi planner (2026-12-28, probe di `%TEMP%` + baca kode):
- `EventKind` belum punya jenis `koreksi`; saat ini koreksi ditafsirkan sebagai `Progress` negatif (`model.rs:34`). Blueprint baris 122 dan judul M1.3 menyebut empat jenis: progres, mulai, jeda, koreksi.
- `achieved_amount` (`score.rs:173`) memakai `net_progress.max(0) as f32 + timer_minutes`. Probe: task `Duration` target 20 dengan segmen 10 menit, lalu `Progress(-10)`, tetap `achieved = 10`, `score = 50`. Artinya nilai negatif **tidak bisa** membatalkan menit timer hari ini.
- `TaskId::new(ms, entropy)` tidak deterministik: `Uuid::new_v7` mengisi bit sisa dengan RNG OS (uuid 1.30.0 `v7.rs:105-111`). Tes M1.3 harus membuat satu id sekali lalu memakainya berulang; jangan membuat dua id dari `(ms, entropy)` yang sama dan menganggapnya sama.

Aturan          : R1. Satu aksi pengguna = satu `event` baru. `crates/core` tidak mengubah, menghapus, atau menyusun ulang slice `events` masukan; tidak ada API yang menerima `&mut Event`/`&mut Vec<Event>`. Hasil fungsi = `event` baru (atau galat).
                  R2. `now` dan `EventId` disuntikkan pemanggil (parameter id atau closure `FnMut() -> EventId`, pilihan agent). Core tidak membaca jam, berkas, acak, SQLite, atau jaringan.
                  R3. `Action` → `event`:
                      - `Check(id)` pada `TaskKind::Check` yang belum selesai → `Progress(1)`; bukan task `Check`, atau sudah `Done` → galat.
                      - `Add(id, n)` pada `TaskKind::Count` dengan `n >= 1` → `Progress(n)`. `n = 0` → galat. Pada `Check`/`Duration` → galat (Duration memakai timer).
                      - `Start(id)` pada `TaskKind::Duration` tanpa segmen terbuka → `Start` pada `now`. Bila timer sudah berjalan → galat.
                      - `Pause(id)` pada `TaskKind::Duration` dengan segmen terbuka → `Pause` pada `now`. Tanpa segmen terbuka → galat.
                      - `Undo(id)` → satu `event` koreksi (R4); tanpa event yang bisa dibatalkan → galat.
                  R4. (A-UNDO-1, ASUMSI planner) Tambah `EventKind::Correction(i64)` sebagai jenis keempat sesuai Blueprint baris 122. `Undo` menambahkan tepat satu `Correction(-delta)` dengan `delta` = sumbangan angka aksi terakhir pada task itu, dihitung dari event task tersebut pada `now` yang sama: `Progress(d)` → `-d`; `Pause` (segmen tertutup terakhir) → `-menit_segmen`; `Correction` terakhir → galat (bukan undo berantai). Koreksi selalu bernilai negatif; `delta = 0` → galat.
                  R5. (A-UNDO-2, ASUMSI planner) Ubah satu hal di `score.rs`: `achieved_amount` menjumlahkan dulu baru menjepit, yaitu `(net_progress as f32 + timer_minutes + net_correction).max(0.0)` dengan `net_correction` = jumlah `Correction` (negatif). Tanpa ini koreksi timer tidak bekerja (lihat Fakta). Rumus S, E(t), M, dan Grade tidak berubah; 39 tes yang ada wajib tetap hijau tanpa diubah.
                  R6. (A-UNDO-3, ASUMSI planner) `Undo` saat timer `Duration` masih berjalan (`Start` terbuka) → galat "jeda dulu": satu aksi tetap satu event, dan menit yang sudah berjalan bukan angka yang bisa dibatalkan satu event koreksi. Alternatif (bila agent menemukan cukup alasan untuk membalik keputusan ini) → berhenti dan tanya, jangan diputuskan sendiri.
                  R7. Kegagalan aksi dikembalikan sebagai `Result` dengan pesan bahasa Indonesia; tidak ada `panic!`/`unwrap()` pada jalur masukan pengguna (ROADMAP §8); nama tipe/fungsi/berkas Inggris (`AGENTS.md` §7). Menit timer pecahan: `Correction` bertipe `i64`, jadi pembatalan memakai menit bulat; tes memakai segmen menit bulat dan selisih pecahan dicatat sebagai batasan yang diketahui.

Selesai bila    : - API publik baru ada di `crates/core`; `rg` ke `crates/core/src` untuk jam/`std::fs`/`std::net`/rusqlite/egui/`debug_assert` = 0 di kode baru; tanpa dependency baru.
                  - Tes-dulu: tes M1.3 ditulis lebih dulu dan MERAH (mis. `E0432`/`E0599`) sebelum implementasi; bukti merah dicatat di REPORT.
                  - `Check` → `Progress(1)`; undo mengembalikan `achieved` 0 dan `CardStatus::Todo`.
                  - `Count` +5 → `achieved` 5; undo → `achieved` 0; undo kedua (tanpa aksi baru) → galat, bukan `Correction(0)` dan bukan angka negatif.
                  - `Duration` `Start`+`Pause` 10 menit pada target 20 → `achieved` 10; undo → `achieved` 0 (inilah yang gagal hari ini, lihat Fakta); sekuens `Start`/`Pause` ganda menghasilkan menit akumulatif yang dijepit target.
                  - `Add(0)`, `Check` pada task sudah selesai, `Start` ganda, `Pause` tanpa segmen, `Undo` tanpa event, `Undo` saat timer berjalan → semua galat, tanpa panic.
                  - Slice `events` masukan tidak berubah setelah tiap panggilan (assert di tes bandingkan isi sebelum/sesudah).
                  - Tidak ada API ubah/hapus/reorder event: daftar `pub fn` di `crates/core/src` tidak memuat argumen `&mut Vec<Event>` atau operasi penghapusan.
                  - Vektor M1 di `AGENTS.md` §5 tetap persis (S = 58, E = 48, pace +10, grade C, M = 76 dari 80); 21 tes M1.1 dan 18 tes M1.2 hijau tanpa diubah.
                  - `DIAG-M1.3.md` ditulis fixer; `cargo check --workspace`, `cargo test --workspace`, clippy `-D warnings`, fmt `--check` hijau.

Verifikasi      : `cargo test -p core` → hijau; `cargo check --workspace` → hijau; `cargo test --workspace` → hijau (`AGENTS.md` §5). Tambahan: `cargo clippy -p core --all-targets -- -D warnings`, `cargo fmt -p core -- --check`, dan `rg` ke `crates/core/src` untuk jam/berkas/jaringan.

ASUMSI          : - A-UNDO-1: koreksi adalah jenis event tersendiri `Correction(i64)` (Blueprint baris 122), bukan `Progress` negatif. `Progress` negatif lama tetap diterima agar M1.1 hijau, tetapi kode baru hanya memancarkan `Correction`.
                  - A-UNDO-2: urutan jumlah-lalu-jepit di `achieved_amount` hanya mengubah perilaku saat progress negatif dan menit timer positif muncul bersama; tidak ada tes M1.1 yang menutup kombinasi itu (sudah saya periksa daftar tesnya).
                  - A-UNDO-3: undo pada timer berjalan = galat "jeda dulu"; pemetaan tombol undo → jeda ada di UI (M3.2).
                  - A-UNDO-4: undo hanya satu langkah dan hanya untuk aksi terakhir task itu.
                  - A-ID: tes membuat satu `TaskId`/`EventId` sekali per kasus (C7 di `REVIEW-M1.2.md`); memperbaiki `id.rs` bukan lingkup bagian ini.
Boleh diputuskan agent: nama tipe/fungsi/modul dan bentuk API (mis. `record_action`, `undo_event`, apakah hasil `Result<Event, ActionError>` atau `Option`), cara mencatat segmen terakhir untuk `delta`, susunan tes, teks galat yang tepat. Soal jenis event baru, urutan jepit, atau perilaku yang menyimpang dari R1-R7 → berhenti dan tanya.
