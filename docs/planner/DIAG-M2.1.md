DIAG
Bagian   : M2.1
Status   : hijau
Perintah : cargo check --workspace; cargo test --workspace; cargo test -p core; cargo test -p store;
           cargo clippy --workspace --all-targets -- -D warnings; cargo fmt --all -- --check;
           cargo tree -p store -e normal; rg (jam, rusqlite di core, panic/unwrap/expect, &mut Event,
           UPDATE event/DELETE FROM event, #[ignore])
Hasil    : seluruh perintah exit 0. check 0.10s; test --workspace 12 target, 0 gagal — core 53
           (0+9+5+18+5+5+11, termasuk 5 `id_text`) dan store 11 (4 `schema` + 7 `data`); clippy 0;
           fmt 0; tree: store → chrono 0.4.46, core, rusqlite 0.37.0 (libsqlite3-sys 0.35.0).
           `uuid`/`csv` hanya transitif lewat `core`, bukan dependensi langsung store.
Gagal    : tidak ada
Sebab    : tidak ada
Bukti    : `crates/store/src/schema.rs:65,67` dua trigger `RAISE(ABORT, 'event is append-only')`;
           `rg` jam/`std::time` di `crates/store/src` 0; `rg rusqlite crates/core` 0;
           `rg panic!|unwrap()|expect(` di `crates/store/src` 0; `#[ignore]` 0 di seluruh `crates/`;
           core hanya bertambah `IdParseError` + `impl FromStr` di `id.rs` dan ekspornya di `lib.rs`
           (46 +2 baris, tanpa perubahan lain); 48 tes core lama hijau tanpa diubah.
Diubah   : tidak ada kode (hanya DIAG dan STATE)
