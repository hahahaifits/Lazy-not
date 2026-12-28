# Observasi jendela di semua mode, pemblokiran hanya di Asian Strict

Pemantau jendela depan dipakai untuk dua hal berbeda: mengamati (menghitung waktu saat aplikasi atau tab target terbuka) dan memblokir (mode `Asian Strict`). Keputusan: mengamati berjalan di semua mode sebagai opt-in per task mulai v0.2, sedangkan memblokir, overlay, dan minimize tetap di balik feature `asian-strict`.

**Considered Options**: membatasi pemantau ke `Asian Strict` saja (aturan blueprint gabungan lama). Ditolak karena pelacakan aplikasi v0.2 membutuhkannya di mode biasa, sehingga aturan lama hanya akan dilanggar.

**Consequences**: crate `windows` masuk build bawaan v0.2 (tidak lagi opsional); kode pemblokir tetap terisolasi di balik feature agar build normal tidak membawa overlay. Yang disimpan hanya segmen (task, mulai, selesai), bukan judul jendela atau tangkapan layar.
