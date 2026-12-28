# Target Harian

Papan to-do harian untuk satu pengguna di Windows: aksi pada kartu menjadi skor, dan skor menjadi umpan balik. Data tinggal di perangkat.

## Language

### Alur kerja

**template**:
Task rutin dari CSV atau form yang menjadi sumber **task_harian** pada tanggal-tanggalnya.
_Avoid_: task, rutinitas, jadwal

**task_harian**:
Salinan **template** untuk satu **Hari**; riwayatnya tetap walau template diedit.
_Avoid_: instance, occurrence, task

**event**:
Catatan satu kejadian pada **task_harian** — progres, mulai, jeda, atau **koreksi** — dengan waktu dan nilai; hanya ditambah.
_Avoid_: log, record, history

**koreksi**:
**event** bernilai negatif yang membatalkan efek event sebelumnya; dasar undo.
_Avoid_: delete, revert, batal

**segmen**:
Rentang mulai–selesai saat timer sebuah **task_harian** berjalan.
_Avoid_: interval, tick, sesi

**Hari**:
Periode yang dimulai pada `day_start_hour` (bawaan 04:00), bukan tengah malam.
_Avoid_: tanggal, hari kalender

### Skor

**Progres (S)**:
Skor 0–100 hari ini dari rasio selesai tiap **task_harian** dikali bobotnya.
_Avoid_: progress, skor total

**Pace**:
Selisih **Progres** dengan posisi yang seharusnya pada jam sekarang; positif berarti di depan.
_Avoid_: kecepatan, delta

**Momentum (M)**:
Nilai 0–100 yang bergerak menuju **Progres** hari ini dan turun pelan; menjadi target minimum hari ini.
_Avoid_: streak, energi

**Grade**:
Huruf mutu harian yang diturunkan dari **Progres** (S, A, B, C, D).
_Avoid_: nilai, rank

### Tampilan

**Snapshot**:
Hasil hitung satu saat: daftar **Card**, **Progres**, **Pace**, **Momentum**, dan **Grade**.
_Avoid_: state, view model, state aplikasi

**Action**:
Permintaan pengguna yang mengubah data: cek, tambah, mulai, jeda, undo.
_Avoid_: command, request, aksi UI

**Card**:
Tampilan satu **task_harian** di papan; statusnya menentukan kolom.
_Avoid_: item, kartu tugas

**Skin**:
Lapisan tampilan yang menggambar **Snapshot** dan mengirim **Action**; tema Kalender slot adalah yang pertama direncanakan.
_Avoid_: theme, tampilan
