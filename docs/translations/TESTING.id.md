# Memeriksa QuickSpace

[English](TESTING.en.md) · [普通话](TESTING.cmn.md) · [हिन्दी](TESTING.hi.md) · [Español](TESTING.es.md) · [العربية الفصحى](TESTING.ar.md) · [Français](TESTING.fr.md) · [বাংলা](TESTING.bn.md) · [Português](TESTING.pt.md) · [Bahasa Indonesia](TESTING.id.md) · [اردو](TESTING.ur.md) · [Русский](TESTING.ru.md) · [Deutsch](TESTING.de.md) · [日本語](TESTING.ja.md) · [Naijá](TESTING.pcm.md) · [مصرى](TESTING.arz.md)

[QuickSpace README](../readme/README.id.md)

### Versi 1.1.2 - ikon dan warna

Di WebView2 asli, kami memeriksa bahwa 20 ikon SVG terlihat saat membuka formulir, tidak ada pemilihan warna sistem, 24 contoh cocok di kedua formulir, dan pratinjau telah diperbarui. Folder dan kartu situs serta kartu kategori telah dibuat. Setelah restart, pembacaan ikon dan warna yang dipilih diperiksa. Saat Anda mengganti nama kartu dan kategori dengan warna khusus yang sama, kedua warna tersebut dipertahankan. Lulus semua 19 tes Rust.
### Versi 1.1.0 - program dan situs

Di WebView2 pada Windows, tombol “Tambahkan Pintasan” membuka formulir, dan “Pilih EXE…” membuka dialog pemilihan file sistem. Program pengujian dengan spasi dan nama Sirilik dipilih darinya. Mengklik pada kartu yang disimpan meluncurkan program, yang dikonfirmasi oleh file kontrol yang dibuatnya. Di kartu kedua, alamat HTTP dimasukkan secara manual. Setelah diklik, server pengujian menerima permintaan dari browser dengan kasus jalur dan parameter yang diharapkan. Menyelesaikan 19 tes Rust, termasuk memeriksa format target dan membaca kartu lama.
## Tahap 1 - prosedur pemeriksaan di Windows

1. Di direktori kerja yang bersih dengan sumber, jalankan `npm.cmd ci`. Centang `node -v`, `cargo -V`, `rustc -Vv` dan `npm.cmd run tauri -- info`. Arsitektur targetnya adalah x86_64 MSVC.
2. Jalankan `npm.cmd run build`. Periksa `dist/index.html` dan JS/CSS lokal. Peluncuran `npm.cmd run dev` harus memiliki alamat yang sama dengan `build.devUrl`.
3. Jalankan `npm.cmd run tauri -- dev`. Tunggu jendela QuickSpace, baca pesan “Folder favorit Anda selalu tersedia” dan versi 1.0.0. Pemetaan versi memeriksa panggilan dari JS melalui IPC yang diizinkan. Tutup jendela dan tunggu hingga Vite berhenti. (RU: «Ваши любимые папки всегда под рукой»)
4. Jalankan `npm.cmd run tauri -- build --no-bundle`. Jalankan `src-tauri/target/release/quickspace.exe` ketika server dev dihentikan. Periksa teks, ikon, versi, dan penutupan proses normal yang sama.
5. Periksa apakah [`SPEC.md`](../../translations/SPEC.id.md) dan [`docs/SPEC.md`](SPEC.id.md) cocok menggunakan SHA-256. Catat versi, pengamatan, dan kesalahan dalam log di bawah.

## Matriks untuk langkah selanjutnya

