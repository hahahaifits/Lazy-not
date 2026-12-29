REPORT
Bagian        : M4.1
Status        : selesai
Diubah        : crates/core/src/model.rs (`Snapshot::prev_momentum: Option<f32>`)
                crates/core/src/score.rs (medan diisi dari parameter `snapshot()`; fungsi murni `next_grade`)
                crates/core/src/lib.rs (ekspor `next_grade`)
                crates/core/tests/meters.rs (baru: 3 tes)
                crates/store/src/store.rs (`Store::days_with_tasks`, helper `parse_day`)
                crates/store/tests/days.rs (baru: 2 tes)
                crates/app/src/hud.rs (baru: `grade_label`, `progress_text`/`pace_text`/`momentum_text`/`grade_text`, `draw`)
                crates/app/src/app.rs (state `prev_momentum`, `history_day`, `history_loads`; `previous_momentum`/`day_end`/`publish_board`; getter `history_loads`; `hud::draw` sebelum `board::draw`; tes unit `a_stale_history_publishes_no_board`)
                crates/app/src/lib.rs (modul `hud`)
                crates/app/tests/hud.rs (baru: 1 tes teks murni + 1 tes integrasi `%TEMP%` delapan fase)
                docs/PROGRESS.md (tutup M3.3, buka M4.1, catatan sesi dua giliran, Temuan Celah 57-70 + satu temuan M4.1)
                docs/planner/REPORT-M4.1.md (berkas ini), docs/planner/STATE.md
Verifikasi    : `cargo test -p core -j 1` -> exit 0, 76 tes (73 lama tanpa diubah + 3 `meters`)
                `cargo test -p store -j 1` -> exit 0, 37 tes (35 + 2 `days`)
                `cargo test -p app -j 1` -> exit 0, 36 tes (33 lama tanpa diubah + tes teks murni + tes integrasi `hud` + tes unit `a_stale_history_publishes_no_board`)
                `cargo check --workspace -j 1` -> exit 0
                `cargo test --workspace -j 1` -> exit 0, 149 tes, 0 gagal, 0 diabaikan
                `cargo clippy --workspace --all-targets -j 1 -- -D warnings` -> exit 0
                `cargo fmt --all -- --check` -> exit 0
                `cargo tree -p app -e normal --depth 1` -> enam baris (root + chrono/core/eframe/egui_extras/store)
                `cargo tree -p app | rg -i "tauri|wry|webview2|ehttp|reqwest|rfd|egui_plot"` -> 0 baris
                `rg "Store|day_data|days_with_tasks" crates/app/src/hud.rs` -> 0
                `rg "fn update\(" crates/app/src` -> 0
                `rg "rusqlite" crates/app` -> 0
                `rg "UPDATE event|DELETE FROM event" crates -g "*/src/**"` -> 0
                `rg "#\[ignore" crates` -> 0
                `git diff --stat -- crates/store/src/schema.rs` -> kosong (`SCHEMA_VERSION` tetap 1)
                `assets/icons/solar/*.svg` -> 11 berkas; `Icon::ALL` -> 12 (tidak berubah, tanpa ikon baru)
                Non-ASCII pada berkas yang disentuh/dibuat hanya `·` (U+00B7); tanpa emoji
                Merah lebih dulu (tes ditulis sebelum kode): `E0432`/`E0609` di `core/tests/meters.rs`, `E0599` di `store/tests/days.rs`, `E0432` (`app::hud`) + `E0599` (`history_loads`) di `app/tests/hud.rs`
                Bukti tes menangkap perilaku lama: (a) `snapshot(..., None, now)` di `refresh` dipulihkan sementara -> `cargo test -p app --test hud` exit 101, panic di `prev_momentum.expect("yesterday has a score")`; (b) syarat riwayat dilonggarkan menjadi "setiap pass" sementara -> exit 101 pada asersi `history_loads` sesudah dua pass diam. Keduanya dikembalikan dan hijau lagi (angka di atas)
                Bukti merah revisi siklus 31: lihat bagian "Revisi REWORK (siklus 31)" di bawah
                `cargo run -p app` -> TIDAK dijalankan (bukan gerbang; sesi ini tidak membuka jendela, Celah 32)
