# Arsitektur QuickSpace

[English](ARCHITECTURE.en.md) · [普通话](ARCHITECTURE.cmn.md) · [हिन्दी](ARCHITECTURE.hi.md) · [Español](ARCHITECTURE.es.md) · [العربية الفصحى](ARCHITECTURE.ar.md) · [Français](ARCHITECTURE.fr.md) · [বাংলা](ARCHITECTURE.bn.md) · [Português](ARCHITECTURE.pt.md) · [Bahasa Indonesia](ARCHITECTURE.id.md) · [اردو](ARCHITECTURE.ur.md) · [Русский](ARCHITECTURE.ru.md) · [Deutsch](ARCHITECTURE.de.md) · [日本語](ARCHITECTURE.ja.md) · [Naijá](ARCHITECTURE.pcm.md) · [مصرى](ARCHITECTURE.arz.md)

[QuickSpace README](../readme/README.id.md)

Target v1.0 adalah peluncur direktori lokal untuk Windows 11 x64. Pembatasan produk dan format data ditentukan di [spesifikasi proyek](SPEC.id.md). Bagian yang diterapkan tercantum di [peta jalan](ROADMAP.id.md).

## Batasan Aplikasi

| Lapisan | Tanggung jawab dan batasan |
|---|---|
| WebView2 dan Vite | Vite mengumpulkan HTML, CSS, JS, dan sumber daya lokal dari `src/` hingga `dist/`. WebView2 menampilkan rakitan yang tertanam. Hanya dalam mode pengembangan, jendela mengakses Vite secara loopback. |
| Antarmuka di Vanilla JS | Tata letak, dialog, filter, tab yang dipilih, fokus, kartu yang terlihat. Pencarian berfungsi berdasarkan data yang sudah dimuat. JS mendapatkan versinya melalui API Tauri resmi. |
| Rust dan Tauri 2 | Satu proses memiliki konfigurasi, jendela asli, baki, dan integrasi Windows. Kode peluncuran terletak di `src-tauri/src/main.rs`. Modul kecil dialokasikan saat diimplementasikan. |
| Batas IPC | Untuk setiap operasi ada tipe argumen dan hasil yang eksplisit. Rust memeriksa nilai, hubungan, dan jalur yang valid. Kesalahan tersebut berisi kode stabil dan pesan Rusia yang jelas. Pada langkah pertama, jendela `main` hanya memerlukan izin untuk membaca versinya. |

## Aliran data

Saat diluncurkan, jendela menerima cuplikan `{config, restored}` hingga `get_config`. Bendera pemulihan memungkinkan Anda memberi tahu pengguna. Modul `src/js/library.js` menampilkan tab dan memfilter snapshot ini di memori. `src/js/categories.js` memanggil `create_category` dan `edit_category`, lalu meminta snapshot saat ini. SortableJS meneruskan Rust daftar UUID yang diurutkan. Toko memeriksa kelengkapannya dalam transaksi yang sama, yang menjaga ketertiban. Menghapus kategori dan menghapus link ke kategori tersebut juga dilakukan dalam satu transaksi.

## Repositori skema v1

Isi tab sistem dihitung dari `favorite` dan `lastOpenedAt`. Menampilkan “Favorit” diatur ke `settings.showFavorites`, menampilkan “Terbaru” dan riwayat rekaman diatur ke `settings.showRecent`. Di profil baru, kedua nilai tersebut adalah `false`. Saat membaca skema sebelumnya v1, bidang yang hilang `showFavorites` diberi nilai `false`. Setelah berhasil dibuka di Explorer, `library.rs` memeriksa ulang apakah jalurnya cocok dengan pintasan dan mencatat waktu jika riwayat diaktifkan.

`availability.js` melalui `IntersectionObserver` kartu antrian yang masuk ke area gulir. Perintah `check_saved_folder` mengambil UUID dan mengembalikan jalur terverifikasi beserta hasilnya. Verifikasi metadata dilakukan setelah kunci penyimpanan dilepaskan. Hingga tiga pemeriksaan dijalankan secara bersamaan. Hasilnya digunakan kembali selama 30 detik dan diperbarui saat kartu ditampilkan lagi. Tidak ada pengatur waktu polling disk.