| Tahapan | Cek |
|---|---|
| 2, 7 | Peluncuran pertama dan berulang, satu contoh, menampilkan dan menyembunyikan dari baki dan menggunakan kunci global, menangani konflik, membuka Explorer, kehilangan fokus, bekerja dengan dialog modal, keluar secara eksplisit. |
| 3 | Tes otomatis Rust untuk model, validasi, migrasi, versi tidak diketahui, pembacaan pertama dan kedua, penulisan yang bersaing, kegagalan penulisan, pemulihan dari salinan, dan penyimpanan dokumen asli yang rusak. Periksa di direktori sementara. |
| 4, 5 | CRUD kategori dan kartu, pembatalan tautan kategori, urutan saat restart, drag and drop internal dari explorer, pencarian lapangan dan restorasi tab. Tes otomatis operasi dasar dengan kartu. Pemilihan folder sistem, jalur manual, duplikat, pembatalan, kesalahan akses. Menghapus pintasan akan mempertahankan konten direktori pengujian. |
| 5, 6 | Folder lokal dengan spasi dan Cyrillic, drive eksternal, folder UNC tidak dapat diakses, responsif ketika perangkat terputus. Favorit, tiga jenis kartu, riwayat hingga 10 entri, penghapusan dan penonaktifan riwayat. Panah, Enter, Esc, Tab dan kombinasi §13 di dalam dan di luar kolom input. |
| 7 | Tema, opacity dan keterbacaan, menyimpan pengaturan setelah restart, autorun dengan persetujuan, reset. Impor dan ekspor melalui dialog sistem, pencadangan, pembatalan, dan file tidak valid. |
| 8 | Windows 11 x64 tanpa Node/Rust, menginstal dan menghapus NSIS, berjalan offline, banyak monitor, skala 100%, 125%, 150% dan 200%. Dengan 500 kartu, ukur tampilan jendela yang sudah berjalan (target ≤200 ms), pencarian (target ≤50 ms), peralihan tab, pemuatan latar belakang, dan memori. |

## Catatan pengujian

### Versi 1.1.3 - memindahkan tab kategori

Di jendela Windows asli, koleksi dengan kategori 1, 6, dan 60 diuji pada lebar 360 dan 720 piksel logis. Dalam pengujian dengan 60 kategori, tab masing-masing mengambil 31 dan 14 baris. Tidak ada luapan horizontal, termasuk judul panjang tanpa spasi. Dalam keenam kasus tersebut, mengklik tab terakhir akan memfilter kartu, sehingga baris bawah jendela tetap terlihat. Lulus semua 19 tes Rust.

### Versi 1.1.1 - menu konteks

Di jendela asli Windows, mengklik kanan latar belakang header tidak membuka menu. Mengklik kanan pada kartu membuka menunya, dan formulir pengeditan berhasil dipanggil. Di bidang pencarian, perintah "Salin" dan "Tempel" diperiksa melalui menu WebView2 standar dengan pembacaan clipboard dan nilai bidang akhir. “Simpan Sebagai” dan “Cetak” tidak ada di menu. Input suara ditampilkan di sub-item “Alat lainnya”. Semua 19 tes Rust lulus.

### Versi 1.0.2 - visibilitas tab sistem

Di profil Windows terpisah, kedua kotak centang tidak dicentang saat peluncuran pertama. Di bagian “Data”, keempat kombinasi pengaturan dicentang. Saat Anda menyembunyikan tab Favorit yang aktif, tab Semua dipilih. Setelah restart, pilihan pengguna dipulihkan. Konfigurasi lama tanpa kolom `showFavorites` dimuat dengan Favorit disembunyikan dan nilai `showRecent` disimpan. Lulus semua 18 tes Rust.

### Versi 1.0.1 - panel atas

Di jendela asli Windows dengan profil terpisah, urutan tombol bilah atas dicentang: tambahkan folder, kategori, pengaturan, sembunyikan. Upaya untuk memanggil perintah yang dihapus `choose_and_open_folder` melalui IPC ditolak. Kartu katalog sementara dibuat menggunakan formulir. Mengklik kartu akan membuka direktori yang sama di Explorer dan memperbarui riwayatnya. Semua 18 tes Rust lulus.

### 7–8 Desember 2026 – Tahap 8

Rilis ini dibuat menggunakan perintah `npm.cmd run tauri -- build --bundles nsis` pada x64 MSVC. Lulus uji build Vite, `cargo fmt`, dan 18 Rust dengan `--locked --offline`. Tes regresi baru memeriksa pembacaan cabang autorun yang hilang di profil Windows yang bersih.

