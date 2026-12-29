REVIEW
Bagian          : M1.2
Verdict         : PASS
Skill           : code-review (wajib; axis Standards + Spec dijalankan paralel di subagent terpisah), grilling (tidak dipakai: tidak ada celah desain baru di luar brief)

Kriteria        : 1. Tipe hasil + fungsi parse publik, teks saja → LULUS (`import.rs:63`, `lib.rs:11`; `rg` jam/berkas/jaringan di kode parser = 0).
                  2. Contoh Blueprint 4 baris, 0 galat, `unit`/`due_time`/`weight`/`days` persis → LULUS (`tests/csv_import.rs:29-89`); `mon-sun` = 7 entri berurutan, `mon;thu` = 2 entri.
                  3. BOM tidak merusak header; CRLF identik LF → LULUS (`tests:93-112`; BOM dibuang `import.rs:64` sebelum crate).
                  4. Berkas berpemisah `;` → galat berkas baris 1 → LULUS (`tests:115-124`; probe saya: header tanpa kolom wajib, line 1).
                  5. Nilai berkutip berisi koma; `;` tak berkutip tidak memecah kolom → LULUS (`tests:127-137`).
                  6. Kutipan tak tertutup → galat bernomor baris, bukan panic, bukan baris diterima → LULUS (`tests:140-159`, nomor baris persis 2 untuk LF dan CRLF).
                  7. Tiap kasus salah ditolak dengan nomor baris yang benar → **LULUS pada putaran ini**. Nomor = baris fisik, dihitung dari teks asli via `physical_line()` (`import.rs:363-397`). Bukti saya sendiri (crate probe di `%TEMP%`, path-dep ke `crates/core`), semua persis: LF/CRLF/CR baris salah → 2/3/3; dua baris kosong sebelum baris salah → 5; Blueprint CRLF + baris salah akhir → 6; kutipan tak tertutup (LF, CRLF, tanpa terminator akhir, dan CR) → 2; nilai berkutip multi-baris lalu baris salah → 4; teks berkutip berisi baris kosong lalu baris salah → 5; terlalu banyak kolom CRLF → 3; BOM+CRLF → 3; kolom kosong berkutip `""` di awal baris salah → 3.
                  8. Tanpa panic, termasuk masukan kosong dan header tanpa kolom wajib → LULUS (`tests:191-210,299-312`; probe saya atas 3 batch input).
                  9. `Task`/`Card`/`snapshot()` tidak berubah; 21 tes M1.1 hijau tanpa diubah → LULUS (`git status`: `model.rs`/`score.rs`/`id.rs` dan `tests/{blueprint_vector,ids,invariants}.rs` tidak tersentuh; 5+5+11 hijau).
                  10. `Cargo.toml` hanya menambah `csv = "1.4.0"`; tree tanpa egui/rusqlite/jaringan → LULUS (`git diff`: satu baris dependensi; `cargo tree -p core -e normal` = chrono, csv 1.4.0/csv-core→memchr/itoa/ryu/serde_core, uuid; tidak ada jam di core).
                  11. `cargo check --workspace` + `cargo test --workspace` hijau; `DIAG-M1.2.md` ada → LULUS.
                  Butir revisi REWORK 1-4 → LULUS: nomor baris fisik (bukti di atas), tes merah-dulu tercatat per-tes di `REPORT-M1.2.md:9` (2→3, 3→5, 5→6, 1→2) dan kini persis `assert_eq!` (`tests:315-399`), assert `kind` ada untuk Duration/Count/Check (`tests:38,46,54,62`), `duration` kosong dan `0` diuji (`tests:386-399`), `ImportError.line` tetap `u32`, pesan tetap Indonesia.

Standar         : Tidak ada pelanggaran `AGENTS.md` §2/§3. Arah dependensi benar (`import.rs` hanya `chrono` tipe + `crate::TaskKind`); core tanpa jam/berkas/SQLite/egui/`debug_assert!`; tidak ada `panic!`/`unwrap` di jalur masukan (`expect` `import.rs:190-193` dijaga pemeriksaan kolom wajib `:175-187`); tak ada rahasia; dependensi baru hanya `csv` yang disetujui P-CSV-A. Nama kode Inggris, teks pengguna Indonesia (§7). Catatan, bukan pelanggaran: `ROADMAP.md` §4 dan `Blueprint` baris 113 masih menyebut pemisah `,` dan `;` — bertentangan dengan KEPUTUSAN pemilik 2026-12-28; kode mengikuti keputusan pemilik (benar).

Spesifikasi     : Mengikuti P-CSV-A dan "Aturan parser" 1-10: pemisah kolom hanya `,`, `flexible(false)` eksplisit (`import.rs:66-70`), BOM dibuang sendiri, header wajib/dobrak, kolom tak dikenal diabaikan, `target`/`weight` dijaga agar `snapshot()` tidak panic (ROADMAP §8). Non-tujuan v0.1 tidak tersentuh. Tafsiran yang dilaporkan dan diizinkan "Boleh diputuskan agent": `fri-mon` melingkar sampai 7 hari, `due_time` ketat 5 karakter, entri `;` kosong dilewati.

