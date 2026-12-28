PLAN
Bagian          : M1.2
Tujuan          : `crates/core` membaca CSV jadwal menjadi baris impor bertipe: menerima pemisah `,` dan `;`, membuang BOM UTF-8, menolak baris salah dengan nomor baris, dan membaca `days` (rentang, tanggal, daftar `;`).
Prasyarat       : `docs/planner/PAUSE-M1.2.md` (P-CSV). Jangan mulai sebelum pemilik menjawab. Jawaban selain rekomendasi → planner memperbarui PLAN ini dulu.
Boleh disentuh  : `crates/core/src/**`, `crates/core/tests/**` (sengaja disebut: cacat `PLAN-M1.1.md:5` di M1.1), `crates/core/Cargo.toml`, `Cargo.toml` root (hanya bila perlu), `Cargo.lock` (dibuat cargo), `docs/PROGRESS.md`, `docs/planner/REPORT-M1.2.md`, `docs/planner/STATE.md`.
Di luar lingkup : mengubah `Task`, `Card`, atau `snapshot()` (termasuk menambah `unit` ke `Task`); `crates/store/**`; `crates/app/**`; UI/egui/ikon; tabel SQLite dan migrasi; menulis `TaskId`/`EventId` saat impor; memilih atau membuat `task_harian` untuk suatu Hari (`day_start_hour`); undo; penanganan berkas di disk (dialog, path, encoding selain UTF-8).
Konteks         : `Blueprint aplikasi target harian.md` baris 100-125 (kolom CSV, contoh 4 baris, aturan baris salah, BOM, pemisah `;`); `ROADMAP.md` §4 baris "Impor CSV" dan §8 "Keandalan: input rusak tidak membuat panic"; `docs/PROGRESS.md` bagian M1.2; `docs/adr/0001` (skor hanya hasil hitung, tidak disimpan); `AGENTS.md` §3.2 dan §7 (nama kode Inggris, teks pengguna Indonesia). Kode M1.1: `crates/core/src/{model,score,id}.rs`, tes di `crates/core/tests/` (21 tes, wajib tetap hijau).
Aturan parser   : 1. Masukan berupa teks (`&str`/`&[u8]`); tidak ada I/O berkas, jam, atau SQLite.
                  2. BOM UTF-8 (`EF BB BF`) dibuang sebelum parsing; CRLF dan LF diterima; baris kosong diabaikan.
                  3. Pemisah dideteksi dari baris header: pilih `,` atau `;` yang menghasilkan keempat kolom wajib; bila tak satu pun atau keduanya → galat berkas pada nomor baris 1.
                  4. Kolom wajib: `title`, `category`, `type` (`check`/`count`/`duration`), `target`. Opsional: `unit`, `due_time`, `weight`, `days`. Nama kolom dicocokkan tanpa membedakan huruf besar/kecil dan di-trim; kolom tak dikenal diabaikan (A4).
                  5. `target`: boleh kosong hanya untuk `check`; `count`/`duration` wajib ≥ 1. `weight`: kosong → 1; `0` atau bukan angka → baris ditolak (mencegah panic `snapshot()`; ROADMAP §8).
                  6. `due_time`: `HH:MM` atau kosong → `None`; selain itu baris ditolak. `title` kosong → baris ditolak. `type` tak dikenal → baris ditolak.
                  7. `days`: rentang `mon-fri`, satu tanggal `YYYY-MM-DD`, atau daftar dipisah `;` yang tiap entrinya hari atau tanggal. Kolom hilang/kosong → `None`, bukan galat parser (A1). Hari/tanggal tak dikenal → baris ditolak.
                  8. Galat baris dikumpulkan semua, tidak berhenti di yang pertama, masing-masing dengan nomor baris fisik berkas (header = baris 1). Hasil = baris valid + daftar galat.
                  9. Kutipan ganda ditangani parser, bukan dipecah manual: pada berkas berpemisah `;`, daftar `days` berisi `;` harus dikutip (`"mon;thu"`); bila tidak dikutip, jumlah kolom jadi salah dan baris ditolak dengan nomor barisnya (A2).
                  10. Pesan galat untuk pengguna berbahasa Indonesia; nama tipe/fungsi/berkas berbahasa Inggris (§7).
Selesai bila    : - Tipe hasil dan fungsi parse publik ada di `crates/core`; fungsinya menerima teks CSV dan mengembalikan baris valid + galat bernomor baris; tidak membaca jam atau berkas.
                  - Contoh CSV Blueprint (4 baris) terbaca: 4 baris valid, 0 galat; `unit`, `due_time`, `weight`, `days` persis seperti contoh (`mon-sun`, `mon;thu`).
                  - Versi berkas yang sama dengan pemisah `;` + BOM terbaca identik; `days` berkutip `"mon;thu"` terbaca dua entri.
                  - Tiap kasus salah ditolak dengan nomor baris yang benar: jumlah kolom salah, `type` tak dikenal, `target` kosong pada `count`/`duration`, `weight` 0, `due_time` rusak, `target`/`weight` bukan angka, hari/tanggal `days` rusak, `title` kosong.
                  - Seluruh kasus di atas kembali sebagai galat tanpa panic (ROADMAP §8), termasuk masukan kosong dan header tanpa kolom wajib.
                  - `Task`, `Card`, dan `snapshot()` tidak berubah; 21 tes M1.1 tetap hijau tanpa diubah.
                  - Tidak ada dependensi baru selain yang disetujui di `PAUSE-M1.2.md`; `crates/core` tetap tanpa egui/rusqlite/jam/jaringan.
                  - `cargo check --workspace` + `cargo test --workspace` hijau; `DIAG-M1.2.md` ditulis fixer.
Verifikasi      : `cargo test -p core` → hijau; `cargo check --workspace` → hijau; `cargo test --workspace` → hijau (`AGENTS.md` §5). Tambahan yang diminta untuk bagian ini: `cargo tree -p core -e normal` dibandingkan dengan persetujuan P-CSV.
ASUMSI          : - A1: memilih "Hari" dan membuat `task_harian` dari baris impor milik M2.2; parser hanya membaca dan tidak menyentuh tanggal hari ini.
                  - A2: aturan `days` berkutip di atas adalah tafsiran planner atas Blueprint (daftar `;` bertabrakan dengan pemisah `;`); pemilik bisa membatalkannya lewat `PAUSE-M1.2.md`.
                  - A3: `unit` disimpan di tipe baris impor, bukan di `Task`; menambah `unit` ke `Task`/`Card` adalah urusan tampilan (M3.1).
                  - A4: kolom header tak dikenal diabaikan agar ekspor Excel yang menambah kolom tidak memaksa ubah kode.
                  - A5: nama kolom ganda di header → galat berkas (baris 1), bukan menebak kolom mana yang dipakai.
                  - A6: versi crate `csv` (bila P-CSV-A dipilih) perlu dicek saat pemilik menyetujui; jangan dikarang.
Boleh diputuskan agent: nama tipe/fungsi/modul (mis. `ImportRow`, `Days`, `ImportError`, `import_csv`), derive, apakah `days` memakai `chrono::Weekday`, bentuk akumulasi galat, dan susunan tes. Soal pemisah, BOM, nomor baris, atau nilai default yang menyimpang dari "Aturan parser" → berhenti dan tanya.