| Periksa | Hasil terukur |
|---|---|
| Kunci pintas untuk 500 kartu | 15 tampilan jendela yang sudah berjalan. Dari tekan ke `IsWindowVisible` median 13,1 ms, maksimum 28,4 ms dengan target 200 ms. |
| Cari di WebView2 | 500 kartu, 10 kategori, 30 kueri dengan hasil 0, 1, 50, atau 500. Dari input event hingga perhitungan layout, maksimal 18,2 ms. Hingga frame berikutnya, median 10,0 ms, persentil ke-95 24,3 ms, maksimum 24,8 ms dengan target 50 ms. Ini adalah waktu hingga frame panggilan balik, tanpa mengukur keluaran piksel monitor. Sebelum melakukan cache node dan string pencarian, satu sampel mencapai 154,5 ms. |
| Perpindahan tab dan penggunaan sumber daya saat menganggur | 12 sakelar dengan perhitungan ulang tata letak, median 11,1 ms dan maksimum 14,1 ms. Setelah disembunyikan, gabungan tujuh proses QuickSpace dan WebView2 menggunakan memori pribadi 285,5 MiB dan waktu CPU 0,047 detik dalam 5 detik. Dalam proses ini, WebView2 menjalankan port uji diagnostik. |
| Menampilkan | Pada tiga tampilan fisik, pada 100%, jendela 720x600 muncul di tengah ruang kerja tampilan aplikasi aktif. Dengan koefisien WebView2 sebesar 1, 1,25, 1,5 dan 2, aksesibilitas garis bawah dan tidak adanya luapan horizontal diperiksa. |
| Drive yang dapat dihubungkan | Di Windows yang terisolasi, VHDX terpisah dibuat dengan volume NTFS dan file kontrol. Kartu tersebut membuka direktori Q: di Explorer. Setelah memutus volume, QuickSpace menampilkan pesan tidak tersedia. Setelah tersambung kembali, kartu yang sama membuka direktori lagi, isi file kontrol dipertahankan. Tidak ada media USB fisik yang digunakan dalam menjalankannya. |

Pemeriksaan pengumpulan dan pencarian dilakukan pada versi rilis dengan pengidentifikasi profil terpisah. Perbaikan selanjutnya berkaitan dengan inisialisasi WebView2 dan autorun. Untuk mengulangi pengukuran, siapkan 500 pintasan dalam 10 kategori di profil pengujian, ganti permintaan dengan awalan umum, kategori, satu nama, dan teks yang hilang dengan pembersihan garis. Ukur secara terpisah tampilan HWND dan respons WebView2.

Pemeriksaan §30 untuk tujuh langkah pertama diberikan di bawah ini. Tahap 2 mencakup hotkey dan jendela sistem, tahap 3 - simpan dan pulihkan, tahap 4-5 - kategori, kartu, dan seret dan lepas. Tahap 6 mencakup jalur UNC yang tidak dapat diakses, tahap 7 - pengaturan, impor, ekspor, dan login ke Windows.

**Instalasi dan penghapusan.** Di Windows Sandbox dengan Windows 11 Enterprise x64 (build 26100), jaringan dinonaktifkan, Node.js, Cargo, Rust, dan MSVC hilang dari PATH. NSIS terakhir menginstal aplikasi di `%LOCALAPPDATA%\QuickSpace`. Tanpa mengatur jalur lingkungan secara eksternal, WebView2 158.0.4370.61 dimuat. Menerima koleksi kosong dan tawaran autostart Rusia. Setelah mengklik “Enable” perintah startup telah didaftarkan di HKCU. Mem-boot ulang Windows tamu dan masuk kembali meluncurkan EXE yang diinstal dengan `--autostart` dengan jendela tersembunyi. Restart menunjukkan contoh yang berfungsi. Setelah keluar melalui baki dan menghapus secara diam-diam, EXE, uninstaller, entri program yang diinstal, perintah autorun, dan pintasan menu Start menghilang. SHA-256 dari file konfigurasi tetap sama, file kontrol pada volume yang dipasang tetap dipertahankan.

**Koreksi berdasarkan hasil proses.** Pada gambar Sandbox asli, pendaftaran WebView2 menunjukkan versi 157 hilang padahal ada file versi 158. Awalnya, jendelanya tidak terbuka. Pencarian cadangan lingkungan sistem memungkinkan aplikasi berjalan pada gambar yang dibuat ulang. Pada upaya pertama untuk mengaktifkan autorun, tidak adanya nilai Run disalahartikan sebagai kegagalan. Pemrosesan kode HRESULT telah diperbaiki dan skrip diulangi dalam profil yang bersih. Menginstal Runtime dari awal pada mesin yang tidak memiliki WebView2 sama sekali tidak dikonfirmasi secara terpisah. Mencoba menghapus registrasi lama pada gambar pertama mengakibatkan kesalahan Pembaruan Microsoft Edge `0x80040902`; itu adalah gambar dengan file Runtime yang sudah ada sebelumnya.

