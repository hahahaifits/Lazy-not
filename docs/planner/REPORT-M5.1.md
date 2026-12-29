REPORT
Bagian        : M5.1
Status        : sebagian (siklus 36: R1-R6, R9, R11 lulus REVIEW; R7/R8/R10 dikembalikan. Siklus 37: R-1..R-5 dikerjakan dan diuji, dinilai LULUS planner di siklus 39. Siklus 39: R-6 (Celah 97) dikerjakan dan diuji, dinilai LULUS planner di siklus 41. Siklus 41: R-7a..R-7c (Celah 100-102) dikerjakan dan diuji; verdict tetap milik planner. Bukti manual R10 belum ada, jadi M5.1 belum boleh ditutup)
Diubah        : `crates/app/Cargo.toml` (dependensi langsung `windows` 0.62.2, tepat lima fitur R1)
                `crates/app/src/tray.rs` (baru: ikon tray, window message-only, handler, parser ICO)
                `crates/app/src/autostart.rs` (baru: `is_enabled`/`value`/`set_enabled`/`disable` atas `HKCU\...\Run`)
                `crates/app/src/instance.rs` (baru: `lock_path`/`acquire`/`Instance`/`InstanceError` lewat `File::try_lock`)
                `crates/app/src/app.rs` (state `tray`/`tray_ready`/`hidden`/`quitting`/`close_handled`/`quit_requested`/`autostart`; `start`, `read_autostart`, `request_autostart`, `apply_autostart_request`, `request_quit`, `apply_quit_request`, `handle_window`, `window_bar`; `draw` menggambar bar window lebih dulu)
                `crates/app/src/main.rs` (kunci instance sebelum `run_native`; `start` memasang tray + membaca registry)
                `crates/app/src/lib.rs` (tiga modul baru)
                `crates/app/examples/tray_icon.rs` (baru: generator ICO sekali pakai)
                `crates/app/tests/lifecycle.rs`, `tests/autostart.rs`, `tests/instance.rs`, `tests/tray_icon.rs` (baru; tes M1-M4.2 tidak disentuh)
                `assets/icons/tray/target-harian.ico` (baru, 5430 byte, entri 16 px + 32 px)
                `docs/ICONS.md` (satu subbagian "Ikon tray")
                `docs/PROGRESS.md` (tutup M4.2, buka M5.1, baris kriteria autostart, Celah 78-84, catatan sesi)
                `Cargo.lock` (SATU baris: `"windows"` masuk daftar dependensi paket `app`; lihat Deviasi)
                `docs/planner/REPORT-M5.1.md`, `docs/planner/STATE.md`

