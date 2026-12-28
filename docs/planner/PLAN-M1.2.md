PLAN
Bagian          : M1.2
Tujuan          : `crates/core` membaca CSV jadwal menjadi baris impor bertipe: pemisah kolom hanya koma `,` (titik koma hanya pemisah di dalam satu nilai, mis. `days` = `mon;thu`), BOM UTF-8 dibuang oleh kode kita, baris salah ditolak dengan nomor baris, dan `days` (rentang, tanggal, daftar `;`) terbaca.
Prasyarat       : KEPUTUSAN `docs/planner/PAUSE-M1.2.md` (2026-12-28) sudah ada: P-CSV-A (crate `csv` 1.4.0) + pemisah kolom hanya `,`. Brief ini sudah memuatnya; tidak ada yang ditunggu. Sebelum mulai, executor menutup M1.1 (`✅`) dan membuka M1.2 (`▶`) di `docs/PROGRESS.md` sesuai `REVIEW-M1.1.md` PASS.
Boleh disentuh  : `crates/core/src/**`, `crates/core/tests/**`, `crates/core/Cargo.toml`, `Cargo.toml` root (hanya bila perlu), `Cargo.lock` (dibuat cargo), `docs/PROGRESS.md`, `docs/planner/REPORT-M1.2.md`, `docs/planner/STATE.md`.
Di luar lingkup : dukungan berkas berpemisah `;` (dibatalkan pemilik 2026-12-28); mengubah `Task`, `Card`, atau `snapshot()` (termasuk menambah `unit` ke `Task`); `crates/store/**`; `crates/app/**`; UI/egui/ikon; tabel SQLite dan migrasi; menulis `TaskId`/`EventId` saat impor; memilih atau membuat `task_harian` untuk suatu Hari (`day_start_hour`); undo; penanganan berkas di disk (dialog, path, encoding selain UTF-8).
Konteks         : `Blueprint aplikasi target harian.md` baris 100-116 (kolom CSV, contoh 4 baris, aturan baris salah, BOM); `ROADMAP.md` §4 "Impor CSV" (lihat "Utang dokumen") dan §8 "input rusak tidak membuat panic"; `docs/PROGRESS.md` M1.2; `docs/adr/0001-log-event-sumber-kebenaran.md` (skor hanya hasil hitung); `AGENTS.md` §3.2, §7. Keputusan + fakta uji `csv` 1.4.0 ada di `PAUSE-M1.2.md` (KEPUTUSAN, Fakta uji): BOM tidak dibuang crate, `mon;thu` tanpa kutip terbaca satu nilai, `"Baca, jurnal"` terbaca satu nilai, kutipan tak tertutup tertangkap lewat `flexible(false)`. Kode M1.1: `crates/core/src/{model,score,id}.rs`; baseline yang saya jalankan 2026-12-28: `cargo test -p core` exit 0 (21 tes), `cargo check --workspace` exit 0, `cargo tree -p core -e normal` = chrono 0.4.46 / num-traits 0.2.19, uuid 1.30.0 / getrandom 0.4.4 / cfg-if 1.0.5.
Aturan parser   : 1. Masukan berupa teks (`&str`/`&[u8]`); tanpa I/O berkas, jam, SQLite, atau jaringan.
                  2. BOM UTF-8 (`EF BB BF`) dibuang kode kita sebelum teks masuk crate `csv`; crate tidak membuangnya (header akan terbaca `"\u{feff}title"`). Pembuangan tidak menggeser nomor baris. CRLF dan LF diterima; baris kosong diabaikan.
                  3. Pemisah kolom hanya koma `,`; tidak ada deteksi otomatis (KEPUTUSAN pemilik). Titik koma hanya pemisah di dalam satu nilai (mis. `days` = `mon;thu`), jadi nilai itu tidak perlu dan tidak boleh dikutip. Berkas berpemisah `;` terbaca satu kolom → header tanpa kolom wajib → galat berkas baris 1, bukan impor diam-diam.
                  4. Header wajib memuat `title`, `category`, `type` (`check`/`count`/`duration`), `target`; salah satu hilang atau nama kolom ganda → galat berkas baris 1 (A5). Opsional: `unit`, `due_time`, `weight`, `days`. Nama dicocokkan tanpa membedakan huruf besar/kecil dan di-trim; kolom tak dikenal diabaikan (A4).
                  5. `target`: boleh kosong hanya untuk `check`; `count`/`duration` wajib ≥ 1. `weight`: kosong → 1; `0` atau bukan angka → baris ditolak (mencegah panic `snapshot()`; ROADMAP §8).
                  6. `due_time`: `HH:MM` atau kosong → `None`; selain itu baris ditolak. `title` kosong → baris ditolak. `type` tak dikenal → baris ditolak.
                  7. `days`: rentang `mon-fri`, satu tanggal `YYYY-MM-DD`, atau daftar dipisah `;` yang tiap entrinya hari atau tanggal. Kolom hilang/kosong → `None`, bukan galat (kolom opsional; hanya empat kolom wajib yang memblokir berkas). Hari/tanggal tak dikenal → baris ditolak.
                  8. Galat baris dikumpulkan semua, tidak berhenti di yang pertama; nomor baris = baris fisik berkas (header = 1).
                  9. Tanda kutip ganda, koma di dalam nilai, dan CRLF diserahkan ke crate: `ReaderBuilder::delimiter(b',').flexible(false)`. `flexible(false)` wajib eksplisit — rekaman yang jumlah kolomnya beda dari header (kutipan tak tertutup, koma tak terkutip di dalam nilai) menjadi galat berposisi, bukan diterima diam-diam.
                  10. Galat crate dipetakan ke pesan pengguna berbahasa Indonesia + nomor baris; galat crate tidak ditelan dan tidak menjadi `panic!`. Nama tipe/fungsi/berkas berbahasa Inggris (§7).