**Artefak.** `QuickSpace_1.0.0_x64-setup.exe`, 300.951.473 byte. SHA-256 `1EEEF32CBDEB6D714316A6F8B605115F3AFE2694BBF563FC426FD5D24A5638C6`. Hasil pengecekan Authenticode adalah `NotSigned`.

**Penskalaan asli, 8 Desember 2026.** Pada monitor fisik DISPLAY1, empat skala sistem diatur secara berurutan. Dalam setiap mode, di atas jendela aktif lainnya, tombol pintas memanggil QuickSpace dengan koleksi 500 kartu yang terisolasi. Dimensi diperoleh melalui `GetWindowRect` dalam konteks Per-Monitor DPI Aware V2, DPI - melalui `GetDpiForWindow`.

| Skala Windows | DPI Jendela | Ukuran jendela dalam piksel fisik | Ukuran area WebView2 dalam piksel CSS |
|---|---:|---:|---:|
| 100% | 96 | 720 × 600 | 720 × 600 |
| 125% | 120 | 900 × 750 | 720 × 600 |
| 150% | 144 | 1080 × 900 | 720 × 600 |
| 200% | 192 | 1440 × 1200 | 720 × 600 |

Dalam semua mode, jendela terbuka di tengah area kerja tampilan yang dipilih. Seluruh garis bawah terlihat dan tidak ada luapan horizontal. Memasuki “Proyek 123” menyisakan satu kartu, kliring mengembalikan semua 500. Pengaturan dan tombol dialog tutup memproses klik. Setelah dijalankan, DISPLAY1 dikembalikan ke 100%. Membaca ulang pengaturan mengonfirmasi skala asli ketiga tampilan. Tahap 8 selesai. (RU: «Проект 123»)

### 7 Desember 2026 - tahap 7

Pada Windows 11 x64, 17 pengujian Rust (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), build Vite, dan build rilis Tauri telah diselesaikan. Dua pengujian baru memeriksa posisi kursor dan bagian atas ruang kerja pada zoom 150%, serta konten cadangan sebelum impor dikonfirmasi.

| Periksa | Hasil |
|---|---|
| Mengubah Tema, Opacity, Lebar, Tinggi dan Posisi di WebView2 | Tema tampilan berhasil diubah. Dengan lebar 640 dan tinggi maksimum 480 piksel logis, WebView mencapai lebar yang ditentukan dan memenuhi batasan tinggi. JSON yang dimuat berisi nilai yang dipilih. |
| Pendaftaran kombinasi dan konflik | Setel ke `Ctrl+Alt+F8`. Tes ini dilakukan `Ctrl+Alt+F9` terlebih dahulu melalui Windows. Upaya untuk mengganti menunjukkan kesalahan, tetapi kombinasi yang disimpan dan didaftarkan tetap `Ctrl+Alt+F8`. |
| Kesalahan ekspor, pembatalan dan impor | Dialog sistem untuk menyimpan dan memilih file, membatalkan pilihan dan membatalkan penggantian, kegagalan dengan versi skema data yang tidak diketahui dan konflik kunci untuk konfigurasi yang diimpor telah diperiksa. Hash dari file yang berfungsi dipertahankan jika terjadi kegagalan. |
| Setel ulang dan pemulihan | Penyetelan ulang mengembalikan lebar ke 720 dan kunci standar, mempertahankan UUID kartu. Membalikkan impor JSON yang diekspor memulihkan file asli byte demi byte. Salinan cadangan cocok dengan keadaan sesaat sebelum diimpor. Setelah restart, kategori yang dipilih dikembalikan. |
| Penjelajah dan baki | Direktori data build pengujian terbuka. Item baki membuka formulir penambahan dan pengaturan. Perintah "Keluar" menyelesaikan proses secara normal. |
| Peluncuran pertama dan masuk ke Windows | Di Windows Sandbox terpisah, EXE rilis reguler dicentang. Pada awalnya autorun dinonaktifkan. Mengklik Aktifkan membuat entri startup dengan jalur ke EXE dan argumen `--autostart`. Setelah me-reboot OS tamu dan masuk lagi, proses muncul di sesi pengguna dengan jendela tersembunyi. Memulai ulang menunjukkan jendela ini. Menonaktifkan autorun melalui menu baki asli menghapus entri Windows. |

Gambar tamu berisi file WebView2, namun aplikasi awalnya melaporkan bahwa Runtime hilang. Untuk memeriksanya, di profil tamu Anda secara eksplisit menunjukkan direktori mesin yang diinstal melalui `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`. Setelah verifikasi, Sandbox satu kali selesai. Pengujian desktop utama dilakukan dengan ID aplikasi dan koleksi pengujian terpisah.