Verifikasi    : Semua dijalankan pada working tree ini, 2026-12-29, rustc/cargo 1.101.0.
                `cargo check --workspace -j 1` -> 0
                `cargo test --workspace -j 1` -> 0, 170 tes (core 86 + store 37 + app 47; app naik dari 41 ke 47: +3 `lifecycle`, +1 `autostart`, +1 `instance`, +1 `tray_icon`), 0 gagal / 0 ignored
                `cargo test -p core` -> 0; `cargo test -p store` -> 0; `cargo test -p app` -> 0
                `cargo clippy --workspace --all-targets -j 1 -- -D warnings` -> 0
                `cargo fmt --all -- --check` -> 0
                `cargo build -p app` -> 0; `cargo build -p app --examples` -> 0
                `cargo tree -p app -e normal --depth 1` -> 7 baris (app + chrono, core, eframe, egui_extras, store, windows)
                `cargo tree -p app | rg -i "tray-icon|auto-launch|single-instance|notify-rust|tauri|wry|webview2"` -> 0
                `git diff --stat -- crates/core crates/store` -> kosong; `git diff --stat -- crates/store/src/schema.rs` -> kosong
                `git diff --stat -- assets/icons/solar` -> kosong; `assets/icons/solar/*.svg` -> 11; `Icon::ALL` tetap 12
                `rg "fn update\(" crates/app/src` -> 0; `rg "rusqlite" crates/app` -> 0
                `rg "UPDATE event|DELETE FROM event" crates -g "*/src/**"` -> 0
                `rg "debug_assert!\(" crates` -> 0. Catatan: `rg "debug_assert" crates` -> 2, keduanya KOMENTAR lama (`core/src/score.rs:28`, `core/src/day.rs:15`) yang justru menyatakan invarian itu bukan `debug_assert!`; tidak ada pemakaian makro
                `rg "#\[ignore" crates` -> 0
                `rg "panic!|unwrap\(|expect\(" crates/app/src/tray.rs crates/app/src/autostart.rs crates/app/src/instance.rs` -> 0
                `rg "unsafe" crates/app/src --glob "!tray.rs" --glob "!autostart.rs"` -> 0
                `rg "include_bytes!" crates/app/src/tray.rs` -> 1 (`assets/icons/tray/target-harian.ico`); modul tray tidak membaca berkas aset saat runtime
                `reg query "HKCU\Software\Microsoft\Windows\CurrentVersion\Run"` SEBELUM tes -> empat nilai milik pemilik (MyAutoHotkeyScript, MisterDownloadManager, Gemini, Argus); SESUDAH `cargo test -p app --test autostart` -> persis empat nilai yang sama, tanpa `TargetHarianSelfTest-<pid>` dan tanpa `TargetHarian`. Tulisan registry terbukti berhasil lalu terhapus
                `cargo run -p app` TIDAK dijalankan: lapisan izin alat shell menolak meluncurkan proses jendela (Celah 32 berlanjut, sama seperti M3.1-M4.2). Bukti jalur window memakai `eframe::App::logic`/`ui` tanpa jendela

