PLAN
Bagian          : M1.1
Tujuan          : `crates/core` berisi tipe domain dan fungsi murni `snapshot()` yang menghitung S, E(t), pace, M, dan Grade, dan lulus vektor pukul 19:09 dari Blueprint.
Prasyarat       : `docs/planner/PAUSE-M1.1.md` (P1 nama paket, P2 dependensi). Jangan mulai sebelum pemilik menjawab. Jawaban selain rekomendasi → planner memperbarui PLAN ini dulu.
Boleh disentuh  : `crates/core/src/**`, `crates/core/Cargo.toml`, `Cargo.toml` (root: hanya `[workspace]` + `members`), `Cargo.lock` (dibuat cargo)
Di luar lingkup : `crates/store/**`, `crates/app/**`, parser CSV (M1.2), API undo & validasi urutan event (M1.3), skema SQLite, logika `day_start_hour`, alpha sebagai setelan, UI/egui/ikon/tray/toast, commit
Konteks         : Blueprint "Meteran dan statistik" (rumus dan contoh 19:09) + "Arsitektur Rust dan egui"; `AGENTS.md` §2 dan §3.2; ADR-0001 (event sumber kebenaran), ADR-0004 (M, alpha 0,2, hari kosong, hari pertama), ADR-0005 (UUIDv7); `GLOSSARY.md` untuk nama baku. Skor hanya f32 hasil hitung, tidak ada kolom agregat.
                  Rumus acuan: `r_i = min(capaian_i / target_i, 1)`; `S = 100 * sum(w_i r_i) / sum(w_i)`; `e_i = clamp((now - (due_i - d_i)) / d_i, 0, 1)` dengan `d_i` = target menit untuk Duration dan 30 menit untuk Check/Count, task tanpa `due_time` bergerak linear 08:00–22:00; `E = 100 * sum(w_i e_i) / sum(w_i)`; pace `= S - E`; `M = alpha*S + (1-alpha)*M_kemarin`, alpha = 0,2; Grade `S >= 95`, `A >= 85`, `B >= 70`, `C >= 40`, selain itu `D`.

Selesai bila    :
- `Cargo.toml` root adalah workspace (`resolver = "2"`, `members = ["crates/core"]`); `cargo check --workspace` hijau dari root repo.
- Tipe publik ada: `TaskId`, `EventId` (newtype UUIDv7 kanonik 36 karakter), `Task`, `TaskKind{Check,Count,Duration}`, `Event`, `EventKind`, `Snapshot`, `Card`, `CardStatus{Todo,Running,Done}`, `Action{Check,Add,Start,Pause,Undo}`, `Grade{S,A,B,C,D}` (nama kode Inggris sesuai `AGENTS.md` §7).
- `pub fn snapshot(tasks: &[Task], events: &[Event], prev_momentum: Option<f32>, now: NaiveDateTime) -> Snapshot`; `Snapshot { cards, score, expected, momentum, grade }` sesuai Blueprint.
- `crates/core/src/**` tidak membaca jam sistem: tidak ada `SystemTime::now`, `Instant::now`, `Local::now`, `Utc::now` (grep 0 hasil). ID dibuat dari masukan yang disuntikkan (milidetik + entropy), bukan dari jam.
- Tes `blueprint_19_09`: Olahraga (w 2, Duration target 20, due 06:50, capaian 20) + Baca jurnal (w 3, Count target 10, due 19:30, capaian 5) + Rapikan meja (w 1, Check, due 21:00, capaian 0), `now` 2026-12-28 19:09:00, prev 80 → score 58,333 ±0,01, expected 48,333 ±0,01, pace 10,000 ±0,01, grade `C`, momentum 75,667 ±0,01 (dibulatkan: 58 / 48 / +10 / C / 76).
- Tes `first_day_momentum_is_score`: `prev_momentum = None` → `momentum == score`.
- Tes `empty_day_keeps_momentum`: `tasks` kosong + prev `Some(80,0)` → `momentum == 80,0`, `score == 0`, tanpa panic; prev `None` → `momentum == 0`.
- Tes jepit dan invarian: capaian 30 pada target 20 → `r = 1`; menit timer dijepit ke target; `weight = 0` dan `target = 0` untuk Count/Duration memicu panik berpesan (bukan `debug_assert!`, tetap hidup di build rilis).
- Tes `e_i`: task tanpa `due_time` → `e = 0,5` pada 15:00; task dengan `due_time` memakai `d_i` di atas dan hasilnya dijepit 0–1.
- Tes ID: dua ID berbeda, panjang 36, digit versi `7`, urut saat milidetik naik.
- Tes ditulis sebelum implementasi (AGENTS §4); REPORT menyatakan urutannya.
- `cargo test -p core` dan `cargo test --workspace` hijau; `DIAG-M1.1.md` ditulis fixer.

Verifikasi      : `cargo test -p core` → hijau; `cargo check --workspace` → hijau; `cargo test --workspace` → hijau (AGENTS.md §5)

ASUMSI          :
- A0: root `Cargo.toml` dan `Cargo.lock` ikut disentuh walau lingkup di `docs/PROGRESS.md` hanya menyebut `crates/core/**`, karena `cargo check --workspace` (§5) menuntut workspace. Hanya `crates/core` yang dibuat; `store`/`app` belum.
- A1: `snapshot()` menilai tepat slice `tasks` yang diberikan; pemilihan "hari ini" (batas 04:00) milik store/app, bukan core.
- A2: `score`/`expected`/`momentum` disimpan f32 tanpa pembulatan; pembulatan tampilan milik HUD (M4.1), tes memakai toleransi 0,01.
- A3: alpha 0,2 berupa konstanta di M1.1; menjadi setelan bersama tabel `setting` (M2.1), di luar lingkup.
- A4: `EventKind` M1.1 = `Progress(i64)` (negatif berarti koreksi), `Start`, `Pause` bertimestamp; `capaian` = progres bersih + menit segmen, dijepit 0..target. Semantik undo, urutan, dan penolakan event ganda adalah M1.3.
- A5: `Card` hanya membawa data untuk M3.1 (task_id, judul, kategori, tipe, target, capaian, rasio, status, penanda telat) tanpa tipe egui dan tanpa teks label; label "Belum/Jalan/Selesai" dipetakan UI di M3.1 dari `CardStatus`.
- A6: nama API crate `uuid` untuk membentuk UUIDv7 dari (milidetik, entropy) perlu dicek di dokumentasi versi terpasang; jangan dikarang.

Boleh diputuskan agent: nama modul/berkas di dalam `crates/core/src`, derive trait (`Debug`, `Clone`, `Copy`, `PartialEq`), edition Cargo (2021 atau 2024, konsisten satu workspace), pilihan `panic!` atau `Result` untuk invarian. Selain itu → berhenti dan tanya.
