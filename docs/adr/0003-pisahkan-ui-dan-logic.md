# Pisahkan App::ui dan App::logic di eframe 0.38.1

Tampilan ditulis di `App::ui`, sedangkan pemrosesan aksi, tray, dan penjadwal berjalan di `App::logic`. Alasan: window bisa disembunyikan ke tray, dan pekerjaan latar harus tetap dipanggil selama ada `request_repaint`; banyak tutorial lama memakai `App::update` yang mengikat semua pekerjaan ke frame tampilan.

**Considered Options**: `App::update` seperti contoh eframe pada umumnya. Ditolak karena logika ikut berhenti ketika window tidak digambar, sehingga pengingat dan timer tidak dapat diandalkan.

**Consequences**: `Action` masuk ke `App::logic` dan `Snapshot` keluar ke `App::ui`; tray memanggil `ctx.request_repaint()` agar `logic` bangun; akses SQLite tidak boleh terjadi di jalur gambar per frame.