### 7 Desember 2026 - tahap 6

Pada Windows 11 x64 kami menjalankan 15 tes Rust (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), build Vite, dan build EXE. Tes riwayat baru menguji batas sepuluh rekaman, membuka jalur yang disimpan satu kali, menonaktifkan rekaman, dan menghapus serta menyimpan kartu favorit. Rilis EXE memuat antarmuka bawaannya sendiri dan keluar secara normal melalui baki.

Skrip fungsional dijalankan di WebView2 dengan profil terpisah. Koleksi aslinya memiliki 14 kartu, termasuk direktori dengan Sirilik dan spasi, jalur dengan huruf drive yang hilang, dan sumber daya UNC yang tidak ada di `127.0.0.1`.

| Skenario | Hasil yang diamati |
|---|---|
| Tambahkan kartu ke favorit melalui menu, buka tab sistem, mulai ulang dan hapus centang. | Tab tersebut menunjukkan kartu yang sama. Kategori UUID dan ukuran koleksi dipertahankan. Menghapus centang akan mengembalikan status favorit yang kosong. |
| Buka jalur yang tidak dapat diakses, lalu pilih direktori yang ada menggunakan tombol Enter. Periksa tab dengan riwayat yang diselesaikan sebelumnya. | Kesalahan pembukaan ditampilkan di jendela dan waktu pembukaan jalur yang hilang dibiarkan kosong. Explorer membuka direktori yang dipilih. Setelah pembukaan berhasil, kartunya menjadi yang pertama dari daftar sepuluh kartu. |
| Nonaktifkan riwayat, hapus, buka kembali kartu dan mulai ulang EXE. Kemudian aktifkan perekaman riwayat. | Saat dinonaktifkan, tab tersebut menghilang. Tanggal pembukaan dibiarkan kosong setelah pembersihan dan pembukaan kembali. Setelah dinyalakan, muncul tab kosong. |
| Alihkan ubin ke mode ringkas dan daftar. Mulai ulang aplikasi. | Dalam mode ringkas, ukuran ikon adalah 18 piksel logis. Baris daftar menunjukkan jalur yang disimpan. Setelah restart, daftar tersebut dipulihkan. |
| Tampilkan kartu dengan huruf drive yang hilang dan direktori jaringan yang tidak dapat diakses. | Keduanya ditandai “Tidak Tersedia”. Penghapusan fisik drive USB dalam pengujian ini disimulasikan dengan huruf drive yang hilang. |
| Kirim pintasan dan tombol navigasi melalui protokol WebView2. | Memeriksa fokus pencarian, membuka formulir dan pengaturan, menavigasi tab dan kartu, Enter, Tab dan Esc. Dalam bentuk terbuka, kombinasi peralihan tab tidak mengubah konteks. |

Proses pertama mengungkapkan ketergantungan Enter pada aktivasi tombol standar di WebView2. Setelah memproses kunci secara eksplisit, proses kedua memverifikasi kesalahan pembukaan dan keberhasilan peluncuran Explorer.

### 7 Desember 2026 - tahap 5

Tim menjalankan 14 tes Rust pada Windows 11 x64, termasuk dua tes CRUD baru untuk operasi pintasan dan penyortiran. Perintah `npm.cmd run tauri -- build --no-bundle` membangun frontend Vite dan EXE mandiri. Untuk pengujian fungsional, EXE kedua digunakan dengan pengidentifikasi aplikasi terpisah dan direktori dengan spasi dan karakter Sirilik. Versi rilis normal juga memuat antarmuka ke WebView2 dan diselesaikan melalui baki.

