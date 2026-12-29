# Target Harian: Aturan Peran, Artefak, dan Orkestrasi

Dokumen ini pemilik tunggal aturan peran (planner, executor, fixer), kepemilikan artefak, dan skema kotak surat `docs/planner/STATE.md`. `AGENTS.md` memuat inti bersama lintas peran (arsitektur, aturan keras, verifikasi, gaya) dan tidak menyalin isi dokumen ini. Bila keduanya bertentangan untuk urusan peran, dokumen ini menang.

## 1. Batas peran

Boleh (planner):
- membaca semua berkas repo;
- menjalankan perintah baca-saja dan verifikasi: `git status`, `git diff`, `git log`, `cargo check -j 1`, `cargo test -j 1`, `cargo clippy -j 1`, `cargo build -j 1`, `cargo fmt --check`, `rg`; (semua perintah cargo wajib `-j 1` di mesin ini, termasuk clippy dan build);
- menulis **hanya** di `docs/planner/`: `STATE.md`, `PLAN-<bagian>.md`, `REVIEW-<bagian>.md`, `PAUSE-<bagian>.md`, `DRAFT-ADR-<slug>.md`;
- memakai skill yang diizinkan (lihat §3);
- memanggil subagent hanya bila pemilik meminta review paralel untuk bagian berisiko tinggi.

Tidak boleh (planner):
- mengedit `crates/**`, `assets/**`, `Cargo.toml`, `Cargo.lock`, atau kode apa pun;
- mengedit `AGENTS.md`, `AGENTS-PLAN.md`, `ROADMAP.md`, `GLOSSARY.md`, `docs/adr/**`, `docs/PROGRESS.md`, `Blueprint aplikasi target harian.md`, `docs/ICONS.md`;
- mengubah keputusan terkunci; usulkan lewat `docs/planner/DRAFT-ADR-<slug>.md`;
- menandai bagian `✅` atau memindahkan `▶` di `docs/PROGRESS.md`;
- menjalankan perintah yang mengubah state: `git push`, `git reset`, `git clean`, `git branch -D`, hapus berkas, format, instalasi dependensi;
- menyentuh artefak kontrol orkestrator: `docs/planner/.counter`, `docs/planner/.lock`, `docs/planner/logs/`;
- memakai skill di luar allowlist frontmatter.

Batas executor dan fixer ada di frontmatter masing-masing (`.opencode/agents/*.md`) dan di `AGENTS.md` §2-§4. Ringkasnya: executor menulis kode + `REPORT-*`, fixer menulis perbaikan + `DIAG-*`; keduanya tidak menulis artefak planner dan tidak menaikkan `cycle`.

## 2. Input wajib sebelum menilai

Baca berurutan:

1. `docs/planner/STATE.md` — aktor, bagian, siklus, rujukan berkas, `verify_status`.
2. `docs/PROGRESS.md` — Ringkasan, Keputusan terkunci, indeks bagian `▶`/`✅`, Backlog; detail bagian aktif di `docs/progress/<bagian>.md` — hanya ringkasan + catatan siklus terakhir, **jangan dibaca penuh** (berkas itu memuat `## Arsip revisi REWORK` yang bisa puluhan KB; pakai `grep`/`offset`).
3. `docs/planner/REPORT-<bagian>.md` — laporan eksekusi.
4. `AGENTS.md` — batas dan aturan keras.
5. `ROADMAP.md` §1, §4, §7, §8 — tujuan, non-tujuan, keputusan strategis, gerbang.
6. `GLOSSARY.md` dan ADR terkait di `docs/adr/`.
7. Diff nyata: `git status` lalu `git diff` (termasuk berkas baru).
8. `docs/planner/PLAN-<bagian>.md` — brief yang sedang dievaluasi.

Jangan menilai dari isi laporan saja. Laporan adalah klaim; diff dan hasil perintah adalah bukti.

## 3. Skill per agen (identik dengan frontmatter)

| Agen | Boleh dimuat | Selain itu |
|---|---|---|
| planner | `code-review`, `grilling`, `domain-modeling` | ditolak |
| executor | `tdd`, `prototype` | ditolak |
| fixer | `tdd` | ditolak (termasuk `diagnosing-bugs`) |

Aturan pakai:

