# Panduan Pengisian: Paket Template Tata Kelola Proyek

Paket ini membuat kerja dengan AI agent terarah dan bisa diaudit, untuk jenis proyek apa pun. Strukturnya generik; hal khusus proyek hanya masuk lewat `{{placeholder}}` dan modul yang dipilih.

## 1. Model: empat dokumen, empat laju perubahan

| Dokumen | Peran | Berubah | Pembaca | Diubah oleh agent? |
|---|---|---|---|---|
| `AGENTS.md` | Aturan kerja dan batas | Jarang | Agent | Tidak |
| `GEMINI.md` | Jembatan model chat ↔ agent: peran, konteks stabil, format brief/laporan | Jarang | Model chat + agent | Tidak |
| `ROADMAP.md` | Arah, tahap, keputusan strategis, risiko, gerbang | Per tahap | Semua | Tidak (agent hanya mengusulkan) |
| `docs/PROGRESS.md` | Status per bagian, keputusan taktis, temuan | Tiap sesi | Agent + pemilik | Ya: tanda, catatan, temuan |

Alur: pemilik dan model chat menalar dan menyusun **Brief** (format di GEMINI.md) → agent mengerjakan satu bagian `▶` menurut AGENTS.md → agent mengirim **Laporan** → pemilik menyetujui, PROGRESS.md diperbarui.

Tata letak repositori:
```
repo/
  AGENTS.md
  GEMINI.md
  ROADMAP.md
  docs/PROGRESS.md
  docs/adr/            (opsional)
```

## 2. Konvensi tag dan placeholder

| Penanda | Arti | Tindakan |
|---|---|---|
| `[WAJIB]` | Bagian inti | Jangan dihapus. Kosong = dokumen belum siap dipakai. |
| `[OPSIONAL]` | Berguna jika relevan | Isi, atau hapus seluruh bagian beserta judulnya. Jangan tinggalkan placeholder kosong. |
| `[BOLEH-HAPUS]` | Varian, modul, atau contoh | Pilih yang cocok, hapus sisanya. |
| `{{nama}}` | Wajib diganti | Isi dengan nilai konkret. |
| `{{a / b / c}}` | Pilih satu | Sisakan satu pilihan. |
| `<!-- PETUNJUK: ... -->` | Instruksi untuk pengisi | Hapus setelah diisi. |

Tag bisa muncul di judul bagian atau di ujung baris (artinya hanya baris itu). Semua tag, komentar, dan `{{}}` harus hilang dari dokumen final (lihat §8).

## 3. Matriks bagian per dokumen

| Dokumen | Bagian | Status |
|---|---|---|
| AGENTS | 1 Wajib baca · 2 Struktur & batas · 3.1 Inti · 4 Cara kerja · 5 Verifikasi · 6 Kapan berhenti | WAJIB |
| AGENTS | 3.3 Aturan khusus · 7 Gaya · item 1.4 (rujukan GEMINI) | OPSIONAL |
| AGENTS | 2 Varian A/B · 3.2 Modul M-A…M-G | BOLEH-HAPUS (pilih yang cocok) |
| GEMINI | 1 Peran · 2 Konteks stabil · 3 Paket tempel · 4 Brief · 5 Laporan · 7 Penalaran & kejujuran | WAJIB |
| GEMINI | 6 Pertanyaan keputusan · 8 Glosarium · 9 Lintas model | OPSIONAL |
| ROADMAP | 1 Tujuan & non-tujuan · 2 Prinsip · 3 Peta tahap · 4 Keputusan terkunci · 8 Gerbang mutu · 9 Terbuka · 10 Langkah terdekat | WAJIB |
| ROADMAP | 5 Risiko (sangat disarankan) · 6 Jalur R&D · 7 Gerbang eksternal · baris gerbang di §3 | OPSIONAL |
| ROADMAP | 7 varian pasar / tinjauan / validasi | BOLEH-HAPUS (pilih satu) |
| PROGRESS | Ringkasan · Keputusan terkunci taktis · Bagian · Temuan | WAJIB |
| PROGRESS | ⛔ gerbang tertunda · kolom "Bergantung pada" | OPSIONAL |

## 4. Pilih profil proyek

Pilih satu profil utama (boleh gabungan). Tabel menentukan varian struktur, modul AGENTS, dimensi gerbang mutu, dan gerbang eksternal.