Rincian implementasi:
                R1 `windows = { version = "0.62.2", features = ["Win32_Foundation", "Win32_UI_Shell",
                "Win32_UI_WindowsAndMessaging", "Win32_System_Registry", "Win32_System_LibraryLoader"] }`
                di `crates/app/Cargo.toml`, tanpa fitur lain. `WNDCLASSW` (dipakai `RegisterClassW`) di crate
                `windows` berada di balik fitur `Win32_Graphics_Gdi`, yang TIDAK saya tambahkan karena R1
                melarangnya; kode tetap kompilasi karena fitur itu sudah aktif secara transitif di graf build
                ini (`cargo tree -p app -e features -i windows` memuat `Win32_Graphics_Gdi` dari wgpu-hal).
                Ini ketergantungan pada penyatuan fitur: bila kelak tidak ada dependensi lain yang
                menyalakannya, `tray.rs` akan gagal kompilasi dan fitur itu harus ditambahkan dengan izin
                pemilik. Dicatat di Temuan.
                R2 `tray::install(ctx)` membuat window message-only sendiri (`RegisterClassW` +
                `CreateWindowExW` dengan induk `HWND_MESSAGE`), pesan callback dari `RegisterWindowMessageW`,
                tooltip "Target Harian", `NIM_ADD` sekali, lalu `NIM_SETVERSION` versi 4. `Tray::drop`
                mengirim `NIM_DELETE`, `DestroyIcon`, `DestroyWindow`, jadi tidak ada ikon hantu. Handler
                (`window_proc`) hanya memanggil `request_wake()` = `AtomicBool` + `ctx.request_repaint()`;
                tidak ada `Store`, data, `panic!`, atau `ShowWindow`. Ikon dimuat dari byte ter-embed
                (`include_bytes!`), entri terdekat `GetSystemMetrics(SM_CXSMICON)` (A-ICO). Setiap blok
                `unsafe` ada di `tray.rs`/`autostart.rs` dan diberi komentar `SAFETY:`.
                R3/R4 `handle_window` di `logic`: flag bangunkan dikosongkan di situ lalu `Visible(true)` +
                `Focus`; `close_requested()` benar dan belum ditangani -> `CancelClose` + `Visible(false)` +
                `hidden = true`. Penjaga `close_handled` membuat satu permintaan tutup ditangani sekali
                (A-CLOSE-STALE), dan direset hanya saat `close_requested()` kembali salah.
                R5 tombol "Keluar" (label teks + tooltip, tanpa emoji) memanggil `request_quit`, yang menandai
                `quitting` lalu mengirim `ViewportCommand::Close`; sesudah itu tutup tidak dibatalkan sehingga
                proses berhenti dan `Tray::drop` melepas ikon. Bar window digambar SEBELUM banner `failure`,
                jadi pass tanpa papan tetap punya jalan keluar.
                R6 `instance::acquire` memakai `std::fs::File::try_lock` atas `<database>.lock`
                (`lock_path` = `with_extension("lock")`). `main.rs` memanggilnya sebelum `run_native`; pada
                `AlreadyRunning` ia mencetak "Target Harian sudah berjalan." dan keluar tanpa window, tray,
                atau database. Berkas kunci tidak dihapus saat keluar.
                R7 `autostart` menulis `REG_SZ` berisi path executable BERKUTIP ke
                `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` dengan nama `TargetHarian`; `is_enabled`
                = `value(name)?.is_some()`, jadi satu jalur baca. UI: satu checkbox "Jalankan saat Windows
                menyala" + tooltip. Status dibaca SEKALI di `start`, ditulis saat diklik; galat -> kalimat
                Indonesia dan checkbox kembali ke isi registry. Tidak ada kunci `setting` baru.
                R8 `assets/icons/tray/target-harian.ico` (5430 byte) berisi dua entri 32-bit BMP 16 px dan
                32 px, diturunkan dari `assets/icons/solar/checklist-linear.svg` (tidak disunting) dengan
                `currentColor` diganti `#3B82F6` saat rasterisasi. Generator `crates/app/examples/tray_icon.rs`
                memakai `egui_extras::image::load_svg_bytes_with_size` + penulis ICO/BMP sendiri; tanpa
                dependensi baru, tanpa build script, tanpa alat konversi. Contoh DISIMPAN (keputusan agen):
                aset biner perlu bisa dibuat ulang, dan `cargo build -p app --examples` hijau. Asal-usul
                tercatat di `docs/ICONS.md` subbagian "Ikon tray". KOREKSI (Celah 91): klaim siklus 36 bahwa
                isi ikon "diperiksa dengan merender ICO ke PNG" TIDAK dapat diulang dari pohon kode dan
                karena itu dicabut. Pemeriksaan isi yang bisa dijalankan ada di bagian "Revisi REWORK
                (siklus 37)" R-1: `crates/app/tests/tray_icon.rs` mem-parse byte ICO/BMP sendiri dan
                memaku warna piksel paling opak entri 16 px.
                R9 (a) `tests/lifecycle.rs` menyuntikkan `ViewportEvent::Close` lewat `RawInput.viewports` ke
                satu pass `logic`+`ui` di `ctx.run_ui`, lalu membaca
                `FullOutput.viewport_output[&ViewportId::ROOT].commands`: pass tutup memuat `CancelClose` dan
                `Visible(false)` dan app tidak keluar; pass bangunkan (dengan permintaan tutup basi masih di
                input) memuat `Visible(true)` + `Focus` dan TIDAK memuat `Visible(false)`; pass tanpa tutup
                mengakhiri penanganan; tutup berikutnya menyembunyikan lagi. (b) sesudah `request_quit`,
                pass tutup tidak memuat `CancelClose` maupun `Visible(false)`. (c) `tests/autostart.rs`
                menulis/membaca/menghapus `TargetHarianSelfTest-<pid>` dengan penjaga `Drop`, plus asersi
                data = `"C:\Program Files\Target Harian\app.exe"` dan asersi akhir nilai tidak ada lagi.
                (d) `tests/instance.rs`: `acquire` pertama `Ok`, kedua `Err(AlreadyRunning)`, path lain `Ok`,
                dan path pertama bisa dikunci lagi setelah handle pertama dilepas. (e) `tests/tray_icon.rs`
                mem-parse ICO murni dan menuntut tepat entri 16 px dan 32 px. (f) jalur klik tray SUNGGUHAN
                (pesan Win32 -> handler) tidak diklaim lulus tes; itu R10.

