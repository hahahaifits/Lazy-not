REPORT
Bagian        : M4.2
Status        : selesai
Diubah        : `crates/core/src/stats.rs` (baru) — `DayScore`/`day_score`, `CategoryScore`/`category_scores`, `WeekEntry`/`last_seven`, `active_days`, `Records`/`records`, dan `focus_minutes`, semuanya fungsi murni di atas helper rumus terkunci `score.rs`.
                `crates/core/src/score.rs` — `tally_progress`, `completion_ratio`, `Tally` naik ke `pub(crate)` agar `stats.rs` memakai aritmetika yang sama; `snapshot`/`grade_for`/`next_grade` tidak berubah perilakunya.
                `crates/core/src/lib.rs` — `mod stats` + ekspor sembilan nama R2.
                `crates/core/tests/stats.rs` (baru) — 10 tes.
                `crates/app/src/stats.rs` (baru) — `StatsStrip`, teks R6 murni (`category_line`, `week_line`, `active_line`, `focus_line`, `record_line`, `weekday_short`, `build`) dan `draw`.
                `crates/app/src/lib.rs` — `pub mod stats`.
                `crates/app/src/app.rs` — `previous_momentum` menjadi `past_history` -> `PastHistory { momentum, days }` (satu `day_data` + satu `snapshot` per Hari lampau), medan `past`/`stats`, `publish_board` menghitung strip, `draw` menggambar sesudah `board::draw`, accessor `stats()`.
                `crates/app/tests/stats.rs` (baru) — 5 tes (3 murni, 2 lewat `pass_at` `%TEMP%`).
                `docs/PROGRESS.md` — M4.1 `✅`, M4.2 `▶`, Ringkasan, catatan sesi, tujuh temuan baru.
                `docs/planner/REPORT-M4.2.md`, `docs/planner/STATE.md`.
Verifikasi    : `cargo check --workspace -j 1` -> exit 0.
                `cargo test -p core -j 1` -> exit 0, 86 tes (76 lama tanpa diubah + 10 `stats`).
                `cargo test -p store -j 1` -> exit 0, 37 tes (tidak berubah).
                `cargo test -p app -j 1` -> exit 0, 41 tes (36 lama + 5 `stats`); `tests/hud.rs` M4.1 lulus tanpa suntingan.
                `cargo test --workspace -j 1` -> exit 0, 164 tes, 0 gagal/0 ignored.
                `cargo clippy --workspace --all-targets -j 1 -- -D warnings` -> exit 0; `cargo fmt --all -- --check` -> exit 0.
                `cargo tree -p app -e normal --depth 1` -> 6 baris; `cargo tree -p app | rg -i "tauri|wry|webview2|ehttp|reqwest|rfd|egui_plot"` -> 0.
                `rg "fn update\(" crates/app/src` -> 0; `rg "rusqlite" crates/app` -> 0; `rg "Store|day_data|days_with_tasks" crates/app/src/stats.rs` -> 0; `rg "UPDATE event|DELETE FROM event" crates -g "*/src/**"` -> 0; `rg "#\[ignore" crates` -> 0.
                `git diff --stat -- crates/store/src/schema.rs` -> kosong (`SCHEMA_VERSION` tetap 1); `assets/icons/solar/*.svg` -> 11; `Icon::ALL` tidak disentuh (tetap 12).
                Non-ASCII empat berkas baru (`core/src/stats.rs`, `core/tests/stats.rs`, `app/src/stats.rs`, `app/tests/stats.rs`) -> hanya `·` U+00B7 dan `—` U+2014 (keduanya diwajibkan R6).
                `cargo build -p app -j 1` -> exit 0. `cargo run -p app` TIDAK dijalankan: lapisan izin alat shell menolak meluncurkan proses jendela (sama seperti Celah 32). Bukti jalur `logic`/`ui` tetap lewat `pass_at` tanpa jendela.
                Bukti merah (mutasi sementara, semuanya dikembalikan): `day_end(past,..)` -> `day_end(day,..)` di `past_history` menjadikan `a_timer_left_running_is_scored_at_its_own_day_end` gagal `100 is not 60 within 0.02` (exit 101); `today = None` di `publish_board` menjadikan fase 1 gagal `Menit fokus hari ini · 0` vs `20` (exit 101); penjaga riwayat `|| true` menjadikan pass diam menambah `history_loads` 3 vs 1 (exit 101); satu `insert_template` disisipkan di `past_history` menjadikan asersi nol-tulis fase 3 gagal (exit 101).
Deviasi dari PLAN: Menambah satu fungsi core publik di luar daftar nama R2: `focus_minutes(events, now)`. Alasan: R4 mewajibkan satu `snapshot` per Hari lampau dipakai bersama, jadi app perlu fokus Hari lampau tanpa memanggil `day_score` (yang akan menilai Hari itu kedua kali); `day_score` sendiri memakai fungsi yang sama, sehingga rumus fokus tetap satu. Nama modul/fungsi di luar R2 memang diserahkan ke agen.
                `previous_momentum` diganti nama menjadi `past_history` (R4 mengizinkan) dan mengembalikan struct `PastHistory { momentum, days }`.
                Celah 71 (penjaga `publish_board` yang tidak dapat menyala dari `refresh`) dan Celah 72 (komentar `refresh` basi) sengaja TIDAK diperbaiki: prasyarat `PLAN-M4.2.md` hanya meminta R11, dan keduanya tetap tercatat di tabel Temuan.
Temuan di luar lingkup: sudah dicatat di `docs/PROGRESS.md` "Temuan": `stats::whole` menyalin `hud::whole` (hud.rs di luar "Boleh disentuh"); rumus S kini dua jalur di core karena `snapshot` tidak boleh diubah (kesamaan dijaga tes); `DayScore` Hari lampau dirakit dari `snapshot` + `focus_minutes`, bukan `day_score`; `active_line` menulis "dari 7" literal; salinan perancah tes app bertambah (Celah 67); accessor `stats()` adalah permukaan `pub` khusus tes; `cargo run -p app` masih tidak dapat dijalankan (Celah 32).
Butuh keputusan pemilik: tidak ada yang menghambat M4.2. Non-blocking: apakah `cargo run -p app` wajib di tiap bagian UI (Celah 32); navigasi "Papan · Statistik · Jadwal · Setelan" dan grafik momentum/`egui_plot` (Celah 56/76) sebelum M5; istilah UI "task" vs **template** (Celah 26/31).
Saran langkah berikut: fixer menjalankan `cargo check --workspace -j 1` + `cargo test --workspace -j 1` (+ clippy/fmt), menulis `DIAG-M4.2.md`, lalu menyerahkan ke planner; bukan menambah fitur baru.
