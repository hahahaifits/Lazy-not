REPORT
Bagian        : M2.1
Status        : selesai

Diubah        : Cargo.toml (root: `members` + `crates/store`)
                Cargo.lock (rusqlite 0.37.0, libsqlite3-sys 0.35.0, hashlink, hashbrown, foldhash, bitflags, fallible-iterator, fallible-streaming-iterator, smallvec, cc, pkg-config, vcpkg; tidak ada entri baru lain)
                crates/core/src/id.rs (R9: `IdParseError` + `impl FromStr` untuk `TaskId`/`EventId`)
                crates/core/src/lib.rs (re-export `IdParseError`)
                crates/core/tests/id_text.rs (baru, 5 tes)
                crates/store/Cargo.toml (baru)
                crates/store/src/lib.rs (baru)
                crates/store/src/error.rs (baru, `StoreError`)
                crates/store/src/schema.rs (baru, `SCHEMA_VERSION`, migrasi v1)
                crates/store/src/store.rs (baru, `Store`, `TemplateRecord`, `DayData`)
                crates/store/tests/support/mod.rs (baru, fixture)
                crates/store/tests/schema.rs (baru, 4 tes)
                crates/store/tests/data.rs (baru, 7 tes)
                docs/PROGRESS.md (M1.3 `✅`, M2.1 `▶`, Ringkasan, catatan sesi, 5 Temuan)
                docs/planner/REPORT-M2.1.md (berkas ini)
                docs/planner/STATE.md (actor: fixer, phase: verify)

Verifikasi    : `cargo test -p core` → exit 0, 53 tes (0 lib + 9 `actions` + 5 `blueprint_vector` + 18 `csv_import` + 5 `id_text` + 5 `ids` + 11 `invariants`). 48 tes lama hijau tanpa berkas tesnya diubah.
                Tes-dulu R9: `cargo test -p core --test id_text` dijalankan sebelum `FromStr` ada → exit 1, 8 galat `E0277` ("the trait bound `TaskId: FromStr` is not satisfied"), lalu implementasi → hijau.
                `cargo test -p store` → exit 0, 11 tes (7 `data` + 4 `schema`). Tidak ada tes yang pernah merah: untuk store tes ditulis setelah implementasi lalu langsung hijau (AGENTS §4 mewajibkan tes-dulu hanya untuk `crates/core`: rumus S/E/M, parser CSV, undo).
                `cargo check --workspace` → exit 0.
                `cargo test --workspace` → exit 0, 64 tes (53 `core` + 11 `store`).
                `cargo clippy --workspace --all-targets -- -D warnings` → exit 0, tanpa peringatan.
                `cargo fmt --all -- --check` → exit 0.
                `cargo tree -p store -e normal` → `chrono 0.4.46` (+`num-traits 0.2.19`), `core 0.1.0` (+`chrono`, `csv 1.4.0` + transitif, `uuid 1.30.0` + `getrandom`/`cfg-if`), `rusqlite 0.37.0` (+`libsqlite3-sys 0.35.0`, `bitflags`, `fallible-iterator`, `fallible-streaming-iterator`, `hashlink`/`hashbrown`/`foldhash`, `smallvec`). Tanpa `egui`, `eframe`, jaringan. **Catatan:** `uuid` muncul di subtree `core`, bukan sebagai dependensi `store` (lihat Deviasi 8 dan Temuan).
                `rg -c "Local::now|Utc::now|SystemTime|std::time|datetime\('now'\)|date\('now'\)" crates/store/src` → tidak ada berkas cocok (exit 1).
                `rg -c "rusqlite" crates/core` → tidak ada berkas cocok (exit 1).
                `rg -c "panic!|unwrap\(\)|expect\(" crates/store/src` → tidak ada berkas cocok (exit 1).
                `rg -c "&mut (Vec<)?Event" crates/store/src` → tidak ada berkas cocok (exit 1).
                `rg -c "UPDATE event|DELETE FROM event" crates/store/src` → tidak ada berkas cocok (exit 1); satu-satunya tulisan ke `event` adalah `INSERT` di `append_event` (`store.rs:187-204`).
                `rg -c "debug_assert" crates/store/src` → tidak ada berkas cocok (exit 1).
                Bukti fungsional REPLACE: `crates/store/tests/data.rs` "an_event_can_be_neither_changed_nor_removed_nor_replaced" lolos, yaitu `UPDATE`, `DELETE`, dan `INSERT OR REPLACE` lewat koneksi `rusqlite` mentah pada berkas yang sama semuanya gagal dengan pesan `event is append-only`, jumlah baris tetap 1, dan `value` tidak berubah.

