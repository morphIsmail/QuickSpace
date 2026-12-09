# Sejarah perubahan

[English](CHANGELOG.en.md) · [普通话](CHANGELOG.cmn.md) · [हिन्दी](CHANGELOG.hi.md) · [Español](CHANGELOG.es.md) · [العربية الفصحى](CHANGELOG.ar.md) · [Français](CHANGELOG.fr.md) · [বাংলা](CHANGELOG.bn.md) · [Português](CHANGELOG.pt.md) · [Bahasa Indonesia](CHANGELOG.id.md) · [اردو](CHANGELOG.ur.md) · [Русский](CHANGELOG.ru.md) · [Deutsch](CHANGELOG.de.md) · [日本語](CHANGELOG.ja.md) · [Naijá](CHANGELOG.pcm.md) · [مصرى](CHANGELOG.arz.md)

[QuickSpace README](../docs/readme/README.id.md)

## 1.2.0 · 2026-12-09

Pilih salah satu dari 15 bahasa pada layar pertama penginstal. Bahasa Inggris dipilih secara default. Bahasa dapat diubah kemudian di pengaturan.

## Mengosongkan koleksi

- Di Pengaturan → Data, pilih «Kosongkan koleksi…» lalu konfirmasi. QuickSpace menyimpan ekspor JSON lengkap di subfolder `exports` dalam folder konfigurasi sebelum menghapus kartu dan kategori. Jika ekspor gagal, koleksi tetap utuh. Gunakan «Impor JSON…» untuk memulihkannya.

## 1.1.3

- Tab kategori dipindahkan ke baris berikutnya sepanjang lebar jendela. Ketika ketinggian maksimum tercapai, daftar akan bergulir secara vertikal bersama dengan kartu.
## 1.1.2

- Dalam formulir untuk folder dan pintasan, 20 ikon terlihat sekaligus. Ikon dan warna yang dipilih ditampilkan di pratinjau. Kartu dan kategori menggunakan satu set 24 warna siap pakai.
## 1.1.1

- Mengklik kanan tombol latar belakang dan peluncur tidak lagi membuka menu browser. Menu tindakan dengan pintasan tersedia di kartu, dan perintah pengeditan standar tersedia di bidang teks.

## 1.1.0

- Di samping menambahkan folder, sekarang ada tombol “Tambahkan Pintasan” untuk program dan situs web Windows lokal. Kartu ini mendukung kategori, favorit, riwayat, dan transfer koleksi melalui JSON.
## 1.0.2

- Di bagian “Data”, Anda dapat mengaktifkan tab “Favorit” secara terpisah. Di profil baru, kedua tab sistem disembunyikan, dan riwayat pembukaan dinonaktifkan. Saat memperbarui, pengaturan riwayat yang disimpan digunakan.

## 1.0.1

- Tombol "Buka folder di Explorer" dan perintah pembukaan direktori satu kali yang terkait telah dihapus dari panel atas.
## 1.0.0 - 8 Desember 2026

### Langkah 8: Bangun untuk Distribusi

- Menguji skala Windows asli 100%, 125%, 150% dan 200% pada monitor fisik. Jendela mempertahankan posisinya di tengah area kerja, pencarian dan pengaturan tersedia di keempat skala.
- Penginstal NSIS berbahasa Rusia untuk Windows x64 dengan paket WebView2 mandiri telah dikompilasi. Menambahkan instruksi pemasangan, pelepasan, dan perakitan.
- Pencarian dan peralihan tab pada koleksi besar telah dipercepat. String pencarian disiapkan ketika konfigurasi dimuat, dan kartu menggunakan kembali node DOM-nya.
- Memperbaiki startup dengan registrasi lingkungan sistem WebView2 yang sudah ketinggalan zaman. Autorun dengan benar menangani profil Windows yang bersih dan mendaftar untuk pengguna saat ini. Saat Anda menghapus instalasi aplikasi, Windows menghapus perintah startupnya.

### Tahap 7. Pengaturan dan integrasi dengan Windows