| Skenario | Hasil |
|---|---|
| Masukkan jalur yang ada, pilih ikon dan warna, ubah nama. Tambahkan kembali jalur yang sama. | Namanya diganti dari jalurnya, pratinjaunya diperbarui. Kartu kedua muncul hanya setelah peringatan itu dikonfirmasi. |
| Di formulir, klik “Pilih folder…”, pilih subfolder di dialog sistem dan simpan. Kemudian klik pada kartu direktori induk. | Jalur dan nama yang dipilih muncul di formulir. Satu klik pada kartu yang disimpan membuka direktori yang benar di Explorer dan menyembunyikan peluncur. |
| Tampilkan jendela lagi dan seret folder ke dalamnya dengan mouse dari Explorer yang terbuka. | Formulir dibuka dengan jalur sebenarnya dan nama folder. Setelah menyimpan dan memulai ulang, pintasan ada di koleksi. |
| Seret kartu, lalu ulangi gerakan tersebut saat pencarian aktif. | Setelah transfer pertama, pesanan yang disimpan berubah. Urutan dipertahankan selama pencarian. Tes Rust secara terpisah menguji permutasi dalam kategori sambil mempertahankan posisi kartu yang tersisa. |
| Menggunakan menu konteks, salin jalur, pindahkan pintasan ke kategori, ubah jalur menjadi hilang, batalkan, lalu konfirmasikan penghapusan. Coba tambahkan file biasa. | Papan klip berisi jalur yang tepat. Perubahan kategori tetap ada. Jalur yang tidak dapat diakses memerlukan konfirmasi. Batalkan menyimpan kartu, konfirmasi menghapus label. File kontrol tetap berada di disk dengan konten aslinya. Untuk file biasa, formulir menunjukkan kesalahan. |

Saat membangun kembali, file ketergantungan yang belum dibongkar hilang dari cache sementara Cargo. Paket dipulihkan dari `Cargo.lock` yang ada di cache terpisah di bawah `src-tauri/target/`, setelah itu `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` diteruskan. Dalam pengujian dialog sistem Windows, AutomationId yang sama ditemukan untuk item daftar dan tombol. Pemeriksaan memilih tombol berdasarkan jenis kontrol dan mengonfirmasi kembalinya jalur ke WebView2.

### 7 Desember 2026 - tahap 4

Pada Windows 11 x64 lulus 12 tes Rust (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), Vite build dan EXE build melalui `tauri build --no-bundle`. Rilis normal EXE memuat antarmuka dan konfigurasi ke WebView2 dan keluar secara normal melalui baki.

Tes fungsional dilakukan pada perakitan dengan ID aplikasi terpisah. Untuk pengulangan, gunakan brankas terpisah dengan garis besar v1, dua kategori, dan dua kartu, masing-masing satu.

| Tindakan | Hasil yang diamati |
|---|---|
| Dari tab “Pekerjaan”, temukan “Arsip” berdasarkan nama, fragmen jalur `Photos` dan kategori “Istirahat”, mengubah huruf besar/kecil dan menambahkan spasi. Masukkan string yang tidak cocok, lalu hapus pencarian. (RU: «Архив», «Работа», «Отдых») | Untuk masing-masing dari tiga bidang, ditemukan kartu dari kategori berbeda. Jika tidak ada yang cocok, “Folder tidak ditemukan” ditampilkan. Setelah dibersihkan, kartu “Laporan” dari “Pekerjaan” terlihat kembali. (RU: «Отчёты», «Папки не найдены») |
| Buat kategori, ubah nama dan warnanya, seret kategori yang ada dengan penanda, lalu hapus kategori “Pekerjaan” dengan konfirmasi. Mulai ulang aplikasi. (RU: «Работа») | Warna yang disimpan dan pesanan sudah dicek. Untuk “Laporan” nilai `categoryId` menjadi `null`. Setelah restart, kedua kartu terlihat di “Semua”, dan kategori kosong menampilkan pesannya. |
| Buka kartu dengan jalur lokal yang hilang. | Sebuah pesan muncul di jendela yang menunjukkan bahwa direktori tidak tersedia. |
| Buka konfigurasi dengan 80 kartu dan 20 kategori. | Saat menampilkan fokus dalam pencarian, tinggi jendela adalah 600 piksel logis. Daftar kartu bergulir secara vertikal, tab bergulir secara horizontal. |

### 7 Desember 2026 - tahap 3

`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` menyelesaikan 11 tes. Semuanya lulus, termasuk tujuh tes penyimpanan baru. Kerusakan file, penulisan bersamaan, dan operasi pemblokiran dilakukan di direktori sementara yang terpisah.

