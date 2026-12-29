REPORT
Bagian        : M3.2
Status        : selesai
Diubah        :
- `crates/core/src/model.rs` (medan `Card.timer_running` + doc, A-TIMER-VISIBLE)
- `crates/core/src/score.rs` (satu-satunya konstruktor `Card` mengisi `timer_running: tally.running`)
- `crates/core/tests/card_timer.rs` (baru, 3 tes)
- `crates/store/src/error.rs` (`StoreError::UnknownTemplate { id }` + `Display` Indonesia)
- `crates/store/src/store.rs` (`Store::update_template(&TemplateRecord)`, satu `UPDATE template`)
- `crates/store/tests/template_edit.rs` (baru, 2 tes)
- `crates/app/src/controls.rs` (baru: `Control`, `card_controls`, label/tooltip/ikon, `add_amount_action`)
- `crates/app/src/form.rs` (baru: `TaskForm`, `TaskInput`, `validate`, `schedule_panel`, `draw_form`, `template_line`; revisi R-2: `validate` membaca `target` untuk semua jenis, baris Target selalu digambar dengan hint "kosong untuk Cek")
- `crates/app/src/board.rs` (`Intent`, `Amounts`, tombol + kotak angka per kartu; `draw` menerima antrean niat)
- `crates/app/src/app.rs` (antrean `Action`, `notice`, form, `templates`, `day_loads`, `repaint_after`, `pass_at`, `EventId` dari `IdMaker`, cache event dipotong ke detik penuh)
- `crates/app/src/icons.rs` (`Icon::{Add, Pause, Undo}`, `ACTION_SIZE` 20 px, `ALL` 8 -> 11)
- `crates/app/src/lib.rs` (`pub mod controls; pub mod form;`)
- `crates/app/tests/controls.rs` (baru, 8 tes tanpa jendela)
- `crates/app/tests/form.rs` (baru, 6 tes tanpa jendela; `a_check_form_keeps_a_target_it_was_given` ditambahkan revisi R-2)
- `crates/app/tests/actions.rs` (baru, 1 tes integrasi dua fase: jam suntikan lalu `logic`/`ui` sungguhan; revisi R-1/R-2/R-3 menambah bukti baris `event` sebelum `Start` kedua, target Cek 3 yang bertahan, dan tiga kelas input tidak sah di jalur `logic`)
- `assets/icons/solar/add-linear.svg`, `assets/icons/solar/pause-linear.svg`, `assets/icons/solar/undo-left-linear.svg` (baru, Solar Linear via MCP icons-d2, isi verbatim)
- `docs/PROGRESS.md` (prasyarat M3.1 -> `✅`/M3.2 -> `▶`, "Bagian aktif", bagian M3.3, Temuan 23-26 + 3 temuan M3.2, catatan sesi M3.2)
- `docs/planner/STATE.md` (`actor: fixer, phase: verify`)
- `docs/planner/REPORT-M3.2.md` (berkas ini)

Verifikasi    :
- `cargo test -p core` -> exit 0, 73 tes (70 lama + 3 baru `card_timer`), 0 gagal. Semua berkas tes lama tidak disentuh.
- `cargo test -p store` -> exit 0, 35 tes (33 lama + 2 baru `template_edit`), 0 gagal.
- `cargo test -p app -j 1` -> exit 0, 28 tes (13 lama + 15 baru: `controls` 8, `form` 6, `actions` 1), 0 gagal.
- `cargo check --workspace -j 1` -> exit 0.
- `cargo test --workspace -j 1` -> exit 0, 136 tes (core 73 + store 35 + app 28), 0 gagal, 0 diabaikan.
- `cargo clippy --workspace --all-targets -j 1 -- -D warnings` -> exit 0, tanpa peringatan.
- `cargo fmt --all -- --check` -> exit 0.
- `cargo tree -p app -e normal --depth 1` -> ENAM baris keluaran (root + lima dependensi langsung), isi:
  `app v0.1.0` / `chrono v0.4.46` / `core v0.1.0` / `eframe v0.38.1` / `egui_extras v0.38.1` / `store v0.1.0`
  (lima dependensi langsung; tanpa crate baru).
