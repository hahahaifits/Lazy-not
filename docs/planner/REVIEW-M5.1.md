REVIEW
Bagian          : M5.1 (tray dan siklus hidup window; siklus 43, review keempat atas revisi siklus 41 / R-7)
Verdict         : PASS_WITH_DEBT
Skill           : code-review (dua axis: Standards `ses_d3f8c3432ffe7R3V2k1oNuuyOZ`, Spec `ses_d3f8c3431ffegzs7gtO7ks92jB`); grilling tidak dipakai (tidak ada celah desain baru). Semua gerbang dijalankan planner sendiri, bukan dikutip dari DIAG/REPORT.

| Kriteria | Hasil | Bukti (path:baris / perintah) |
|---|---|---|
| R-7a asersi negatif `!sent(Close)` | lulus | `crates/app/tests/lifecycle.rs:105-108`, `:138-141`, `:203-206` |
| R-7a komentar fase 2 hanya klaim terbukti | lulus | `tests/lifecycle.rs:151-157`; klaim lama "would already fail the first assertion" hilang |
| R-7a tanpa dependensi/simulasi klik | lulus | `crates/app/Cargo.toml` tetap; `git diff -- Cargo.lock` = 1 baris `"windows"`; tanpa `egui_kittest` |
| R-7a asersi lama utuh | lulus | `lifecycle.rs:95-110,117-129,144-148,162-187,195-202` |
| R-7b komentar `SAFETY:` dua medan | lulus | `crates/app/src/tray.rs:102-105` |
| R-7c kalimat dibatasi | lulus | `app.rs:640-664` hanya `request_autostart` (`:650`) + `request_quit` (`:660`); `send_viewport_cmd` hanya `app.rs:325,367,368,385,386` (`logic`) |
| R-1..R-6, R1-R9, R11 tetap | lulus | ICO 5430 B 2 entri (16 px BGR 245,130,60 α235; 32 px 246,130,59); `tray.rs:74-84`, `:107-118`; `app.rs:247,262,333-354`; `main.rs:13-14`; `Cargo.toml:21-27` (lima fitur); `include_bytes!` 1 |
| R10 bukti manual pemilik | lulus (dibuktikan ulang planner) | `REPORT-M5.1.md` blok "Bukti R10": 7/7 pada `app.exe` sungguhan, 2026-12-29, keluaran mentah per langkah |

Standar         : Tidak ada pelanggaran aturan keras: arah `app -> store -> core` utuh, `crates/core`/`store`/skema tetap, tanpa `App::update`, `event` append-only, tanpa `debug_assert!(`/`#[ignore`/emoji, nama kode Inggris + teks pengguna Indonesia. Dua catatan rendah jadi utang: Celah 105 (alasan `uFlags` di `tray.rs:103` berasal dari PLAN, bukan terdokumentasi di sumber primer) dan Celah 106 (presisi prosa).

Spesifikasi     : R-7a/b/c terpenuhi tanpa perilaku baru. Non-goal v0.1 tidak tersentuh (toast, penjadwal, AppUserModelID, menu tray, IPC, layar Setelan, `windows_subsystem`, skema). Deviasi 1-5 siklus 36 tetap diterima; tidak ada deviasi baru.

Lingkup         : Diff siklus 41 hanya `crates/app/tests/lifecycle.rs`, satu komentar `tray.rs`, `REPORT-M5.1.md`, catatan M5.1, `STATE.md`. Tidak ada perubahan di luar "Boleh disentuh".

Tes             : `DIAG-M5.1.md` hijau (fixer siklus 42, tanpa perubahan kode); planner mengulang seluruh gerbang dengan hasil sama. `cargo test -p app --test lifecycle -j 1` 3x hijau. Bukti MERAH R-7a (baris sementara `send_viewport_cmd(Close)` di `window_bar` -> exit 101 "only a quit may ask to close") konsisten dengan urutan `logic` lalu `ui`; tidak ada sisa mutasi.

