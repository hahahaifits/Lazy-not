# Target Harian: Aturan Proyek

Aplikasi papan to-do Windows lokal untuk satu pengguna: setiap aksi (cek, jumlah, durasi) langsung menggerakkan meteran Progres, Pace, Momentum, dan Grade. Rust + eframe 0.38.1, data di SQLite lokal; v0.1 tanpa jaringan dan tanpa Tauri/WebView2.

## 1. Wajib baca tiap sesi

1. `docs/PROGRESS.md`: kerjakan HANYA bagian bertanda `▶`. Bagian ditutup hanya setelah `REVIEW` ber-verdict PASS; dalam satu perubahan, ubah ke `✅` dan tandai bagian berikutnya `▶`.
2. File terlindungi (jangan ubah tanpa izin eksplisit): `Blueprint aplikasi target harian.md`, `GLOSSARY.md`, `docs/adr/`; serta bagian "Keputusan terkunci" di `ROADMAP.md` dan `docs/PROGRESS.md`.
3. Instruksi bertentangan dengan keputusan terkunci, spesifikasi saling konflik, atau ragu → berhenti dan tanya. Jangan menebak.
4. Brief kerja dibaca dari `docs/planner/PLAN-<bagian>.md` yang ditulis AI Planner; format dan alur ada di `AGENTS-PLAN.md`. Brief tidak lengkap → minta dilengkapi, jangan diisi dengan tebakan.
5. `docs/planner/STATE.md`: bila `actor` bukan peranmu, berhenti dan laporkan. Jangan mengambil giliran peran lain.

## 2. Struktur & batas

### Varian A: proyek berlapis (kode)

```
crates/app  ->  crates/store  ->  crates/core
```

- Panah = boleh bergantung. Arah sebaliknya dilarang: `crates/core` tidak mengimpor `crates/store`/`crates/app`; `crates/store` tidak mengimpor `crates/app`.
- `crates/core` murni: tanpa egui, SQLite, atau jam sistem; waktu masuk sebagai parameter.
- Urutan pengerjaan: `crates/core` -> `crates/store` -> `crates/app`.
- `crates/app` menggambar di `App::ui` dan memproses aksi di `App::logic`; `App::update` tidak dipakai.
- Akses penyimpanan hanya lewat `crates/store`; `crates/app` tidak mengimpor `rusqlite`.
- `Snapshot` dihitung ulang hanya saat ada `event` atau tiap detik selama timer berjalan; tidak ada query SQLite per frame.
- Dilarang menambah di v0.1: Tauri/WebView2, `egui`/`eframe` di `crates/core`, dependensi jaringan/cloud.

## 3. Aturan keras

### 3.1 Inti, berlaku untuk semua proyek

- Berkas asli/input tidak dimodifikasi; kerja dilakukan pada salinan atau keluaran terpisah.
- Dilarang menulis rahasia (kunci, password, token, data pribadi) di kode, log, pesan error, atau commit.
- Tindakan merusak atau tak terbalikkan (`git push --force`, `git reset --hard`, `git clean -fd`, `git branch -D`, hapus massal, timpa) hanya dengan konfirmasi eksplisit untuk tindakan itu.
- Jangan menambah, menghapus, atau menaikkan versi dependensi/alat tanpa konfirmasi. Dilarang memasang: `tauri`, `wry`, `webview2`.
- Hasil yang dilaporkan harus hasil yang benar-benar dijalankan. Dilarang menyatakan lulus tanpa menjalankan verifikasi.

### 3.2 Modul profil

#### M-A Data & transaksi

- Skor `S`, `E(t)`, `M`, rasio, dan segmen waktu dihitung di `crates/core` dari `event`; tidak disimpan sebagai kolom agregat di database.
- Satu aksi pengguna = satu `event`, ditulis dalam satu transaksi atomik. Tabel `event` append-only: tanpa `UPDATE`/`DELETE`; undo adalah `event` koreksi bernilai negatif.
- `TaskId` dan `EventId` memakai UUIDv7 kanonik, dibuat lokal tanpa koordinasi; ID tidak pernah diubah atau dipakai ulang.
- Timer disimpan sebagai pasangan waktu mulai–selesai, bukan `timer_tick` per detik; rasio `r_i` dijepit 0–1 dan timer dihitung maksimal sampai target.
- `snapshot(tasks, events, prev_momentum, now)` menerima `now` sebagai parameter; `crates/core` tidak membaca jam sistem.
- Invarian memakai `Result`/`panic!` yang tetap hidup di build rilis; `debug_assert!` tidak dipakai untuk invarian.
- Akses penyimpanan hanya lewat `crates/store`.

