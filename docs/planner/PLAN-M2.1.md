PLAN
Bagian          : M2.1
Tujuan          : `crates/store` membuat database SQLite baru dengan tabel `template`, `task_harian`, `event`, `setting`, menjalankan migrasi versi, dan menolak `UPDATE`/`DELETE` pada `event` — di tingkat skema (trigger) dan di tingkat API (tidak ada fungsi ubah/hapus).
Prasyarat       : `REVIEW-M1.3.md` PASS dan `PAUSE-M2.1.md` bagian KEPUTUSAN (P-SQL-A + P-TZ-A, 2026-12-29). Sebelum menulis kode, executor menutup M1.3 (`✅`), membuka M2.1 (`▶`), dan memperbarui "Bagian aktif" di Ringkasan `docs/PROGRESS.md`.
Boleh disentuh  : `crates/store/**` (crate baru), `Cargo.toml` root (`members`), `Cargo.lock`, `crates/core/src/id.rs`, `crates/core/tests/id_text.rs` (baru), `docs/PROGRESS.md`, `docs/planner/REPORT-M2.1.md`, `docs/planner/STATE.md`.
Di luar lingkup : impor CSV dan pratinjau (M2.2), `crates/app`, egui/ikon/tray/notifikasi, memilih Hari (`day_start_hour` 04:00 — pemanggil memberi label hari), menyimpan `prev_momentum` untuk `snapshot()`, rumus S/E(t)/M/Grade, undo berantai, timer rules v0.2, membuat folder data (paket `directories` baru), `TemplateId` sebagai tipe baru di core, dan memperbaiki non-determinisme `TaskId::new` (Temuan `docs/PROGRESS.md` 2026-12-28, bagian lain).

Konteks         : `Blueprint aplikasi target harian.md:100-125` (empat tabel + aturan "hanya ditambah"), `:184` (`rusqlite` bundled); `docs/PROGRESS.md` M2.1; `GLOSSARY.md` (template, task_harian, event, koreksi, segmen, Hari); `docs/adr/0001` (event append-only), `0005` (UUIDv7); `ROADMAP.md` §4 (sumber data, ID, Hari), §8 (keandalan, performa); `REVIEW-M1.3.md` Celah 2 dan 5; `PAUSE-M2.1.md` Catatan 1 (a)(b)(c).
Kode acuan      : `crates/core/src/model.rs:15-52` (`Task`, `Event`, `EventKind`), `:110-129` (`Action`), `crates/core/src/id.rs:23-60` (`TaskId`/`EventId`, hanya `new` + `as_uuid` + `Display`), `crates/core/src/score.rs:29-34` (`snapshot` menerima `now`), `crates/core/src/action.rs:64-115` (`record_action`), `crates/core/Cargo.toml` (chrono tanpa fitur `clock`), `Cargo.toml` root (`members = ["crates/core"]`).

Fakta terverifikasi planner (2026-12-29, jalankan sendiri):
- Baseline `cargo test --workspace` exit 0: 48 tes (0 + 9 `actions` + 5 `blueprint_vector` + 18 `csv_import` + 5 `ids` + 11 `invariants`); `crates/` hanya berisi `core`; `git status` bersih.
- `Event.at` bertipe `chrono::NaiveDateTime` (`model.rs:50`); tidak ada tipe berzona di core. Ini cocok dengan P-TZ-A.
- **Core belum bisa membaca ulang ID dari teks**: `TaskId`/`EventId` hanya punya `new(millis, entropy)`, `as_uuid()`, dan `Display` (`id.rs:29-48`). Tidak ada `FromStr`/`from_uuid`. Karena `Event.id`/`Event.task_id` bertipe itu, store **tidak bisa** mengembalikan `Event`/`Task` ke `snapshot()` tanpa satu tambahan kecil di core (R9). Ini satu-satunya perubahan core di bagian ini.
- `crates/core/Cargo.toml:12` memakai `chrono` tanpa fitur `clock`, sehingga `Utc::now()`/`Local::now()` ditolak compiler di core. Store harus memakai konfigurasi fitur yang sama agar aturan "tanpa jam" tetap ditegakkan compiler.
- `snapshot()` mem-`assert!` `weight >= 1` dan `target >= 1` untuk `Count`/`Duration` (`score.rs:41-53`), jadi baris yang melanggar itu tidak boleh masuk database (R4).

