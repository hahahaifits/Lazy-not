# Blueprint aplikasi target harian

Dec 28, 2026 · @Ahmad Afif

## Model dan prinsip

Aplikasinya adalah papan to-do yang setiap aksinya langsung menggerakkan meteran. Statistiknya berasa seperti layar statistik game, tanpa tema game. Loopnya: target, aksi, catat, hitung, meteran, lalu sesuaikan target.

- **Check-in maksimal 2 klik.** Mencatat tidak boleh lebih capek dari mengerjakan.
- **Feedback instan.** Semua data lokal, meter berubah saat tombol ditekan.
- **Gagal itu murah.** Momentum turun pelan, tidak ada streak yang hangus jadi nol.
- **Satu meter, satu pertanyaan.** Meter yang tidak mengubah keputusanmu dibuang.
- **Data terpisah dari tampilan.** Tema bergaya game nyata bisa ditambah tanpa mengubah logika.

## Ruang lingkup v0.1

v0.1 cukup untuk tiga hal: impor jadwal, catat progres sepanjang hari, dan lihat posisimu sekilas.

| Area | Masuk v0.1 | Ditunda |
| --- | --- | --- |
| Input | Impor CSV, tambah dan edit task di aplikasi | Berbagi template rutin |
| Papan | Belum, Jalan, Selesai; tipe cek, jumlah, durasi; undo | Tombol “Lagi malas”, hari minimum, boss task |
| Statistik | Progres, pace, momentum, grade, kategori, 7 hari | Heatmap, rekap mingguan, kalibrasi target |
| Tampilan | Default egui | Tema bergaya game nyata, XP, level, toko reward |
| Sistem | Windows, tray, notifikasi | Linux, hotkey global, widget mini, cloud, AI |

## Rancangan layar

Layar utama adalah papan tiga kolom, dengan deretan meteran di atasnya seperti HUD. Task pindah kolom sendiri sesuai progresnya.

![Diagram: Meteran di atas, papan tugas di bawah (sketsa layar Papan dengan data contoh)](images/chart-4c81eb1e3b9de638.png)

+ Target Harian · Senin, 28 Des · 19:09 · Papan · Statistik · Jadwal · Setelan
  + Belum · Jalan · Selesai
  + Progres hari ini · 58%
  + Pace (garis = target) · +10 di depan
  + Momentum (kemarin 80) · 76
  + Grade sementara · C · B mulai dari 70
  + Rapikan meja · Rumah · cek · 21:00
    + ✓ Selesai
  + Baca jurnal
    + Akademik · 5/10 halaman
    + +1 · +5
    + Undo
  + Olahraga · Fisik · 20/20 menit
    + Undo
  + Kategori hari ini
    + Fisik · 100%
    + Akademik · 50%
    + Rumah · 0%
  + 7 hari terakhir

| Tipe task | Aksi di kartu | Masuk Selesai saat |
| --- | --- | --- |
| Cek | Satu klik ✓ | Dicentang |
| Jumlah | +1, +5, atau isi angka | Angka mencapai target |
| Durasi | Mulai, jeda | Menit timer mencapai target |

| Layar | Isi |
| --- | --- |
| Papan | HUD, tiga kolom, ringkasan kategori, 7 hari terakhir |
| Statistik | Rekor pribadi, atribut per kategori, menit fokus, grafik momentum |
| Jadwal | Impor CSV dengan pratinjau, tambah, edit, nonaktifkan task |
| Setelan | Jam mulai hari (default 04:00), notifikasi, jalan saat login |

Setiap kartu punya tombol undo. Kartu yang melewati jamnya diberi label “telat”, tetapi tetap bernilai penuh kalau diselesaikan hari itu.

## Meteran dan statistik

Semua angka berasal dari satu hal: rasio selesai tiap task (0 sampai 1) dikali bobotnya. Skor hari ini S:

```latex
S = 100 \times \frac{\sum_i w_i r_i}{\sum_i w_i}, \qquad r_i = \min\left(\frac{\text{capaian}_i}{\text{target}_i},\, 1\right)
```

Posisi yang seharusnya pada jam t, E(t), dipakai untuk pace meter. Pace = S − E(t).

```latex
E(t) = 100 \times \frac{\sum_i w_i e_i(t)}{\sum_i w_i}, \qquad e_i(t) = \text{clamp}\left(\frac{t - (\text{due}_i - d_i)}{d_i},\, 0,\, 1\right)
```

