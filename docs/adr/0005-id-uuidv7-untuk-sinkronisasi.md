# ID UUIDv7 untuk data yang akan disinkronkan

Rencana pemakaian lintas perangkat dengan layanan cloud membuat ID harus unik tanpa koordinasi antar perangkat. Keputusan: `TaskId` dan `EventId` memakai UUIDv7 kanonik (teks 36 karakter), dibuat lokal saat data dibuat, dan tidak pernah diubah atau dipakai ulang.

**Considered Options**: `INTEGER` autoincrement (paling ringkas dan cepat, tetapi dua perangkat menghasilkan ID yang sama sehingga penggabungan harus menomori ulang atau memakai kunci gabungan perangkat+urutan); UUIDv4 (unik tanpa koordinasi, tetapi acak sehingga urutan waktu hilang dan indeks lebih tersebar).

**Consequences**: butuh crate `uuid` dengan fitur `v7` (dependensi baru, menunggu konfirmasi pemilik); kunci lebih besar daripada integer; urutan event dapat memakai ID karena UUIDv7 terurut waktu; desain sinkronisasi (konflik, auth, enkripsi) tetap terbuka di `ROADMAP.md` §9 dan belum masuk v0.1.
