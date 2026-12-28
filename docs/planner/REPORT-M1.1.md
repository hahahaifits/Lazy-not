REPORT
Bagian        : M1.1
Status        : selesai
Diubah        : `Cargo.toml` (baru, workspace `resolver = "2"`, `members = ["crates/core"]`)
                `Cargo.lock` (baru, dibuat cargo: uuid 1.30.0, chrono 0.4.46)
                `crates/core/Cargo.toml` (baru, paket `core`, edition 2021, dependensi sesuai PAUSE P2-A)
                `crates/core/src/lib.rs` (baru, modul + re-export publik)
                `crates/core/src/id.rs` (baru, `TaskId`/`EventId` newtype UUIDv7 dari milidetik + entropy)
                `crates/core/src/model.rs` (baru, `Task`, `TaskKind`, `Event`, `EventKind`, `Card`, `CardStatus`, `Action`, `Grade`, `Snapshot`)
                `crates/core/src/score.rs` (baru, `snapshot()`, `grade_for()`, `DEFAULT_ALPHA`)
                `crates/core/tests/support/mod.rs` (baru, fixture tanggal tetap)
                `crates/core/tests/blueprint_vector.rs` (baru, vektor 19:09 + aturan momentum)
                `crates/core/tests/invariants.rs` (baru, jepit, panik invarian, E(t))
                `crates/core/tests/ids.rs` (baru, UUIDv7 kanonik)
                `docs/PROGRESS.md` (catatan sesi M1.1)
                `docs/planner/STATE.md` (actor fixer, phase verify)
                `docs/planner/REPORT-M1.1.md` (berkas ini)
Verifikasi    : Urutan TDD (AGENTS §4). Tes ditulis lebih dulu, lalu dijalankan sebelum implementasi:
                - `cargo test -p core` sebelum `src/` ada → GAGAL (exit 1): `error[E0432]: unresolved imports
                  core::snapshot, core::CardStatus, core::EventKind, core::TaskKind` pada ketiga berkas tes.
                  Ini merah yang diharapkan; dependensi sudah ter-resolve dari cache registry lokal.
                Setelah implementasi:
                - `cargo test -p core` → exit 0; 5 (blueprint_vector) + 5 (ids) + 11 (invariants) lulus, 0 gagal.
                - `cargo check --workspace` → exit 0, tanpa warning.
                - `cargo test --workspace` → exit 0; total 21 tes lulus, 0 gagal, tanpa warning.
                - `cargo tree -p core -e normal` → hanya `chrono 0.4.46` (+`num-traits`) dan `uuid 1.30.0`
                  (+`getrandom`, `cfg-if`). Tidak ada egui/rusqlite/jaringan.
                - grep `crates/core/src` untuk `SystemTime::now|Instant::now|Local::now|Utc::now` → 0 hasil
                  (hanya kata "clock" di komentar).
                - grep `crates/core/src` untuk `debug_assert` → 0 hasil (hanya di komentar dokumentasi).
                - Tambahan di luar §5: `cargo fmt --all` (exit 0) dan
                  `cargo clippy -p core --all-targets -- -D warnings` (exit 0, tanpa warning).
                Angka vektor 19:09 yang benar-benar keluar: score 58,3333; expected 48,3333; pace +10,0;
                grade C; momentum 75,6667 (dibulatkan 58 / 48 / +10 / C / 76).
Deviasi dari PLAN: tidak ada yang menyimpang dari kriteria. Catatan keputusan yang boleh diputuskan agent:
                1. `Snapshot::pace()` ditambahkan sebagai metode (`score - expected`) karena PLAN menyebut pace
                   dihitung di core, sedangkan struct `Snapshot` di Blueprint tidak punya field `pace`.
                2. `Task` dan `Card` tidak membawa `unit` (mis. "halaman"); A5 hanya menyebut target/capaian.
                   Kolom `unit` dari CSV menjadi urusan M1.2.
                3. `late` = `due_time` terlewati **dan** status bukan `Done`; kartu selesai tidak pernah "telat"
                   (Blueprint: "tetap bernilai penuh kalau diselesaikan hari itu").
                4. `Card.achieved` untuk `Check` yang dicentang = 1 walau `target` = 0; UI memetakan labelnya (A5).
                5. `Event` dengan `at > now` diabaikan saat menghitung (defensif, tanpa panic); `Start` saat segmen
                   masih terbuka memulai ulang titik mulai segmen. Semantik undo/urutan penuh tetap M1.3 (A4).
                6. Edition 2021 dipilih untuk seluruh workspace; nama lib mengikuti nama paket (`core`).
                7. Invarian memakai `assert!` berpesan, bukan `Result`, agar `snapshot()` tetap sesuai signature
                   Blueprint dan tetap hidup di build rilis.
Temuan di luar lingkup: 1. `Cargo.lock` memuat entri wasm (`js-sys`, `wasm-bindgen`, `bumpalo`, `futures-*`)
                sebagai dependensi opsional `uuid` yang tidak diaktifkan; graf build nyata
                (`cargo tree -e normal`) hanya berisi chrono/num-traits/uuid/getrandom/cfg-if. Bukan masalah,
                dicatat agar reviewer tidak mengira fitur wasm ikut terkompilasi. Sudah dicatat di
                PROGRESS.md "Temuan".
                2. `docs/PROGRESS.md` baris "Lingkup (boleh disentuh)" M1.1 belum menyebut `Cargo.toml` root dan
                `Cargo.lock` (ASUMSI A0 di PLAN). Tidak diubah karena bagian itu bukan milik executor untuk
                ditulis ulang; perlu dirapikan pemilik/planner.
Butuh keputusan pemilik: tidak ada.
Saran langkah berikut: fixer menjalankan `cargo check --workspace` + `cargo test --workspace`, menulis
                `DIAG-M1.1.md`, lalu menyerahkan ke planner.