### 3.3 Aturan khusus proyek

- Semua ikon UI berasal dari icons-d2 dan disimpan di `assets/icons/`; prosedur di `docs/ICONS.md`, kredit di `THIRD-PARTY-NOTICES.md`.
- Emoji tidak dipakai sebagai ikon UI.

## 4. Cara kerja

- Satu bagian per sesi. Baca `PLAN-<bagian>` dan `STATE.md` dulu, lalu tulis rencana singkat, baru eksekusi.
- Untuk `crates/core` (rumus S/E/M, parser CSV, undo): tulis tes dulu, baru implementasi.
- Skill yang boleh dipanggil sendiri: `tdd` untuk `crates/core`, `prototype` untuk uji UI egui, `code-review` untuk self-check sebelum lapor. Skill `implement-spec`, `handoff`, `to-spec`, `ask-matt`, `retro` bertanda `disable-model-invocation` — pakai hanya bila pemilik memintanya. Daftar skill terlarang ada di `AGENTS-PLAN.md` §1.
- Jangan mengubah berkas di luar lingkup bagian aktif. Masalah di bagian lain → catat di "Temuan" `docs/PROGRESS.md`, jangan diperbaiki sekarang.
- Jangan menambah hal di luar bagian aktif walaupun tampak berguna.
- Bila `REVIEW` ber-verdict REWORK, perbaiki dalam bagian yang sama; jangan pindah bagian.
- Akhir sesi: perbarui `docs/PROGRESS.md` (tanda, catatan, temuan), tulis `docs/planner/REPORT-<bagian>.md`, set STATE ke `actor: fixer, phase: verify`, lalu laporkan hasil apa adanya (termasuk yang gagal). Jangan menandai `✅` sebelum REVIEW PASS.

## 5. Verifikasi

```
cargo test -p core        # vektor uji M1: S = 58, E = 48, pace +10, grade C, M = 76 dari kemarin 80
cargo check --workspace
cargo test --workspace
```

Bagian dianggap selesai hanya jika semua perintah di atas yang relevan untuk bagian itu lulus.

## 6. Kapan berhenti dan bertanya

Berhenti, laporkan, dan tunggu keputusan bila:

- instruksi bertentangan dengan keputusan terkunci;
- spesifikasi konflik atau ambigu;
- perlu mengubah file terlindungi atau keluar dari lingkup bagian aktif;
- perlu tindakan tak terbalikkan atau dependensi baru;
- `REVIEW` ber-verdict BLOCKED atau `STATE.md` berisi `actor: owner`;
- verifikasi masih gagal setelah dua putaran perbaikan dan sebabnya belum jelas. Untuk kasus ini **fixer** menulis `DIAG` berstatus `blocked` berisi dua–tiga opsi lalu menyerahkan ke planner (`phase: decide`); planner yang menyusun `PAUSE` untuk pemilik. Jangan menebak, jangan menanyai pemilik langsung dari giliran fixer.

## 7. Gaya

- Bahasa nama kode dan komentar teknis: Inggris. Teks untuk pengguna: Indonesia, register netral-santai (label papan: "Belum", "Jalan", "Selesai").
- Format pesan commit: bahasa **Inggris**, bentuk:

```
<Shortdesc>(<jenis>): <specification desc>
- <detailed shortened desc>
- <more detailed desc>
```

  - `Shortdesc`: 2–4 kata, huruf kapital di kata pertama, ringkas — `Governance loop`, `Score vectors`, `Icon loader`.
  - `jenis`: `feat` | `fix` | `docs` | `rename` | `refactor` | `test` | `chore` | `build` | `ci`.
  - `specification desc`: satu baris, kalimat perintah, tanpa titik di akhir.
  - Baris berikutnya: daftar `- `, makin ke bawah makin rinci; maksimal sekitar enam poin.
  - Satu commit = satu niat. Jangan mencampur `docs` dan `feat` dalam satu commit.

  Contoh:

```
Governance loop(docs): add planner, executor, and fixer roles
- add AGENTS-PLAN.md as the planner constitution
- add docs/planner mailbox and scripts/ai-loop.ps1 orchestrator
- record icons-d2, UUIDv7, and commit policy decisions
```

