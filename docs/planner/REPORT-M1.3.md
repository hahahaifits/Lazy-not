REPORT
Bagian        : M1.3
Status        : selesai
Diubah        : `crates/core/src/model.rs` — jenis keempat `EventKind::Correction(i64)`; doc `Progress`/`Card::achieved` disesuaikan; `Action::task_id()` ditambahkan sebagai `pub(crate)` (bukan API publik baru).
                `crates/core/src/action.rs` (baru) — `record_action(tasks, events, action, now, id) -> Result<Event, ActionError>`: satu aksi = satu event baru, `events` hanya dibaca; `ActionError` bertipe enum (7 varian) dengan pesan Indonesia lewat `Display`; `undo_amount()` mencari aksi terakhir task pada `now` (`Progress(d)` → `d`, `Pause` → menit segmen terdekat dibulatkan, `Correction`/`Start`/tanpa event → galat), timer terbuka → galat "jeda dulu", `amount <= 0` → galat.
                `crates/core/src/score.rs` — `Tally.net_correction`; `task_events()` diekstrak dari `tally_progress()` (filter `at <= now`, urut `at`, sort stabil); `EventKind::Correction` ikut dijumlah; `achieved_amount` menjumlah dulu (`progress + menit timer + koreksi`) baru menjepit `0..target`; helper `pub(crate)` `task_status()`, `timer_running()`, `minutes_between()` untuk `action.rs`.
                `crates/core/src/lib.rs` — `mod action` + `pub use action::{record_action, ActionError}`.
                `crates/core/tests/actions.rs` (baru) — 9 tes M1.3.
                `docs/PROGRESS.md` — M1.2 ditutup `✅`, M1.3 dibuka `▶`, catatan sesi M1.3, dan dua baris Temuan dari catatan STATE (id tidak deterministik; `days` berkutip).
                `docs/planner/REPORT-M1.3.md`, `docs/planner/STATE.md`.
                Tidak ada perubahan `Cargo.toml`, `Cargo.lock`, `id.rs`, parser CSV, rumus S/E(t)/M/Grade, `tests/blueprint_vector.rs`, `tests/ids.rs`, `tests/invariants.rs`, `tests/csv_import.rs`.
Verifikasi    : 1. Tes dulu, MERAH: `cargo test -p core --test actions` → exit 1, `error[E0432]: unresolved imports core::record_action, core::ActionError` + tiga `error[E0599] ... EventKind::Correction`, "could not compile `core` (test \"actions\") due to 4 previous errors". Dijalankan sebelum `action.rs` ada.
                2. `cargo test -p core --test actions` sesudah implementasi → exit 0, 9 tes lulus.
                3. `cargo test -p core` → exit 0, 48 tes (0 unit, 9 `actions`, 5 `blueprint_vector`, 18 `csv_import`, 5 `ids`, 11 `invariants`). 21 tes M1.1 dan 18 tes M1.2 hijau tanpa diubah; vektor 19:09 (S 58, E 48, pace +10, grade C, M 76) tetap lulus di `blueprint_vector`.
                4. `cargo check --workspace` → exit 0.
                5. `cargo test --workspace` → exit 0 (48 tes, alokasi sama seperti butir 3).
                6. `cargo clippy -p core --all-targets -- -D warnings` → exit 0.
                7. `cargo fmt -p core -- --check` → exit 0. Catatan: pengecekan pertama GAGAL (diff hanya di `tests/actions.rs` yang baru); saya jalankan `cargo fmt -p core` (hanya menyentuh `crates/core`) lalu `--check` ulang hijau. `git status` sebelum/sesudah tidak menambah berkas di luar `crates/core`.
                8. `rg "SystemTime|Local::now|Utc::now|std::fs|std::net|std::time|rusqlite|egui|eframe|reqwest|debug_assert" crates/core/src crates/core/tests` → 2 kecocokan, keduanya komentar (`lib.rs:3`, `score.rs:28`); kode baru 0.
                9. `rg "&mut (Vec<)?Event" crates/core/src` → 0 (exit 1). Daftar `pub fn` di `crates/core/src`: `snapshot`, `grade_for`, `record_action`, `import_csv`, `Card::pace`, `TaskId::new`/`EventId::new`, `as_uuid` — tidak ada yang menerima `&mut`.
                10. `cargo tree -p core -e normal` → chrono 0.4.46/num-traits, csv 1.4.0 (csv-core/memchr/itoa/ryu/serde_core), uuid 1.30.0/getrandom/cfg-if; tanpa egui/rusqlite/jaringan; tidak ada dependensi baru.
Deviasi dari PLAN: 1. Bentuk API dipilih sesuai "Boleh diputuskan agent": `record_action(&tasks, &events, action, now, id: EventId)` mengembalikan satu `Event` (bukan closure `FnMut() -> EventId`), dan `ActionError` berupa enum bertipe, bukan string.
                2. Pembulatan menit untuk koreksi `Pause` memakai `.round()` (terdekat). R7 hanya menulis "menit bulat" tanpa aturan pembulatan; tes memakai segmen menit bulat, jadi batasan ini tercatat, bukan diuji. Konsekuensi: segmen 10 menit 30 detik dibatalkan `-11`, pencapaian tetap 0 (dijepit) tetapi rasionya bergeser sebelum di-clamp.
                3. Tafsiran R4 "koreksi selalu negatif": bila aksi terakhir adalah `Progress` bernilai negatif (warisan log lama), `delta` hasilnya positif, jadi ditolak sebagai `NothingToUndo`, bukan dipancarkan sebagai `Correction` positif. Tidak ada tes M1.1 yang memakai kombinasi ini.
                4. `minutes_between` dibulatkan hanya saat dipakai undo; perhitungan `timer_minutes` di `snapshot()` tetap pecahan (tidak berubah).
                5. Satu tes tambahan di luar daftar minimum: `unknown_task_is_an_error` (id task tidak ada di slice `tasks`), karena `record_action` menerima daftar task dan perlu perilaku tegas.
Temuan di luar lingkup: Tidak ada temuan baru. Dua temuan dari catatan STATE sudah dicatat di "Temuan" `docs/PROGRESS.md`: (a) `TaskId::new`/`EventId::new` tidak deterministik dan doc `id.rs:3-4` menyesatkan — tes M1.3 membuat satu id lalu memakainya, sesuai A-ID; memperbaiki `id.rs` bukan lingkup M1.3; (b) `days` berkutip diterima walau `PLAN-M1.2.md` menulis tidak boleh dikutip (butuh kalimat tegas di brief impor berikutnya).
Butuh keputusan pemilik: tidak ada.
Saran langkah berikut: fixer menjalankan `cargo check --workspace` + `cargo test --workspace` + clippy/fmt, lalu menulis `docs/planner/DIAG-M1.3.md`.