`cards.rs` menerima bidang pintasan yang dapat diedit melalui `save_card`. Pemeriksaan direktori dilakukan pada thread pekerja sebelum kunci penyimpanan diperoleh. Perbandingan jalur dan penulisan terjadi dalam satu transaksi. Frontend menampilkan peringatan dan mengirimkan konfirmasi terpisah untuk duplikat dan jalur yang tidak dapat dijangkau. ID, pesanan, dan waktu pembuatan kartu yang ada dipertahankan saat diedit.

`change_cards` menerima penghapusan, perubahan kategori, dan pertukaran UUID. Saat mengurutkan dalam suatu kategori, Rust hanya mengatur ulang posisi yang ditempatinya dalam urutan keseluruhan. Transfer direktori eksternal ke WebView membuka bentuk yang sama seperti entri manual dan pemilihan sistem. Penyortiran dalam grid dikendalikan oleh SortableJS dalam mode `forceFallback`. [Acara tarik Tauri](https://v2.tauri.app/reference/javascript/api/namespacewebview/#ondragdropevent).

`models.rs` membaca header `schemaVersion` sebelum menguraikan bidang, lalu memeriksa jenis, nilai, dan referensi. Versi 1 adalah skema data pertama yang dirilis. Ketika versi berikutnya tersedia, konversi dari v1 ditambahkan ke manajer `decode` dengan pengujian untuk memastikan bahwa data dari versi sebelumnya dipertahankan. Saat ini, versi numerik yang tidak diketahui berhenti memuat dan memulihkan di atas file ini.

`config.rs` mendapatkan direktori dari Tauri Path API. Setiap permintaan membaca data di thread pekerja. Mutex dari satu instance aplikasi mencakup siklus baca, modifikasi, periksa, dan tulis. Setelah validasi, Rust menulis konfigurasi sebelumnya ke cadangan, lalu mengganti file utama. Untuk setiap penggantian, file sementara dibuat di direktori yang sama, `sync_all` dipanggil, lalu `persist`. Kesalahan dikembalikan ke kode panggilan sebelum operasi dilakukan. Jika kedua file rusak, keduanya disimpan untuk pemulihan manual.

## Integrasi Sistem Tahap 2

`main.rs` menghubungkan satu instance terlebih dahulu. Menjalankan kembali, item menu di `tray.rs` dan pengendali kunci di `shortcuts.rs` mengakses pengontrol yang sama di `window.rs`. Ini memperhitungkan ruang kerja, DPI, dan metode penempatan yang disimpan. Untuk mode Near Cursor, monitor ditentukan oleh pointer. Kombinasi yang disimpan dibaca dari konfigurasi, dan hasil registrasinya di Windows tersedia melalui `current_shortcut`.

Di `folders.rs`, perintah `pick_card_path` mengembalikan direktori atau jalur EXE yang dipilih dalam dialog sistem ke bentuk kartu. Saat membuka kartu yang disimpan, `open_saved_folder` mendapatkan jalurnya dari penyimpanan melalui UUID. Modul `targets.rs` memeriksa tipe target di thread pekerja. Direktori dibuka dengan tindakan Windows `explore`, tautan HTTP/HTTPS dengan tindakan `open`, program lokal dengan `Command::new` dengan path lengkap ke EXE dan tanpa argumen. Ketersediaan situs tidak diperiksa oleh permintaan jaringan. Dialog sistem dan editor kategori berhenti sejenak menyembunyikan jendela saat fokus hilang. Saat jendela ditampilkan, acara `launcher-shown` mengembalikan fokus ke pencarian. Perubahan ketinggian konten diteruskan dari `ResizeObserver` ke `window.rs`, yang ukurannya dibatasi oleh area aktif monitor.

## Solusi untuk langkah selanjutnya

- **Pengaturan dan perubahan sistem.** `settings.rs` membuat serial perubahan pengaturan bersama dengan registrasi kombinasi dan tombol autorun. Jika penyimpanan gagal, nilai sistem sebelumnya akan dipulihkan. `autostart.rs` menyetel mode `auto-launch` ke `CurrentUser`. Entri Jalankan dimiliki oleh pengguna saat ini bahkan dalam proses yang ditinggikan. Saat membaca, mematikan melalui pengelola tugas diperhitungkan. Uninstaller NSIS menghapus entri dari partisi HKCU yang sama.
- **Pertukaran konfigurasi.** `data.rs` menerima operasi dan jalur dipilih dalam dialog sistem. Sebelum mengonfirmasi impor, Rust memvalidasi file dan menyimpan status saat ini ke salinan cadangan. Sebelum penggantian, kondisi kunci diperiksa kembali. Parameter tab terakhir menerima UUID kategori pengguna, kunci tab terhitung, atau `null`.
- **Window.** Proses residen memisahkan menampilkan, menyembunyikan, dan keluar secara eksplisit. Posisi dihitung di wilayah kerja monitor aktif, dengan mempertimbangkan DPI. Saat ditampilkan, fokus kembali ke pencarian. Saat dialog atau pengeditan terbuka, persembunyian karena kehilangan fokus diblokir. Kami melihat peluncuran pertama, autorun tersembunyi diterapkan sesuai dengan pengaturan.
- **Penyimpanan.** Rust mendapatkan direktori data melalui Tauri Path API. `config.json` berisi `schemaVersion`, pengaturan, kategori, dan kartu dengan UUID dan urutan yang stabil. Kartu tanpa kategori memiliki `categoryId: null`. Semua, Favorit, dan Terbaru adalah penayangan terhitung. Riwayat pembukaan berasal dari `lastOpenedAt` setelah pembukaan berhasil.
- **Integritas.** Perubahan dilakukan melalui satu pemilik rekaman. Status yang divalidasi disimpan ke file sementara di sebelah file utama, kemudian file target diganti, dengan mempertimbangkan semantik penggantian pada Windows. `config.backup.json` terakhir yang valid disimpan. Byte yang rusak disimpan secara terpisah sebelum dipulihkan. Versi skema masa depan harus secara eksplisit memblokir penulisan. Impor diverifikasi dan salinannya disiapkan sebelum penggantian dikonfirmasi.
- **Kecepatan.** Periksa ketersediaan berdasarkan permintaan, batasi jumlah pemeriksaan simultan, buang hasil yang sudah ketinggalan zaman. Seret dan lepas elemen melalui SortableJS menggunakan urutan internal kartu. Folder eksternal datang melalui acara Tauri. Kedua jalur masukan diperiksa bersama di Windows.
- **Sumber daya dan distribusi.** Lucide disertakan dalam build lokal dengan ikon terpisah. Font sistem adalah Segoe UI. Paket targetnya adalah NSIS EXE x64, pengguna akhir membutuhkan WebView2. v1.0 tidak memiliki bagian server, halaman eksternal, telemetri, dan pembaruan otomatis.

Pencarian menggunakan string judul, jalur, dan kategori yang telah disiapkan. Kartu mempertahankan simpul DOM-nya di antara permintaan. Ketika konfigurasi berubah, antarmuka memperbarui indeks dan mengatur ulang cache node.

Penginstal NSIS untuk pengguna saat ini menyertakan paket WebView2 mandiri. Saat startup, `runtime.rs` pertama-tama memeriksa deteksi default WebView2. Jika bootloader tidak menemukan lingkungan terinstal dan jalur tidak ditentukan secara eksplisit, QuickSpace memeriksa direktori sistem Microsoft EdgeWebView di Program Files (x86) dan menentukan versi terbaru yang ditemukan untuk prosesnya. [Opsi Pemuat WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/webview2-idl).

Bahan referensi untuk pengembangan. [Pengaturan Vite](https://v2.tauri.app/start/frontend/vite/) · [Capabilities](https://v2.tauri.app/security/capabilities/) · [Persyaratan Windows](https://v2.tauri.app/start/prerequisites/).

## 1.2.0 · 2026-12-09

Rust dan antarmuka menggunakan katalog terjemahan lokal yang sama. Bahasa pilihan disimpan di `settings.language`.