Aturan          : R1. Crate baru `crates/store` (paket `store`, `publish = false`, edition 2021) bergantung hanya pada `core = { path = "../core" }`, `rusqlite = { version = "0.37.0", features = ["bundled"] }`, dan `chrono = { version = "0.4", default-features = false, features = ["std"] }`. Versi `rusqlite` tepat 0.37.0 karena bukti build/trigger di `PAUSE-M2.1.md` Fakta uji hanya berlaku untuk versi itu. Tidak ada dependensi lain; `uuid` tidak dipakai store (tulis ID lewat `Display`, baca lewat R9). `Cargo.toml` root: `members = ["crates/core", "crates/store"]`.
                  R2. Skema versi 1 persis seperti blok di bawah; `PRAGMA user_version` = 1 setelah migrasi. Migrasi berjalan di dalam transaksi, idempoten (buka ulang tidak menjalankan ulang langkah), dan `user_version` yang lebih tinggi dari yang dikenal → galat, bukan diabaikan. `PRAGMA user_version = n` tidak bisa diparameterkan; `n` berasal dari konstanta program, bukan masukan pengguna.
                  R3. Setiap koneksi menjalankan `PRAGMA foreign_keys = ON` sebelum dipakai; FK yang gagal → galat, bukan baris hilang diam-diam.
                  R4. Skema menegakkan invarian yang tidak boleh mati di build rilis: `weight >= 1`; `target >= 1` untuk `count`/`duration`; `target >= 0`; `kind` salah satu dari tiga/empat nilai; `event.value` bertanda sesuai jenis (R6).
                  R5. Waktu: `at` disimpan sebagai teks `YYYY-MM-DD HH:MM:SS` waktu lokal apa adanya (P-TZ-A); `day` disimpan sebagai teks `YYYY-MM-DD`; `due_time` sebagai teks `HH:MM:SS`. Presisi detik: nilai `at` dengan sub-detik dipotong ke detik saat disimpan (`with_nanosecond(0)`), dan itu didokumentasikan di kode. Tidak ada `datetime('now')`, `date('now')`, `Local::now`, `Utc::now`, `SystemTime`, atau `std::time` di `crates/store/src` — waktu selalu tiba sebagai parameter/nilai di struct.
                  R6. `event` append-only, dua lapis: (i) trigger `BEFORE UPDATE` dan `BEFORE DELETE` pada `event` memanggil `RAISE(ABORT, 'event is append-only')`; (ii) tidak ada API store yang mengubah/menghapus event, dan tidak ada fungsi yang menerima `&mut Event`/`&mut Vec<Event>`. `INSERT OR REPLACE` pada `id` yang sudah ada juga harus gagal (jalur hapus tertutup trigger).
                  R7. Koreksi hanya lahir dari `core::record_action` (Celah 2 `REVIEW-M1.3.md`): store tidak punya konstruktor `EventKind`; `Store::append_event` hanya menerima `&Event` yang sudah jadi. Skema menolak `correction` dengan nilai `>= 0` dan `progress` dengan nilai `<= 0`, jadi store tidak bisa menjadi penulis `Progress` negatif warisan core.
                  R8. Satu panggilan memberi himpunan yang konsisten untuk `snapshot()` (Celah 5 `REVIEW-M1.3.md`): `Store::day_data(day)` mengembalikan `tasks` dan `events` dari Hari yang sama dalam satu struct; tidak ada jalur "task dari sini, event dari sana". Store tidak menghitung skor dan tidak menyimpan agregat.
                  R9. Satu-satunya perubahan core: `impl std::str::FromStr` untuk `TaskId` dan `EventId` di `crates/core/src/id.rs` (lewat makro yang sudah ada), menerima teks UUID kanonik ber-hyphen dan **menolak** teks lain serta UUID yang versinya bukan 7; galat dikembalikan sebagai `Err`, tanpa panic. `new`, `as_uuid`, `Display`, doc, dan perilaku non-deterministik **tidak** diubah. Tes baru di `crates/core/tests/id_text.rs`; 48 tes lama wajib hijau tanpa diubah.
                  R10. Kegagalan dikembalikan sebagai `Result` dengan `StoreError` bertipe (bukan `String`), tanpa `panic!`/`unwrap()`/`expect()` pada jalur yang bisa dipicu masukan atau isi database; `Display` berbahasa Indonesia, tanpa rahasia. Nama tipe/fungsi/berkas berbahasa Inggris (`AGENTS.md` §7).