Lingkup         : Tidak ada perubahan di luar "Boleh disentuh". Hanya `crates/core/src/{import,lib}.rs`, `crates/core/tests/csv_import.rs`, `crates/core/Cargo.toml`, `Cargo.lock`, `docs/PROGRESS.md`, berkas `docs/planner/*` milik peran masing-masing.

Tes             : `DIAG-M1.2.md` hijau (check/test/clippy/fmt exit 0, 39 tes) dan angkanya cocok persis dengan jalankan ulang saya; tidak ada perbedaan planner vs fixer.

Verifikasi      : `cargo test -p core` exit 0 (39 tes: 0+5+18+5+11); `cargo check --workspace` exit 0; `cargo test --workspace` exit 0; `cargo clippy -p core --all-targets -- -D warnings` exit 0; `cargo fmt -p core -- --check` exit 0; `cargo tree -p core -e normal` sesuai P-CSV; `rg` pola jam/berkas/SQLite/egui/`debug_assert` = 2 kecocokan, keduanya komentar. Probe nomor baris: 20 input adversarial, semua nomor baris benar (rincian di Kriteria 7). `git status` tidak menunjukkan berkas di luar lingkup, termasuk sisa probe.

Celah           : 1. `days` berkutip (`"mon;thu"`) diterima dan terbaca dua entri, padahal `PLAN:10` menulis nilai `days` "tidak perlu dan tidak boleh dikutip". Saya nilai sebagai ambiguitas, bukan kegagalan: aturan 9 menyerahkan kutipan ke crate, jadi menolak nilai berkutip akan bertentangan dengan aturan itu. Perlu kalimat tegas di brief bagian berikutnya.
                  2. Nama kolom ganda untuk kolom **tak dikenal** tidak ditolak (`import.rs:167-169` lanjut sebelum cek duplikat); A5 hanya tegas untuk kolom dikenal. Perilaku tak berbahaya, tetapi tidak dipatok tes.
                  3. Kelas nomor baris yang benar tetapi belum dipatok tes: CR saja, BOM+CRLF dengan baris salah, kutipan tak tertutup di EOF tanpa terminator. Saya verifikasi lewat probe; tanpa tes, regresi kelas ini tidak tertangkap.
                  4. Jalur galat crate tanpa posisi (`import.rs:120-126`) melaporkan `line = baris terakhir diketahui` sambil menambahkan "(posisi baris tidak diketahui)" → pesan memuat angka dan kata "tidak diketahui" sekaligus. Praktis tak terjangkau (tak ditemukan input pemicu); kosmetik.
                  5. `garbage_input_never_panics` (`tests:299-312`) masih tidak meng-assert apa pun selain "tidak panic"; namanya menjanjikan lebih (dibawa dari REVIEW sebelumnya, memang di luar butir revisi).
                  6. Bau desain (judgement, tidak menghalangi): `parse_row` 68 baris; empat blok pengambilan nilai opsional berulang (`import.rs:231-258`); `ImportError` hanya menyimpan kalimat jadi sehingga pratinjau M2.2 tak bisa membedakan sebab tanpa mencocokkan string; `value()`/`file_error()` tipis.
                  7. **Temuan baru, di luar M1.2 (kode M1.1)**: `TaskId::new`/`EventId::new` tidak deterministik. `Uuid::new_v7` mengisi bit sisa dengan RNG OS (uuid 1.30.0 `v7.rs:105-111`), sehingga dua panggilan `TaskId::new(1, 1)` menghasilkan UUID berbeda (dibuktikan probe), padahal doc `id.rs:3-4` menyatakan tidak ada sumber acak dan entropi disuntikkan pemanggil. Tidak melanggar keputusan terkunci (ID tetap UUIDv7 lokal), tetapi doc menyesatkan dan tes M1.3 tidak boleh mengandalkan konstruksi ID dari `(millis, entropy)`.

Butuh pemilik   : Tidak ada untuk M1.2. Utang dokumen tetap: pemilik perlu memperbarui `ROADMAP.md` §4 dan `Blueprint` baris 113 agar tidak bertentangan dengan KEPUTUSAN 2026-12-28 (sudah di "Temuan" `docs/PROGRESS.md`).

Rekomendasi     : Tutup M1.2 (`✅`), buka M1.3 (`▶`), dan jalankan `docs/planner/PLAN-M1.3.md`. Celah 1-6 dicatat sebagai masukan, bukan syarat M1.3; Celah 7 masuk "Temuan" dan dipakai sebagai batasan tes di brief M1.3.
