REPORT
Bagian        : M3.3
Status        : selesai
Diubah        : crates/app/src/import_screen.rs (baru: state pratinjau, `read_csv`, teks murni, panel)
                crates/app/src/app.rs (field `import`, `apply_import`/`show_preview` di `refresh`, panel di `draw`, tiga aksesori)
                crates/app/src/icons.rs (`Icon::Import`, `ALL` 12)
                crates/app/src/lib.rs (modul `import_screen`)
                crates/app/tests/import.rs (baru: 3 tes)
                assets/icons/solar/import-linear.svg (baru, verbatim MCP icons-d2)
                docs/PROGRESS.md (tutup M3.2, buka M3.3, catatan sesi, Temuan Celah 41-48)
                docs/planner/REPORT-M3.3.md (berkas ini), docs/planner/STATE.md
Verifikasi    : `cargo test -p core -j 1` -> exit 0, 73 tes
                `cargo test -p store -j 1` -> exit 0, 35 tes
                `cargo test -p app -j 1` -> exit 0, 31 tes (28 lama + 3 baru)
                `cargo check --workspace -j 1` -> exit 0
                `cargo test --workspace -j 1` -> exit 0, 139 tes, 0 gagal, 0 diabaikan
                `cargo clippy --workspace --all-targets -j 1 -- -D warnings` -> exit 0
                `cargo fmt --all -- --check` -> exit 0
                `cargo tree -p app -e normal --depth 1` -> enam baris (root + chrono/core/eframe/egui_extras/store)
                `cargo tree -p app | rg -i "tauri|wry|webview2|ehttp|reqwest|rfd"` -> 0 baris
                `rg "Store|rusqlite" crates/app/src/import_screen.rs` -> 0
                `rg "fn update\(" crates/app/src` -> 0
                `rg "rusqlite" crates/app` -> 0
                `rg "UPDATE event|DELETE FROM event" crates -g "*/src/**"` -> 0
                `rg "#\[ignore" crates` -> 0
                `git diff --stat -- crates/store/src/schema.rs` -> kosong (SCHEMA_VERSION tetap 1)
                `assets/icons/solar/*.svg` -> 11 berkas; `Icon::ALL` -> 12 entri
                Emoji: `rg -n "[^\x00-\x7F]" crates/app/src/import_screen.rs crates/app/tests/import.rs` -> hanya `·` (U+00B7), sama dengan `board.rs`/`form.rs`
                `cargo run -p app` -> TIDAK dijalankan (bukan gerbang; sesi ini tidak membuka jendela, Celah 32)
Deviasi dari PLAN: 1. Tes ditulis sesudah modul pada giliran ini (PLAN R10 menuntut tes tanpa jendela, bukan urutan tulis). Dua asersi pertama saya salah dan diperbaiki, bukan kode: (a) fixture 2026-12-29 adalah Selasa, jadi hanya template tanpa `days` yang berlaku Hari itu — harapan `task_harian` dikoreksi 2 -> 1; (b) `no_rows_sentence` awalnya selalu mengembalikan kalimat; kini `Option<String>` (`None` bila ada baris sah) supaya tidak bisa dipakai untuk menandai berkas yang bisa disimpan sebagai gagal. Tidak ada perubahan perilaku lain.
                2. Kotak teks jalur berkas (R6 opsional) disertakan: satu `TextEdit` + tombol "Pratinjau" yang bermuara ke `read_csv` yang sama dengan jalur jatuh-tempel.
                3. Kalimat simpan memakai kata "task" ("N task tersimpan, M sudah ada") mengikuti string UI yang sudah ada; istilah **template** vs "task" tetap Celah 26/31 dan tidak diputuskan di sini.
Temuan di luar lingkup: tidak ada temuan baru; Celah 41-48 dari `REVIEW-M3.2.md` sudah dicatat di `docs/PROGRESS.md` tabel Temuan tanpa diperbaiki. Catatan kecil untuk bagian berikutnya (tidak saya perbaiki): `refresh` bertambah satu cabang impor sehingga nama/percabangannya makin jauh dari Celah 48.
Butuh keputusan pemilik: tidak ada yang menghambat. Non-blocking seperti `REVIEW-M3.2.md`: istilah UI "task" vs template; doc-debt `ROADMAP.md`/`docs/ICONS.md`; apakah `cargo run -p app` wajib tiap bagian UI.
Saran langkah berikut: review M3.3 lalu lanjut M4.1 (HUD meteran) sesuai urutan `docs/PROGRESS.md`.