Skema (versi 1, satu blok migrasi):
```sql
CREATE TABLE template (
  id       TEXT PRIMARY KEY NOT NULL,
  title    TEXT NOT NULL,
  category TEXT NOT NULL,
  kind     TEXT NOT NULL CHECK (kind IN ('check','count','duration')),
  target   INTEGER NOT NULL DEFAULT 0 CHECK (target >= 0),
  unit     TEXT,
  due_time TEXT,
  weight   INTEGER NOT NULL DEFAULT 1 CHECK (weight >= 1),
  days     TEXT NOT NULL DEFAULT '',           -- teks mentah kolom `days`; ditafsirkan di M2.2
  CHECK (kind = 'check' OR target >= 1)
);
CREATE TABLE task_harian (
  id          TEXT PRIMARY KEY NOT NULL,
  template_id TEXT NOT NULL REFERENCES template(id) ON DELETE RESTRICT,
  day         TEXT NOT NULL,                    -- label Hari (YYYY-MM-DD) dari pemanggil
  title       TEXT NOT NULL,
  category    TEXT NOT NULL,
  kind        TEXT NOT NULL CHECK (kind IN ('check','count','duration')),
  target      INTEGER NOT NULL DEFAULT 0 CHECK (target >= 0),
  unit        TEXT,
  due_time    TEXT,
  weight      INTEGER NOT NULL DEFAULT 1 CHECK (weight >= 1),
  UNIQUE (template_id, day),
  CHECK (kind = 'check' OR target >= 1)
);
CREATE TABLE event (
  id      TEXT PRIMARY KEY NOT NULL,
  task_id TEXT NOT NULL REFERENCES task_harian(id) ON DELETE RESTRICT,
  at      TEXT NOT NULL,                        -- 'YYYY-MM-DD HH:MM:SS' waktu lokal (P-TZ-A)
  kind    TEXT NOT NULL CHECK (kind IN ('progress','start','pause','correction')),
  value   INTEGER NOT NULL DEFAULT 0,
  CHECK ((kind = 'progress'   AND value > 0)
      OR (kind = 'correction' AND value < 0)
      OR (kind IN ('start','pause') AND value = 0))
);
CREATE TABLE setting (
  key   TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL
);
CREATE TRIGGER event_no_update BEFORE UPDATE ON event
BEGIN SELECT RAISE(ABORT, 'event is append-only'); END;
CREATE TRIGGER event_no_delete BEFORE DELETE ON event
BEGIN SELECT RAISE(ABORT, 'event is append-only'); END;
INSERT INTO setting (key, value) VALUES ('day_start_hour', '4');
```

API minimum (nama boleh diputuskan agent, bentuk wajib ada):
- `Store::open(path: &Path)`, `Store::open_in_memory()` (untuk tes), `Store::schema_version()`.
- `get_setting`/`set_setting` (upsert; `setting` satu nilai per kunci dan boleh diubah).
- `insert_template`/`template(id)`; `insert_task`/`day_data(day)`; `append_event(&Event)`.
- `day_data(day) -> DayData { tasks: Vec<core::Task>, events: Vec<core::Event> }` dengan `tasks` berurut `ORDER BY title, id` dan `events` berurut `ORDER BY at, id` (deterministik).
- Tidak ada `update_event`/`delete_event`, tidak ada getter yang membocorkan `rusqlite::Connection` ke pemanggil lain.

