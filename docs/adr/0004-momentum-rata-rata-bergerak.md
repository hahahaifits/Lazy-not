# Momentum sebagai rata-rata bergerak, bukan penalti idle

Momentum hari ini dihitung sebagai `M = αS + (1−α)M` kemarin, dengan α bawaan 0,2. Alasan: aturan lama yang mengurangi 2–15 poin per jam idle membuat nilai 100 habis dalam 20 jam dan menghukum istirahat, padahal prinsip proyek adalah "gagal itu murah". Rata-rata bergerak membuat momentum naik hanya bila `S` melampaui momentum kemarin, sehingga angka kemarin menjadi target minimum hari ini.

**Considered Options**: penalti per jam idle (reaktif terhadap jam dinding, tetapi menghukum tidur dan istirahat); streak (mudah dipahami, tetapi hangus total dan melanggar prinsip).

**Consequences**: nilai α menjadi setelan (0,1 / 0,2 / 0,3 / 0,4); hari tanpa task tidak mengubah `M`; hari pertama `M = S`; perhitungan selalu berasal dari log event, sehingga berlaku surut untuk riwayat lama.