| Skenario | Hasil |
|---|---|
| Mulai ulang | Setelah kategori dibuat, instance penyimpanan baru membaca UUID dan nama yang sama. Cadangan berisi konfigurasi sebelumnya. |
| Model dan versi | Kartu yang disimpan dengan jalur UNC yang tidak dapat diakses melewati siklus pembacaan dan serialisasi. Bidang yang tidak valid, tautan, dan UUID duplikat ditolak. Petugas operator membaca v1 dan menolak versi yang tidak diketahui, termasuk versi di atas rentang u32. |
| Pemulihan | Setelah file utama rusak, byte asli disimpan secara terpisah, dan data kerja dipulihkan dari salinan. Pemulihan tanpa adanya file utama juga telah diuji. Jika ada dua file yang rusak dan versi yang tidak didukung, perekaman akan diblokir. |
| Konflik dan kegagalan menulis | Setelah 12 kueri simultan, semua kategori dipertahankan dengan nomor seri berbeda. Memblokir penggantian file menggunakan alat Windows mengakibatkan kesalahan terstruktur. JSON asli dipertahankan, pemutaran ulang dilakukan setelah kunci dilepas. |
| Release EXE | Vite dan Tauri membuat lamarannya. Dengan dua peluncuran berturut-turut, WebView2 menerima skema v1 dengan nol folder dan kategori melalui IPC. Salinan cadangan ada, SHA-256 dari file utama cocok ketika dimulai ulang. Kedua proses keluar dari tray dengan kode 0. |

### 6–7 Desember 2026 – tahap 2

Pemeriksaan dilakukan pada Windows 11 x64 dengan WebView2. Salinan uji perakitan akhir dihentikan dari baki dengan perintah “Keluar”, kode keluar 0.

Pada tanggal 7 Desember, kami lulus kembali `cargo fmt --check`, empat pengujian unit, dan versi rilis Tauri. Untuk EXE yang dihasilkan, jendela awal, menerima versi melalui IPC, bersembunyi dengan tombol, ditampilkan dengan kunci global dan keluar dari baki diperiksa secara terpisah. SHA-256 dari file yang dipindai adalah `45E549F5281520947956DD04A1EC0BE2D1A958B52CEB0543369B3D4714038256`.

| Skenario | Pengamatan |
|---|---|
| Kunci global | Windows menolak pendaftaran Ctrl+Alt+Space bahkan ketika QuickSpace dihentikan. Ctrl+Alt+Shift+Space dipilih di antarmuka. Pintasan itu menampilkan dan menyembunyikan jendela. Upaya berulang kali untuk memilih kombinasi sibuk menyelamatkan kombinasi yang berfungsi. |
| Baki dan fokus | Menguji dua klik berturut-turut pada ikon sebenarnya di area notifikasi, perintah "Buka QuickSpace" dan "Keluar". Saat saya memindahkan fokus ke menu konteks, peluncurnya menghilang. Tidak ada tombol QuickSpace terpisah di antara tombol taskbar. |
| Siklus hidup | Diperiksa persembunyiannya dengan tombol, Esc dan permintaan penutupan sistem. EXE kedua keluar dengan kode 0 dan menampilkan jendela proses pertama. |
| Penjelajah dan dialog | Direktori "Periksa QuickSpace - Folder" dipilih dalam dialog sistem. Kecocokan jalur terbuka diperiksa melalui Windows Shell. Setelah dibuka, peluncurnya menghilang. Centang pembatalan dan kunci global selama pemilihan. Saat memasuki jalur yang hilang, Windows menampilkan pesan, peluncur tetap terlihat. (RU: «Проверка QuickSpace — папка») |
| Geometri | Pada tiga tampilan fisik 100%, jendela 720x360 muncul di tengah ruang kerja 1920x1032, 2560x1392, dan 1080x2512, termasuk koordinat negatif. Skala 125%, 150% dan 200% diverifikasi dengan uji perhitungan. Verifikasi WebView2 pada skala sistem ini tetap berada dalam matriks Tahap 8. |
| Tes otomatis Rust | Keempat pengujian tersebut meliputi pemusatan, batas ukuran, jalur tidak valid, dan membedakan antara direktori, file, dan jalur yang hilang. Perintah coba lagi adalah `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline` ketika cache sudah penuh. |

### 6 Desember 2026 - tahap 1

Lingkungan sumber - Windows 11 Education x64, build 26300, WebView2 Runtime 158.0.4370.61, sistem Node.js 21.7.3 dan npm 10.5.0. Vite 8.4.1 memerlukan Node.js `^20.19.0 || >=22.12.0`. Node.js 24.22.3 tersedia untuk pengembangan dari Codex runtime lokal. Saat saya pertama kali memeriksanya, pustaka Rust, MSVC, dan Windows SDK tidak ada di jalur standar.