Deviasi dari PLAN: tidak ada yang mengubah perilaku di luar brief. Catatan keputusan yang diserahkan PLAN ke agen:
                  1. Tanpa ikon di HUD. R9 mengizinkan ikon "bila dipakai" dan menyatakan tidak perlu ikon baru; strip digambar sebagai teks berlabel (empat meter), jadi `assets/icons/` dan `Icon::ALL` tidak berubah.
                  2. `next_grade` menyalin ambang `grade_for` alih-alih berbagi tabel: "Di luar lingkup" melarang mengubah `grade_for`, jadi kesamaan ambang diikat oleh tes sapuan 0..=100 (setiap nilai antara skor dan ambang harus tetap bergrade sama, ambang itu sendiri sudah bergrade berikutnya, dan tidak ada nilai di bawahnya yang sudah bergrade berikutnya).
                  3. Riwayat memakai satu fungsi `previous_momentum(store, day, day_start_hour)` di `app.rs`, bukan di `hud.rs`: R4/R10 menuntut `hud.rs` bebas `Store`, dan `draw` tetap nol akses data.
                  4. `hud::draw` dipanggil di cabang `Some(snapshot)` tepat sebelum `board::draw`, sehingga Hari tanpa task menampilkan strip + kalimat papan kosong, dan banner `failure` tetap menggantikan keduanya seperti sebelumnya (R7).
                  5. R-1 memakai pilihan (b) dari PLAN, bukan (a): lihat bagian revisi di bawah.