Nilai d adalah menit target untuk task durasi, dan 30 menit untuk task cek atau jumlah. Task tanpa due\_time dianggap bertahap dari 08:00 sampai 22:00.

```latex
M_{\text{hari ini}} = 0{,}2\, S + 0{,}8\, M_{\text{kemarin}}
```

Di HUD, momentum dihitung seolah hari ditutup sekarang. Angkanya naik hanya jika S melampaui momentum kemarin, jadi angka kemarin adalah target minimum hari ini. Hari pertama M = S, dan hari tanpa task tidak mengubah M.

| Statistik | Cara hitung |
| --- | --- |
| Grade harian | S ≥ 95, A ≥ 85, B ≥ 70, C ≥ 40, D di bawahnya |
| Hari aktif | Jumlah hari dengan S ≥ 50 dalam 7 hari terakhir |
| Menit fokus | Total sesi timer |
| Atribut kategori | Skor per kategori selama 14 hari |
| Rekor pribadi | Skor tertinggi dan menit fokus terbanyak dalam sehari |

Contoh pukul 19:09: olahraga (bobot 2) selesai, jurnal berbatas 19:30 (bobot 3) baru 5 dari 10, meja (bobot 1) belum. Hasilnya S = 58, E = 48, pace +10, grade C, dan momentum 76 (kemarin 80).

## Model data dan format CSV

Database menyimpan kejadian, bukan skor. Skor, pace, dan momentum selalu dihitung ulang dari kejadian itu.

```csv
title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon-sun
Kerjakan tugas,Akademik,duration,45,menit,13:45,3,mon;thu
```

- Kolom wajib: `title`, `category`, `type` (`check`, `count`, `duration`), `target`.
- `target` boleh kosong untuk `check`. `weight` default 1.
- `days` berupa rentang (`mon-fri`) , tanggal sekali jalan (YYYY-MM-DD), atau daftar dipisah `;`.
- Excel dengan regional Indonesia sering menyimpan CSV memakai `;`. Importer memakai `,` sebagai pemisah kolom dan membuang BOM UTF-8; berkas berpemisah `;` harus disimpan ulang sebagai koma, sedangkan `;` di dalam satu nilai (mis. `mon;thu`) dibiarkan utuh.
- Baris salah ditolak dengan nomor barisnya, dan ada pratinjau sebelum disimpan.

| Tabel | Isi | Aturan |
| --- | --- | --- |
| `template` | Task rutin dari CSV atau form | Bebas diedit |
| `task_harian` | Salinan template untuk satu tanggal | Edit template tidak mengubah riwayat |
| `event` | Task, waktu, jenis (progres, mulai, jeda, koreksi), nilai | Hanya ditambah |
| `setting` | Jam mulai hari, notifikasi | Satu nilai per kunci |

Undo adalah event koreksi bernilai negatif. Timer disimpan sebagai waktu mulai, sehingga tetap benar setelah aplikasi ditutup, dan dihitung maksimal sampai target.

## Arsitektur Rust dan egui

Logika dipisah dari tampilan: `core` tidak mengenal egui, sehingga bisa dites sendiri dan tema baru cukup menggambar ulang data yang sama.

![Diagram: Aksi diproses logic, layar hanya menggambar Snapshot (alur data dan thread)](images/chart-c1c7080d97375328.png)

+ App::ui · gambar papan dan meter
+ App::logic (highlighted) · proses aksi dan tray
+ core::snapshot · skor, pace, momentum
+ Ikon tray · tetap ada saat window hilang
+ store (SQLite) · tabel event
+ Thread penjadwal · jalan tanpa UI
+ Toast Windows · pengingat task
+ App::ui → App::logic: Action
+ App::logic → App::ui: Snapshot
+ App::logic ↔ core::snapshot: hitung
+ App::logic → store (SQLite): event
+ App::logic → Thread penjadwal: jadwal
+ Ikon tray → App::logic: bangunkan
+ Thread penjadwal → Toast Windows

```text
target-harian/
├─ crates/core    task, event, skor, pace, momentum, parser CSV
├─ crates/store   SQLite dan migrasi
└─ crates/app     eframe: layar, tray, notifikasi, penjadwal
```