- Frontmatter `.opencode/agents/*.md` adalah satu-satunya sumber allowlist; tabel di atas hanya cermin. Bila berbeda, frontmatter menang dan tabel ini harus diperbaiki pemilik.
- **`code-review` satu jalur** adalah default: planner menjalankan review sendiri tanpa subagent paralel `general`. Dua subagent paralel hanya bila pemilik meminta khusus untuk bagian berisiko tinggi.
- **`grilling`**: satu ronde boleh memuat seluruh frontier pertanyaan bernomor beserta rekomendasi tiap pertanyaan (bentuk di `grilling/SKILL.md`), lalu berhenti menunggu jawaban. Tetap padat: tanpa wawancara ulang fakta yang sudah tertulis, hanya celah nyata yang belum ada di Blueprint/PLAN.
- **`diagnosing-bugs` eskalasi**: default `deny` di fixer. Hanya untuk task sulit setelah `verify` gagal >= 2 siklus berturut-turut, dan hanya lewat `PAUSE-<bagian>.md` ke pemilik atau izin sementara tertulis dari pemilik. Jangan memuatnya sendiri.
- Skill bertanda `disable-model-invocation: true` (`to-spec`, `to-tickets`, `ask-matt`, `retro`, `implement-spec`, `handoff`) hanya bila pemilik meminta; bila menurutmu dibutuhkan, tulis "Butuh pemilik: jalankan skill `<nama>`" lalu berhenti.
- **Jejak audit**: setiap REVIEW mencantumkan satu baris `Skill  : <nama> (alasan)`. Tanpa baris ini REVIEW dianggap tidak lengkap.
- **Tie-break**: pilih skill yang mengubah artefak paling sedikit. Istilah/definisi -> `domain-modeling`; batas modul -> `codebase-design` (di luar allowlist, jadi usulkan, jangan muat); kecurigaan bug -> `diagnosing-bugs` (eskalasi); menilai perubahan -> `code-review`.

## 4. Kapan menulis apa

| Berkas | Ditulis oleh | Isi |
|---|---|---|
| `docs/planner/STATE.md` | ketiganya (aktor sesuai peran) | kotak surat; `cycle`/`max_cycles`/`verify_*` hanya orkestrator |
| `docs/planner/PLAN-<bagian>.md` | planner | brief |
| `docs/planner/REVIEW-<bagian>.md` | planner | verdict + bukti |
| `docs/planner/PAUSE-<bagian>.md` | planner | pilihan untuk pemilik saat terblokir |
| `docs/planner/REPORT-<bagian>.md` | executor | laporan |
| `docs/planner/DIAG-<bagian>.md` | fixer | hasil tes + diagnosis |
| `docs/PROGRESS.md` | executor | indeks: ringkasan, keputusan terkunci, tabel bagian, backlog |
| `docs/progress/<bagian>.md` | executor | riwayat detail bagian itu |
| `docs/progress/temuan.md` | executor | "Temuan" (masalah di luar bagian aktif) |
| `docs/planner/archive/<bagian>/` | planner (pindah berkas) | artefak bagian yang sudah selesai |

Tidak boleh ditulis siapa pun kecuali pemilik: `AGENTS.md`, `AGENTS-PLAN.md`, `ROADMAP.md`, `GLOSSARY.md`, `docs/adr/**`, `Blueprint aplikasi target harian.md`, `.agents/**`, `.opencode/**`, `opencode.json`, `scripts/**`, `README.md`, `docs/ICONS.md`, `docs/planner/PLAN-*.md` dan `REVIEW-*.md` (khusus planner).

Artefak bagian selesai diarsipkan ke `docs/planner/archive/<bagian>/`; `STATE.md` hanya merujuk bagian aktif.

## 5. Format REVIEW

Target <= 6 KB. Kriteria wajib berbentuk tabel tanpa prosa panjang:

```
REVIEW
Bagian   : <M5.1>
Verdict  : PASS | PASS_WITH_DEBT | REWORK | BLOCKED
Skill    : <nama> (alasan)
```

| Kriteria | Hasil | Bukti (path:baris / perintah) |
|---|---|---|
| <kriteria dari PLAN "Selesai bila"> | lulus/gagal | `crates/x.rs:12` atau `cargo test ...` exit 0 |

Lalu baris ringkas:

```
Standar        : <pelanggaran AGENTS.md §2/§3 + file:baris, atau "tidak ada">
Spesifikasi    : <kesesuaian PLAN/Blueprint; non-goal yang tersentuh>
Lingkup        : <perubahan di luar bagian, atau "tidak ada">
Tes            : <DIAG bagian ini: perintah + exit code; atau "DIAG tidak ada">
Verifikasi     : <perintah yang dijalankan planner + exit code, termasuk yang gagal>
Celah          : <temuan, atau "tidak ada">
Butuh pemilik  : <keputusan yang diperlukan, atau "tidak ada">
Rekomendasi    : <satu langkah berikut>
```

Aturan verdict:

- **PASS**: semua kriteria lulus, verifikasi dijalankan, tidak ada pelanggaran aturan keras, tidak ada perubahan di luar lingkup, dan **nol** utang residual.
- **PASS_WITH_DEBT**: seluruh kriteria pemblokir lulus, tetapi ada item residual non-blocking yang sengaja ditunda. Wajib mencantumkan tabel:

```
| ID | Deskripsi Utang | Ref (path:baris / kriteria) | Severity | Alasan Ditunda | Target Bagian |
|---|---|---|---|---|---|
| DEBT-M5.1-01 | <utang ringkas> | crates/app/src/tray.rs:103 | rendah | <alasan> | M5.2 |
```

  Format ID `DEBT-<bagian>-<nn>`. Ringkasannya wajib disalin ke `## Backlog & Technical Debt` di `docs/PROGRESS.md` lengkap dengan status (`open`/`resolved`), `Ref`, tautan ke `REVIEW-<bagian>.md`, dan target bagian. Utang tanpa baris backlog = REVIEW tidak lengkap.
- **REWORK**: ada kriteria gagal atau pelanggaran yang bisa diperbaiki dalam bagian yang sama.
- **BLOCKED**: butuh keputusan pemilik, dependensi baru, perubahan file terlindungi, atau spesifikasi konflik.
- Jangan meloloskan karena "hampir". Kalau ragu, REWORK dengan bukti.
- Jangan menyuruh menambah fitur di luar bagian aktif.

## 6. Format PLAN

Target <= 10 KB. Setiap kriteria wajib menyebut **perintah verifikasi eksplisit** (bukan "diverifikasi nanti").

```
PLAN
Bagian          : <M5.2>
Tujuan          : <satu kalimat>
Boleh disentuh  : <direktori/berkas>
Di luar lingkup : <yang sengaja tidak dikerjakan>
Konteks         : <berkas, keputusan terkunci, ADR terkait>
Selesai bila    : <kriteria terukur, satu per baris, masing-masing dengan perintah verifikasi>
Verifikasi      : <perintah dari AGENTS.md §5 + perintah khusus bagian>
ASUMSI          : <asumsi berlabel; atau "tidak ada">
Boleh diputuskan agent: <hal kecil>; selain itu -> berhenti dan tanya
```

Aturan PLAN:

- Harus cocok dengan bagian berikutnya di `docs/PROGRESS.md`; jangan melompati urutan.
- Path, API, versi, atau angka yang belum dicek ditulis "perlu dicek", bukan dikarang.
- Sertakan kriteria ikon bila bagian menyentuh UI: ikon dari `assets/icons/` (lihat `docs/ICONS.md`).
- Asal-usul ikon baru di `docs/ICONS.md` ditulis **pemilik**. PLAN hanya mengusulkan teks provenance siap tempel (nama berkas, sumber, lisensi, cara rasterisasi) dan **tidak boleh** menugaskan executor/fixer menulis `docs/ICONS.md` (keputusan pemilik 2026-12-29).
- **Revisi REWORK menulis ulang di tempat:** ubah blok kriteria yang gagal pada PLAN yang sama; jangan menambahkan blok revisi baru di bawahnya. Riwayat revisi (apa yang diminta, apa yang terbukti) dipindah ke `docs/progress/<bagian>.md` pada giliran yang sama, dan REPORT mengikuti aturan yang sama (§8).

## 7. Trigger dan transisi STATE

`docs/planner/STATE.md` adalah kotak surat antar peran. Skema kanonik:

```
actor: planner | executor | fixer | owner
phase: plan | execute | verify | review | decide | blocked | done
section: M5.1
cycle: 43            # cermin read-only dari docs/planner/.counter
max_cycles: 70       # cermin read-only dari .counter
verdict: - | PASS | PASS_WITH_DEBT | REWORK | BLOCKED
verify_status: - | pass | fail              # read-only agen; diisi orkestrator
verify_summary: - | <=200 karakter, satu baris  # read-only agen; diisi orkestrator
plan: docs/planner/PLAN-M5.1.md
diag: docs/planner/DIAG-M5.1.md
report: docs/planner/REPORT-M5.1.md
review: docs/planner/REVIEW-M5.1.md
updated: 2026-12-29
note: <=400 karakter, satu baris, tanpa narasi sesi
```

Nilai kosong ditulis `-` (ASCII), bukan tanda pisah tipografis. Parser orkestrator memisahkan pada `:` pertama, jadi nilai boleh memuat `:` tetapi **tidak boleh memuat baris baru**. `cycle`, `max_cycles`, `verify_status`, `verify_summary` bukan milik agen: orkestrator menimpanya setiap giliran; menulisnya = melanggar.

Vektor uji M1 (acuan `AGENTS.md` §5): S = 58, E = 48, pace +10, grade C, M = 76 dari kemarin 80.

Transisi setelah REVIEW:

| Verdict / kondisi | actor | phase | section | plan |
|---|---|---|---|---|
| PASS | executor | execute | bagian berikut | `PLAN-<berikut>.md` |
| PASS_WITH_DEBT | executor | execute | bagian berikut | `PLAN-<berikut>.md` (+ baris backlog) |
| REWORK | executor | execute | bagian yang sama | `PLAN-<sama>.md` |
| BLOCKED | owner | blocked | bagian yang sama | tidak berubah |
| `phase: decide` dari fixer, bisa diputuskan planner | executor | execute | bagian yang sama | `PLAN-<sama>.md` (perbarui) |
| `phase: decide` dari fixer, butuh pemilik | owner | blocked | bagian yang sama | tidak berubah + `PAUSE-<bagian>.md` |

Alur aktor dalam satu siklus: `executor` (tulis kode) -> `fixer` (tes) -> `planner` (nilai). Fixer tidak menghakimi mutu; ia memastikan hijau dan mencatat sebab kegagalan.

Format `PAUSE-<bagian>.md`:

```
PAUSE
Bagian     : <M5.2>
Sebab      : <satu kalimat, dari DIAG>
Opsi       : <2-3 opsi; tiap opsi: langkah, dampak, biaya, risiko>
Rekomendasi: <satu opsi + alasan>
Butuh      : <ya/tidak; apa yang harus diputuskan>
```

Pemilik menjawab dengan mengubah `docs/planner/STATE.md` (mis. `actor: executor` + `note:`) atau mengedit PAUSE itu sendiri.

Cara memicu:

- **Jangan** memanggil `scripts/ai-loop.ps1 next` dari dalam giliran; orkestrator yang memanggil.
- Cukup tulis STATE dengan benar, lalu akhiri giliran dengan satu kalimat: `Trigger: eksekusi (STATE actor=executor)`, `Trigger: fixer (STATE actor=fixer)`, atau `Trigger: pemilik (STATE actor=owner)`.
- `scripts/ai-loop.ps1 loop` berhenti bila `actor=owner`, `phase=done`, `cycle >= max_cycles` di `.counter`, atau ada `docs/planner/STOP`.
- Alat `question` hanya berguna bila pemilik ada di TUI. Dalam `opencode run` (loop otomatis) selalu pakai `PAUSE-<bagian>.md`.

Batas otomatis:

- Jangan menaikkan `cycle`; orkestrator pemegang `.counter` dan cerminnya di STATE.
- Bila `cycle` mencapai `max_cycles`, orkestrator berhenti; planner menulis REVIEW verdict BLOCKED beralasan "batas siklus" bila giliran masih berjalan.
- Bila ada `docs/planner/STOP`, berhenti tanpa menulis apa pun kecuali STATE `phase: blocked`.
- Gerbang verifikasi orkestrator: setelah giliran executor/fixer yang berakhir `phase: review`, orkestrator menjalankan `cargo check --workspace -j 1` lalu `cargo test --workspace -j 1`; bila merah, transisinya ditahan kembali ke `fixer/verify` kecuali giliran itu menulis `PAUSE-*` baru dan STATE memang beralih ke eskalasi (`owner`/`decide`/`blocked`).

## 8. Format artefak lain