Deviasi dari PLAN:
                1. R1 vs `Cargo.lock`. R1 menuntut `git diff -- Cargo.lock` kosong, tetapi R1 sendiri
                   mewajibkan `windows` menjadi dependensi LANGSUNG `app`, dan itu tidak mungkin tanpa satu
                   baris di entri paket `app` pada lock. Diff-nya persis:
                   `@@ -195,6 +195,7 @@ dependencies = [ "eframe", "egui_extras", "store", + "windows", ]`.
                   Tidak ada paket baru, tidak ada versi berubah, `windows` tetap 0.62.2 (sudah ada di lock
                   sebagai dependensi transitif sejak sebelum M5.1). Saya tidak menghentikan bagian ini
                   karena kedua klausa R1 saling bertentangan dan perubahan ini adalah akibat mekanis dari
                   klausa pertama; menghapusnya akan membuat build gagal. Dilaporkan apa adanya untuk
                   diputuskan planner.
                2. R2c menyebut jalur `failure` untuk kegagalan Win32. Kegagalan tray/autostart dikirim ke
                   `notice`, bukan `failure`: `failure` menggambar banner lalu `return` (papan hilang) dan
                   dikosongkan `publish_board` pada pass pertama, sehingga kalimat tray akan hilang sebelum
                   sempat tergambar atau menutupi seluruh jendela. `notice` adalah jalur kalimat Indonesia
                   yang sudah ada dan tidak menghalangi pemakaian, sesuai maksud R2c "aplikasi tetap hidup
                   dan tetap bisa dipakai TANPA ikon tray".
                3. R3 "tutup = sembunyi" diimplementasikan dengan satu syarat dari R2c: tutup hanya
                   menyembunyikan bila ikon tray benar-benar terpasang. Tanpa ikon, window tersembunyi tidak
                   punya jalan kembali (tidak ada di taskbar, dan peluncuran kedua ditolak kunci instance),
                   jadi tutup dibiarkan berjalan seperti aplikasi biasa. Tes R9a menandai ikon hadir lewat
                   seam `set_tray_ready(true)` (PLAN menyerahkan "bentuk seam tes" ke agen). Tes ketiga
                   `a_close_without_a_tray_lets_the_app_end` memaku perilaku tanpa tray.
                4. A-TRAY-THREAD: dipakai opsi PERTAMA, yaitu ikon ditambahkan di thread UI eframe lewat
                   window message-only buatan sendiri; tidak ada thread khusus dengan message loop sendiri.
                5. `autostart::value` ditambahkan di luar daftar R7 (`is_enabled`/`set_enabled`/`disable`)
                   supaya tes R9c bisa membuktikan data `REG_SZ` berisi path BERKUTIP, bukan hanya
                   keberadaan nilai; `is_enabled` kini turunan `value`, jadi tidak ada jalur baca kedua.

Temuan di luar lingkup:
                1. `WNDCLASSW`/`RegisterClassW` di crate `windows` 0.62.2 berada di balik fitur
                   `Win32_Graphics_Gdi`, yang tidak ada di daftar R1. Build ini lolos karena fitur itu aktif
                   transitif (wgpu-hal). Bila graf dependensi berubah, `tray.rs` gagal kompilasi dan fitur
                   itu perlu izin pemilik. Sudah dicatat di `docs/PROGRESS.md` "Temuan".
                2. Tanpa ikon tray, window yang disembunyikan tidak bisa dipulihkan; karena itu tutup tidak
                   menyembunyikan saat tray gagal (lihat Deviasi 3). Bila kelak tray dibuat bisa gagal
                   sesudah dipasang (mis. Explorer restart), jalur pemulihan belum ada.
                3. `cargo run -p app` masih tidak bisa dijalankan dari sesi ini (Celah 32), jadi seluruh
                   bukti window berasal dari `logic`/`ui` tanpa jendela; R10 menutup celah itu lewat pemilik.

Butuh keputusan pemilik:
                1. Jalankan bukti manual R10 di bawah dan tempel hasil per langkah. Tanpa itu M5.1 tetap
                   `▶` walau semua tes hijau (A-MANUAL).
                2. Putuskan Deviasi 1 (`Cargo.lock` satu baris) dan Deviasi 2/3 (`notice` dan syarat tray
                   pada tutup) — planner boleh menerima atau meminta REWORK.