| Periksa | Hasil |
|---|---|
| Integritas spesifikasi teknis | Kedua file memiliki SHA-256 `2B0D7F014BA366ECFE475F8580B09BBC4CC27033C65B2759C6C07BAB3E082764`. |
| Ketergantungan frontend | `npm ci` di bawah Node.js 24.22.3 dijalankan menggunakan file kunci. Proses pertama sistem `npm.cmd` memilih Node 21 dari direktorinya dan mengembalikan `EBADENGINE`. Untuk pengujian murni, npm CLI dijalankan melalui Node 24 yang kompatibel. |
| Membangun dan mengembangkan server | Vite 8.4.1 menyatukan HTML, CSS, JS dan SVG. Permintaan ke `/`, `/main.js`, `/styles/base.css`, dan `/assets/logo.svg` mengembalikan HTTP 200 pada `127.0.0.1:1420`. |
| Render peramban | Profil Edge terpisah menguji header Rusia, tampilan SVG dari Lucide, dan mode browser tanpa IPC. |
| Lingkungan asli | Visual Studio Build Tools 2022 (17.14.37906.3), MSVC 14.44 dan Windows SDK 10.0.26100.0 diinstal. Diuji x64 `kernel32.lib` dan `rc.exe`. `tauri info` final dikonfirmasi MSVC, WebView2, rustup 1.29.3, Rust/Cargo 1.100.1, target x64 MSVC dan versi yang disepakati Tauri. |
| Release EXE | `tauri build --no-bundle` keluar dengan kode 0. Menerima AMD64 PE berukuran 8.901.120 byte. Saat Vite dimatikan, jendela QuickSpace terbuka. WebView2 memuat `http://tauri.localhost`, menampilkan judul Rusia, logo lokal, ikon Lucide, dan “Versi 1.0.0” melalui IPC. Menutup jendela menghentikan proses dengan kode 0. |
| Modus pengembangan | `tauri dev` meluncurkan Vite dan men-debug EXE sendiri. Di jendela asli, sumber `http://127.0.0.1:1420`, teks, ikon, dan versi yang sama dicentang. Setelah shutdown normal, CLI keluar dengan kode 0. Port Vite dan port inspeksi WebView2 sementara menjadi bebas. |
| Target pengujian Rust | `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml` mengumpulkan target tes. Ada 0 pengujian unit dalam tahap inisialisasi. Pengujian model dan operasi akan muncul bersamaan dengan implementasi pada tahap 3 dan 5. |

JS API dan CLI Tauri 2.13.0 dan Lucide 1.88.0 diinstal. SortableJS akan diperlukan untuk langkah 5. Tauri 2.13.0 dan tauri-build 2.8.0 telah diperbaiki di Cargo.lock. Kedua peti menunjukkan minimum Rust 1.92. Rust dan Cargo 1.100.1 diinstal dengan profil minimal di direktori sementara. `cargo metadata --offline --locked --no-deps` mengonfirmasi versi, target biner, dan manifes aplikasi.

Kriteria tahap 1 telah terpenuhi. Pengujian instalasi pada Windows bersih dan matriks skenario sistem yang dihasilkan direncanakan pada tahap 8.

### Ulangi tes dengan alat sementara

Di mesin ini, di terminal Codex, Anda dapat memilih kembali lingkungan yang sama untuk proses PowerShell saat ini. Saat membersihkan direktori sementara sistem, gunakan instalasi Rust normal [README](../readme/README.id.md).

```powershell
$node24 = (Get-Command node.exe -All | Where-Object Source -like '*CodexPrimaryRuntime*' | Select-Object -First 1).Source
$rustTools = Join-Path $env:TEMP 'quickspace-stage1-rust-01a24c98'
$env:CARGO_HOME = Join-Path $rustTools 'cargo'
$env:RUSTUP_HOME = Join-Path $rustTools 'rustup'
$env:Path = (Join-Path $env:CARGO_HOME 'bin') + ';' + (Split-Path $node24) + ';' + $env:Path
$npmCli = Join-Path (Split-Path (Get-Command npm.cmd).Source) 'node_modules/npm/bin/npm-cli.js'
& $node24 $npmCli ci
& $node24 $npmCli run tauri -- dev
```

## 1.2.0 · 2026-12-09

Diuji di Windows 11. Penginstal memilih bahasa Inggris secara default. Peralihan ke 15 bahasa dan penyimpanan pilihan setelah aplikasi dimulai ulang telah diperiksa.
