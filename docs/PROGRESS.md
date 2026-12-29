# PROGRESS: Target Harian

Legenda: `▶` aktif (hanya satu) · `✅` selesai · `⬜` belum · `⛔` gerbang tertunda

Indeks ini sengaja <= 8 KB. Riwayat detail tiap bagian ada di `docs/progress/<bagian>.md`; temuan luar lingkup di `docs/progress/temuan.md`; artefak planner bagian selesai di `docs/planner/archive/<bagian>/`.

## Ringkasan

- Bagian aktif: M5.1: tray dan siklus hidup window
- Diperbarui: 2026-12-29
- Siklus: 43 / 70 (cermin `docs/planner/.counter`)
- Terblokir: M5.1 menunggu pemilik membalik `STATE.md` ke `actor: planner`; bukti manual R10 sudah LULUS 7/7 (2026-12-29)

## Keputusan terkunci (taktis)

Ubah hanya dengan izin eksplisit. Keputusan strategis lintas tahap ada di `ROADMAP.md` §4.

| Topik | Keputusan | Alasan | Tanggal |
|---|---|---|---|
| Loop dua peran (DIGANTIKAN ADR-0008) | Planner menulis `PLAN-*`/`REVIEW-*`, eksekusi menulis kode/`REPORT-*`; kotak surat `docs/planner/STATE.md`; orkestrator `scripts/ai-loop.ps1` | memisahkan penilai dari penulis kode; giliran dibaca dari berkas, bukan dari chat (ADR-0007) | 2026-12-28 |
| Peran fixer | Agen ketiga `fixer` masuk loop di antara executor dan planner: menjalankan `cargo check` + `cargo test`, memperbaiki maksimal dua putaran, menulis `DIAG-*`; buntu → planner (`phase: decide`) → `PAUSE-*` untuk pemilik | tes selalu jadi gerbang sebelum dinilai; konteks fixer dibatasi agar murah; keputusan fatal tetap di pemilik (ADR-0008) | 2026-12-28 |
| Ikon | Semua ikon UI dari icons-d2, SVG di-vendor di `assets/icons/`, prosedur `docs/ICONS.md` | satu bahasa visual, lisensi jelas, tanpa paket Rust resmi (ADR-0006) | 2026-12-28 |

Baris "Loop dua peran" sudah **digantikan ADR-0008**: loop kini tiga peran (planner, executor, fixer). Planner tetap penilai dan penulis brief; executor penulis kode; fixer gerbang tes + diagnosis. Rincian peran ada di `AGENTS-PLAN.md`.

## Bagian

| Bagian | Status | Isi | Detail | Artefak terbaru |
|---|---|---|---|---|
| M1.1 | ✅ | tipe domain + `snapshot()` S/E(t)/M/Grade | `docs/progress/M1.1.md` | `docs/planner/archive/M1.1/REVIEW-M1.1.md` |
| M1.2 | ✅ | parser CSV di `crates/core` | `docs/progress/M1.2.md` | `docs/planner/archive/M1.2/REVIEW-M1.2.md` |
| M1.3 | ✅ | event dan undo (koreksi negatif) | `docs/progress/M1.3.md` | `docs/planner/archive/M1.3/REVIEW-M1.3.md` |
| M2.1 | ✅ | skema SQLite dan migrasi | `docs/progress/M2.1.md` | `docs/planner/archive/M2.1/REVIEW-M2.1.md` |
| M2.2 | ✅ | impor CSV dengan pratinjau | `docs/progress/M2.2.md` | `docs/planner/archive/M2.2/REVIEW-M2.2.md` |
| M3.1 | ✅ | papan tiga kolom dan kartu | `docs/progress/M3.1.md` | `docs/planner/archive/M3.1/REVIEW-M3.1.md` |
| M3.2 | ✅ | aksi maksimal 2 klik dan undo | `docs/progress/M3.2.md` | `docs/planner/archive/M3.2/REVIEW-M3.2.md` |
| M3.3 | ✅ | layar impor CSV | `docs/progress/M3.3.md` | `docs/planner/archive/M3.3/REVIEW-M3.3.md` |
| M4.1 | ✅ | HUD meteran | `docs/progress/M4.1.md` | `docs/planner/archive/M4.1/REVIEW-M4.1.md` |
| M4.2 | ✅ | statistik | `docs/progress/M4.2.md` | `docs/planner/archive/M4.2/REVIEW-M4.2.md` |
| M5.1 | ▶ | tray, satu instance, autostart, siklus hidup window | `docs/progress/M5.1.md` | `docs/planner/REVIEW-M5.1.md` (PASS_WITH_DEBT; R10 7/7, menunggu tutup) |
| M5.2 | ⬜ | penjadwal dan toast Windows | `docs/progress/M5.2.md` | — |
| M6.1 | ⬜ | uji pakai 7 hari | `docs/progress/M6.1.md` | — |

## Backlog & Technical Debt

Format rujukan (dari `AGENTS-PLAN.md` §5): verdict `PASS_WITH_DEBT` wajib menyalin tabel utang dari `REVIEW-<bagian>.md` ke sini.

| ID | Deskripsi Utang | Ref (path:baris / kriteria) | Severity | Alasan Ditunda | Target Bagian | Status | Sumber |
|---|---|---|---|---|---|---|---|
| DEBT-M5.1-01 | Komentar `SAFETY:` menyatakan `NIM_SETVERSION` mensyaratkan `uFlags` nol; sumber primer tidak menyatakan syarat itu (kalimat berasal dari brief) | `crates/app/src/tray.rs:103` (REVIEW-M5.1 Celah 105) | rendah | komentar, bukan perilaku; cukup satu kalimat saat `tray.rs` disentuh lagi | M5.2 | open | `docs/planner/REVIEW-M5.1.md:45` |
| DEBT-M5.1-02 | Dua presisi prosa laporan: "hanya dua medan niat" terlalu luas untuk `draw`; `docs/progress/M5.1.md` tidak menamai `apply_quit_request` sedangkan REPORT mengklaim kedua berkas menamainya | `docs/planner/REPORT-M5.1.md:300` (REVIEW-M5.1 Celah 106) | rendah | prosa saja, tanpa dampak kode | M5.2 | open | `docs/planner/REVIEW-M5.1.md:46` |

Catatan: `REVIEW-M5.1.md` sekarang ber-verdict `PASS_WITH_DEBT` (dua item di atas), sesuai kebijakan. Utang lain yang belum tertutup tetap dilacak di `docs/progress/temuan.md` kolom "Ditangani di".

## Temuan

102 temuan tercatat (100 belum `selesai`), dipindah utuh ke `docs/progress/temuan.md`. Masalah di luar bagian aktif dicatat di sana, jangan diperbaiki di bagian lain.