Selesai bila    : - `crates/store` ada, terdaftar di workspace, `cargo tree -p store -e normal` hanya memuat `core`, `rusqlite` 0.37.0 + transitifnya (`libsqlite3-sys` 0.35.0 dst.), `chrono` 0.4.46 + `num-traits`; tanpa `uuid`, `egui`, `eframe`, jaringan, atau paket tak terduga.
                  - Database baru: `Store::open` pada path yang belum ada membuat berkas dan keempat tabel; `PRAGMA user_version` = 1; `setting['day_start_hour'] = '4'` sudah terisi.
                  - Migrasi idempoten: tutup lalu buka ulang path yang sama tidak menjalankan ulang langkah dan data tetap ada (template, task_harian, event, setting). `user_version` yang dinaikkan manual ke 99 → galat saat dibuka, bukan diam.
                  - Round-trip utuh: `template` (semua kolom, termasuk `unit` NULL dan `due_time` terisi), `task_harian` (+ `UNIQUE(template_id, day)` menolak duplikat), `setting`, dan `event` untuk keempat jenis; `event.at` terbaca kembali sama sampai detik dan `ORDER BY at` kronologis.
                  - Append-only: `UPDATE event SET value = ...` dan `DELETE FROM event` (dijalankan lewat koneksi `rusqlite` mentah pada berkas yang sama) gagal dengan pesan `event is append-only`, jumlah baris dan isinya tidak berubah; `INSERT OR REPLACE` pada `id` event yang sudah ada juga gagal. Tidak ada `pub fn` di `crates/store/src` yang menerima `&mut Event`/`&mut Vec<Event>` atau menulis `UPDATE event`/`DELETE FROM event`.
                  - Skema menolak: `correction` dengan nilai 0 atau positif, `progress` dengan nilai 0 atau negatif, `start`/`pause` dengan nilai bukan 0, `kind` tak dikenal, `weight` 0, `target` 0 pada `count`/`duration`, `event` dengan `task_id` yang tidak ada.
                  - `day_data` mengembalikan hanya task pada `day` itu beserta event-nya; task dan event hari lain tidak ikut.
                  - `crates/core` bertambah `FromStr` untuk `TaskId`/`EventId`: teks kanonik UUIDv7 bolak-balik sama, teks bukan UUID dan UUID non-v7 ditolak; 48 tes core lama hijau tanpa diubah dan tidak ada perubahan lain di `id.rs` selain tambahan itu.
                  - `rg "Local::now|Utc::now|SystemTime|std::time|datetime\('now'\)|date\('now'\)" crates/store/src` = 0; `rg "rusqlite" crates/core` = 0; `rg "panic!|unwrap\(\)|expect\(" crates/store/src` = 0 pada jalur masukan.
                  - `DIAG-M2.1.md` ditulis fixer; `cargo check --workspace`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` hijau.

Verifikasi      : `cargo test -p store` → hijau; `cargo test -p core` → hijau (48 + tes `id_text`); `cargo check --workspace` → hijau; `cargo test --workspace` → hijau (`AGENTS.md` §5). Tambahan wajib: `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `cargo tree -p store -e normal` (tempel di REPORT), dan `rg` pada butir "Selesai bila" di atas. Tes store memakai `std::env::temp_dir()` dengan nama berkas unik (`std::process::id()` + nomor) dan menghapus berkasnya di akhir; tidak menambah crate `tempfile`.

ASUMSI          : - A-SQL: versi `rusqlite` 0.37.0 + `bundled` terbukti terkompilasi di mesin ini (25 detik, MSVC 1.101.0, SQLite 3.50.2) dan trigger `RAISE(ABORT)` menolak `UPDATE`/`DELETE`; angka itu berlaku untuk 0.37.0 saja (bukti pemilik di `PAUSE-M2.1.md`).
                  - A-TZ: `at` teks waktu lokal tanpa zona (P-TZ-A); tidak ada kolom zona, tidak ada konversi.
                  - A-ID-BRIDGE: `FromStr` di core adalah satu-satunya tambahan core di M2.1. Tanpanya store tidak bisa mengembalikan `Event`/`Task` ke `snapshot()`. Menambah `TemplateId` sebagai tipe baru **tidak** dilakukan; `template.id` dan `task_harian.template_id` memakai `TaskId` (UUIDv7) sampai ada pemanggil yang benar-benar perlu membedakan tipe — dicatat sebagai Temuan untuk M2.2.
                  - A-TPL-DAYS: `template.days` disimpan sebagai teks mentah; store tidak menafsirkan rentang/tanggal/daftar `;` (parser `Days` di core belum punya API publik untuk satu nilai). Penafsiran ada di M2.2.
                  - A-DAY: label Hari (`task_harian.day`) dipilih pemanggil. Store tidak menghitung batas 04:00 dan tidak membaca jam.
                  - A-DB-CHECK: skema lebih ketat daripada pembaca core (`progress` negatif lama ditolak store) karena store adalah penulis baru; core tetap menerima `Progress` negatif saat membaca.
                  - A-DEV-DEP: `rusqlite` juga dicantumkan di `[dev-dependencies]` store (versi & fitur sama) agar tes integrasi bisa mencoba `UPDATE`/`DELETE` mentah; crate yang sama, tanpa unduhan tambahan.
Boleh diputuskan agent: nama tipe/fungsi/berkas di store (`StoreError` varian, `TemplateRecord`/`TaskRecord`/`DayData`), bentuk migrasi (array konstanta atau fungsi), jenis galat `FromStr`, teks SQL yang diformat, nama dan jumlah tes, serta cara mencatat `day`/`at` di kode. Soal: dependensi selain R1, perubahan core di luar R9, menambah/menghapus kolom atau CHECK pada skema, melemahkan trigger, mengubah format waktu, atau memakai jam di store → berhenti dan tanya.