R10. Bukti manual (pemilik; `AGENTS.md` §5 tidak menuntutnya)
                1. `cargo run -p app`. Bila backend bawaan gagal `STATUS_ACCESS_VIOLATION`, ulangi dengan
                   `WGPU_BACKEND=dx12` (Celah 32).
                2. Klik X. Harapan: window hilang, proses masih hidup, ikon tray "Target Harian" ada di
                   notification area.
                3. Klik ikon tray. Harapan: window kembali dan mendapat fokus.
                4. Klik X lagi. Harapan: window sembunyi lagi (bukan keluar).
                5. Jalankan `.exe` kedua (mis. `target\debug\app.exe`). Harapan: tidak ada window kedua,
                   proses kedua langsung keluar, dan konsolnya mencetak "Target Harian sudah berjalan."
                6. Centang "Jalankan saat Windows menyala", lalu
                   `reg query "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v TargetHarian`
                   -> harus ada `REG_SZ` berisi `"<path exe>"` BERKUTIP. Lepas centang, jalankan perintah
                   yang sama -> harus "Unable to find the specified registry key or value".
                7. Klik "Keluar". Harapan: proses berhenti dan ikon tray hilang (tidak ada ikon hantu).
                Tempel hasil apa adanya per langkah (lulus/gagal + pesan yang muncul).
Bukti R10       : pernyataan pemilik (7/7, 2026-12-29) DIBUKTIKAN ULANG oleh planner pada `app.exe`
                   sungguhan (bukan `cargo run`, bukan tes headless), skrip lepas di `%TEMP%`, keluaran mentah:
                   `nilai TargetHarian sebelum: "D:\Project_LazyNot\target\debug\app.exe"`
                   `langkah 1 LULUS` setelah WM_CLOSE: `proses_hidup=True visible=False`
                   `langkah 2 LULUS` setelah pesan tray (callback `TargetHarianTrayCallback`, lparam `0x0202`): `visible=True`
                   `langkah 3 LULUS` setelah WM_CLOSE kedua: `proses_hidup=True visible=False`
                   `langkah 4 LULUS` instance2 `exit=0 output='Target Harian sudah berjalan.'` dan jumlah jendela tetap 1
                   `langkah 6 LULUS` checkbox dimatikan -> `reg query` gagal (`ERROR: The system was unable to find the specified registry key or value.`)
                   `langkah 5 LULUS` checkbox dinyalakan -> `TargetHarian REG_SZ "D:\Project_LazyNot\target\debug\app.exe"`
                   `langkah 7 LULUS` tombol "Keluar" (UI Automation Invoke) -> `proses_keluar=True`
                   `nilai akhir=["D:\Project_LazyNot\target\debug\app.exe"] sisa proses app: 0` (registry kembali ke keadaan awal)
                   Batas: langkah 2 memakai pesan callback yang sama dengan yang dikirim shell (bukan klik tetikus
                   fisik); langkah 5-7 lewat UI Automation AccessKit, jadi jalur `window_bar` sungguhan. Ikon tray
                   "hilang" saat keluar tidak bisa difoto; yang terbukti proses berhenti dan `Shell_NotifyIcon`
                   `NIM_DELETE` berjalan di `Tray::drop` (jalur yang sama dengan tes).

Saran langkah berikut: planner/plan menulis `PLAN-M5.2.md` (penjadwal + toast, `Win32_UI_Notifications` +
                `Win32_Graphics_Gdi`); giliran executor menutup M5.1 (`✅`) dan membuka M5.2 (`▶`).

## Riwayat revisi REWORK

Tiga bagian revisi (siklus 37, 39, 41) dan perintah verifikasinya dipindah utuh ke `docs/progress/M5.1.md` bagian Arsip revisi REWORK. Sejak `AGENTS-PLAN.md` A6/A8 revisi ditulis ulang di tempat, bukan ditambahkan.
