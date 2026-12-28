# Dua peran: planner menilai, eksekusi menulis kode

Target Harian dikerjakan oleh dua AI dengan batas tegas: **planner** menulis brief dan verdict, **eksekusi** menulis kode dan laporan. Keduanya tidak menulis berkas peran lain.

**Considered Options**: satu AI yang merencanakan, menulis kode, dan menilai hasilnya sendiri (cepat, tetapi penilaian jadi bias karena penulis menilai pekerjaannya sendiri); planner sebagai model chat tanpa alat (tidak bisa membaca diff atau menjalankan verifikasi, jadi verdict hanya sekuat klaim laporan); planner berselang-seling di sesi yang sama (konteks bercampur dan sulit diaudit).

**Consequences**: kotak surat `docs/planner/STATE.md` menjadi satu-satunya penanda giliran; brief dan verdict adalah berkas berdiri sendiri (`PLAN-*`, `REVIEW-*`) sehingga bisa diaudit tanpa riwayat chat. Planner berjalan sebagai agen OpenCode (`.opencode/agents/planner.md`) karena butuh membaca repo dan menjalankan verifikasi baca-saja, tetapi izin edit-nya dibatasi `docs/planner/**`. Orkestrator `scripts/ai-loop.ps1` memanggil `opencode run --agent <peran>` dan memegang kenaikan `cycle`, sehingga loop berhenti sendiri saat `actor: owner`, `phase: done`, batas siklus, atau berkas `docs/planner/STOP`. Biayanya: satu bagian butuh dua sesi model, dan eksekusi wajib menunggu `REVIEW` PASS sebelum menandai bagian `✅`.