Selesai bila    : - Tipe hasil dan fungsi parse publik ada di `crates/core`; menerima teks CSV, mengembalikan baris valid + galat bernomor baris; tidak membaca jam, berkas, atau jaringan.
                  - Contoh CSV Blueprint (4 baris) terbaca: 4 baris valid, 0 galat; `unit`, `due_time`, `weight`, `days` persis seperti contoh — `mon-sun` dan `mon;thu` utuh sebagai dua entri.
                  - BOM UTF-8 di awal berkas tidak merusak header (kolom pertama tetap `title`, bukan `\u{feff}title`); versi ber-CRLF terbaca identik dengan ber-LF.
                  - Berkas berpemisah `;` (isi sama dengan contoh) ditolak sebagai galat berkas baris 1, bukan diimpor sebagai satu kolom.
                  - Nilai berkutip berisi koma (`"Baca, jurnal"`) terbaca satu nilai; titik koma tak berkutip dalam `days` tidak memecah kolom.
                  - Kutipan tak tertutup → galat bernomor baris, bukan panic dan bukan baris diterima.
                  - Tiap kasus salah ditolak dengan nomor baris yang benar: jumlah kolom beda dari header, `type` tak dikenal, `target` kosong pada `count`/`duration`, `weight` 0, `due_time` rusak, `target`/`weight` bukan angka, hari/tanggal `days` rusak, `title` kosong.
                  - Seluruh kasus di atas kembali sebagai galat tanpa panic (ROADMAP §8), termasuk masukan kosong dan header tanpa kolom wajib.
                  - `Task`, `Card`, dan `snapshot()` tidak berubah; 21 tes M1.1 tetap hijau tanpa diubah.
                  - `crates/core/Cargo.toml` hanya menambah `csv = "1.4.0"`; `cargo tree -p core -e normal` menunjukkan `csv` 1.4.0 + transitif (perkiraan dari fakta uji: `csv-core`, `memchr`, `itoa`, `ryu`, `serde_core`; versi nyata dicatat apa adanya), tanpa egui/rusqlite/jaringan; core tetap tanpa jam sistem.
                  - `cargo check --workspace` + `cargo test --workspace` hijau; `DIAG-M1.2.md` ditulis fixer.
Verifikasi      : `cargo test -p core` → hijau; `cargo check --workspace` → hijau; `cargo test --workspace` → hijau (`AGENTS.md` §5). Tambahan untuk bagian ini: `cargo tree -p core -e normal` dibandingkan dengan persetujuan P-CSV, dan `rg` ke `crates/core/src` untuk jam sistem/`rusqlite`/`egui`/`std::fs` → 0 hasil di kode parser.
ASUMSI          : - A1: memilih "Hari" dan membuat `task_harian` dari baris impor milik M2.2; parser hanya membaca dan tidak menyentuh tanggal hari ini.
                  - A2 (diperbarui 2026-12-28 atas KEPUTUSAN pemilik): pemisah kolom hanya koma; `;` adalah pemisah di dalam nilai dan tidak memicu pemisah kolom; tafsiran lama ("daftar `days` wajib dikutip") batal.
                  - A3: `unit` disimpan di tipe baris impor, bukan di `Task`; menambah `unit` ke `Task`/`Card` adalah urusan tampilan (M3.1).
                  - A4: kolom header tak dikenal diabaikan agar ekspor Excel yang menambah kolom tidak memaksa ubah kode.
                  - A5: nama kolom ganda di header → galat berkas (baris 1), bukan menebak kolom mana yang dipakai.
                  - A6 (diputuskan): `csv` 1.4.0 disetujui pemilik; tulis `csv = "1.4.0"`, jangan mengarang versi transitif — catat hasil `cargo tree` nyata di REPORT.
                  - A7: `serde` (derive) tidak dipakai; parser memakai `StringRecord` biasa. `serde_core` yang ikut sebagai transitif bukan alasan menambah fitur serde.
