REPORT
Bagian        : M2.2
Status        : selesai
Diubah        : docs/PROGRESS.md (M2.1 ditutup `✅`, M2.2 dibuka `▶`, "Bagian aktif" diperbarui, dua baris Temuan dari `REVIEW-M2.1.md` Celah 8 dan 9, catatan sesi M2.2)
                crates/core/src/import.rs (`Display` untuk `Days`; satu tabel `WEEKDAY_TEXT` dipakai bersama oleh `weekday_from` dan `weekday_text`)
                crates/core/tests/days_text.rs (baru, 7 tes teks kanonik `Days`)
                crates/store/src/schema.rs (trigger ketiga `event_no_duplicate_id`, R6)
                crates/store/src/store.rs (`templates()`, `preview_import()`, `import_templates()`, `connection_flags()`, `PreviewRow`, `ImportPreview`, `ImportReport`, `ConnectionFlags`, pembantu `import_key`/`template_keys`/`days_text`)
                crates/store/src/error.rs (varian `StoreError::IdCount { rows, ids }` + `Display` bahasa Indonesia)
                crates/store/src/lib.rs (ekspor `ConnectionFlags`, `ImportPreview`, `ImportReport`, `PreviewRow`)
                crates/store/tests/import.rs (baru, 11 tes jalur impor)
                crates/store/tests/data.rs (6 tes R9: dua pragma koneksi, REPLACE tanpa `recursive_triggers`, `target` negatif/`duration` 0 pada kedua tabel, `kind` tak dikenal pada kedua tabel, tiebreak `ORDER BY`, berkas benar-benar dibuat)
                crates/store/tests/schema.rs (daftar trigger jadi tiga nama)
                crates/store/tests/support/mod.rs (helper `raw_plain`: koneksi tanpa pragma apa pun)
Verifikasi    : Tes ditulis lebih dulu dan MERAH, lalu hijau:
                - `cargo test -p core --test days_text` → exit 1, 8 galat `E0599` (`core::Days` belum `Display`)
                - `cargo test -p store` → exit 1, `E0432` `store::ImportPreview` + `E0599` untuk `preview_import`/`import_templates`/`templates`/`connection_flags`
                Hasil akhir:
                - `cargo test -p core` → exit 0, 60 tes (9 + 5 + 18 + 7 + 5 + 5 + 11), 0 gagal; 53 tes lama hijau tanpa berkasnya diubah
                - `cargo test -p store` → exit 0, 28 tes (13 `data` + 11 `import` + 4 `schema`), 0 gagal
                - `cargo check --workspace` → exit 0
                - `cargo test --workspace` → exit 0, 87 tes, 0 gagal
                - `cargo clippy --workspace --all-targets -- -D warnings` → exit 0
                - `cargo fmt --all -- --check` → exit 0
                - `rg "Local::now|Utc::now|SystemTime|std::time|datetime\('now'\)|date\('now'\)" crates/store/src` → 0 kecocokan
                - `rg "panic!|unwrap\(\)|expect\(" crates/store/src` → 0 kecocokan
                - `rg "UPDATE event|DELETE FROM event" crates/store/src` → 0 kecocokan
                - `cargo tree -p store -e normal` → lihat lampiran di bawah
                - Jejak berkas `%TEMP%\target-harian-store-*.sqlite` setelah `cargo test --workspace` yang terakhir: 0 berkas baru
Deviasi dari PLAN:
                1. Bentuk tanda tangan R8: `import_templates(&outcome, &ids)` dengan `ids: &[TaskId]` paralel terhadap `outcome.rows`; jumlahnya diperiksa dan ketidakcocokan menjadi `StoreError::IdCount`. R8 menyerahkan bentuk ini ke agen.
                2. R2 "penanda sudah ada per baris" diwujudkan sebagai `PreviewRow { row, already_stored }`. Nomor baris fisik hanya ada pada `errors`, karena `core::ImportRow` tidak membawa nomor baris dan R5 melarang mengubah `ImportRow`. Jadi pratinjau memberi nomor baris untuk baris yang DITOLAK, bukan untuk baris sah.
                3. Tambahan kecil di luar daftar R7: `Store::connection_flags()` + `ConnectionFlags` (dua bool). Dibutuhkan untuk membuktikan butir R9 "koneksi `Store` terbukti menyalakan `recursive_triggers` dan `foreign_keys`" tanpa membocorkan `rusqlite::Connection`.
                4. `weekday_from` diubah dari `match` menjadi pencarian di tabel `WEEKDAY_TEXT` supaya kosakata hari hanya satu sumber; perilaku tidak berubah (18 tes `csv_import` lama hijau tanpa diubah).
                5. Baris kembar di dalam satu teks CSV (pasangan `(title, category)` sama) dilewati seperti baris yang sudah ada di berkas; perilaku ini tidak diminta eksplisit, tetapi menjaga arti "idempoten" yang sama. Belum ada tes khusus untuk kasus ini.
                6. Sisa artefak: 38 berkas `%TEMP%\target-harian-store-*.sqlite` dari dua kali `cargo test -p store` SEBELUM perbaikan (versi pertama tes impor tidak menutup `Store` sebelum `remove_db`, sehingga Windows menolak menghapusnya). Versi tes sekarang menutup store lebih dulu dan run terakhir tidak meninggalkan berkas baru. Sesi ini tidak boleh menghapus berkas (perintah hapus ditolak izin alat), jadi 38 berkas sisa itu masih ada di `%TEMP%`.