- `cargo tree -p app | rg -i "tauri|wry|webview2|ehttp|reqwest"` -> 0 baris.
- `rg "fn update\(" crates/app/src` -> 0.
- `rg "rusqlite" crates/app` -> 0.
- `rg "Store|rusqlite" crates/app/src/board.rs` (case-sensitive) -> 0; komentar lama yang berbunyi "opens the store" diganti "opens the database" supaya pemeriksaan tanpa `-i` pun bersih.
- `rg "UPDATE event|DELETE FROM event" crates -g "*/src/**"` -> 0. (Dua perintah yang sama tetap ada di `crates/store/tests/data.rs:209,219` sebagai tes negatif trigger, berkas tes lama yang tidak boleh diubah; lihat Temuan 2026-12-29 M3.1.)
- `git diff --stat -- crates/store/src/schema.rs` -> kosong; `SCHEMA_VERSION` tetap 1, tanpa migrasi.
- Daftar ikon baru vs isi `assets/icons/solar/` -> folder kini 10 SVG: `add-linear.svg`, `alarm-linear.svg`, `check-circle-linear.svg`, `checklist-linear.svg`, `circle-dot-linear.svg`, `danger-circle-linear.svg`, `pause-linear.svg`, `play-circle-linear.svg`, `stopwatch-linear.svg`, `undo-left-linear.svg`. Tiga yang bertanda baru adalah yang ditambahkan M3.2, semuanya Solar Linear, digambar lewat `include_image!` + `Image::tint(warna teks, 20.0)`, dan `Icon::ALL` = 11. Kredit Solar di `THIRD-PARTY-NOTICES.md:8-11` tidak diubah.
- Tanpa emoji: pindai `crates/app/src/**/*.rs` untuk U+2600–U+27BF, U+2B00–U+2BFF, U+FE0F, dan pasangan surrogate -> 0 kecocokan. Satu-satunya karakter non-ASCII di `crates/app/src` adalah `·` (U+00B7) pada teks kartu/daftar.
- Hitungan baris `event` sebelum/sesudah satu aksi (`crates/app/tests/actions.rs`, dibaca dari berkas SQLite `%TEMP%` lewat `Store::day_data`): Hari kosong 0 -> `Add(count, 5)` 1 baris `Progress(5)`; `Undo(count)` 2 baris (`Progress(5)` utuh + `Correction(-5)`); dua klik `Add(5)` dalam satu pass 4 baris; `Undo`/`Add(0)`/`Check` yang ditolak core 4 baris (0 baru); `Check(check)` 5 baris; `Start(duration)` lalu `Start` kedua/`Undo` saat timer jalan 0 baris baru; `Pause` menutup segmen; fase `logic` sungguhan: 1 klik -> `before + 1` baris `Progress(1)`, dan `App::ui` menulis 0 baris.
- `cargo run -p app` -> TIDAK dijalankan giliran ini (bukan gerbang). Menjalankan proses jendela ditolak lapisan izin alat shell sesi ini (`Permission denied`), dan sesi desktop tidak bisa saya pastikan. Bukti jalur UI tetap ada lewat `eframe::App::logic` + `ui` tanpa jendela (`window_smoke` lama + `tests/actions.rs` fase 2) yang hijau.

Deviasi dari PLAN: tidak ada yang mengubah lingkup. Dua penafsiran yang perlu diketahui reviewer:
- R6: kartu Durasi yang sudah Selesai tetapi segmennya masih terbuka menampilkan tombol Jeda (bukan Mulai). R6 melarang kontrol "mulai" pada kartu Selesai, bukan jeda; tanpa jeda segmen itu tidak akan pernah bisa ditutup, dan `Undo` saat timer jalan ditolak core. Kartu Selesai tanpa timer berjalan hanya menampilkan Undo.
- R8: "materialisasi Hari ini sekali" dijalankan sebagai `insert_template`/`update_template` lalu `load_day` (yang memanggil `materialize_day` dengan `INSERT OR IGNORE`) sebagai dua panggilan, bukan satu transaksi gabungan di store; brief menyerahkan bentuk ini ke agen (butir "Boleh diputuskan agent"). Konsekuensinya dicatat sebagai Temuan M3.2.

Temuan di luar lingkup: tidak ada temuan baru di bagian lain. Tiga temuan dari pekerjaan ini sudah dicatat di `docs/PROGRESS.md` "Temuan" (semua rendah): tambah-template + materialisasi Hari ini tidak satu transaksi; `form.rs` menyalin aturan `HH:MM` dari `core/src/import.rs`; `notice` hanya bertahan sampai repaint berikutnya. Temuan M3.1 Celah 24 (fixture tes app kembar) bertambah satu salinan karena `crates/app/tests/actions.rs` memakai pola `temp_db`/`remove_db`/`seed` yang sama; ekstraksi tetap ditunda karena tes lama tidak boleh diubah.

Butuh keputusan pemilik: tidak ada.