| Profil | Struktur (AGENTS §2) | Modul (AGENTS §3.2) | Dimensi gerbang mutu (ROADMAP §8) | Gerbang eksternal (ROADMAP §7) |
|---|---|---|---|---|
| Aplikasi/produk dengan pengguna | A | M-A, M-B bila ada data sensitif | Fungsional · keandalan · keamanan · performa · kompatibilitas | Pasar |
| Library / alat / CLI | A | M-F (+ M-A bila ada data) | API stabil · tes · dokumentasi · kompatibilitas versi · rilis | Adopsi atau hapus |
| Riset / analisis data / tugas akademik | B | M-C (+ M-G untuk laporan) | Reproduksibilitas · validitas · kelengkapan · sitasi · kesesuaian rubrik | Tinjauan |
| Reverse engineering / replikasi sistem | A atau B | M-D (+ M-C bila ada pengukuran) | Kesesuaian dengan acuan · cakupan · determinisme · dokumentasi temuan | Validasi |
| Infrastruktur / admin sistem / otomasi | B | M-E (+ M-B bila ada rahasia) | Idempotensi · pemulihan · keamanan · observabilitas | Hapus |
| Tulisan / konten / dokumen | B | M-G | Akurasi · struktur · sumber · gaya · kelengkapan | Tinjauan |

Istilah "versi" dan "tahap" boleh diganti sesuai profil (versi, milestone, bab, pekan). Yang tidak boleh berubah: satu bagian aktif, gerbang keluar terukur, keputusan terkunci.

## 5. Urutan pengisian

1. **ROADMAP §1-3.** Tujuan, non-tujuan, prinsip, dan peta tahap kasar. Tahap jauh boleh kasar; hanya tahap berjalan yang rinci.
2. **AGENTS.** Pilih varian struktur, modul profil, file terlindungi, dan perintah verifikasi. Isi mulai dari bagian yang paling mahal jika salah.
3. **ROADMAP §4, 8-10.** Keputusan terkunci, gerbang mutu, pertanyaan terbuka, langkah terdekat.
4. **PROGRESS.** Pecah tahap berjalan menjadi bagian kecil, satu sesi per bagian; tandai satu `▶`.
5. **GEMINI.** Isi peran dan konteks stabil, lalu uji dengan satu brief nyata untuk bagian `▶`.
6. Hapus semua tag, komentar, dan modul yang tidak dipakai. Jalankan §8.
7. Isi ROADMAP §5-7 (opsional) setelah pilot kerja pertama menghasilkan data nyata.

Prompt untuk meminta agent mewawancarai Anda:
```
Baca PANDUAN-PENGISIAN.md lalu template di folder ini. Wawancarai saya satu bagian
demi satu bagian (satu pertanyaan sekali, mulai ROADMAP §1). Setelah tiap jawaban,
tulis ke berkas yang sesuai. Jangan mengarang isi; bila saya tidak tahu, tulis ke
ROADMAP §9 "Terbuka". Di akhir, jalankan pemeriksaan §8 dan laporkan hasilnya.
```

## 6. Sumber kebenaran tunggal

Satu fakta hidup di satu berkas; berkas lain menunjuk, tidak menyalin. Penyalinan adalah sumber utama drift.

| Fakta | Hidup di | Dokumen lain |
|---|---|---|
| Aturan kerja, larangan, perintah verifikasi | AGENTS.md | Menunjuk |
| Tujuan, non-tujuan, tahap, gerbang, keputusan strategis | ROADMAP.md | Menunjuk |
| Bagian aktif, kriteria selesai, keputusan taktis, temuan | PROGRESS.md | Menunjuk; GEMINI hanya lewat "paket tempel" |
| Peran, format brief/laporan, urutan prioritas sumber | GEMINI.md | AGENTS menunjuk di §1.4 |

Keputusan terkunci ada dua tingkat: strategis (ROADMAP §4, lintas tahap) dan taktis (PROGRESS, per bagian). Satu keputusan tidak boleh muncul di keduanya.

## 7. Rubrik menulis aturan

Sebuah aturan layak masuk AGENTS.md jika lolos keempatnya:
1. **Bisa dijawab ya/tidak** oleh pembaca atau mesin ("uang bertipe bilangan bulat", bukan "hati-hati dengan uang").
2. **Menyebut objek konkret**: direktori, tipe, perintah, atau berkas.
3. **Punya pemicu pelanggaran yang bisa dideteksi** (lint, tes, grep, atau tinjauan).
4. **Punya alasan satu baris** di benak penulis, supaya bisa dicabut jika alasannya hilang.

Aturan yang gagal rubrik tempatnya di GEMINI.md §2 (konteks) atau dihapus. Lebih sedikit aturan yang ditegakkan lebih baik daripada banyak aturan yang diabaikan.