Utang dokumen   : `ROADMAP.md` §4 baris "Impor CSV" masih berbunyi "Menerima pemisah `,` dan `;` serta membuang BOM UTF-8". Itu bertentangan dengan KEPUTUSAN pemilik 2026-12-28 (pemisah kolom hanya `,`). Planner tidak boleh mengedit `ROADMAP.md`; pemilik perlu memperbarui baris itu (dicatat di `note:` `STATE.md`). Brief ini mengikuti keputusan pemilik, bukan baris ROADMAP yang basi. Tidak menghalangi M1.2.
Boleh diputuskan agent: nama tipe/fungsi/modul (mis. `ImportRow`, `Days`, `ImportError`, `import_csv`), derive, apakah `days` memakai `chrono::Weekday`, bentuk akumulasi galat, susunan tes, dan cara memetakan galat crate. Soal pemisah, BOM, nomor baris, nilai default, atau aturan yang menyimpang dari "Aturan parser" → berhenti dan tanya.

## Revisi REWORK 2026-12-28 (verdict `REVIEW-M1.2.md`)

Sebab: kriteria "Tiap kasus salah ditolak dengan nomor baris yang benar" GAGAL. Nomor baris bukan baris fisik untuk berkas CRLF dan untuk baris yang didahului baris kosong. Bukti probe planner (crate sementara di `%TEMP%`, path-dep ke `crates/core`):

```
LF         baris fisik 2 -> line 2   (benar)
CRLF       baris fisik 2 -> line 1   (salah)
baris kosong sebelum baris salah, fisik 5 -> line 3 (LF) / line 2 (CRLF)   (salah)
Blueprint CRLF + baris salah di fisik 6 -> line 5   (salah)
```

Akar masalah: `csv::StringRecord::position().line()` bukan nomor baris fisik. Posisi rekaman dicatat sebelum crate mengonsumsi terminator CRLF (`\n` dari `\r\n` sebelumnya) dan sebelum crate melewati baris kosong, jadi angkanya tertinggal. `tests/csv_import.rs:88-108` hanya membandingkan `rows`, sehingga tidak menangkapnya.

Wajib diperbaiki (semua di `crates/core/src/import.rs`, tanpa dependensi baru):

1. Nomor baris tiap galat = baris fisik berkas, header = 1, dihitung terhadap teks asli setelah BOM dibuang (BOM tidak menggeser nomor). CRLF, LF, dan CR dihitung satu terminator; baris kosong ikut dihitung; baris di dalam nilai berkutip ikut dihitung karena itu memang baris fisik. Bila galat crate tidak membawa posisi, jangan melaporkan baris 1 secara menyesatkan — pakai baris terakhir yang diketahui atau nyatakan baris tidak diketahui di pesan.
2. Tes ditulis lebih dulu dan harus MERAH sebelum perbaikan, minimal:
   - baris salah di berkas CRLF → nomor baris fisik yang persis (bukan `>= 2`);
   - baris salah yang didahului satu/lebih baris kosong (LF dan CRLF) → nomor baris fisik yang persis;
   - kutipan tak tertutup → nomor baris yang persis;
   - contoh Blueprint ber-CRLF + satu baris salah di akhir → baris fisik yang persis.
3. Tambahan kecil pada tes yang sudah ada (kriteria 2 dan 7): assert `kind` untuk `duration`, `count`, dan `check` pada contoh Blueprint; tambah kasus `target` kosong untuk `duration` (dan `duration` target `0`).
4. Tidak boleh mengubah perilaku lain: 13 tes lama tetap lulus tanpa diubah selain pengetatan di butir 2-3; `Task`/`Card`/`snapshot()` tidak disentuh; pesan tetap bahasa Indonesia; `ImportError.line` tetap `u32`.

Verifikasi: sama seperti di atas (`cargo test -p core`, `cargo check --workspace`, `cargo test --workspace`), plus `cargo clippy -p core --all-targets -- -D warnings` dan `cargo fmt -p core -- --check`. REPORT harus mencantumkan bukti merah (tes nomor baris gagal sebelum perbaikan) dan hijau sesudahnya.
