DIAG
Bagian   : M1.2
Status   : hijau
Perintah : cargo check --workspace; cargo test --workspace; cargo test -p core; cargo clippy -p core --all-targets -- -D warnings; cargo fmt -p core -- --check
Hasil    : semua exit 0. core: blueprint_vector 5, csv_import 18, ids 5, invariants 11 = 39 tes; workspace hijau. clippy/fmt bersih.
Gagal    : tidak ada
Sebab    : perbaikan REWORK sudah masuk: physical_line() memakai Position::byte() sebagai jangkar dan menghitung CRLF/LF/CR sendiri.
Diubah   : docs/planner/DIAG-M1.2.md, docs/planner/STATE.md
Bukti    : tests/csv_import.rs:315 CRLF → vec![3]; :330 baris kosong LF/CRLF → vec![5]; :356 Blueprint CRLF → 6; :370 baris salah setelah nilai berkutip multi-baris; :387 duration target kosong/0. Semua assert_eq! persis, bukan >=.
Tambahan : cargo tree -p core -e normal = chrono 0.4.46, csv 1.4.0 (csv-core→memchr, itoa, ryu, serde_core), uuid 1.30.0 — sesuai P-CSV, tanpa egui/rusqlite/jaringan.
Catatan  : satu-satunya hit rg di import.rs adalah `use chrono::{NaiveDate, NaiveTime, Weekday}` (tipe, bukan baca jam); tidak ada SystemTime/Instant/Utc::now/std::fs/rusqlite/egui.