Saran langkah berikut: fixer menjalankan `cargo check`/`cargo test` (mesin ini wajib `-j 1`), lalu planner menilai ulang `REVIEW-M3.2.md`. Bagian M3.3 (layar impor CSV) sudah terdaftar di `docs/PROGRESS.md` dan keputusan pemiliknya ada di `STATE.md`, tetapi `PLAN-M3.3.md` belum ada; planner menulisnya setelah M3.2 PASS.

## Revisi REWORK (siklus 22)

Sebab: `REVIEW-M3.2.md` verdict REWORK. Empat butir "Revisi REWORK" `PLAN-M3.2.md` dikerjakan; tetap di M3.2; tanpa dependensi baru, tanpa perubahan skema, `crates/core` dan `crates/store` tidak berubah.

R-1. `Start` saat timer jalan -> 0 baris baru (sebelumnya tidak dibuktikan).
- `crates/app/tests/actions.rs`: jumlah baris `event` diambil SEBELUM klik `Start` kedua (`before_second_start`), dibandingkan sesudah pass (`before_undo`), lalu angka sesudah dipakai pemeriksaan `Undo` saat timer jalan yang sudah ada. Fase 2 dan tes lama tidak diubah.
- Bukti tes menangkap perilaku lama: penjagaan `TimerRunning` di `crates/core/src/action.rs:94-96` dinonaktifkan sementara (`if false && timer_running(...)`) -> `cargo test -p app -j 1 --test actions` exit 101, panik di `crates/app/tests/actions.rs:211`: `assertion \`left == right\` failed: a start while the timer runs writes no row`. Berkas `action.rs` dipulihkan dan `git diff --stat -- crates/core/src/action.rs` kosong sesudahnya.

R-2. `kind = Check` tidak lagi membuang `template.target` diam-diam (R8).
- `crates/app/src/form.rs`: `validate` membaca medan `target` untuk semua jenis (`target` kosong = 0), batas `>= 1` tetap hanya untuk Jumlah/Durasi, dan nilai non-numerik pada Cek tetap dianggap 0 supaya aturan lama "Cek tidak butuh target" (`tests/form.rs:53-64`, tes yang tidak boleh diubah) tetap sah. Baris Target kini digambar untuk semua jenis dengan hint "kosong untuk Cek" (`TARGET_HINT`); `TaskForm::from_record` sudah menampilkan nilai tersimpan apa adanya, sehingga target 3 terlihat dan kembali utuh.
- Tes: `crates/app/tests/form.rs::a_check_form_keeps_a_target_it_was_given` (tampil "3", simpan tanpa menyentuh = 3, isi "3" = 3, kosong = 0) dan di `crates/app/tests/actions.rs` fase `logic`: template Cek dengan target 3 ditulis, lalu diedit judulnya saja -> `target` tetap 3.
- Bukti tes menangkap bug lama: `validate` dikembalikan sementara ke `Check => 0` -> `cargo test -p app -j 1 --test actions` exit 101, panik di `crates/app/tests/actions.rs:469`: `a Cek form may fill a target and keeps it`. Kode dipulihkan; `tests/form.rs` lama tidak diubah.

R-3. Kelas input tidak sah dibuktikan di jalur `logic`, bukan hanya di `form::validate`.
- `crates/app/tests/actions.rs`, sesudah kasus judul kosong: satu putaran per kelas (`weight` = "0", `target` = "0" pada Jumlah, `days` = "funday"). Tiap putaran: `begin_new_task`, medan lain sah (`fill_valid`), `request_save`, `eframe::App::logic`, lalu `form.error` harus terisi ("`weight` minimal 1", "`target` minimal 1", alasan memuat "`days`") dan jumlah template tidak bertambah — diperiksa dua kali, pada cache `app.templates()` dan pada berkas (`Store::templates()`).
- Tanpa perubahan kode produksi; perilaku lama sudah benar, buktinya yang kurang.

