# Target Harian

Papan to-do harian untuk satu pengguna di Windows. Setiap aksi pada kartu langsung menggerakkan meteran **Progres**, **Pace**, **Momentum**, dan **Grade** — mencatat tidak boleh lebih capek dari mengerjakan.

Data tinggal di SQLite lokal. Tanpa jaringan, tanpa akun, tanpa Tauri/WebView2.

**Status: v0.1 dalam pengerjaan.** Papan, aksi, undo, form task, impor CSV, HUD meteran, statistik, tray, dan autostart sudah jalan. Sisa: penjadwal + toast (M5.2), lalu uji pakai 7 hari (M6.1). Status per bagian ada di [`docs/PROGRESS.md`](docs/PROGRESS.md).

## Yang sudah bisa dipakai

- **Papan tiga kolom** — Belum / Jalan / Selesai, kartu berpindah sendiri mengikuti progres, label "telat" bila lewat `due_time`.
- **Aksi maksimal 2 klik** — cek, `+1`, `+5`, isi angka sendiri, mulai/jeda timer durasi, dan undo per kartu.
- **Task dari form atau CSV** — `check`, `count`, `duration`, dengan jadwal per hari kerja atau tanggal tunggal.
- **Impor CSV dengan pratinjau** — baris salah ditolak dengan nomor baris fisik; pratinjau menulis nol baris; simpan berjalan dalam satu transaksi.
- **HUD meteran** — Progres, Pace, Momentum (dengan nilai kemarin), dan Grade plus petunjuk grade berikutnya, dihitung dari `event` di `crates/core`.

## Arsitektur

```
crates/app  ->  crates/store  ->  crates/core
```

Panah berarti boleh bergantung; arah sebaliknya dilarang.

| Crate | Isi |
|---|---|
| `crates/core` | Murni: rumus S/E/M/Grade, parser CSV, aturan Hari, event + undo. Tanpa egui, SQLite, atau jam sistem — waktu masuk sebagai parameter. |
| `crates/store` | SQLite: skema versi 1, migrasi, `event` append-only (dijaga trigger), impor, materialisasi Hari. Satu-satunya yang memegang `rusqlite`. |
| `crates/app` | eframe 0.38.1. Tampilan di `App::ui`, pekerjaan di `App::logic`; `App::update` tidak dipakai. Tidak ada query SQLite di jalur gambar. |

Keputusan yang mengikat ada di [`ROADMAP.md`](ROADMAP.md) §4 dan [`docs/adr/`](docs/adr/); kosakata proyek di [`GLOSSARY.md`](GLOSSARY.md).

## Menjalankan

Butuh Rust toolchain (edition 2021) dan penginstalan MSVC di Windows.

```powershell
cargo run -p app
```

Catatan mesin pengembangan: backend wgpu bawaan pernah gagal `STATUS_ACCESS_VIOLATION` sebelum frame pertama, sedangkan DX12 berjalan normal.

```powershell
$env:WGPU_BACKEND = "dx12"; cargo run -p app
```

### Lokasi data

Berkas `target-harian.sqlite` dibuat di samping executable. Untuk menunjuk berkas lain:

```powershell
$env:TARGET_HARIAN_DB = "D:\data\target-harian.sqlite"
```

Hari dimulai pukul **04:00**, bukan tengah malam.

## Impor CSV

Pemisah kolom **hanya koma**. Tanda `;` hanya memisahkan entri di dalam satu nilai (mis. `days`). Berkas ber-BOM UTF-8 tetap terbaca; berkas berpemisah `;` dari Excel regional Indonesia harus disimpan ulang sebagai koma.

Kolom wajib: `title, category, type, target`
Kolom opsional: `unit, due_time, weight, days`

- `type`: `check`, `count`, atau `duration`.
- `target`: untuk `count` dan `duration` wajib >= 1; untuk `check` boleh kosong.
- `due_time`: `HH:MM`.
- `weight`: bobot dalam Progres dan Pace, bawaan 1.
- `days`: `mon`..`sun`, rentang seperti `mon-sun`, satu tanggal `YYYY-MM-DD`, atau daftar `mon;thu`. Kosong berarti setiap Hari.

```csv
title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon;thu
```

Baris yang salah tidak menggagalkan berkas: baris itu ditolak dengan nomor barisnya, sisanya tetap bisa disimpan.

## Tes

```powershell
cargo test -p core          # vektor Blueprint 19:09: S = 58, E = 48, pace +10, grade C, M = 76 dari kemarin 80
cargo check --workspace -j 1
cargo test --workspace -j 1
```

Tambahan yang dipakai loop: `cargo clippy --workspace --all-targets -- -D warnings` dan `cargo fmt --all -- --check`.

Saat ini **170 tes** (core 86, store 37, app 47). Semua perintah di repo ini memakai `-j 1` karena build paralel pernah kehabisan memori di mesin pengembangan.

## Cara kerja repo ini

Bagian dikerjakan satu per satu oleh loop tiga peran yang berkomunikasi lewat berkas di [`docs/planner/`](docs/planner):

1. **Planner** menulis `PLAN-<bagian>.md`, lalu `REVIEW-<bagian>.md` berisi verdict.
2. **Executor** menulis kode dan `REPORT-<bagian>.md`.
3. **Fixer** menjalankan gerbang tes dan menulis `DIAG-<bagian>.md`.

Kotak suratnya `docs/planner/STATE.md`; orkestratornya `scripts/ai-loop.ps1`. Aturan lengkap ada di [`AGENTS.md`](AGENTS.md) dan [`AGENTS-PLAN.md`](AGENTS-PLAN.md). Perubahan hanya masuk setelah `REVIEW` ber-verdict `PASS` atau `PASS_WITH_DEBT`.

## Ikon

Semua ikon UI berasal dari [icons-d2](https://github.com/godwin159/icons-d2), di-vendor sebagai SVG di `assets/icons/`. Set bawaan: Solar Linear. Tidak ada emoji sebagai ikon.

Ikon Solar oleh 480 Design, lisensi CC BY 4.0 — kredit wajib disertakan. Rincian lisensi dan prosedur menambah ikon ada di [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) dan [`docs/ICONS.md`](docs/ICONS.md).