Deviasi dari PLAN:
                1. **R9 — tipe galat publik.** `IdParseError { Malformed, NotVersion7 { version } }` ditambahkan di `id.rs` dan di-re-export dari `lib.rs`, karena `FromStr` butuh tipe `Err` yang bisa dinamai pemanggil. PLAN menyerahkan "jenis galat `FromStr`" ke agen. `new`, `as_uuid`, `Display`, doc, dan perilaku non-deterministik `TaskId::new` tidak berubah.
                2. **Penerimaan teks kanonik diperketat lewat bolak-balik `Display`.** `from_str` mem-parse dengan `Uuid::parse_str` lalu menolak bila `uuid.to_string() != text`, jadi simple (tanpa hyphen), ber-braces, `urn:uuid:`, huruf besar, spasi, dan teks terpotong ditolak. Versi selain 7 ditolak dengan `NotVersion7`. Tidak ada `panic!`/`unwrap()`/`expect()`.
                3. **Tipe `day` di API.** `Store::insert_task(&self, template_id, day: NaiveDate, task: &Task)` dan `Store::day_data(day: NaiveDate)` memakai `NaiveDate` (diformat `%Y-%m-%d`), bukan string bebas; PLAN tidak menentukan tipenya. Pemanggil tetap yang memilih Hari (A-DAY).
                4. **`task_harian.unit` = NULL.** `core::Task` tidak punya medan `unit`, jadi `insert_task` menulis `NULL` dan hanya `template.unit` yang menyimpan nilai; didokumentasikan di doc-fungsi dan dicatat sebagai Temuan (M2.2).
                5. **`PRAGMA recursive_triggers = ON` di setiap koneksi** (`Store::prepare`). Ini bukan perubahan skema: trigger `BEFORE DELETE` hanya menyala untuk baris yang dihapus akibat `INSERT OR REPLACE` bila pragma aktif, jadi tanpa itu R6 butir "REPLACE juga gagal" tidak tercapai. Terbukti di tes (lihat Verifikasi). Keterbatasan: koneksi mentah tanpa pragma ini masih bisa menimpa baris; dicatat di Temuan.
                6. **`day_data` membaca di satu transaksi baca** (`Connection::unchecked_transaction`, metode `&self`): dua query (task, lalu event) melihat keadaan yang sama, memenuhi R8 tanpa membuat `Store` butuh `&mut self`.
                7. **Nama dan bentuk** yang PLAN serahkan ke agen: `TemplateRecord` (9 kolom, `days` teks mentah), `DayData { tasks, events }`, `StoreError` (3 varian yang benar-benar bisa muncul: `Database`, `UnknownSchemaVersion`, `Corrupt`; `Display` Indonesia), `SCHEMA_VERSION = 1`, `MIGRATIONS: &[&str]` dengan `MIGRATION_1` sebagai blok SQL persis dari PLAN, helper `database()`, `row_get`, `parse_*`, serta `OptionalExtension` milik `rusqlite` untuk baris opsional. Urutan `day_data` persis `ORDER BY title, id` dan `ORDER BY at, id`.
                8. **Kriteria `cargo tree` "tanpa uuid"** tidak bisa dipenuhi harfiah karena `uuid` adalah dependensi `core` sejak M1.1, bukan dependensi `store`; tidak ada perubahan dependensi core di bagian ini. Dilaporkan, bukan diperbaiki (bukan wewenang executor mengubah kriteria).
                9. **Pembersihan berkas tes.** Setiap tes men-`drop` `Store`/koneksi mentah sebelum `support::remove_db`, dan `remove_db` mencoba ulang (10×, jeda 20 ms), karena Windows menolak menghapus berkas yang handle-nya masih terbuka; versi pertama meninggalkan 42 berkas di `%TEMP%`. Sesudah perbaikan: satu run penuh meninggalkan 0 berkas `target-harian-store-*`.

Temuan di luar lingkup: sudah dicatat di `docs/PROGRESS.md` "Temuan" (2026-12-29, lima baris): (a) rumusan kriteria `cargo tree` soal `uuid`; (b) ketergantungan penjagaan REPLACE pada `recursive_triggers`; (c) `task_harian.unit` selalu NULL; (d) belum ada tipe `TemplateId`; (e) pesan galat SQLite berbahasa Inggris di dalam `Display` Indonesia.

Butuh keputusan pemilik: tidak ada. `rusqlite` + `bundled` dan format waktu lokal sudah diputuskan lewat `PAUSE-M2.1.md` (P-SQL-A + P-TZ-A, 2026-12-29) dan dipakai persis.

Saran langkah berikut: fixer menjalankan `cargo check --workspace` + `cargo test --workspace` (ditambah clippy/fmt seperti PLAN) pada kode saat ini dan menulis `docs/planner/DIAG-M2.1.md`.