R-4. Akurasi laporan (berkas ini + `docs/PROGRESS.md`).
- Klaim "`PLAN-M3.3.md` sudah menunggu" dibetulkan: berkas itu belum ada dan baru ditulis planner setelah PASS.
- Klaim `cargo tree -p app -e normal --depth 1` dibetulkan menjadi ENAM baris (root + lima dependensi langsung).
- Angka tes diperbarui (app 27 -> 28, workspace 135 -> 136); klaim tanpa emoji dibuat presisi (rentang yang dipindai + `·` U+00B7 satu-satunya non-ASCII).
- `docs/PROGRESS.md` "Temuan": ditambah baris `cargo run -p app` tidak dijalankan walau sesi desktop ada (bukan gerbang, Celah 32) dan baris tegangan istilah UI "task" untuk template yang kini bertambah empat string (Celah 26/31).
- Semua klaim yang tersisa diperiksa ulang dengan perintah yang sama: `cargo tree -p app | rg -i "tauri|wry|webview2|ehttp|reqwest"` = 0, `rg "fn update\(" crates/app/src` = 0, `rg "rusqlite" crates/app` = 0, `rg "Store|rusqlite" crates/app/src/board.rs` = 0, `rg "UPDATE event|DELETE FROM event" crates -g "*/src/**"` = 0, `git diff --stat -- crates/store/src/schema.rs` kosong, `assets/icons/solar/` = 10 SVG.

Hasil verifikasi giliran revisi (semua dijalankan, exit code dari `$LASTEXITCODE`):
- `cargo test -p core -j 1` -> 0, 73 tes.
- `cargo test -p store -j 1` -> 0, 35 tes.
- `cargo test -p app -j 1` -> 0, 28 tes.
- `cargo test --workspace -j 1` -> 0, 136 tes (0 gagal, 0 diabaikan).
- `cargo check --workspace -j 1` -> 0; `cargo clippy --workspace --all-targets -j 1 -- -D warnings` -> 0; `cargo fmt --all -- --check` -> 0.
- `git status --short` -> tidak ada berkas terlindungi yang tersentuh; tidak ada berkas tes lama M1/M2/M3.1 yang berubah.

## Revisi REWORK (siklus 23)

Sebab: `REVIEW-M3.2.md` verdict REWORK siklus 23. R-1..R-4 lulus dan seluruh kriteria kode lulus; yang tersisa R-5 (satu klaim laporan), R-6 dan R-7 (dua defek fungsional di `crates/app`). Ketiganya dikerjakan; `crates/core` dan `crates/store` tidak berubah, tanpa dependensi baru, tanpa perubahan skema (`SCHEMA_VERSION` tetap 1), dan berkas tes lama M1-M3.1 tidak disentuh.

R-5. Klaim `cargo tree` di `docs/PROGRESS.md`.
- `docs/PROGRESS.md` baris 91: klaim jumlah baris `cargo tree -p app -e normal --depth 1` (yang salah: ia menyebut satu baris lebih sedikit) dibetulkan menjadi "`cargo tree -p app -e normal --depth 1` tetap enam baris (root + lima dependensi langsung) tanpa crate terlarang", cocok dengan keluaran perintah. Angka lain di baris itu (135 tes, app 27) tidak diubah karena itu angka giliran eksekusi pertama dan cocok dengan bagian pertama laporan ini.
- `rg -n "lima baris" docs/PROGRESS.md` -> 0 baris.

R-6. `kind = Check` tidak lagi membuang `target` non-numerik menjadi 0 diam-diam.
- `crates/app/src/form.rs`: cabang `Err(_) if form.kind == TaskKind::Check => 0` dibuang. `target` kosong tetap 0 untuk Cek (sama dengan impor dan `PLAN:26`); teks non-numerik kini galat "`target` bukan angka: `{text}`" untuk SEMUA jenis, seperti `crates/core/src/import.rs:280-291`. Doc `validate` diperbarui.
- `crates/app/tests/form.rs::a_check_task_needs_no_target` disesuaikan (berkas ini dibuat di M3.2, bukan tes lama): kotak KOSONG membuktikan "Cek tanpa target", ditambah dua kasus teks sampah ("3x" dan angka yang meluap `u32`) yang harus galat. Alasan perubahan: kasus lama memakai teks sampah untuk membuktikan `target = 0`, yaitu perilaku yang justru dihapus R-6; aturan "tes lama tidak diubah" tidak berlaku untuk berkas ini (dicatat R-6 di PLAN).
- Bukti tes menangkap perilaku lama: cabang `Err(_) if kind == Check => 0` dikembalikan sementara -> `cargo test -p app -j 1 --test form` exit 101, panik di `crates/app/tests/form.rs:69`: `called Result::unwrap_err() on an Ok value: TaskInput { kind: Check, target: 0, ... }`. Cabang dibuang lagi dan `git diff` `form.rs` hanya berisi perubahan R-6.
- Bukti R-2 tetap hidup: `a_check_form_keeps_a_target_it_was_given` dan jalur `logic` Cek target 3 yang diedit judulnya (`tests/actions.rs`) hijau.