```rust
pub enum Action {
    Check(TaskId), Add(TaskId, u32), Start(TaskId), Pause(TaskId), Undo(TaskId),
}

pub struct Snapshot {
    pub cards: Vec<Card>,   // kolom ditentukan status kartu
    pub score: f32,         // S
    pub expected: f32,      // E(t), garis pace
    pub momentum: f32,
    pub grade: Grade,
}

// Fungsi murni: waktu disuntikkan agar bisa dites
pub fn snapshot(tasks: &[Task], events: &[Event],
                prev_momentum: Option<f32>, now: NaiveDateTime) -> Snapshot;
```

Snapshot dihitung ulang hanya saat ada event, atau tiap detik selama timer jalan (`request_repaint_after`). Jangan membaca SQLite di setiap frame.

Tema bergaya game nanti dibuat sebagai `trait Skin` yang menerima `Snapshot`. Trait itu baru ditulis saat tema kedua benar-benar ada.

## Stack dan risiko teknis di Windows

Risiko terbesar ada pada perilaku saat window disembunyikan ke tray. Di [eframe 0.38.1](https://docs.rs/eframe/latest/eframe/trait.App.html), tampilan ditulis di `App::ui`. Pekerjaan latar ditaruh di `App::logic`, yang tetap dipanggil saat window tersembunyi jika ada `request_repaint`. Banyak tutorial lama masih memakai `App::update`.

| Kebutuhan | Crate |
| --- | --- |
| UI dan grafik | `eframe`, `egui_plot` (versi egui-nya harus sama) |
| Database | `rusqlite` dengan fitur `bundled` |
| CSV dan waktu | `csv`, `serde`, `chrono` |
| Tray dan notifikasi | `tray-icon`, `tauri-winrt-notification` |
| Dialog file dan folder data | `rfd`, `directories` |
| Satu instance dan autostart | `single-instance`, `auto-launch` |

| Risiko | Penanganan |
| --- | --- |
| Pengingat tidak muncul saat window tersembunyi | Thread penjadwal sendiri yang langsung mengirim toast |
| Klik tray tidak direspons | Buat ikon di thread utama; handler tray memanggil `ctx.request_repaint()`, lalu diproses di `logic` |
| Tombol tutup mematikan aplikasi | Kirim `CancelClose`, lalu sembunyikan window |
| Toast tanpa identitas aplikasi | Daftarkan AppUserModelID lewat installer; saat uji pakai ID PowerShell |
| Laptop sleep saat timer jalan | Deteksi lompatan waktu, lalu jeda otomatis |

## Urutan pengerjaan

Kerjakan dari logika ke tampilan. Tiap tahap selesai jika kriterianya terpenuhi.

- [ ] **M1, core:** tes lolos untuk contoh di atas (S = 58, E = 48, momentum 76)
- [ ] **M2, store dan CSV:** impor contoh CSV, tutup, buka lagi, data utuh
- [ ] **M3, papan:** tiga tipe task tercatat maksimal 2 klik, undo jalan
- [ ] **M4, meteran dan statistik:** angka tampil dari data nyata
- [ ] **M5, tray dan notifikasi:** pengingat muncul saat window tersembunyi
- [ ] **M6, pakai 7 hari:** catat yang mengganggu, baru pilih fitur v0.2

# Fitur v0.2 ke atas

Tema, poin dinamis, aturan timer, dan pelacakan aplikasi tidak mengubah rumus Progres, Pace, atau Momentum. Satu aturan lama harus diubah: membaca jendela aktif tidak bisa lagi khusus `Asian Strict`.

## Tema: tampilan dan cara main

Tema mengganti layar dan gerakan tangannya, sedangkan data dan skor tetap sama. Referensinya dipinjam di level mekanik; aset dan namanya dibuat sendiri.

| Tema (referensi) | Isi layar | Cara berinteraksi | Meteran tampil sebagai |
| --- | --- | --- | --- |
| Papan (bawaan) | Tiga kolom | Tombol pada kartu | Bar dan grade |
| Kalender slot (Persona) | Hari dibagi pagi, siang, sore, malam | Pilih aktivitas per slot; slot lewat terkunci | Atribut kategori naik bertingkat |
| Dek kartu (Slay the Spire) | Task hari ini jadi kartu di tangan | Seret kartu ke arena untuk mulai; tiap kartu memakan energi | Energi = sisa jam aktif |
| Kebun (Stardew Valley) | Tiap task rutin satu petak | Klik untuk menyiram (check-in); tahan untuk timer | Tanaman tumbuh mengikuti frekuensi; layu, tidak mati |
| Perburuan (Monster Hunter) | Task terbesar jadi monster | Check-in dan menit fokus menyerang | HP monster dan stamina |

Slot yang terkunci hanya aturan tampilan; task-nya tetap bisa dicatat lewat tab Jadwal. Semua tema tetap maksimal 2 klik dan punya pintasan keyboard.

```rust
pub trait Skin {
    fn show(&mut self, ui: &mut egui::Ui, snap: &Snapshot) -> Vec<Action>;
}
```

Tema hanya membaca `Snapshot` dan mengirim `Action`, jadi bisa diganti di tengah hari tanpa kehilangan apa pun. Buat Kalender slot lebih dulu: paling dekat dengan jadwal dan tidak butuh aset gambar.

## Poin dinamis

Poin naik karena rutin, karena bangkit setelah bolos, dan karena cepat. Poin dipakai untuk XP dan Toko Reward, tanpa memengaruhi Grade.

```latex
P = \text{round}\big(10 \cdot w \cdot r \cdot \min(2,\; C \cdot B \cdot T)\big)
```

| Faktor | Cara hitung | Rentang |
| --- | --- | --- |
| w | Bobot task | 1 – 3 |
| r | Rasio selesai | 0 – 1 |
| C (rutin) | 1 + 0,5 f | 1,0 – 1,5 |
| B (bangkit) | 1 + 0,25 × jadwal terlewat berturut-turut, maksimal 2 | 1,0 – 1,5 |
| T (cepat) | 1,1 bila selesai sebelum batas asli, dikali median ÷ durasi aktual | 1,0 – 1,32 |

f adalah frekuensi task itu: f baru = 0,8 f + 0,2 r, diperbarui tiap hari ia dijadwalkan. C dan B memakai keadaan sebelum hari ini.

Faktor median ÷ durasi hanya untuk task jumlah atau “sampai ditekan” yang memakai timer, setelah 5 riwayat. Nilainya dijepit 1,0 – 1,2, jadi lambat tidak dihukum. Durasi di bawah 25% median tidak diberi bonus.

- **Rutin dan cepat:** w 2, f 0,6, tepat waktu, 25 menit (median 30) menghasilkan 34 poin.
- **Bangkit:** w 2, f 0,4, terlewat 2 kali, tanpa bonus cepat menghasilkan 36 poin.

| Pola selama 60 hari (w 2, tanpa bonus cepat) | Total poin |
| --- | --- |
| Tiap hari | 1.750 |
| 6 dari 7 hari | 1.497 |
| Selang-seling | 896 |
| 1 dari 3 hari | 671 |

Bonus bangkit membuat kembali terasa bernilai, tetapi sengaja bolos tidak pernah menguntungkan. Karena dihitung dari log, poin juga berlaku surut ke riwayat lama.

## Aturan timer per task

Tiap task punya tiga pengaturan yang berdiri sendiri: kapan mulai, waktu mana yang dihitung, dan kapan selesai.

![Diagram: Jeda dan lanjut bisa berulang, Selesai hanya sekali (status timer per task)](images/chart-046986e69fa41df3.png)

+ Belum
+ Menghitung (highlighted)
+ Selesai
+ Jeda
+ Belum → Menghitung: tombol, jam, cocok
+ Menghitung → Selesai: target, jam, tombol
+ Menghitung → Jeda: jeda, idle, tak cocok, sleep
+ Jeda → Menghitung: lanjut atau cocok lagi
+ Jeda → Selesai: jam tercapai atau tombol

| Pengaturan | Pilihan | Perilaku |
| --- | --- | --- |
| Mulai | Tombol (bawaan) | Ditekan sendiri |
| Mulai | Jam tertentu | Mulai otomatis, disertai notifikasi |
| Mulai | Saat aplikasi cocok | Mulai begitu aplikasi atau tab target ada di depan |
| Hitung | Selalu | Semua waktu sejak mulai, kecuali dijeda |
| Hitung | Hanya saat cocok | Waktu di aplikasi atau tab target |
| Selesai | Target menit | r = menit ÷ target |
| Selesai | Sampai jam | Berhenti di `due_time`; r = menit ÷ target, target wajib |
| Selesai | Sampai ditekan | r = 1, atau menit ÷ target bila target diisi |

```rust
pub enum Start { Manual, At(NaiveTime), OnMatch }
pub enum Gate  { Always, While(Vec<Matcher>) }
pub enum Stop  { Target, Until, Manual }
pub struct TimerRule { start: Start, gate: Gate, stop: Stop, idle_min: u32 }
```

Nilai r selalu paling besar 1. Jeda yang ditekan sendiri hanya bisa dilanjutkan dengan tombol, sehingga aplikasi yang cocok tidak menimpanya.

## Hitung waktu per aplikasi atau tab

Untuk task yang mengaktifkannya, aplikasi membaca nama proses dan judul jendela terdepan sekali per detik. Judul jendela browser memuat judul tab aktif, jadi pelacakan tab bisa jalan tanpa ekstensi.

| Isi `allowed_apps` | Dihitung bila |
| --- | --- |
| `code.exe` | VS Code ada di depan |
| `zen.exe~YouTube` | Zen di depan dan judulnya memuat “YouTube” |
| `~Jurnal` | Jendela apa pun yang judulnya memuat “Jurnal” |

Beberapa pola dipisah `;`. Judul bukan alamat situs, jadi pencocokan URL yang tepat butuh ekstensi browser (v0.3).

| Situasi | Perilaku |
| --- | --- |
| Pindah jendela kurang dari 10 detik | Tidak dijeda, tetapi detik di luar tidak dihitung |
| Tanpa input lebih dari `idle_min` (bawaan 3 menit) | Jeda; isi 0 untuk menonton video |
| Dua task cocok dengan jendela yang sama | Satu saja: yang sedang jalan, lalu yang batasnya terdekat |
| Jendela Target Harian atau Mini-HUD di depan | Netral selama 10 detik |
| Layar terkunci atau laptop sleep | Segmen ditutup pada waktu terakhir terlihat |
| Aplikasi dari Microsoft Store | Bisa terbaca `ApplicationFrameHost.exe`; cocokkan lewat judul |

Pemantau berjalan di thread sendiri: `GetForegroundWindow`, `QueryFullProcessImageNameW`, `GetWindowTextW`, dan `GetLastInputInfo`. Yang disimpan hanya segmen (task, mulai, selesai), bukan judul jendela atau tangkapan layar.

## Aturan yang disesuaikan

Empat aturan di blueprint gabungan perlu diganti agar fitur di atas berjalan konsisten.

| Aturan lama | Masalah | Pengganti |
| --- | --- | --- |
| Akses jendela hanya untuk `Asian Strict` | Pelacakan aplikasi membutuhkannya di semua mode | Mengamati: semua mode, opt-in per task. Memblokir: `Asian Strict` saja |
| Momentum turun 2–15 poin per jam idle | Pada 5 poin per jam, nilai 100 habis dalam 20 jam | M = α S + (1 − α) M kemarin; α = 0,1 / 0,2 / 0,3 / 0,4. Sehari kosong: 80 menjadi 72 / 64 / 56 / 48 |
| Event `timer_tick` | Log cepat membengkak | Simpan segmen mulai dan selesai |
| `Shift Waktu` menggeser batas task | Bonus tepat waktu bisa dipancing | Bonus T selalu memakai batas asli |

## CSV dan urutan rilis

Kolom baru hanya `start`, `stop`, `count_when`, dan `idle_min`. Daftar `allowed_apps` dipakai untuk menghitung waktu sekaligus allowlist `Asian Strict`.

```csv
title,category,type,target,unit,due_time,weight,days,start,stop,count_when,allowed_apps,idle_min
Ngoding tugas,Akademik,duration,45,menit,,3,mon-fri,match,target,app,code.exe,3
Nonton kuliah,Akademik,duration,60,menit,21:00,2,tue;thu,19:00,until,app,zen.exe~YouTube,0
Rapikan kamar,Rumah,duration,,menit,,1,sat,manual,manual,always,,0
```

| Versi | Tambahan |
| --- | --- |
| v0.2 | Tiga pengaturan timer, pelacakan aplikasi dan judul tab |
| v0.3 | Poin dinamis, tema Kalender slot lalu tema lain, ekstensi browser |
| v0.4 | `Asian Strict` memakai pemantau yang sama untuk memblokir |

Karena pemantau masuk di v0.2, crate `windows` ikut build bawaan. Hanya overlay dan minimize yang tetap di balik feature `asian-strict`.