Temuan di luar lingkup: `store::parse_kind` masih melaporkan `what: "kind task"` untuk baris `template` (`REVIEW-M2.1.md` Celah 6) — tidak disentuh karena di luar R1-R10; belum dicatat sebagai baris Temuan baru karena sudah ada di REVIEW-M2.1 dan belum ada bagian pemiliknya. Sisa artefak `%TEMP%` di atas bukan keadaan repo.
Butuh keputusan pemilik: tidak ada. A-UI-LATER dipakai: pemanggil UI untuk jalur impor ini masuk M3.2; bila pemilik menghendaki UI impor di M2.2, giliran ini harus diulang dengan lingkup berbeda.
Saran langkah berikut: fixer menjalankan `cargo check --workspace` + `cargo test --workspace`, menulis `docs/planner/DIAG-M2.2.md`, lalu menyerahkan ke planner (`actor: planner, phase: review`).

## Lampiran: `cargo tree -p store -e normal`

```
store v0.1.0 (D:\Project_LazyNot\crates\store)
├── chrono v0.4.46
│   └── num-traits v0.2.19
├── core v0.1.0 (D:\Project_LazyNot\crates\core)
│   ├── chrono v0.4.46 (*)
│   ├── csv v1.4.0
│   │   ├── csv-core v0.1.13
│   │   │   └── memchr v2.8.4
│   │   ├── itoa v1.0.19
│   │   ├── ryu v1.0.23
│   │   └── serde_core v1.0.230
│   └── uuid v1.30.0
│       └── getrandom v0.4.4
│           └── cfg-if v1.0.5
└── rusqlite v0.37.0
    ├── bitflags v2.13.2
    ├── fallible-iterator v0.3.0
    ├── fallible-streaming-iterator v0.1.9
    ├── hashlink v0.10.0
    │   └── hashbrown v0.15.5
    │       └── foldhash v0.1.5
    ├── libsqlite3-sys v0.35.0
    └── smallvec v1.16.7
```

Tidak ada paket baru: `Cargo.toml` dan `Cargo.lock` tidak disentuh pada giliran ini (perubahan keduanya yang terlihat di `git status` berasal dari M2.1).

## Lampiran: tes yang membuktikan kriteria

- Pratinjau Blueprint 4 baris tanpa menulis: `crates/store/tests/import.rs::a_preview_lists_the_blueprint_rows_and_writes_nothing`
- Baris salah bernomor fisik: `a_preview_keeps_the_good_rows_and_names_the_bad_line`, `preview_errors_keep_the_parser_line_numbers`
- Kolom template persis: `applying_the_blueprint_writes_every_column`
- Id dari pemanggil: `the_ids_come_from_the_caller`, `ids_must_match_the_valid_rows`
- Idempoten: `importing_the_same_text_twice_writes_nothing_the_second_time`, `a_title_in_another_category_is_another_row`, `a_row_without_days_stores_the_empty_text`
- Batch atomik: `a_failing_row_rolls_back_the_whole_batch`
- Gerbang M2 (buka → impor → tutup → buka ulang): `the_file_reopens_with_the_same_rows`
- REPLACE tanpa `recursive_triggers`: `crates/store/tests/data.rs::a_replace_without_recursive_triggers_is_still_refused`; dua pragma koneksi: `a_store_connection_turns_on_its_two_switches`; tiga nama trigger: `crates/store/tests/schema.rs::a_new_file_gets_the_whole_schema`
- R9 lain: `a_negative_target_and_a_duration_without_target_are_refused`, `an_unknown_kind_is_refused_on_template_and_task_harian`, `rows_with_the_same_title_and_events_at_the_same_time_have_a_stable_order`, `opening_a_store_creates_the_file`
- Teks kanonik `Days` bolak-balik: `crates/core/tests/days_text.rs` (7 tes, termasuk rentang `mon-sun` dan daftar tujuh hari yang menghasilkan teks sama)
