REPORT
Bagian        : M1.2 (putaran REWORK atas `REVIEW-M1.2.md`, 2026-12-28)
Status        : selesai
Diubah        : `crates/core/src/import.rs` — `line_of_record()` dihapus, diganti `physical_line(text, byte) -> Option<u32>`; `import_csv` memakai baris fisik untuk galat baris dan galat crate, melacak `last_line`, dan tidak lagi melaporkan baris 1 saat posisi crate tidak ada (pesan ditambah "(posisi baris tidak diketahui)"). Logika parse lain tidak disentuh.
                `crates/core/tests/csv_import.rs` — 13 tes menjadi 18: `unterminated_quote_is_an_error_not_a_panic` diganti `unterminated_quote_reports_its_physical_line` (LF + CRLF, baris persis 2); baru `crlf_bad_row_reports_its_physical_line` (3), `blank_lines_before_a_bad_row_are_counted` (LF + CRLF, 5), `blueprint_crlf_with_a_bad_last_row_reports_line_six` (6), `bad_row_after_a_multiline_quoted_value_keeps_the_physical_line` (4), `duration_target_must_be_filled_and_positive` (baris 2 dan 3); assert `kind` ditambahkan untuk `duration`/`count`/`check` di `blueprint_example_reads_four_rows`.
                `docs/PROGRESS.md` — catatan sesi M1.2 untuk putaran REWORK.
                `docs/planner/REPORT-M1.2.md`, `docs/planner/STATE.md`.
                Tidak ada perubahan `Cargo.toml`, `Cargo.lock`, `Task`/`Card`/`snapshot()`, `lib.rs`, `model.rs`, `score.rs`, `id.rs`.
Verifikasi    : 1. Tes dulu, MERAH: `cargo test -p core --test csv_import` → exit 1, 13 lulus / 4 gagal. Bukti angka (kiri = hasil kode, kanan = harapan): `crlf_bad_row_reports_its_physical_line` 2 vs 3; `blank_lines_before_a_bad_row_are_counted` (LF) 3 vs 5; `blueprint_crlf_with_a_bad_last_row_reports_line_six` 5 vs 6; `unterminated_quote_reports_its_physical_line` (CRLF) 1 vs 2.
                2. `cargo test -p core --test csv_import` sesudah perbaikan → exit 0, 18 tes lulus.
                3. `cargo test -p core` → exit 0, 39 tes (0 unit, 5 `blueprint_vector`, 18 `csv_import`, 5 `ids`, 11 `invariants`), 0 gagal. 21 tes M1.1 tetap hijau tanpa diubah.
                4. `cargo check --workspace` → exit 0.
                5. `cargo test --workspace` → exit 0.
                6. `cargo clippy -p core --all-targets -- -D warnings` → exit 0.
                7. `cargo fmt -p core -- --check` → exit 0 (tanpa menjalankan `cargo fmt`).
                8. `cargo tree -p core -e normal` → `csv` 1.4.0 (`csv-core` 0.1.13 → `memchr` 2.8.4, `itoa` 1.0.19, `ryu` 1.0.23, `serde_core` 1.0.230) + `chrono` 0.4.46/`num-traits` 0.2.19 + `uuid` 1.30.0/`getrandom` 0.4.4/`cfg-if` 1.0.5; tanpa egui/rusqlite/jaringan.
                9. `rg "rusqlite|egui|eframe|std::fs|SystemTime|Local::now|Utc::now|std::net|reqwest|debug_assert" crates/core/src crates/core/tests` → 2 kecocokan, keduanya komentar (`score.rs:28`, `lib.rs:3`); kode parser 0.
                10. Probe sementara `crates/core/tests/tmp_probe.rs` (dipakai untuk memastikan semantik `Position::byte()` crate `csv`, dihapus sebelum verifikasi akhir; `git status` bersih dari berkas itu).
Deviasi dari PLAN: 1. Cara perbaikan nomor baris bukan "hitung ulang per record dari crate" melainkan menghitung dari teks asli: `Position::byte()` dipakai sebagai jangkar, dimajukan melewati `\r`/`\n` yang belum dikonsumsi crate, lalu pemisah dihitung sendiri (`\r\n`, `\n`, `\r` = satu). Alasan (fakta probe, bukan tebakan): `Position::byte()` selalu menunjuk byte terakhir yang sudah dikonsumsi — tepat di awal record untuk LF/CR, tetapi di `\n` terminator CRLF, dan bisa tertinggal di baris kosong; `Position::line()` = jumlah `\n` yang sudah dikonsumsi + 1, karena itu meleset. Pendekatan ini memenuhi butir 1 revisi tanpa dependensi baru.
                2. Untuk galat crate tanpa posisi: `ImportError.line` diisi baris terakhir yang diketahui (bukan 1) dan pesan ditambah "(posisi baris tidak diketahui)". Jalur ini praktis tak terjangkau (dibuktikan tidak muncul di probe), jadi tidak ada tes khusus.
                3. Tambahan satu tes di luar daftar minimum butir 2: baris salah setelah nilai berkutip multi-baris (fisik 4) — kelas yang sama dengan kriteria nomor baris dan menguji aturan "baris di dalam nilai berkutip ikut dihitung".
                4. Celah 3 REVIEW (`garbage_input_never_panics` tidak meng-assert apa pun) dan Celah 6 (bau desain `parse_row`/`Columns`) tidak diubah: tidak termasuk butir revisi, dan mengubahnya berarti mengubah perilaku/struktur di luar perintah REWORK.
Temuan di luar lingkup: Tidak ada temuan baru. Utang dokumen tetap: `ROADMAP.md` §4 dan `Blueprint` baris 113 masih menyebut pemisah `,` dan `;` (bertentangan dengan KEPUTUSAN 2026-12-28); sudah tercatat di `docs/PROGRESS.md` "Temuan" baris 113.
Butuh keputusan pemilik: tidak ada untuk perbaikan ini. Tetap menunggu pemilik memperbarui `ROADMAP.md` §4 dan `Blueprint` baris 113.
Saran langkah berikut: fixer menjalankan `cargo check --workspace` + `cargo test --workspace` + clippy/fmt lalu menulis `DIAG-M1.2.md` putaran kedua; setelah REVIEW PASS, lanjut M1.3 (event dan undo).