R-7. Pesan penolakan kotak angka kini benar-benar tergambar.
- `crates/app/src/app.rs`: `refresh` tidak lagi mengosongkan `notice` (komentar R-7 di tempatnya). `draw` menggambar lalu MENGAMBIL pesan (`self.notice.take()`), jadi pesan yang lahir di jalur gambar tetap ada sampai satu pass gambar memakainya, lalu hilang. Penanganan niat dipindah ke `apply_intents` (dipakai `draw` dan tes); perilaku penolakan `Action` dari `logic` tidak berubah (pesan tetap diset di dalam `logic`, sebelum `ui`).
- `crates/app/tests/actions.rs` (fase 2, tes buatan M3.2): satu `Intent::Message` yang sama dengan keluaran `controls::add_amount_action` dimasukkan lewat `apply_intents`, lalu dibuktikan (a) masih ada sesudah `eframe::App::logic` berikutnya, (b) hilang sesudah satu `eframe::App::ui` (pesan diambil saat digambar), dan (c) tidak berulang pada pass gambar berikutnya.
- Bukti tes menangkap perilaku lama: `self.notice = None;` dikembalikan sementara ke `refresh` -> `cargo test -p app -j 1 --test actions` exit 101, panik di `crates/app/tests/actions.rs:289`: `assertion left == right failed: a sentence from the draw path survives the next logic pass`, `left: None`, `right: Some("jumlah bukan angka: `x`")`. Baris itu dihapus lagi; `refresh` kini hanya memanggil `ids.advance_to`.
- `docs/PROGRESS.md` Temuan M3.2 tentang `notice` diperbarui: pesan tidak lagi dibuang `refresh`; ia menempati satu pass gambar, jadi penolakan aksi terlihat sampai repaint berikutnya (30 detik saat diam, 1 detik bila timer durasi berjalan). Sisa perilaku itu dicatat sebagai Celah rendah untuk bagian UX berikutnya.

Hasil verifikasi giliran revisi siklus 23 (semua dijalankan, exit code dari `$LASTEXITCODE`):
- `cargo test -p core -j 1` -> 0, 73 tes. `cargo test -p store -j 1` -> 0, 35 tes. `cargo test -p app -j 1` -> 0, 28 tes (2 lib + 1 `actions` + 7 `board` + 8 `controls` + 6 `form` + 3 `icons` + 1 `window_smoke`; satu tes `form` diperluas, tidak ada tes baru sehingga jumlahnya tetap 28).
- `cargo test --workspace -j 1` -> 0, 136 tes (core 73 + store 35 + app 28), 0 gagal, 0 diabaikan.
- `cargo check --workspace -j 1` -> 0; `cargo clippy --workspace --all-targets -j 1 -- -D warnings` -> 0 (tanpa peringatan); `cargo fmt --all -- --check` -> 0.
- `cargo tree -p app -e normal --depth 1` -> exit 0, ENAM baris: `app v0.1.0` + `chrono`/`core`/`eframe`/`egui_extras`/`store` (lima dependensi langsung, tanpa crate baru).
- `cargo tree -p app | rg -i "tauri|wry|webview2|ehttp|reqwest"` -> 0; `rg "fn update\(" crates/app/src` -> 0; `rg "rusqlite" crates/app` -> 0; `rg "Store|rusqlite" crates/app/src/board.rs` -> 0; `rg "UPDATE event|DELETE FROM event" crates -g "*/src/**"` -> 0; `git diff --stat -- crates/store/src/schema.rs` -> kosong; `assets/icons/solar/` -> 10 SVG (tidak ada ikon baru di giliran ini); `rg -n "lima baris" docs/PROGRESS.md` -> 0.
- `cargo run -p app` tidak dijalankan (bukan gerbang; Celah 32 tetap tercatat di `docs/PROGRESS.md`).
- Berkas yang disentuh giliran ini: `crates/app/src/app.rs`, `crates/app/src/form.rs`, `crates/app/tests/form.rs`, `crates/app/tests/actions.rs`, `docs/PROGRESS.md`, `docs/planner/REPORT-M3.2.md`, `docs/planner/STATE.md`. Tidak ada berkas terlindungi, `crates/core`, `crates/store`, `assets/`, atau `Cargo.toml`/`Cargo.lock` yang berubah.

Deviasi dari PLAN (siklus 23): tidak ada yang mengubah lingkup. Satu catatan bentuk: pesan `notice` dikonsumsi di `draw` (bukan di akhir `draw`), dan `apply_intents` diekspos `pub` supaya tes tanpa jendela memakai jalur yang sama dengan `ui`; keduanya bentuk yang diserahkan PLAN ke agen.