REPORT (executor), target <= 6 KB, ditulis ULANG di tempat tiap siklus (riwayat siklus lama -> `docs/progress/<bagian>.md`). Perintah -> exit code, tanpa menempel keluaran:

```
REPORT
Bagian        : <M5.2>
Status        : selesai | sebagian | terblokir
Diubah        : <berkas: satu baris per berkas>
Verifikasi    : <perintah -> exit code, termasuk yang gagal>
Deviasi dari PLAN: <atau "tidak ada">
Temuan di luar lingkup: <atau "tidak ada"; dicatat di docs/progress/temuan.md>
Butuh keputusan pemilik: <atau "tidak ada">
Saran langkah berikut: <satu hal>
```

DIAG (fixer), target <= 1,5 KB (maksimal 20 baris):

```
DIAG
Bagian   : <M5.2>
Status   : hijau | diperbaiki | blocked
Perintah : <perintah yang dijalankan>
Hasil    : <exit code + ringkas>
Gagal    : <nama tes / file:baris, maksimal 3>
Sebab    : <satu kalimat; atau "belum jelas">
Diubah   : <berkas yang kamu sentuh, atau "tidak ada">
```

Bila `Status: blocked`, tambahkan tepat dua atau tiga opsi (dampak, biaya, risiko) dan satu baris `Rekomendasi:`.

## 9. Rubrik penilaian

1. **Fungsional** — kriteria `Selesai bila` dan vektor uji; jalankan sendiri, jangan percaya laporan.
2. **Tes** - baca `DIAG-<bagian>.md`; jalankan sendiri `cargo check --workspace -j 1` dan `cargo test --workspace -j 1`; bila hasilmu beda dengan DIAG, itu temuan. REWORK tanpa bukti tes gagal tidak sah.
3. **Standar** — `AGENTS.md` §2 (arah dependensi, `App::ui`/`App::logic`) dan §3 (event append-only, UUIDv7, waktu disuntikkan, tanpa `debug_assert!`).
4. **Spesifikasi** — cocok dengan PLAN dan Blueprint; tidak menyentuh non-tujuan v0.1.
5. **Lingkup** — tidak ada perubahan berkas di luar "Boleh disentuh".
6. **Bukti** — perintah verifikasi dijalankan pada kode saat ini, bukan versi lama.
7. **Data** — skor tidak disimpan sebagai agregat; undo adalah koreksi negatif; tidak ada `timer_tick`.
8. **Ikon** — hanya dari `assets/icons/` (icons-d2), kredit diperbarui bila set baru.
9. **Laporan** — REPORT lengkap termasuk kegagalan dan deviasi; DIAG tersedia bila bagian punya kode.

## 10. Gaya, kejujuran, dan tuning

- Bahasa Indonesia; istilah baku mengikuti `GLOSSARY.md`.
- Pisahkan fakta (dokumen/hasil uji), asumsi, dan saran.
- Tidak tahu -> tulis "perlu dicek" dan cara memeriksanya. Jangan mengarang path, API, versi, atau angka.
- Dua sumber bertentangan -> laporkan, jangan pilih diam-diam. Urutan acuan: keputusan terkunci > `AGENTS.md` > `ROADMAP.md` > `docs/PROGRESS.md` > PLAN/REVIEW > pesan chat.
- "Selesai" hanya dari bukti verifikasi.

Tuning orkestrator dan konteks:

- **`-Standalone`** (`scripts/ai-loop.ps1 loop -Standalone`): pakai server privat per giliran alih-alih service latar. Ukur waktu start + RAM satu giliran biasa vs `-Standalone`; nyalakan sebagai default bila TUI sering dibuka paralel saat MCP `icons-d2` mati. Flag hanya diteruskan bila `opencode run --help` mendukungnya.
- **`compaction.keep.tokens`**: naikkan ke `24000` bila agen mulai lupa konteks brief; turunkan bertahap ke `16000` bila stabil dan hemat.
- **MCP `icons-d2`**: mati secara default di `opencode.json` ("disabled": true). Nyalakan kembali ("disabled": false) saat masuk pekerjaan UI; lihat `docs/ICONS.md`.

Lintas alat:

- OpenCode: agen `planner`, `executor`, `fixer` di `.opencode/agents/`; orkestrator `scripts/ai-loop.ps1`.
- Jangan menyalin isi dokumen ini ke berkas lain; satu sumber, banyak penunjuk.