## 8. Pemeliharaan dan pemeriksaan konsistensi

Kapan memperbarui:
- Tiap sesi: PROGRESS.md (tanda `▶`, catatan sesi, temuan, ringkasan).
- Tiap tahap selesai: ROADMAP.md (peta tahap, langkah terdekat, "Terbuka").
- Saat aturan berubah: AGENTS.md. Bila aturan berubah diam-diam di kode tetapi tidak di sini, itu drift.
- Tiap kali ada keputusan baru: catat di ROADMAP §4 (strategis) atau PROGRESS (taktis), sebelum dikerjakan.

Pemeriksaan sisa template (hasil harus kosong):
```
grep -rnE '\{\{|PETUNJUK|\[(WAJIB|OPSIONAL|BOLEH-HAPUS)\]' AGENTS.md GEMINI.md ROADMAP.md docs/PROGRESS.md
```
Pemeriksaan satu `▶` (hasil harus tepat 1 baris bagian):
```
grep -nE '^### .*▶' docs/PROGRESS.md
```
Pemeriksaan rujukan: tiap berkas yang disebut di AGENTS.md §1 harus ada (`ls`), dan tiap rujukan `§` antar dokumen harus menunjuk bagian yang masih ada.

## 9. Checklist siap pakai

- [ ] Satu profil dipilih; hanya satu varian struktur dan modul yang relevan tersisa.
- [ ] File terlindungi terdaftar dan benar-benar ada.
- [ ] Perintah verifikasi dijalankan sekali dan hasilnya lulus.
- [ ] Ada tepat satu bagian `▶` dan "Ringkasan" cocok dengannya.
- [ ] ROADMAP §1 punya minimal tiga non-tujuan; §9 tidak kosong.
- [ ] Tiap gerbang keluar terukur dan menyebut lingkungan uji.
- [ ] Tidak ada fakta yang tertulis di dua dokumen (§6).
- [ ] Pemeriksaan §8 bersih.
- [ ] Satu brief nyata sudah diuji dari GEMINI.md ke agent dan kembali sebagai laporan.

## Lampiran: pemisahan aturan posarus

Hasil tinjauan AGENTS/GEMINI/ROADMAP posarus. Kolom kanan menunjukkan di mana tiap aturan hidup sekarang.

| Aturan di posarus | Sifat | Tempat di template |
|---|---|---|
| Satu `▶` aktif, `⛔` gerbang, berhenti dan tanya, lapor apa adanya | Generik | AGENTS §1, §4, §6; PROGRESS |
| File terlindungi (`docs/*`), tanpa ubah keputusan terkunci | Generik, isi spesifik | AGENTS §1.2 (daftar diisi per proyek) |
| Lapisan `features → domain → core`, urutan pengerjaan | Generik, isi spesifik | AGENTS §2 Varian A |
| Tanpa kode native (MethodChannel, C++, NDK) | Spesifik | AGENTS §2 "Dilarang menambah" |
| Uang/qty `INTEGER`, `throw` bukan `assert`, `divRoundHalfUp` | Modul | M-A ("uang" = besaran kritis) |
| `stock_movements` append-only, satu peristiwa = satu transaksi, UTC, UUIDv7 | Modul | M-A |
| Urutan PRAGMA, cek `cipher_version`, DEK hanya di RAM, backup snapshot | Modul + spesifik | M-B (urutan/cek diisi per proyek) |
| Dilarang `sqlite3_flutter_libs`, `sqflite` | Spesifik | AGENTS §3.1 "Dilarang memasang" |
| `flutter analyze/test/build` | Spesifik | AGENTS §5 (diisi per proyek) |
| Teks pengguna "bahasa warung", kode berbahasa Inggris | Spesifik | AGENTS §7 |
| Prinsip local-first, gerbang pasar toko pilot, metrik UX | Generik + spesifik | ROADMAP §2.1, §7 varian pasar, §8 |
| KDF Infinix, QRIS, kasbon, mode LAN, lisensi sekali bayar | Murni spesifik | Tetap di ROADMAP posarus; tidak masuk template |

Temuan drift pada berkas posarus: `GEMINI.md` lama menyalin aturan AGENTS.md, memakai arsitektur yang berbeda (`data/repositories` vs `domain/services`), dan masih menyebut `docs/spec.md` yang oleh AGENTS.md dinyatakan tidak dipakai. Di paket ini GEMINI.md tidak menyalin aturan sama sekali; itulah alasan §6.