## Revisi REWORK (siklus 27)

REPORT
Bagian        : M3.3 (revisi REWORK siklus 27)
Status        : selesai
Diubah        : crates/app/src/app.rs (R-1 `fail`/`succeed` di semua cabang; R-3 galat pertama pratinjau; R-4 seam `request_import_preview`)
                crates/app/src/import_screen.rs (R-1 `ImportState::fail`/`succeed`; R-2 `rejection_lines`; panel menggambar error atau result; R-4 `request_preview`)
                crates/app/tests/import.rs (2 tes murni baru + perluasan tes integrasi untuk R-1..R-4)
                docs/PROGRESS.md (catatan sesi revisi; Temuan Celah 49-56)
                docs/planner/REPORT-M3.3.md (bagian ini), docs/planner/STATE.md
Verifikasi    : `cargo test -p core -j 1` -> exit 0, 73 tes
                `cargo test -p store -j 1` -> exit 0, 35 tes
                `cargo test -p app -j 1` -> exit 0, 33 tes (31 lama + 2 baru)
                `cargo check --workspace -j 1` -> exit 0
                `cargo test --workspace -j 1` -> exit 0, 141 tes, 0 gagal, 0 diabaikan
                `cargo clippy --workspace --all-targets -j 1 -- -D warnings` -> exit 0
                `cargo fmt --all -- --check` -> exit 0
                `cargo tree -p app -e normal --depth 1` -> enam baris (root + chrono/core/eframe/egui_extras/store)
                `cargo tree -p app | rg -i "tauri|wry|webview2|ehttp|reqwest|rfd"` -> 0 baris
                `rg "Store|rusqlite" crates/app/src/import_screen.rs` -> 0
                `rg "fn update\(" crates/app/src` -> 0
                `rg "rusqlite" crates/app` -> 0
                `rg "UPDATE event|DELETE FROM event" crates -g "*/src/**"` -> 0
                `rg "#\[ignore" crates` -> 0
                `rg "panic!|unwrap\(\)|expect\(" crates/app/src/import_screen.rs` -> 0
                `git diff --stat -- crates/store/src/schema.rs` -> kosong (SCHEMA_VERSION tetap 1)
                Non-ASCII pada berkas yang disentuh hanya `·` (U+00B7) yang sudah ada
                Bukti R-4: penjagaan `EMPTY_PATH` dicabut sementara -> tes integrasi exit 101 (`left: Some("berkas  tidak dapat dibuka: ...")`, `right: Some("isi jalur berkas dulu")`); dikembalikan. Penjagaan `NO_PREVIEW` dicabut sementara -> exit 101 (`left: None`, `right: Some("pratinjau dulu sebelum menyimpan")`); dikembalikan. Keduanya kembali hijau (cargo test di atas).
                `cargo run -p app` -> TIDAK dijalankan (bukan gerbang; Celah 32)
Deviasi dari PLAN: tidak ada. R-1: semua cabang `apply_import`/`show_preview` yang gagal kini lewat `state.fail` (mengosongkan `result`) dan cabang sukses lewat `state.succeed` (mengosongkan `error`); `show_preview` Ok menyetel `error = no_rows_sentence(...)` dan `result = None` bersama; cabang `Err` `import_templates` (`app.rs:571-574`) ikut memakai `state.fail` tetapi tidak dipicu tes karena menuntut berkas database rusak. R-2 memakai bentuk (b) yang diperhalus: `rejection_lines` hanya menahan galat PERTAMA bila `rows` kosong dan `state.error` sudah memuatnya, sehingga galat lain pada berkas 0-baris-sah tidak hilang. R-3 memakai `error.to_string()` apa adanya. R-4 menambah tes di tes integrasi yang sama karena `TARGET_HARIAN_DB` process-wide (R10: satu tes integrasi `%TEMP%`).
Temuan di luar lingkup: tidak ada temuan baru; Celah 49-56 dari `REVIEW-M3.3.md` dicatat di tabel Temuan tanpa diperbaiki.
Butuh keputusan pemilik: tidak ada yang menghambat (non-blocking sama seperti sebelumnya: istilah UI task vs template, doc-debt ROADMAP/ICONS, apakah `cargo run` wajib tiap bagian UI, bentuk navigasi Papan/Statistik/Jadwal/Setelan).
Saran langkah berikut: fixer memverifikasi lalu planner menilai ulang M3.3; `PLAN-M4.1.md` setelah REVIEW PASS.