- Lima bagian pengaturan telah ditambahkan. Tema, geometri jendela, opasitas latar belakang, perilaku buka dan fokus, tab terakhir, dan kombinasi global dipertahankan. Jika ada konflik registrasi, kombinasi sebelumnya tetap berfungsi.
- Peluncuran pertama meminta Anda untuk mengaktifkan autorun. Dari baki Anda dapat membuka formulir penambahan, masuk ke pengaturan dan mengalihkan peluncuran bersama dengan Windows.
- Ekspor dan impor menggunakan dialog sistem. Sebelum penggantian, aplikasi memeriksa data dan membuat salinan cadangan. Menyetel ulang pengaturan akan menyimpan kategori, peta, dan riwayat.

### Tahap 6. Favorit, sejarah dan navigasi

- Menambahkan tab "Favorit" dan "Terbaru". Riwayat menyimpan hingga sepuluh pintasan yang berhasil dibuka. Anda dapat mematikan rekaman dan menghapus riwayat yang disimpan.
- Ubin, mode ringkas, dan daftar dengan jalur tersedia di pengaturan. Mode tampilan dipulihkan setelah startup.
- Kartu yang terlihat menerima indikator yang tidak tersedia setelah pemeriksaan latar belakang. Panah memindahkan fokus di sekitar grid sebenarnya, pintasan lokal membuka pencarian, kategori, menambahkan formulir dan pengaturan.

### Tahap 5. Manajemen kartu

- Menambahkan pintasan dari dialog sistem, menggunakan jalur yang dimasukkan dan menyeretnya dari Explorer. Formulir menawarkan nama folder, pilihan kategori, 20 ikon, palet dan warna khusus dengan pratinjau.
- Menu konteks memungkinkan Anda membuka direktori, menyalin jalur, mengganti kartu, memindahkannya ke kategori, atau menghapus pintasan. Repositori membedakan antara jalur duplikat, direktori yang tidak dapat diakses, dan file biasa.
- Urutan kartu dipertahankan setelah diseret. Penyortiran dalam suatu kategori mempertahankan posisi kartu yang tersisa dalam keseluruhan koleksi.

### Tahap 4. Antarmuka utama

- Menambahkan pencarian berdasarkan nama folder, jalur dan kategori, tab dengan label warna dan kotak kartu. Menghapus pencarian akan memulihkan tab yang dipilih.
- Di editor kategori Anda dapat mengubah nama, warna dan urutan tab. Setelah menghapus kategori, pintasannya tetap ada dalam koleksi.
- Kartu tersebut membuka direktori tersimpan di Explorer. Jika jalur tidak tersedia, jendela akan menampilkan pesan. Ketinggian jendela menyesuaikan dengan konten hingga 600 piksel logis, dan kisi panjang bergulir.

### Tahap 3. Model data

- Menambahkan model pengaturan, kategori dan kartu skema v1, memeriksa UUID, koneksi, urutan dan nilai. Memuat kartu yang disimpan tidak memerlukan akses ke drive dan folder jaringan yang ditentukan di jalurnya.
- Saat diluncurkan, antarmuka membaca konfigurasi melalui Rust. Menambahkan perintah pembuatan kategori yang diketik untuk tahap selanjutnya.
- Entri JSON menggunakan file sementara, penggantian atom, dan cadangan. Pemulihan mempertahankan dokumen asli yang rusak.

### Tahap 2. Integrasi sistem

- Jendela tanpa bingkai terbuka di area kerja monitor aktif. Visibilitas pengalih baki dan kunci global. Memulai ulang akan mengaktifkan instance yang ada.
- Jika Windows menolak kombinasi default, Anda dapat memilih kombinasi lain untuk sesi saat ini. Registrasi baru mendahului rilis yang sebelumnya.
- Dialog pemilihan asli membuka direktori di Explorer. Saat pengguna memilih folder, peluncur tetap terlihat. Perintah "Keluar" di baki mengakhiri proses.

### Tahap 1. Inisialisasi

- Menambahkan jendela dasar Tauri 2, halaman awal Rusia dalam HTML/CSS dan JavaScript Vanilla, logo lokal dan ikon Lucide.
- Konfigurasi Vite build, membaca versi dari Tauri dan memisahkan kebijakan keamanan untuk pengembangan dan frontend bawaan.
- Arsitektur, peta jalan delapan fase, instruksi pengembangan, dan log tinjauan telah disiapkan.
- Pada tanggal 6 Desember 2026, pada Windows 11 x64, peluncuran melalui Tauri dev, peluncuran independen rilis EXE dengan Vite dimatikan, penerimaan versi melalui IPC dan penutupan jendela secara teratur diuji.
