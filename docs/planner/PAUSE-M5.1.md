PAUSE (DITUTUP 2026-12-29)
Bagian     : M5.1
Status     : Tidak ada pertanyaan terbuka. Dua blok di bawah semuanya sudah dijawab pemilik; berkas ini
             disimpan sebagai catatan keputusan, bukan lagi kotak tanya.

Keputusan 2026-12-29 (blok awal, sudah dijawab sebelum brief M5.1 ditulis):
- P-WIN32-B: `windows` 0.62.2 sebagai dependensi langsung `crates/app` (bukan FFI tangan, bukan crate khusus).
  Menyentuh keputusan terkunci `ROADMAP.md` §4 "mulai v0.2" -> disetujui pemilik untuk v0.1.
- P-ICON-TRAY-A: satu ICO turunan ikon Solar yang sudah di-vendor, entri 16 px + 32 px, di `assets/icons/tray/`.
- P-MINWIN-A: Windows 10 21H2 (10.0.19044) sebagai versi minimum + mesin uji.
- Autostart WAJIB di v0.1, dan pemilik mengizinkan tes menulis/menghapus `HKCU\...\Run` pada mesin ini
  (nilai produksi `TargetHarian` hanya ditulis lewat UI, setiap tulisan tes dibersihkan).
- Bukti tray manual (R10) wajib; tanpa bukti itu M5.1 tetap `▶`.

Keputusan 2026-12-29 (blok R10, dijawab dan DIBUKTIKAN):
- Pemilik menjalankan R10: 7/7 lulus (pernyataan, tanpa keluaran mentah).
- Planner membuktikan ulang pada `app.exe` sungguhan: 7/7, keluaran mentah di `REPORT-M5.1.md`
  blok "Bukti R10" (X menyembunyikan; pesan tray membangunkan; X kedua tetap sembunyi; instance kedua
  `exit=0` mencetak "Target Harian sudah berjalan."; checkbox autostart dua arah dengan `reg query`;
  tombol "Keluar" menghentikan proses). Registry kembali persis ke nilai awal.
- Dua butir yang dulu "Butuh pemilik" di `REVIEW-M5.1.md`:
  1. `docs/ICONS.md` TETAP hanya-pemilik; provenance ikon ditulis pemilik, PLAN hanya mengusulkan teksnya
     (aturan di `AGENTS-PLAN.md` §6). Baris provenance M5.1 yang sudah ada diterima, bukan REWORK.
  2. Fitur keenam `Win32_Graphics_Gdi` DISETUJUI; dideklarasikan di M5.2 bersama `Win32_UI_Notifications`.

Akibat   : M5.1 boleh ditutup. `STATE.md` diarahkan ke `planner/plan` (keputusan pemilik): planner
           menulis `PLAN-M5.2.md`, giliran executor menutup M5.1 (`✅`) dan membuka M5.2 (`▶`).