Temuan di luar lingkup: Celah 57-61 (`REVIEW-M3.3.md`) dan Celah 63-70 (`REVIEW-M4.1.md`) dicatat di tabel Temuan `docs/PROGRESS.md`, tidak diperbaiki di M4.1. Satu temuan baru dari bagian ini juga tercatat: momentum riwayat dihitung dengan `day_start_hour` yang berlaku sekarang, sehingga mengubah batas Hari kelak akan menilai ulang Hari lampau (rendah, tidak menulis data). A-HISTORY (O(#Hari) baca per Hari berganti) tetap seperti yang disetujui planner; belum terasa lambat pada data uji dan tidak dioptimalkan sekarang.
Butuh keputusan pemilik: tidak ada yang menghambat M4.1. Non-blocking yang masih terbuka: istilah UI "task" vs **template** (Celah 26/31), doc-debt `ROADMAP.md:100`/`docs/ICONS.md:35`, apakah `cargo run -p app` wajib di tiap bagian UI (Celah 32), bentuk navigasi "Papan · Statistik · Jadwal · Setelan" (Celah 56).
Saran langkah berikut: fixer menjalankan gerbang lalu planner menilai ulang M4.1; bila PASS, lanjut M4.2 (statistik) sesuai urutan `docs/PROGRESS.md`.

## Revisi REWORK (siklus 31)

Acuan: `PLAN-M4.1.md` bagian "Revisi REWORK (siklus 31)", R-1..R-5, ditambah Temuan Celah 63-70 dari `REVIEW-M4.1.md`. Tes lama tidak diubah dan tidak dikurangi; app 35 -> 36 hanya karena satu tes unit baru.

### R-1 Kehilangan bacaan riwayat tidak lagi menampilkan Momentum Hari sebelumnya

Bentuk yang dipilih: pilihan (b) PLAN, penanda `history_day: Option<NaiveDate>`.

- `crates/app/src/app.rs`: medan `history_day` (default `None`) hanya ditulis di cabang `Ok` bacaan riwayat. Syarat menghitung riwayat menjadi `self.history_day != Some(day)`, bukan `day_changed`, jadi bacaan yang gagal diulang pada pass berikutnya walaupun Hari cache tidak berubah.
- Penerbitan `Snapshot` dipindah dari `refresh` ke metode baru `publish_board(day, now)`; metode itu langsung kembali bila `self.history_day != Some(day)`. Jadi pass yang gagal membaca riwayat tidak menerbitkan papan dari `prev_momentum` Hari lain, dan `failure` (banner) tidak dihapus sampai satu bacaan untuk Hari itu berhasil.
- `prev_momentum` tidak pernah dipakai lintas Hari: nilai hanya dipakai oleh `publish_board`, yang mensyaratkan `history_day == day`, dan `history_day` hanya bergerak saat riwayat Hari itu sendiri selesai dibaca.

Keterbatasan yang dilaporkan apa adanya: kegagalan baca TIDAK dapat disuntikkan lewat API publik `Store` pada giliran ini — tidak ada panggilan publik yang menulis Hari tak-terurai, `crates/app` dilarang memuat `rusqlite` (jadi tidak bisa merusak berkas sendiri), dan mengubah izin berkas SQLite akan menguji lapisan OS, bukan penjaga ini. Karena itu R-1 dibuktikan secara struktural dan langsung:

- tes unit baru `a_stale_history_publishes_no_board` (`crates/app/src/app.rs` `mod tests`) membangun state app dengan `data_day = hari ini` tetapi `history_day = kemarin` dan `failure` terisi, lalu memanggil `publish_board` untuk hari ini: papan TIDAK terbit dan banner tetap; sesudah `history_day` dipindahkan ke hari ini, `publish_board` menerbitkan papan (`prev_momentum` = 80) dan mengangkat banner.
- bukti tes berdaya: mencabut baris `if self.history_day != Some(day) { return; }` dari `publish_board` sementara -> `cargo test -p app --lib -j 1` exit 101, `a board was published from another Hari's momentum`. Baris dikembalikan, lalu hijau.
- alur end-to-end Hari berganti (fase 8 `tests/hud.rs`, lihat R-4) menunjukkan penanda yang sama bekerja: `history_loads` hanya naik saat bacaan berhasil, dan `prev_momentum` Hari baru berasal dari Hari sebelumnya, bukan dari pass Hari itu.

### R-2 Nol-tulis diukur pada pass yang benar-benar membaca riwayat

- Fixture baru `MONDAY_ONLY` (`days` = `mon;thu`); Hari lampau `2026-12-21` (Senin) di-materialise manual lewat `materialise(&store, recorded)` dan diisi satu event, lalu pass dijalankan pada Selasa `2026-12-29` dengan `pass_at(at(idle, 12, 0), millis)`. Karena tidak ada template yang berlaku pada Selasa, materialisasi menulis nol baris; riwayat tetap dibaca.
- Asersi: `app.history_loads() == 1` (pass itu benar-benar menilai riwayat) dan `everything(&readonly) == before`, dengan `before` diambil dari koneksi terpisah SETELAH fixture selesai dan SEBELUM `pass_at`. `everything` membaca `template` + seluruh `task_harian`/`event` per Hari.
- Momentum yang terlihat pada pass bacaan itu ikut dipaku (`Momentum · 50 (kemarin 50)`), jadi asersi nol-tulis tidak bisa lulus pada pass yang melewatkan riwayat.
- Pesan asersi fase 2 yang terlalu mengklaim dibetulkan: klaim nol-tulis R8 sekarang menempel pada asersi fase 6; asersi dua pass diam di fase 2 berbunyi "two idle passes read no Hari and score no history, so template, task_harian, and event are unchanged".
- Bukti tes berdaya: menyisipkan satu `store.insert_template(...)` di `load_day` sementara -> `cargo test -p app --test hud -j 1` exit 101 pada asersi nol-tulis fase 6 (baris `probe` muncul di `left`). Disisipkan lalu dicabut, hijau lagi. Percobaan pertama membuktikan hal lain yang berguna: dengan template berlaku pada Hari uji, materialisasi sendiri menulis baris dan asersi merah (`Momentum · 40` vs `50`), jadi fixture `mon;thu` memang syarat agar klaim "pass membaca riwayat" dan "pass menulis nol baris" bisa diukur bersama.

### R-3 Rantai momentum dua Hari lampau bertask

Fase 7 `tests/hud.rs`: Hari A `2026-12-25` (S = 50: hanya `Baca jurnal`, bobot 3 dari 6) dan Hari B `2026-12-26` (S = 100: ketiga task selesai), lalu satu instance app melayani Hari berjalan C `2026-12-27`.

- `m_A = S_A = 50`.
- `m_B = DEFAULT_ALPHA * 100 + (1 - DEFAULT_ALPHA) * m_A` = 60.
- `board.prev_momentum == m_B`, dan asersi tambahan menolak nilai yang tak bisa dibedakan dari `S_A` (50) atau dari `S_B` (100), jadi rantai terbalik atau rantai satu-Hari akan merah.
- `board.momentum == DEFAULT_ALPHA * board.score + (1 - DEFAULT_ALPHA) * m_B`.
- Bukti tes berdaya: memaksa `previous = Some(snapshot(..., None, end).momentum)` (rantai satu Hari) sementara -> exit 101, "100 is not 60 within 0.01". Dikembalikan, hijau.

### R-4 Pemicu batas Hari 04:00 pada satu instance

Fase 8 `tests/hud.rs`: satu `TargetHarianApp` dipakai dua kali tanpa dibangun ulang.

- Pass pertama Hari D `2026-12-28` 12.00: `history_loads` = 1, `prev_momentum` = `None`, `momentum` = 50 (S Hari D).
- Pass kedua `2026-12-29` 04.30 (`millis + 59_400_000`): `data_day` = Hari baru (04.30 sudah lewat batas 04.00), `history_loads` = 2 (riwayat dinilai ulang tanpa membuka ulang jendela), `prev_momentum` = `M(D)` = 50, dan `momentum` = `0,2 * S(D+1) + 0,8 * 50`.
- Fase ini juga menutup sisi R-1: karena Hari cache berganti, riwayat dibaca lagi, dan nilai Hari D menjadi masukan Hari D+1, bukan nilai sisa pass Hari D.

### R-5 Asersi `EMPTY_BOARD` tidak lagi mengklaim urutan gambar

`crates/app/tests/hud.rs` fase 1: asersi `board::EMPTY_BOARD` kini hanya memaku kalimat papan kosong ("the empty-board sentence is unchanged"), dengan komentar bahwa urutan gambar (strip di atas kalimat) dijaga oleh urutan di `App::draw`, bukan oleh asersi ini. Tidak ada asersi baru yang berpura-pura mengukur tata letak.

### Angka dan lingkup

- `cargo test --workspace -j 1` 149 tes: core 76, store 37, app 36 (sebelumnya 148 / 76 / 37 / 35).
- Berkas yang berubah di revisi ini hanya `crates/app/src/app.rs`, `crates/app/tests/hud.rs`, `docs/PROGRESS.md`, `docs/planner/REPORT-M4.1.md`, `docs/planner/STATE.md`. `crates/core`, `crates/store`, skema, dependensi, dan `assets/icons/` tidak berubah.
- Bukti merah yang dicoba dan dikembalikan: penjaga `publish_board` dicabut (exit 101), rantai riwayat dipaksa satu Hari (exit 101), satu tulisan `template` disisipkan di `load_day` (exit 101), syarat `days.includes(day)` dilonggarkan (exit 101 pada asersi momentum fase 6). Semua dikembalikan; `Compare-Object` terhadap salinan `app.rs` kosong sebelum gerbang akhir dijalankan.
- Temuan Celah 63-70 dari `REVIEW-M4.1.md` dicatat di tabel Temuan `docs/PROGRESS.md` (delapan baris, 2026-12-29, bagian M4.1) dan tidak diperbaiki di sini.
