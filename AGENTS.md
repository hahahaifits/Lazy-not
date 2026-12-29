# Target Harian: Aturan Proyek

Papan to-do Windows satu pengguna: aksi menggerakkan Progres, Pace, Momentum, Grade. Rust + eframe 0.38.1 + SQLite; v0.1 tanpa jaringan, Tauri/WebView2. Peran & artefak: `AGENTS-PLAN.md`.

## 1. Wajib baca tiap sesi

1. `docs/PROGRESS.md` = indeks: kerjakan HANYA bagian `▶`; riwayat di `docs/progress/<bagian>.md`.
2. Terlindungi tanpa izin: `Blueprint aplikasi target harian.md`, `GLOSSARY.md`, `docs/adr/`, "Keputusan terkunci" `ROADMAP.md`/`PROGRESS.md`.
3. Konflik/ragu: berhenti, tanya; jangan menebak.
4. Brief `PLAN-<bagian>.md` kurang: minta dilengkapi; `STATE.md` `actor` bukan peranmu: berhenti.

## 2. Struktur & batas

`crates/app -> crates/store -> crates/core`; panah = boleh, balik dilarang.

- core murni (tanpa egui, SQLite, jam; waktu = parameter); urutan kerja core -> store -> app.
- app: `App::ui` gambar, `App::logic` aksi; tanpa `App::update`; simpan hanya lewat `crates/store`, tanpa `rusqlite`.
- `Snapshot` dihitung hanya saat `event` atau tiap detik saat timer jalan; tanpa query per frame.
- Dilarang di v0.1: Tauri/WebView2, `egui`/`eframe` di core, jaringan/cloud.

## 3. Aturan keras

- Input tidak dimodifikasi (kerja pada salinan); tanpa rahasia di kode, log, error, commit.
- Tak terbalikkan (`git push --force`, `git reset --hard`, `git clean -fd`, `git branch -D`, hapus massal, timpa) hanya dengan konfirmasi eksplisit.
- Tanpa ubah dependensi/alat tanpa konfirmasi; dilarang `tauri`, `wry`, `webview2`.
- Laporan = hasil yang dijalankan; dilarang menyatakan lulus tanpa verifikasi.
- `S`, `E(t)`, `M`, rasio, segmen dihitung di core dari `event`, bukan agregat. Satu aksi = satu `event`, atomik; `event` append-only, undo = koreksi negatif.
- `TaskId`/`EventId`: UUIDv7 kanonik, lokal, tidak dipakai ulang.
- Timer = pasangan mulai-selesai, bukan `timer_tick`; `r_i` dijepit 0-1, berhenti di target.
- `snapshot(..., now)`: `now` sebagai parameter; core tanpa jam. Invarian `Result`/`panic!`, bukan `debug_assert!`.
- Ikon UI hanya icons-d2 di `assets/icons/` (`docs/ICONS.md`, kredit `THIRD-PARTY-NOTICES.md`); emoji bukan ikon.

## 4. Cara kerja

- Satu bagian per sesi: baca PLAN + STATE, rencana singkat, eksekusi. core (rumus S/E/M, CSV, undo): tes dulu.
- Skill: frontmatter `.opencode/agents/*.md`; `disable-model-invocation` hanya bila pemilik meminta.
- Jangan keluar lingkup; masalah lain jadi "Temuan" di `docs/progress/temuan.md`. REWORK diperbaiki di bagian yang sama.
- Akhir sesi: perbarui indeks + `docs/progress/<bagian>.md`, tulis `REPORT-<bagian>.md`, STATE `actor: fixer, phase: verify`; `✅` hanya setelah REVIEW `PASS`/`PASS_WITH_DEBT`.

## 5. Verifikasi

```
cargo test -p core -j 1   # vektor uji M1 (angka lengkap di AGENTS-PLAN.md)
cargo check --workspace -j 1
cargo test --workspace -j 1
```

Yang relevan harus lulus; `-j 1` wajib.

## 6. Berhenti dan bertanya

Bila: bertentangan dengan keputusan terkunci; spesifikasi konflik/ambigu; butuh file terlindungi atau keluar lingkup; butuh tindakan tak terbalikkan/dependensi baru; `REVIEW` BLOCKED atau `actor: owner`; gagal dua putaran tanpa sebab jelas (eskalasi: `DIAG` blocked -> planner `PAUSE`). Jangan menebak atau menanyai pemilik dari giliran fixer.

## 7. Gaya

Nama kode/komentar: Inggris; teks pengguna: Indonesia netral-santai ("Belum", "Jalan", "Selesai").

- Commit (Inggris): `<Shortdesc>(<jenis>): <specification desc>` + poin `- ` makin rinci (maks ~6). `Shortdesc` 2-4 kata kapital; `<jenis>`: `feat|fix|docs|rename|refactor|test|chore|build|ci`; deskripsi satu baris kalimat perintah tanpa titik; satu commit satu niat.
- `git commit` boleh dijalankan agen sesuai format bila bagian meminta; `git commit --amend` dan `git rebase` dilarang.

## 8. Efisiensi konteks & orkestrasi

- Berkas > 15 KB (`app.rs`, `store.rs`, `PLAN-*`, `REPORT-*`): `grep` dulu, `read` dengan `offset`/`limit`; dilarang baca penuh berulang.
- `scripts/ai-loop.ps1` dijalankan dari terminal PowerShell terpisah, bukan tool call di chat.
- Jangan memanggil `next` atau menaikkan `cycle`; `.counter`, `.lock`, `logs/` milik orkestrator.