Verifikasi      : planner, 2026-12-29, HEAD `41187a4` + perubahan M5.1, cargo/rustc 1.101.0, semua `-j 1`:
                  `fmt --check` 0 · `check --workspace` 0 · `test --workspace` 0 (170 tes, 0 gagal/0 ignored) · `test --test lifecycle` 0 3x · `clippy --workspace --all-targets -D warnings` 0 · `build -p app` 0 · `build --examples` 0
                  `tree -p app -e normal --depth 1` 7 baris; crate terlarang 0; `git diff -- Cargo.lock` 1 baris; `--stat -- crates/core crates/store` kosong; `schema.rs` kosong; solar 11 SVG; `Icon::ALL` 12; ICO 5430 B
                  Penjaga `rg`: `fn update\(` 0; `rusqlite` di app 0; `UPDATE/DELETE event` di `*/src` 0; `debug_assert!\(` 0; `#[ignore` 0; `panic!/unwrap(/expect(` di tray/autostart/instance 0; `unsafe` di luar dua modul itu 0
                  `reg query HKCU\...\Run` sesudah suite: empat nilai pemilik, tanpa `TargetHarian*`. `cargo run -p app` tidak dijalankan planner (bukan gerbang, Celah 32); R10 milik pemilik.

Celah           : (100)(101)(102) DITUTUP oleh R-7a/R-7b/R-7c.
                  (92) DITUTUP oleh keputusan pemilik 2026-12-29: fitur `Win32_Graphics_Gdi` disetujui dan dideklarasikan bersama `Win32_UI_Notifications` di M5.2.
                  (103) [rendah] `%TEMP%` menyisakan `target-harian-*.sqlite` dari jalur tes; bukan milik M5.1.
                  (104) [rendah] Tidak ada asersi bahwa tombol "Keluar" memanggil `request_quit`; hanya R10 langkah 7 yang menutupnya.
                  (105) [rendah] `tray.rs:103` menyatakan `NIM_SETVERSION` mensyaratkan `uFlags` nol; sumber primer tidak menyatakan itu.
                  (106) [rendah] Dua presisi prosa. (a)/(b) sudah diperbaiki R-7c; sisa klaimnya ada di riwayat `docs/progress/M5.1.md`.
                  (93)-(96), (98), (99) tetap seperti review sebelumnya.

| ID | Deskripsi Utang | Ref (path:baris / kriteria) | Severity | Alasan Ditunda | Target Bagian |
|---|---|---|---|---|---|
| DEBT-M5.1-01 | Komentar `SAFETY:` menyatakan `NIM_SETVERSION` mensyaratkan `uFlags` nol; sumber primer tidak menyatakan syarat itu | `crates/app/src/tray.rs:103` | rendah | komentar, bukan perilaku; `tray.rs` disentuh lagi untuk toast | M5.2 |
| DEBT-M5.1-02 | Dua presisi prosa: "hanya dua medan niat" terlalu luas untuk `draw`; `docs/progress/M5.1.md` tidak menamai `apply_quit_request` | `REPORT-M5.1.md` siklus 41; `docs/progress/M5.1.md` | rendah | prosa saja, tanpa dampak kode | M5.2 |

Keputusan pemilik: 1. `docs/ICONS.md` tetap **hanya-pemilik**; provenance ikon ditulis pemilik, PLAN hanya mengusulkan teks siap tempel (aturan ditambahkan di `AGENTS-PLAN.md` §6). Baris provenance yang sudah ditulis executor di M5.1 diterima, bukan REWORK.
                  2. Fitur keenam `Win32_Graphics_Gdi` **disetujui**; dideklarasikan di M5.2 bersama `Win32_UI_Notifications`.

Rekomendasi     : Tutup M5.1 (`✅`), buka M5.2 (`▶`); planner/plan menulis `PLAN-M5.2.md` (penjadwal + toast) dengan dua utang di atas sebagai bahan dan fitur `Win32_UI_Notifications` + `Win32_Graphics_Gdi`.
