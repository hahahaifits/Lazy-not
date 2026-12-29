REPORT
Bagian        : M3.1
Status        : selesai (revisi REWORK siklus 15: R-1, R-2, R-3; siklus 17: R-4 — lihat bagian "Revisi REWORK")
Diubah        : docs/PROGRESS.md (M2.2 ditutup `✅`, M3.1 dibuka `▶`, "Bagian aktif" diperbarui, angka 87 → 88 di baris catatan M2.2, catatan sesi M3.1, tiga baris Temuan baru: backend wgpu/Vulkan, kriteria `rg` event, nama modul `app::app`; pada revisi REWORK: catatan sesi revisi + satu Temuan OOM)
                docs/planner/REPORT-M2.2.md (angka 87 → 88, Celah 1 `REVIEW-M2.2.md`; prasyarat PLAN)
                Cargo.toml (anggota workspace `crates/app`)
                Cargo.lock (eframe 0.38.1, egui_extras 0.38.1, dan pohon transitifnya)
                crates/core/src/day.rs (baru: `day_of(now, day_start_hour)`)
                crates/core/src/import.rs (`Days::includes`, `DaysTextError`, `parse_days_text`; `Datelike` untuk `NaiveDate::weekday`)
                crates/core/src/lib.rs (ekspor `day_of`, `parse_days_text`, `DaysTextError`)
                crates/core/tests/day_rule.rs (baru, 10 tes)
                crates/store/src/store.rs (`materialize_day`, `MaterializeReport`, `NewDayTask`, pembantu `template_exists`; `insert_task`/`append_event` tidak disentuh)
                crates/store/src/error.rs (varian `StoreError::MissingTemplate { id }` + `Display` bahasa Indonesia)
                crates/store/src/lib.rs (ekspor `MaterializeReport`, `NewDayTask`)
                crates/store/tests/materialize.rs (baru, 5 tes)
                crates/app/Cargo.toml (baru: `core`, `store`, `eframe` 0.38.1, `egui_extras` 0.38.1 `svg`, `chrono` `clock`)
                crates/app/src/lib.rs, app.rs, board.rs, icons.rs, main.rs (baru)
                crates/app/tests/board.rs (baru, 6 tes), tests/icons.rs (baru, 3 tes), tests/window_smoke.rs (baru, 1 tes)
                Revisi REWORK: crates/app/src/board.rs (`detail_line` + kartu), crates/app/src/app.rs (`unix_millis`, tanda tangan `refresh`), crates/app/tests/board.rs (+1 tes), crates/app/tests/window_smoke.rs (harapan dari fixture + tes id Unix ms)
                Revisi REWORK siklus 17: crates/app/src/app.rs (`IdMaker::advance_to`, panggilan tiap pass di `refresh`, penghapusan reset `IdMaker::new` saat berkas dibuka, `#[cfg(test)] mod tests` dengan dua tes)
                assets/icons/solar/*.svg (baru, 7 berkas Solar Linear)
Verifikasi    : Tes ditulis lebih dulu dan MERAH, lalu hijau:
                - `cargo test -p core --test day_rule` → exit 1, `E0432` (`day_of`, `parse_days_text` belum ada)
                - `cargo test -p store --test materialize` → exit 1, `E0432` `store::NewDayTask` + `E0599` `materialize_day`
                Hasil akhir (dijalankan sendiri di giliran ini):
                - `cargo test -p core` → exit 0, 70 tes (9 `actions` + 5 `blueprint_vector` + 18 `csv_import` + 10 `day_rule` + 7 `days_text` + 5 `id_text` + 5 `ids` + 11 `invariants`), 0 gagal; 60 tes lama hijau tanpa berkasnya diubah
                - `cargo test -p store` → exit 0, 33 tes (13 `data` + 11 `import` + 5 `materialize` + 4 `schema`), 0 gagal; 28 tes lama hijau tanpa diubah
                - `cargo test -p app` → exit 0, 10 tes (6 `board` + 3 `icons` + 1 `window_smoke`), 0 gagal
                - `cargo check --workspace` → exit 0
                - `cargo test --workspace` → exit 0, 113 tes, 0 gagal
                (Revisi REWORK siklus 15: app 11 tes, workspace 114 tes — rincian di bagian "Revisi REWORK")
                (Revisi REWORK siklus 17: app 13 tes, workspace 116 tes — rincian di bagian "Revisi REWORK (siklus 17)")
                - `cargo clippy --workspace --all-targets -- -D warnings` → exit 0
                - `cargo fmt --all -- --check` → exit 0
                - `cargo tree -p app --duplicates` → tidak ada `egui`/`eframe`/`epaint` ganda; yang ganda hanya `foldhash`, `hashbrown`, `log`, `miniz_oxide`, `rustc-hash`, `syn`, `windows-sys` (pohon wgpu/winit bawaan eframe)
                - `cargo tree -p app | Select-String "tauri|wry|webview2|ehttp|reqwest"` → 0 kecocokan
                - `rg "fn update\(" crates/app/src` → 0 kecocokan
                - `rg "rusqlite" crates/app` → 0 kecocokan
                - `rg "panic!|unwrap\(\)|expect\(|unreachable!" crates/app/src` → 0 kecocokan
                - `rg "UPDATE event|DELETE FROM event" crates` → 2 kecocokan, keduanya di `crates/store/tests/data.rs:209,219` (tes negatif lama yang membuktikan trigger menolak kedua perintah). Di `crates/*/src` → 0
                - `git diff --stat -- crates/store/src/schema.rs` → kosong; `SCHEMA_VERSION` masih `1`; `cargo test -p store --test schema` hijau
                - Jejak berkas `%TEMP%\target-harian-*.sqlite*` sebelum dan sesudah `cargo test --workspace` terakhir: 4 → 4 (tidak ada berkas baru)
                - `cargo run -p app` (backend wgpu bawaan) → proses berhenti `STATUS_ACCESS_VIOLATION` (0xc0000005) sebelum frame pertama; `target\debug\target-harian.sqlite` tidak terbentuk, jadi bukan jalur data. `WGPU_BACKEND=vulkan` → jatuh sama. `WGPU_BACKEND=dx12` → jendela "Target Harian" terbuka, berkas database terbentuk, jendela ditutup rapi, exit 0 (bukan gerbang)
Deviasi dari PLAN:
                 1. R4 bentuk API: `parse_days_text(&str) -> Result<Days, DaysTextError>` + `Days::includes(NaiveDate) -> bool`. `Days` sudah ada (M2.2, dengan `Display` kanonik), jadi `includes` diletakkan di sana; teks rusak menjadi `DaysTextError` (bukan `panic!`, bukan "tidak cocok"). `import_csv` tidak berubah: 18 tes `csv_import` lama hijau tanpa diubah. PLAN menyerahkan bentuk ini ke agen.
                 2. R5 bentuk tanda tangan: `Store::materialize_day(day, &[NewDayTask { template_id, task_id }])` dengan `MaterializeReport { written, skipped }`. Id berpasangan dengan template, jadi tidak ada risiko salah urutan seperti irisan `&[TaskId]`. Satu transaksi `unchecked_transaction`; `INSERT OR IGNORE ... SELECT` dari `template` (menyalin `title, category, kind, target, unit, due_time, weight`); template yang tidak ada → `StoreError::MissingTemplate` dan seluruh batch di-rollback; panggilan kedua menulis 0 baris.
                 3. R7 jumlah ikon: 7 berkas, bukan 8. `pause-circle-linear` (ikon tombol) tidak dipakai karena M3.1 tidak punya tombol aksi (R6). Ikon yang ada: `circle-dot` (Belum), `play-circle` (Jalan), `check-circle` (Selesai, sekaligus tipe Cek), `checklist` (Jumlah), `stopwatch` (Durasi), `alarm` (telat), `danger-circle` (galat). Dua ikon berbagi satu berkas (`Done`/`Check`), jadi `include_image!` muncul 7 kali untuk 7 berkas.
                 4. R7 ukuran: ikon kolom 20 px (`HEADER_SIZE`), ikon kartu dan baris galat 16 px (`INLINE_SIZE`). Karena tidak ada tombol di M3.1, "20 px tombol" dipakai untuk tajuk kolom.
                 5. R8 cache: `snapshot` dihitung ulang setiap `logic` dari `DayData` yang disimpan di struct; `day_data` dipanggil hanya ketika `day_of(now)` berubah, jadi satu baca per Hari, bukan per frame. `request_repaint_after` 30 detik (≤ 60).
                 6. R9 jalur DB: env `TARGET_HARIAN_DB` (bila tidak kosong), jatuhan ke `target-harian.sqlite` di folder executable; A-DB-PATH. Kegagalan buka/baca/jam mulai hari tampil sebagai satu baris berikon di jendela, `logic` tidak mengulang buka berkas yang sudah gagal (kecuali muat Hari, yang dicoba ulang tiap giliran).
                 7. R10 tambahan di luar daftar: `crates/app/tests/window_smoke.rs` menjalankan `eframe::App::logic` + `App::ui` yang sebenarnya di atas `egui::Context` tanpa jendela memakai `eframe::Frame::_new_kittest()` (konstruktor yang disediakan eframe untuk kittest). Untuk itu `TargetHarianApp` mendapat tiga pembaca read-only: `snapshot()`, `failure()`, `data_day()`.
                 8. Bukti loader SVG (kriteria ikon): `crates/app/tests/icons.rs` memakai `Context::try_load_image` setelah `install_image_loaders`, dan `window_smoke` membuktikan pass gambar benar-benar menghasilkan tekstur ikon (dan 0 delta pada pass kedua, yaitu cache). `SizeHint::default()` cukup; tidak ada kendala URI, jadi tidak perlu catatan pengecualian.
                 9. Sisa artefak uji: 4 berkas `%TEMP%\target-harian-*.sqlite` (2 dari versi merah `window_smoke`, 2 dari versi merah `materialize`) tertinggal karena tes gagal sebelum sempat menghapus; perintah hapus ditolak kebijakan alat sesi ini. Versi tes sekarang menutup `Store` sebelum menghapus, dan run terakhir tidak menambah berkas. Berkas `target\debug\target-harian.sqlite` (40 KB, skema kosong) berasal dari `cargo run -p app`; keduanya di luar repo (target/ dan %TEMP%).
Temuan di luar lingkup: (1) `cargo run -p app` dengan backend wgpu bawaan jatuh `STATUS_ACCESS_VIOLATION` di mesin ini (Vulkan), sedangkan DX12 berjalan; yaitu sisi driver, bukan jalur data — dicatat di tabel Temuan, bagian M5.1 atau pemilik yang memutuskan backend/renderer. (2) Kriteria `rg "UPDATE event|DELETE FROM event" crates` di `PLAN-M3.1.md:45` tidak bisa 0 karena `crates/store/tests/data.rs` (tes lama, tidak boleh diubah) memuat keduanya sebagai tes negatif — dicatat di tabel Temuan. (3) `unit` masih belum tampil di kartu (`core::Task`/`Card` tanpa medan itu) — sudah tercatat sebagai Temuan M3.1 sebelum giliran ini. (4) `assets/icons/solar/` baru berisi 7 ikon yang dipakai M3.1; ikon tombol (pause) menyusul M3.2. Semua sudah masuk "Temuan" `docs/PROGRESS.md`.
Butuh keputusan pemilik: tidak ada yang menghambat M3.1. Satu hal untuk diputuskan nanti (bukan gerbang): backend wgpu mana yang dipakai sebagai bawaan, karena di mesin ini Vulkan jatuh dan DX12 jalan. Pilihannya: (a) biarkan bawaan wgpu (pemilik memakai `WGPU_BACKEND=dx12`), (b) app menetapkan DX12 di `NativeOptions`, (c) pindah ke renderer `glow` milik eframe. Semua pilihan tetap di dalam eframe (tanpa dependensi baru).
Saran langkah berikut: fixer menjalankan `cargo check --workspace` + `cargo test --workspace`, menulis `docs/planner/DIAG-M3.1.md`, lalu menyerahkan ke planner (`actor: planner, phase: review`).

## Revisi REWORK (siklus 15, 2026-12-29)

Mengikuti bagian "Revisi REWORK" `PLAN-M3.1.md` (R-1, R-2, R-3). Tidak ada kriteria baru, tidak ada perubahan skema, dependensi, ikon, atau berkas tes core/store.

R-1: label tipe kini benar-benar tergambar (Kriteria 7).
- `crates/app/src/board.rs`: fungsi murni baru `detail_line(&CardText) -> String` menghasilkan baris kedua kartu: `Akademik · Jumlah · 5/10`; untuk Cek tanpa angka `Rumah · Cek`. Kategori kosong tidak meninggalkan pemisah ganda.
- `draw_card` menggambar baris itu sebagai teks (`ui.label(detail_line(&text))`); ikon tipe dan tooltip `Tipe: …` tetap ada.
- Tes baru ditulis lebih dulu dan MERAH (exit 1: empat `E0425` "cannot find function `detail_line` in module `board`"), lalu hijau: `crates/app/tests/board.rs::the_detail_line_carries_the_type_label_and_the_amount` memeriksa ketiga label ("Cek"/"Jumlah"/"Durasi"), angka hanya untuk Jumlah/Durasi, dan kartu selesai tanpa "telat".

R-2: `window_smoke` tidak lagi bergantung pada hari nyata.
- `crates/app/tests/window_smoke.rs`: harapan kartu dihitung dari fixture, bukan dari angka 3. `expected_titles(path)` membaca `Store::templates()`, menyaring dengan `parse_days_text(&template.days).includes(today())` — aturan yang sama dengan `load_day` (`app.rs:205-207`) — lalu membandingkan judul dan jumlah kartu dengan hasil saringan itu. `today()` = `day_of(Local::now().naive_local(), DAY_START_HOUR)` dengan `DAY_START_HOUR = 4`.
- Pada Senin/Kamis `mon;thu` ikut berlaku: harapan menjadi 4 kartu dan tes tetap hijau, karena keduanya memakai aturan yang sama.
- Tes `crates/app/tests/board.rs` tidak diubah (tanggal tetap, deterministik); yang ditambah hanya satu tes R-1 di akhir berkas.

R-3: id memakai Unix ms sebenarnya.
- `crates/app/src/app.rs`: `millis_from(NaiveDateTime)` dihapus, diganti `unix_millis(chrono::DateTime<Local>) -> u64` yang memakai `timestamp_millis()` (dijepit >= 0), jadi zona waktu ikut terhitung.
- `logic` membaca `Local::now()` sekali: `naive_local()` untuk Hari/`snapshot`, `unix_millis(now)` untuk `IdMaker`. Tanda tangan `refresh(now: NaiveDateTime, now_millis: u64)`.
- Tes: di `window_smoke` fase 1, id `task_harian` yang baru dimaterialisasi dibaca kembali dari berkas lalu `TaskId::as_uuid().get_timestamp().to_unix()` dibandingkan dengan `Local::now().timestamp_millis()` (toleransi 60 detik). Tidak perlu dependensi baru; `uuid` dipakai lewat tipe yang sudah dikembalikan `core`.
- Bukti tes ini menangkap bug lama: `unix_millis` sementara dikembalikan ke `naive_local().and_utc()` (kode lama) dan tes MERAH dengan selisih 25.199.929 ms (± 7 jam); setelah dikembalikan, hijau.

Deviasi dari PLAN (revisi):
1. R-2 menulis "saring `import_csv(BLUEPRINT).rows` dengan `parse_days_text(row.days)`", tetapi `ImportRow::days` bertipe `Option<Days>` (sudah terurai), bukan teks. Harapan karena itu disaring dari `template.days` yang tersimpan — teks yang sama yang dibaca `load_day` — memakai `parse_days_text` + `Days::includes`. Aturan yang diuji jadi persis aturan produksi.
2. R-3 menawarkan "hapus `millis_from` atau ubah agar menerima `chrono::DateTime<Local>`": dipilih menghapus dan menggantinya dengan `unix_millis`, supaya tidak ada nama yang menyiratkan "dari jam dinding".
3. Tes id R-3 ditempatkan di `window_smoke` (jalur `logic` sebenarnya), bukan tes baru di `crates/app/src`, karena `IdMaker` privat dan app tidak punya jalur lain yang membuat id hari.

Verifikasi ulang (dijalankan sendiri di giliran ini):
- `cargo test -p app --test board` sebelum implementasi → exit 1, `E0425` (merah); sesudah → 7 tes, exit 0
- `cargo test -p core` → exit 0, 70 tes
- `cargo test -p store` → exit 0, 33 tes
- `cargo test -p app` → exit 0, 11 tes (7 `board` + 3 `icons` + 1 `window_smoke`)
- `cargo test --workspace -j 1` → exit 0, 114 tes, 0 gagal (bertambah 1 dari 113 karena tes R-1)
- `cargo check --workspace -j 1` → exit 0
- `cargo clippy --workspace --all-targets -j 1 -- -D warnings` → exit 0
- `cargo fmt --all -- --check` → exit 0
- `cargo tree -p app -e normal --depth 1` → tetap lima baris (chrono, core, eframe, egui_extras, store); tidak ada dependensi baru
- `rg "fn update\(" crates/app/src` → 0; `rg rusqlite crates/app` → 0; `rg "panic!|unwrap\(\)|expect\(" crates/app/src` → 0; `rg "UPDATE event|DELETE FROM event" crates/*/src` → 0; `git diff --stat -- crates/store/src/schema.rs` → kosong
- Non-ASCII di `crates/app/src` → hanya `·` (pemisah baris detail), tanpa emoji
- Catatan keandalan: tiga kali `cargo test --workspace` dengan paralelisme bawaan gagal di mesin ini dengan `memory allocation of 49152 bytes failed` / `error[E0463] can't find crate for app` (RAM bebas ±5 GB dari 16 GB; kompilasi eframe/wgpu berat). Pengulangan dengan `-j 1` hijau. Dicatat di tabel Temuan `docs/PROGRESS.md`; bukan kegagalan kode.

## Revisi REWORK (siklus 17, 2026-12-29)

Mengikuti satu perbaikan wajib R-4 di bagian "Revisi REWORK (siklus 17)" `PLAN-M3.1.md`. R-1 dan R-2 lulus pada review kedua dan tidak disentuh. Tidak ada kriteria `Selesai bila` baru, tidak ada dependensi, skema, ikon, atau berkas core/store yang berubah.

R-4: basis milidetik id mengikuti instan berjalan secara monoton.
- `crates/app/src/app.rs`: `IdMaker::advance_to(now_millis)` baru. Hanya bergerak bila `now_millis > self.millis`; millis yang lebih besar memulai counter dari 0, sedangkan instan yang sama atau lebih awal tidak mengubah apa pun. Karena millis hanya pernah naik secara ketat, tidak ada pasangan `(millis, counter)` yang terpakai dua kali dan id tetap urut waktu pembuatan.
- `refresh` memanggil `self.ids.advance_to(now_millis)` di awal setiap pass, sebelum Hari dimuat/dimaterialisasi.
- Penyetelan `self.ids = IdMaker::new(now_millis)` di cabang buka-berkas (`app.rs`, `Ok(hour)` ) dihapus, jadi Hari yang berganti setelah 04:00 memakai instan pass itu, bukan milidetik peluncuran aplikasi. `IdMaker::new` tinggal untuk keadaan awal (`Default` 0 ms) dan tes.
- Tanda tangan `refresh(now: NaiveDateTime, now_millis: u64)` tidak diubah: penyatuan menjadi satu `DateTime<Local>` hanya "boleh sekalian" di PLAN, dan menyentuhnya akan menggeser Celah 21 yang eksplisit tidak diminta.

Bukti merah -> hijau:
- Tes ditulis lebih dulu di `#[cfg(test)] mod tests` `crates/app/src/app.rs`. `the_id_clock_moves_with_the_running_instant` menyemai satu template `mon-sun` ke berkas `%TEMP%`, menjalankan `refresh` sungguhan pada `2026-12-28 12:00` (1 000 000 ms) lalu `2026-12-29 12:00` (4 600 000 ms) — Hari berganti tanpa aplikasi dibuka ulang — dan menuntut `app.ids.millis` membesar.
- Sebelum perbaikan: MERAH pada perilaku, bukan galat kompilasi. `cargo test -p app --lib` exit 1: `the id clock stayed at 1000000 ms while the pass ran at 4600000 ms`.
- Sesudah perbaikan: `cargo test -p app --lib` exit 0, 2 tes hijau.
- Tes kedua, `the_id_clock_never_moves_backwards`: instan lebih awal diabaikan (millis dan counter tetap), millis lebih besar memulai counter 0, dan dua id berurutan tidak sama.
- Tes timestamp R-3 di `window_smoke` (id < 60 detik dari `Local::now()`) tetap ada, tidak diubah, dan hijau.

Koreksi klaim REPORT (Celah 17 `REVIEW-M3.1.md`): kalimat lampiran "satu-satunya karakter non-ASCII: `·`" tidak tepat. Pemeriksaan ulang `rg "[^\x00-\x7F]" crates/app/src crates/app/tests` juga menemukan em dash `—` di komentar `crates/app/tests/window_smoke.rs:3,63,118,193` dan `crates/app/src/board.rs:100`. Yang benar: `·` adalah satu-satunya karakter non-ASCII yang tampil di UI; komentar memakai em dash. `crates/app/src/app.rs` tetap tanpa karakter non-ASCII, dan tidak ada emoji di crate ini.

Deviasi dari PLAN (revisi siklus 17):
1. Tes R-4 ditempatkan di `#[cfg(test)] mod tests` `crates/app/src/app.rs` dan menggerakkan `refresh` sebenarnya (bukan hanya `IdMaker`), supaya merahnya adalah perilaku basi, bukan galat kompilasi. PLAN mengizinkan "unit test atas `IdMaker`/pembantu murninya, atau jalur setara".
2. Penyatuan tanda tangan `refresh` menjadi satu `DateTime<Local>` tidak dikerjakan (opsional di PLAN; Celah 21 ada di daftar yang tidak diminta).

Verifikasi ulang (dijalankan sendiri di giliran ini):
- `cargo test -p app --lib` sebelum perbaikan → exit 1 (merah, pesan di atas); sesudah → exit 0, 2 tes
- `cargo test -p app` → exit 0, 13 tes (2 lib + 7 `board` + 3 `icons` + 1 `window_smoke`), 0 gagal
- `cargo test --workspace -j 1` → exit 0, 116 tes (app 13 + core 70 + store 33), 0 gagal
- `cargo check --workspace -j 1` → exit 0
- `cargo clippy --workspace --all-targets -j 1 -- -D warnings` → exit 0
- `cargo fmt --all -- --check` → exit 0
- `rg "fn update\(" crates/app/src` → 0; `rg rusqlite crates/app` → 0; `rg "panic!|unwrap\(\)|expect\(|unreachable!" crates/app/src` → 0 (tes memakai `unwrap_or_default()`, bukan `unwrap()`); `rg "UPDATE event|DELETE FROM event" crates -g "*/src/**"` → 0
- `git diff --stat -- crates/store/src/schema.rs` → kosong; giliran ini hanya mengubah `crates/app/src/app.rs` di luar dokumen
- Artefak: satu berkas `%TEMP%\target-harian-id-32964-clock.sqlite` tertinggal dari run MERAH R-4 (panic melewati `remove_db`); run hijau tidak menambah berkas. Sebelum giliran ini 4 berkas `%TEMP%\target-harian-*`, sekarang 5. Semua di luar repo.

## Lampiran: `cargo tree -p app -e normal --depth 1`

```
app v0.1.0 (D:\Project_LazyNot\crates\app)
├── chrono v0.4.46
├── core v0.1.0 (D:\Project_LazyNot\crates\core)
├── eframe v0.38.1
├── egui_extras v0.38.1
└── store v0.1.0 (D:\Project_LazyNot\crates\store)
```

Pohon penuh `cargo tree -p app -e normal` = 523 baris; setiap paket di luar lima baris di atas berada di subtree `chrono`, `eframe`, atau `egui_extras` (tidak ada paket non-platform di luar ketiga pohon itu). Subtree `chrono` dengan fitur `clock` di mesin ini hanya menambah `num-traits` dan `windows-link` (bukan `iana-time-zone`); `resvg 0.50.0`/`usvg`/`tiny-skia` masuk lewat fitur `svg` `egui_extras`, `wgpu 30.0.2`/`winit 0.30.13`/`accesskit` lewat `eframe`.

## Lampiran: `cargo tree -p app --duplicates` (ringkas)

```
foldhash v0.1.5 / v0.2.0        (rusqlite vs epaint/wgpu)
hashbrown v0.15.5 / v0.16.1 / v0.17.2
log v0.4.35                      (dua kali: dependensi biasa + build-dependencies)
miniz_oxide v0.8.9 / v0.9.1
rustc-hash v1.1.0 / v2.1.5
syn v2.0.119 / v3.0.12           (proc-macro)
windows-sys v0.52.0 / v0.61.2
```

Tidak ada `egui`, `eframe`, `epaint`, atau `egui_extras` ganda: satu versi 0.38.1 untuk masing-masing.

## Lampiran: daftar `include_image!` vs isi `assets/icons/solar/`

| Ikon | Berkas | Pemakaian |
|---|---|---|
| `Icon::Todo` | `circle-dot-linear.svg` | tajuk kolom "Belum" (20 px) |
| `Icon::Running` | `play-circle-linear.svg` | tajuk kolom "Jalan" (20 px) |
| `Icon::Done` | `check-circle-linear.svg` | tajuk kolom "Selesai" (20 px) |
| `Icon::Check` | `check-circle-linear.svg` | kartu tipe Cek (16 px + tooltip "Tipe: Cek") |
| `Icon::Count` | `checklist-linear.svg` | kartu tipe Jumlah (16 px + tooltip) |
| `Icon::Duration` | `stopwatch-linear.svg` | kartu tipe Durasi (16 px + tooltip) |
| `Icon::Late` | `alarm-linear.svg` | baris "telat" (16 px + label teks) |
| `Icon::Error` | `danger-circle-linear.svg` | baris galat (16 px + pesan teks) |

Isi `assets/icons/solar/` = 7 berkas, semuanya dipakai; tidak ada berkas tanpa rujukan dan tidak ada rujukan tanpa berkas. Semua diambil lewat MCP `icons-d2` (`get_icon`, platform `svg`, set `solar`, style `linear`, `stroke-width="1.5"`) dan isinya tidak disunting. Tidak ada emoji di `crates/app/src` (satu-satunya karakter non-ASCII: `·` sebagai pemisah teks).

## Lampiran: tes yang membuktikan kriteria

- `day_of`: `crates/core/tests/day_rule.rs::four_in_the_morning_starts_the_next_hari`, `another_cutoff_hour_moves_the_break`, `a_midnight_cutoff_keeps_the_plain_date`, `an_hour_outside_the_clock_is_refused`
- `days`: `an_empty_schedule_matches_every_date` (P-DAYS-A), `a_weekday_matches_only_that_weekday` (`thu` vs Senin `2026-12-28`), `a_single_date_matches_only_that_date`, `a_full_range_matches_every_day_of_the_week`, `a_two_day_list_matches_both_and_nothing_else`, `broken_days_text_is_an_error_not_a_mismatch`
- Materialisasi: `crates/store/tests/materialize.rs::importing_templates_writes_no_day_task` (Celah 2 `REVIEW-M2.2`), `one_call_copies_every_template_of_the_day` (4 baris + `unit` `menit`/`halaman`/`NULL` + id pemanggil), `a_second_call_for_the_same_day_adds_nothing`, `only_the_named_templates_and_the_named_day_are_written`, `a_template_that_is_not_stored_is_refused_and_writes_nothing`
- Papan dan kartu: `crates/app/tests/board.rs::the_three_headings_are_the_blueprint_words`, `every_card_sits_in_the_column_of_its_status`, `a_card_shows_its_type_the_amount_and_only_then_the_late_mark`, `the_detail_line_carries_the_type_label_and_the_amount` (R-1), `the_two_instants_differ_only_in_what_grew_late` (19:09 vs 22:00), `the_icon_of_a_column_follows_its_status`, `a_day_without_tasks_has_no_card`
- Ikon: `crates/app/tests/icons.rs::every_embedded_icon_still_names_its_svg_file`, `the_svg_loader_decodes_every_embedded_icon`, `installing_the_loaders_twice_is_harmless`
- Jalur `logic` + `ui` sebenarnya: `crates/app/tests/window_smoke.rs::the_window_reads_the_day_draws_it_and_reports_a_broken_file` (tiga fase: Hari termaterialisasi + papan + tekstur ikon; berkas tak terbuka → pesan; `day_start_hour` 27 → pesan). Fase 1 kini menurunkan harapan dari fixture (R-2) dan memeriksa timestamp id (R-3)
- Id monoton (R-4): `crates/app/src/app.rs::tests::the_id_clock_moves_with_the_running_instant` (dua pass `refresh` pada Hari berbeda; basis milidetik membesar — merah sebelum perbaikan) dan `the_id_clock_never_moves_backwards` (instan lebih awal diabaikan, millis lebih besar memulai counter 0, id berurutan tidak kembar)