## 8. Loop planner ↔ eksekusi

Dua peran, dua batas. Planner menilai dan menulis brief; eksekusi menulis kode dan laporan. Tidak ada peran yang menulis berkas peran lain.

| Berkas | Ditulis oleh | Isi |
|---|---|---|
| `docs/planner/STATE.md` | ketiganya | aktor, fase, bagian, siklus, rujukan |
| `docs/planner/PLAN-<bagian>.md` | planner | brief |
| `docs/planner/REVIEW-<bagian>.md` | planner | verdict + bukti |
| `docs/planner/PAUSE-<bagian>.md` | planner | pilihan untuk pemilik saat terblokir |
| `docs/planner/REPORT-<bagian>.md` | executor | laporan |
| `docs/planner/DIAG-<bagian>.md` | fixer | hasil tes + diagnosis |
| `docs/PROGRESS.md` | executor | tanda, catatan, temuan |

Boleh ditulis **executor**: `crates/**`, `assets/icons/**`, `Cargo.toml`, `Cargo.lock`, `docs/PROGRESS.md`, `docs/planner/REPORT-*.md`, `docs/planner/STATE.md`, `scripts/**` (bila bagian memintanya).

Boleh ditulis **fixer**: `crates/**`, `assets/icons/**`, `Cargo.toml`, `Cargo.lock`, `docs/planner/DIAG-*.md`, `docs/planner/STATE.md`.

Boleh ditulis **planner**: `docs/planner/STATE.md`, `PLAN-*.md`, `REVIEW-*.md`, `PAUSE-*.md`, `DRAFT-ADR-*.md`.

Tidak boleh ditulis siapa pun kecuali pemilik: `AGENTS.md`, `AGENTS-PLAN.md`, `ROADMAP.md`, `GLOSSARY.md`, `docs/adr/**`, `Blueprint aplikasi target harian.md`, `.agents/**`, `docs/planner/PLAN-*.md` dan `REVIEW-*.md` (khusus planner).

Alur satu siklus:

1. Planner menulis `PLAN-<bagian>` dan STATE `actor: executor, phase: execute`.
2. Executor menulis kode, menulis REPORT, STATE `actor: fixer, phase: verify`.
3. Fixer menjalankan `cargo check` + `cargo test`. Hijau → STATE `actor: planner, phase: review`. Merah → perbaiki (maksimal dua putaran), lalu tetap STATE `actor: planner, phase: review`; bila buntu → `DIAG` berstatus `blocked` + dua–tiga opsi, STATE `actor: planner, phase: decide`.
4. Planner menulis REVIEW. PASS → PLAN berikutnya; REWORK → PLAN yang sama, `actor: executor`; BLOCKED atau `phase: decide` → planner menulis `PAUSE-<bagian>` berisi pilihan dan STATE `actor: owner`.
5. Executor berikutnya membaca REVIEW; bila PASS, tutup bagian (`✅`) dan buka bagian berikutnya (`▶`), lalu jalankan PLAN.

Belum ada commit di v0.1 (format pesan commit belum ditetapkan). Gerbang "tes hijau sebelum commit" saat ini berarti: fixer tidak boleh menyerahkan ke planner sebelum `cargo check --workspace` dan `cargo test --workspace` hijau.

Trigger:

- `scripts/ai-loop.ps1 status` — lihat STATE.
- `scripts/ai-loop.ps1 next` — satu giliran.
- `scripts/ai-loop.ps1 loop -MaxCycles 12` — otomatis sampai `owner`, `done`, atau batas.
- `scripts/ai-loop.ps1 stop` / `resume` — pasang atau cabut `docs/planner/STOP`.

Jangan memanggil `next` dari dalam giliran sendiri; orkestrator yang memanggil. Jangan menaikkan `cycle`.

Format REPORT:

```
REPORT
Bagian        : <M1.1>
Status        : selesai | sebagian | terblokir
Diubah        : <berkas: satu baris per berkas>
Verifikasi    : <perintah → hasil, termasuk yang gagal>
Deviasi dari PLAN: <atau "tidak ada">
Temuan di luar lingkup: <atau "tidak ada"; sudah dicatat di PROGRESS.md "Temuan">
Butuh keputusan pemilik: <atau "tidak ada">
Saran langkah berikut: <satu hal>
```
