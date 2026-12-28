# Log event sebagai sumber kebenaran

Skor, pace, dan momentum tidak disimpan; semuanya dihitung ulang dari tabel `event` yang hanya ditambah. Alasan: undo, hitung ulang berlaku surut, dan perubahan rumus tidak merusak riwayat. Menyimpan agregat harian akan memaksa migrasi data setiap kali rumus berubah, dan undo menjadi operasi tulis yang sulit diaudit.

**Considered Options**: kolom agregat per hari (lebih cepat dibaca, tetapi undo dan hitung ulang menjadi rumit); snapshot berkala (menghemat hitung, tetapi menambah sumber kebenaran kedua).

**Consequences**: aplikasi menghitung `Snapshot` saat muat dan setiap ada event; undo ditulis sebagai event koreksi bernilai negatif; tidak ada `timer_tick` per detik, timer disimpan sebagai segmen mulai–selesai.
