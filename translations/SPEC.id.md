# Spesifikasi teknis - QuickSpace v1.0

[English](SPEC.en.md) · [普通话](SPEC.cmn.md) · [हिन्दी](SPEC.hi.md) · [Español](SPEC.es.md) · [العربية الفصحى](SPEC.ar.md) · [Français](SPEC.fr.md) · [বাংলা](SPEC.bn.md) · [Português](SPEC.pt.md) · [Bahasa Indonesia](SPEC.id.md) · [اردو](SPEC.ur.md) · [Русский](SPEC.ru.md) · [Deutsch](SPEC.de.md) · [日本語](SPEC.ja.md) · [Naijá](SPEC.pcm.md) · [مصرى](SPEC.arz.md)

[QuickSpace README](../docs/readme/README.id.md)

## 1. Informasi umum

**Nama:** QuickSpace  
**Versi:** 1.0.0  
**Jenis Produk:** Aplikasi Desktop  
**Sistem operasi:** Windows 11, x64  
**Bahasa antarmuka:** Pilih salah satu dari 15 bahasa pada layar pertama penginstal. Bahasa Inggris dipilih secara default. Bahasa dapat diubah kemudian di pengaturan.  
**Lisensi:** MIT. Teks lengkapnya ada di file root [`LICENSE.txt`](../LICENSE.txt).

QuickSpace adalah aplikasi desktop ringan untuk mengatur dan mengakses folder komputer lokal dengan cepat melalui peluncur pop-up visual.

Aplikasi ini memungkinkan Anda membuat kartu folder, menetapkan nama arbitrer, mendistribusikannya ke dalam kategori, dan membukanya di Windows Explorer standar.

QuickSpace bukan pengelola file dan tidak menggantikan Windows Explorer.

### Prinsip dasar

- Minimalisme.
- Kecepatan tinggi.
- Kemudahan penggunaan.
- Antarmuka modern.
- Konsumsi sumber daya yang rendah.
- Pekerjaan yang sepenuhnya lokal.
- Tidak diperlukan koneksi internet.
- Kurangnya registrasi dan otorisasi.
- Keamanan data pengguna.
- Kemungkinan perluasan fungsionalitas lebih lanjut.

---

## 2. Tumpukan teknologi

Gunakan teknologi berikut:

| Teknologi | Tujuan |
|---|---|
| Tauri 2.x | Dasar dari aplikasi desktop |
| Rust | Backend dan interaksi dengan Windows |
| HTML5 | Penandaan antarmuka |
| CSS3 | Gaya antarmuka |
| Vanilla JavaScript | Logika klien |
| Vite | Lingkungan pengembangan dan pembangunan frontend |
| JSON | Penyimpanan data lokal |
| Lucide Icons | Ikon antarmuka |
| SortableJS | Seret dan lepas elemen |
| WebView2 | Menampilkan Antarmuka pada Windows |

Gunakan versi dependensi yang stabil dan kompatibel saat ini.

Jangan gunakan kecuali diperlukan:

- React.
- Vue.
- Angular.
- TypeScript.
- Electron.
- Kerangka UI.
- Kerangka kerja CSS.
- Basis Data.
- Server eksternal.
- Layanan awan.
- CDN.

Semua sumber daya yang diperlukan harus disediakan dengan aplikasi.

Untuk integrasi sistem, gunakan plugin resmi Tauri 2 jika cocok untuk tugas tersebut.

---

## 3. Kasus penggunaan utama

1. Pengguna menyalakan komputer.
2. QuickSpace secara otomatis dimulai dengan Windows.
3. Aplikasi berjalan di latar belakang dan muncul di system tray.
4. Pengguna menekan kombinasi global Ctrl + Alt + Spasi.
5. Jendela QuickSpace muncul di atas aplikasi saat ini.
6. Pengguna memilih kategori yang diinginkan atau menggunakan pencarian.
7. Pengguna mengklik pada kartu folder.
8. Folder terbuka di Windows Explorer standar.
9. QuickSpace secara otomatis disembunyikan.
10. Aplikasi terus berjalan di latar belakang.

Memanggil aplikasi tidak boleh bergantung pada program apa yang sedang dibuka, kecuali batasan sistem Windows.

---

## 4. Jendela utama

Jendela utama adalah peluncur pop-up yang ringkas.

### Persyaratan jendela

- Tanpa kerangka sistem standar.
- Tanpa header Windows standar.
- Sudut membulat.
- Posisi defaultnya adalah di tengah monitor yang aktif.
- Tampilan di atas jendela aplikasi biasa.
- Kurangnya tombol terpisah di taskbar.
- Kemampuan untuk mengubah ukuran melalui pengaturan.
- Dukungan beberapa monitor.
- Pengoperasian yang benar saat menskalakan Windows.
- Pembatasan otomatis ukuran area kerja monitor.
- Menyembunyikan alih-alih mengakhiri proses.

Ukuran bawaan:

- Lebar: 720 piksel logis.
- Tinggi maksimum: 600 piksel logis.
- Tingginya tergantung pada jumlah isinya.
- Jika jumlah kartunya banyak, pengguliran vertikal akan muncul.

### Struktur jendela utama

1. Panel atas.
2. Bidang pencarian.
3. Panel kategori.
4. Kotak kartu.
5. Panel informasi bawah.

---

## 5. Panel atas

Tempatkan di panel atas:

- Logo QuickSpace.
- Nama aplikasi.
- Tombol Tambahkan folder.
- Di sebelahnya terdapat tombol “Tambahkan pintasan” untuk program atau situs web Windows lokal (mulai dari versi 1.1).
- Tombol manajemen kategori.
- Tombol pengaturan.
- Sembunyikan tombol jendela.

Untuk tombol gunakan ikon Lucide.

Saat Anda mengarahkan kursor ke tombol, tampilkan petunjuk singkat.

---

## 6. Pencarian

Tempatkan bidang pencarian di bawah panel atas.

Placeholder: "Temukan folder..."

### Persyaratan

- Fokus otomatis saat membuka peluncur.
- Cari secara real-time.
- Pencarian tidak peka huruf besar-kecil.
- Cari berdasarkan nama kartu.
- Cari berdasarkan jalur folder.
- Cari berdasarkan nama kategori.
- Dukungan untuk alfabet Sirilik dan Latin.
- Abaikan spasi di awal dan akhir permintaan.
- Tombol Hapus permintaan pencarian.
- Tampilkan pesan jika tidak ada hasil.

Pencarian harus berfungsi di semua kategori, apa pun tab yang dipilih.

Menghapus permintaan pencarian akan memulihkan kategori yang dipilih sebelumnya.

Pencarian dilakukan hanya di antara kartu yang disimpan, dan tidak di seluruh sistem file komputer.

---

## 7. Kategori

Kategori dirancang untuk mengelompokkan kartu.

Tab sistem:

- Semua.

Kategori khusus dibuat secara independen.

Contoh kategori:

- Pribadi.
- Pekerjaan.
- Perkembangan.
- Dokumen.
- Proyek.
- Isi.

Jangan membuat kategori dan folder demo pada peluncuran pertama tanpa persetujuan pengguna.

### Manajemen kategori

Pengguna harus dapat:

- Buat kategori.
- Ganti nama kategori.
- Hapus kategori.
- Ubah warna kategori.
- Ubah urutan kategori dengan menyeret dan melepas.

Kategori ditampilkan dalam tab horizontal.

Tab kategori dipindahkan ke baris berikutnya sepanjang lebar jendela. Jika ketinggian maksimum tercapai, kategori dan kartu akan bergulir secara vertikal.

Kategori bertingkat tidak disediakan di versi 1.0.

Saat Anda menghapus suatu kategori, kartunya tidak dihapus, tetapi ditransfer ke status “Tidak ada kategori”.

---

## 8. Kartu folder

Kartu adalah elemen utama antarmuka.

### Isi kartu

- Ikon.
- Nama folder.
- Warna khusus.
- Indikator folder tidak tersedia jika perlu.

Jalur lengkap tidak ditampilkan terus-menerus agar tidak membebani antarmuka.

Saat Anda mengarahkan kursor ke kartu, tampilkan jalur lengkap di keterangan alat.

### Perilaku

Satu klik membuka folder di Windows Explorer standar.

Tidak diperlukan klik dua kali.

Jika permintaan untuk membuka folder berhasil, QuickSpace disembunyikan jika pengaturan terkait diaktifkan.

Jika ada kesalahan pembukaan, jendela tetap terlihat dan pesan jelas ditampilkan.

### Menu konteks kartu

Saat Anda mengklik kanan, sebuah menu muncul:

- Buka map.
- Salin jalur.
- Sunting.
- Pindah ke kategori.
- Hapus pintasan.

Menghapus kartu tidak akan menghapus folder sebenarnya atau isinya.

### Seret dan lepas

Gunakan SortableJS untuk mengubah urutan kartu.

Pesanan disimpan secara otomatis.

Seret dan lepas tidak boleh mengakibatkan pembukaan folder secara tidak sengaja.

Dalam mode pencarian aktif, pemesanan ulang dinonaktifkan.

---

## 9. Menambahkan folder

Berikan tiga cara untuk menambahkan:

1. Melalui tombol “Tambah Folder”.
2. Melalui penyisipan jalur manual.
3. Dengan menyeret folder dari Windows Explorer ke jendela QuickSpace.

Untuk memilih folder, gunakan dialog sistem Windows standar.

Untuk drag and drop eksternal, gunakan kemampuan Tauri yang sesuai, dan bukan hanya Drag and Drop HTML berbasis browser.

### Formulir tambahan

Bidang:

- Judul.
- Jalur ke folder.
- Kategori.
- Warna.
- Ikon.

Tombol:

- Pilih folder.
- Menyimpan.
- Membatalkan.

### Bentuk perilaku

Setelah memilih folder, secara otomatis mengganti nama sebenarnya.

Pengguna dapat mengubah nama kartu.

Nama kartu tidak mempengaruhi nama folder sebenarnya.

Berikan pratinjau kartu.

Periksa apakah jalurnya benar dan foldernya ada.

Saat mencoba menambahkan jalur yang sama lagi, tampilkan peringatan, tetapi izinkan pembuatan kartu terpisah saat pengguna mengonfirmasi.

Jika folder terletak di drive atau sumber daya jaringan yang sementara tidak tersedia, izinkan penyimpanan setelah ada peringatan.

---

## 10. Mengedit kartu

Formulir pengeditan mirip dengan formulir penambahan.

Pengguna dapat mengubah:

- Judul.
- Jalan.
- Kategori.
- Warna.
- Sebuah ikon.

Perubahan disimpan secara lokal.

Saat mengedit kartu, file dan folder sebenarnya tidak berubah.

---

## 11. Ikon dan warna

Gunakan Ikon Lucide.

Berikan satu set ikon:

- Folder.
- Folder Open.
- File Text.
- Download.
- Image.
- Camera.
- Video.
- Music.
- Code.
- Briefcase.
- Archive.
- Book.
- Graduation Cap.
- Star.
- Heart.
- Hard Drive.
- Globe.
- Terminal.
- Settings.
- Package.

Saat menambahkan dan mengedit folder dan pintasan, tampilkan 20 ikon dalam kotak. Setiap ikon memiliki label aksesibilitas dan tooltip hover.

Palet umum kartu dan kategori mencakup warna dasar berikut:

- Kuning.
- Oranye.
- Merah.
- Berwarna merah muda.
- Ungu.
- Biru.
- Biru muda.
- Hijau.
- Cokelat.
- Abu-abu.

Lengkapi set dengan lemon, amber, coral, burgundy, raspberry, lilac, indigo, turquoise, mint, emerald, olive, lime, sand dan grafit. Pada formulir, pilih warna dari 24 sampel ini. Saat mengedit, warna khusus yang disimpan sebelumnya akan disimpan hingga warna baru dipilih.

Ikon defaultnya adalah Folder.

Warna defaultnya adalah emas netral.

---

## 12. Mode tampilan

Menyediakan tiga mode.

### Ubin

- Ikon besar.
- Namanya ada di bawah ikon.
- Jaringan adaptif.
- Modus bawaan.

### Kompak

- Ikon kecil.
- Namanya ada di sebelah kanan ikon.
- Peningkatan jumlah kartu di layar.

### Daftar

- Ikon.
- Judul.
- Jalur ke folder.
- Satu kartu per baris.

Mode yang dipilih disimpan di antara peluncuran aplikasi.

---

## 13. Tombol pintas global

Kombinasi bawaan:

Ctrl + Alt + Space.

Kombinasi tersebut harus bekerja secara global melalui mekanisme registrasi hotkey sistem.

Mengklik lagi menyembunyikan jendela.

Sediakan untuk mengubah kombinasi global dalam pengaturan.

Jika ada konflik dengan program lain, tampilkan pesan dan sarankan untuk memilih kombinasi lain.

Jangan nonaktifkan secara permanen kombinasi kerja sebelumnya hingga kombinasi baru berhasil didaftarkan.

### Tombol pintas lokal

| Kombinasi | Tindakan |
|---|---|
| Esc | Menutup menu, dialog, atau menyembunyikan jendela |
| Enter | Buka kartu yang dipilih |
| panah | Navigasi antar kartu |
| Ctrl + N | Tambahkan map |
| Ctrl + F | Fokus pada bidang pencarian |
| Ctrl + 1–9 | Beralih kategori |
| Ctrl + , | Buka pengaturan |
| Tab | Mengganti elemen antarmuka |

Tombol pintas tidak boleh mengganggu entri teks dalam formulir.

---

## 14. Baki sistem

Aplikasi harus memiliki ikonnya sendiri di baki sistem Windows.

Satu klik pada ikon menampilkan atau menyembunyikan jendela utama.

Menu konteks:

- Buka QuickSpace.
- Tambahkan folder.
- Pengaturan.
- Jalankan dengan Windows.
- KELUAR.

Hanya perintah Keluar yang mematikan aplikasi sepenuhnya.

Memberikan perlindungan terhadap menjalankan beberapa instans QuickSpace.

Saat Anda memulai ulang aplikasi, aktifkan instans yang ada.

---

## 15. Perilaku Jendela

QuickSpace harus mendukung:

- Sembunyikan setelah membuka folder.
- Sembunyikan saat fokus hilang.
- Sembunyikan oleh Esc.
- Bersembunyi dengan menekan kembali kombinasi global.
- Pemulihan saat dipanggil dari baki.
- Fokus otomatis pada pencarian.
- Menghapus permintaan pencarian saat membuka kembali.

Ketika dialog sistem untuk memilih folder terbuka, mengedit kartu, atau mengubah pengaturan, penyembunyian otomatis ketika fokus hilang harus dinonaktifkan sementara.

Posisi jendela:

- Berpusat pada monitor aktif.
- Di bagian atas monitor aktif.
- Di sebelah kursor mouse.

Jendela tidak boleh melampaui area kerja layar yang tersedia.

---

## 16. Pengaturan aplikasi

Pengaturannya dibagi menjadi beberapa kelompok.

### Umum

- Berjalan dengan Windows.
- Jalankan dalam mode sembunyi-sembunyi.
- Sembunyikan setelah membuka folder.
- Sembunyikan saat fokus hilang.
- Ingat kategori yang terakhir dipilih.
- Konfirmasikan penghapusan kartu.

### Penampilan

- Tema ringan.
- Tema gelap.
- Tema sistem.
- Mode tampilan kartu.
- Lebar jendela.
- Ketinggian jendela maksimum.
- Posisi jendela.
- Opasitas latar belakang jendela.

Pengaturan opacity tidak boleh mengganggu keterbacaan teks. Jika transparansi jendela sistem tidak tersedia, gunakan latar belakang buram tanpa kesalahan.

### Tombol pintas

- Mengubah kombinasi global.
- Memulihkan kombinasi standar.
- Bantuan tentang kombinasi lokal.

### Data

- Konfigurasi ekspor.
- Impor konfigurasi.
- Buka folder penyimpanan pengaturan.
- Reset pengaturan aplikasi.

### Tentang programnya

- Nama aplikasi.
- Versi saat ini.
- Deskripsi singkat.

Jangan menambahkan informasi penulis fiktif, lisensi, atau tautan ke situs yang tidak ada.

---

## 17. Favorit

Memberikan kemampuan untuk menandai kartu sebagai favorit.

Untuk kartu favorit, gunakan tab sistem terpisah “Favorit”. Secara default, tab tersebut disembunyikan. Di bagian pengaturan “Data”, Anda dapat mengaktifkannya dengan mencentang kotak “Tampilkan tab Favorit”. Saat Anda menyembunyikan tab, tanda kartu disimpan.

Kartu tersebut tetap termasuk dalam kategori utamanya.

Menambah ke favorit tidak membuat kartu duplikat.

---

## 18. Folder terbaru

Sediakan tab sistem "Terbaru" yang terpisah. Saat pertama kali diluncurkan, pencatatan riwayat dimatikan dan tab disembunyikan. Kotak centang “Simpan riwayat pembukaan” memungkinkan perekaman riwayat dan tampilan tab terlepas dari “Favorit”.

Tampilkan folder terbaru yang dibuka melalui QuickSpace.

Jumlah maksimumnya adalah 10.

Penyortiran - dari yang paling baru dibuka hingga yang terlama.

Jangan lacak aktivitas pengguna di Windows Explorer atau program lain.

Menyediakan untuk menonaktifkan riwayat dan menghapusnya.

---

## 19. Memeriksa ketersediaan folder

Aplikasi harus mendukung:

- Disk lokal.
- Drive eksternal.
- drive USB.
- Folder jaringan.
- jalur UNC.
- Folder dengan spasi dan Sirilik pada namanya.

Jika folder tidak tersedia:

- Kartu tidak dihapus.
- Kartu ditampilkan dengan indikator yang tidak tersedia.
- Saat Anda mencoba membukanya, sebuah pesan ditampilkan.
- Pengguna dapat mengubah jalur.

Pemeriksaan aksesibilitas tidak boleh memblokir antarmuka.

Jangan terus-menerus memindai sistem file.

Periksa jalur secara asinkron bila diperlukan, sehingga membatasi pemeriksaan secara bersamaan.

Sumber daya jaringan yang tidak tersedia seharusnya tidak menyebabkan peluncur terhenti.

---

## 20. Penyimpanan data

Semua data disimpan secara lokal dalam format JSON.

Gunakan direktori data aplikasi sistem yang diperoleh melalui Tauri Path API.

Jangan simpan pengaturan pengguna di direktori instalasi program.

Struktur yang disarankan:

```text
QuickSpace/
├── config.json
└── config.backup.json
```

File config.json berisi:

- Versi skema data.
- Pengaturan aplikasi.
- Kategori.
- Kartu map.
- Urutan elemen.
- Favorit.
- Sejarah penggunaan.

### Contoh struktur JSON

```json
{
  "schemaVersion": 1,
  "settings": {
    "theme": "system",
    "language": "en",
    "globalShortcut": "Ctrl+Alt+Space",
    "autostart": false,
    "startMinimized": true,
    "hideAfterOpen": true,
    "hideOnBlur": true,
    "rememberCategory": true,
    "confirmDelete": true,
    "showRecent": false,
    "showFavorites": false,
    "viewMode": "grid",
    "windowWidth": 720,
    "windowMaxHeight": 600,
    "windowPosition": "center",
    "backgroundOpacity": 100,
    "lastCategoryId": null
  },
  "categories": [
    {
      "id": "category-uuid",
      "name": "Разработка",
      "color": "#82A9F3",
      "order": 0
    }
  ],
  "folders": [
    {
      "id": "folder-uuid",
      "name": "Мои проекты",
      "path": "D:\\Projects",
      "categoryId": "category-uuid",
      "icon": "folder",
      "color": "#DCB264",
      "order": 0,
      "favorite": false,
      "createdAt": "2026-01-01T12:00:00Z",
      "updatedAt": "2026-01-01T12:00:00Z",
      "lastOpenedAt": null
    }
  ]
}
```

Gunakan UUID untuk pengidentifikasi.

Untuk kartu tanpa kategori, gunakan categoryId dengan nilai null.

Kategori sistem tidak disimpan seperti kategori pengguna biasa.

Riwayat folder terbaru dihasilkan berdasarkan lastOpenedAt.

Data yang diberikan merupakan contoh struktur, dan bukan isi konfigurasi saat pertama kali diluncurkan.

### Persyaratan untuk menabung

- Penyimpanan otomatis setelah perubahan.
- Penulisan file aman atom atau setara.
- Perlindungan terhadap perekaman simultan.
- Salinan cadangan dari konfigurasi terakhir yang benar.
- Validasi data saat memuat.
- Memulihkan dari cadangan jika file utama rusak.
- Dukungan untuk migrasi skema data di masa mendatang.

Jangan menimpa data pengguna yang rusak tanpa membuat salinan cadangan.

---

## 21. Impor dan ekspor

Pengguna dapat mengekspor konfigurasi ke file JSON melalui dialog penyimpanan sistem.

Impor dilakukan melalui dialog pemilihan file sistem.

Sebelum mengimpor:

1. Periksa format file.
2. Periksa versi skema.
3. Periksa kebenaran strukturnya.
4. Buat salinan cadangan dari konfigurasi saat ini.
5. Minta konfirmasi penggantian data.

Jika impor gagal, konfigurasi saat ini tidak akan berubah.

Menggabungkan beberapa konfigurasi tidak diperlukan di versi 1.0.

---

Di Pengaturan → Data, pilih «Kosongkan koleksi…» lalu konfirmasi. QuickSpace menyimpan ekspor JSON lengkap di subfolder `exports` dalam folder konfigurasi sebelum menghapus kartu dan kategori. Jika ekspor gagal, koleksi tetap utuh. Gunakan «Impor JSON…» untuk memulihkannya.

## 22. Desain antarmuka

Gaya visual:

- Minimalisme modern.
- Elemen Desain yang Lancar.
- Kemudahan visual Spotlight.
- Tipografi yang rapi.
- Hierarki visual sederhana.
- Kurangnya elemen dekoratif tanpa tujuan fungsional.

### Persyaratan Dasar

- Fillet elemen: 8–12 piksel.
- Pembulatan jendela utama: sekitar 16 px.
- Sistem indentasi terpadu.
- Bayangan lembut.
- Palet warna netral.
- Tampilkan dengan jelas saat penunjuk berada di atas kontrol.
- Status fokus terlihat.
- Animasi halus berdurasi 100–180 ms.
- Dukungan untuk pengaturan sistem untuk mengurangi animasi.

### huruf

Gunakan tumpukan sistem:

```css
font-family: "Segoe UI Variable", "Segoe UI", sans-serif;
```

### Tema warna

Cahaya:

- Latar Belakang: #F7F8FA.
- Kartu: #FFFFFF.
- Teks utama: #202124.
- Teks sekunder: #6B7280.
- Perbatasan: #E5E7EB.
- Aksen: #6366F1.

Gelap:

- Latar Belakang: #18181B.
- Kartu: #242428.
- Teks utama: #F4F4F5.
- Teks sekunder: #A1A1AA.
- Perbatasan: #34343A.
- Aksen: #818CF8.

Tambahkan semua warna primer, ukuran dan padding ke Properti Kustom CSS.

Jangan gunakan gambar dan emoji sebagai pengganti ikon antarmuka sistem.

---

## 23. Arsitektur proyek

Bagilah aplikasi menjadi modul logis independen.

Frontend bertanggung jawab untuk:

- Tampilan antarmuka.
- Formulir.
- Mencari.
- Penyaringan.
- Navigasi.
- Menu konteks.
- Manajemen status antarmuka.

Backend bertanggung jawab untuk:

- Bekerja dengan sistem file.
- Membuka folder.
- Memeriksa jalur.
- Konfigurasi baca dan tulis.
- Validasi data.
- Tombol pintas global.
- Baki sistem.
- Mulai otomatis.
- Manajemen jendela.

Backend adalah sumber status tersimpan tepercaya.

Jangan membuat beberapa mekanisme independen untuk menyimpan data yang sama.

### Struktur proyek yang diusulkan

```text
quickspace/
├── src/
│   ├── index.html
│   ├── main.js
│   ├── assets/
│   │   ├── icons/
│   │   └── logo.svg
│   ├── styles/
│   │   ├── variables.css
│   │   ├── reset.css
│   │   ├── base.css
│   │   ├── layout.css
│   │   ├── components.css
│   │   └── themes.css
│   └── js/
│       ├── app.js
│       ├── state.js
│       ├── api.js
│       ├── folders.js
│       ├── categories.js
│       ├── search.js
│       ├── settings.js
│       ├── shortcuts.js
│       ├── context-menu.js
│       ├── drag-drop.js
│       ├── dialogs.js
│       ├── notifications.js
│       └── utils.js
├── src-tauri/
│   ├── capabilities/
│   ├── icons/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands.rs
│   │   ├── config.rs
│   │   ├── models.rs
│   │   ├── folders.rs
│   │   ├── tray.rs
│   │   ├── shortcuts.rs
│   │   └── window.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── tests/
├── docs/
├── package.json
├── vite.config.js
├── README.md
├── CHANGELOG.md
└── .gitignore
```

Strukturnya direkomendasikan. Hal ini dapat disesuaikan apabila ada justifikasi teknisnya.

Jangan membuat modul kosong yang tidak terpakai.

---

## 24. Backend API

Menyediakan serangkaian Perintah Tauri yang diketik secara terbatas.

Contoh perintah:

- get_config
- create_folder
- update_folder
- delete_folder
- reorder_folders
- create_category
- update_category
- delete_category
- reorder_categories
- open_folder
- check_folder_exists
- toggle_favorite
- clear_recent
- update_settings
- import_config
- export_config
- reset_settings
- register_global_shortcut
- show_launcher
- hide_launcher
- quit_app

Nama perintah dapat disesuaikan selama pengembangan.

Semua perintah harus mengembalikan hasil yang dapat diprediksi atau kesalahan terstruktur.

Validasi data masukan di sisi Rust.

Jangan percaya data hanya karena berasal dari frontend lokal.

---

## 25. Keamanan

QuickSpace tidak boleh:

- Hapus folder sebenarnya.
- Ganti nama folder asli.
- Pindahkan file.
- Ubah konten file pengguna.
- Kirim data pengguna ke Internet.
- Kumpulkan telemetri.
- Jalankan perintah sistem operasi sewenang-wenang.
- Minta hak administrator jika tidak perlu.

Buka folder melalui API sistem yang aman atau mekanisme Tauri terbatas yang sesuai.

Jangan membentuk perintah shell dengan menggabungkan input pengguna.

Jangan gunakan evaluasi.

Jangan masukkan nama dan jalur khusus ke dalam HTML tanpa pemrosesan yang aman.

Untuk Kemampuan Tauri, gunakan izin minimum yang diperlukan.

Konfigurasikan Kebijakan Keamanan Konten.

Jangan memuat halaman web jarak jauh ke jendela aplikasi utama.

---

## 26. Kinerja

Aplikasi harus tetap responsif ketika terdapat beberapa ratus kartu.

Indikator sasaran:

- Tampilan peluncur yang sudah berjalan: hingga 200 ms.
- Respons pencarian: hingga 50 ms dengan 500 kartu.
- Tidak ada beban latar belakang yang konstan pada prosesor.
- Tidak ada pemblokiran operasi sistem file di UI.
- Tidak ada penundaan yang nyata saat berpindah kategori.
- Konsumsi RAM minimum dengan mempertimbangkan WebView2.

Metriknya adalah target pengoptimalan, bukan nilai yang dijamin.

Indikator aktual harus diukur pada tahap pengujian.

---

## 27. Penanganan kesalahan

Menyediakan penanganan situasi berikut:

- Foldernya tidak ada.
- Disk terputus.
- Sumber daya jaringan tidak tersedia.
- Tidak ada hak akses.
- Gagal membuka File Explorer.
- Gagal menyimpan konfigurasi.
- File JSON rusak.
- Impor salah.
- Konflik hotkey global.
- Gagal mengaktifkan autorun.
- Kesalahan inisialisasi aplikasi.

Untuk kesalahan yang tidak kritis, gunakan notifikasi kecil di dalam antarmuka.

Untuk kesalahan kritis, gunakan pesan dialog yang jelas.

Jangan tampilkan pengecualian yang tidak tertangani atau jejak teknis kepada pengguna alih-alih pesan yang jelas.

---

## 28. Peluncuran pertama

Saat pertama kali diluncurkan, tampilan antarmuka kosong.

Pesan utama:

"Folder favorit Anda selalu tersedia."

Teks tambahan:

"Tambahkan folder pertama untuk mengaksesnya dengan cepat."

Tombol:

"Tambahkan map".

Tampilkan juga tooltip dengan hotkey global.

Sarankan untuk mengaktifkan autorun bersama dengan Windows.

Jangan aktifkan autorun tanpa persetujuan pengguna.

Jangan membuat jalur demo ke folder yang tidak ada.

---

## 29. Perakitan dan distribusi

Mempersiapkan:

- Modus pengembangan.
- Perakitan produksi.
- Penginstal untuk Windows x64.
- Ikon aplikasi.
- Ikon baki sistem.
- Petunjuk instalasi.
- Instruksi perakitan mandiri.

Gunakan kemampuan perakitan Tauri standar.

Format penginstal yang disukai adalah NSIS EXE.

Pertimbangkan kehadiran Microsoft Edge WebView2 Runtime.

Aplikasi setelah instalasi harus bekerja tanpa Node.js, Rust dan lingkungan pengembangan.

Tidak memerlukan koneksi internet untuk penggunaan normal.

Jangan menambahkan pembaruan otomatis di versi pertama.

Jangan menganggap aplikasi ditandatangani dengan sertifikat digital jika tidak ada tanda tangan sebenarnya.

---

## 30. Pengujian

Periksa skenario berikut:

- Peluncuran pertama.
- Luncurkan kembali aplikasi.
- Membuat kartu.
- Mengedit kartu.
- Menghapus kartu.
- Membuat dan menghapus kategori.
- Seret dan lepas kartu.
- Seret folder dari Explorer.
- Cari berdasarkan nama dan jalur.
- Membuka folder lokal.
- Membuka folder dengan Cyrillic di jalan.
- Membuka folder dengan spasi di jalurnya.
- Bekerja dengan drive eksternal.
- Bekerja dengan folder jaringan yang tidak dapat diakses.
- Operasi tombol pintas global.
- Konflik tombol pintas.
- Pengoperasian baki sistem.
- Mulai otomatis.
- Sembunyikan jendela saat fokus hilang.
- Pengoperasian dialog pemilihan folder sistem.
- Menyimpan pengaturan setelah restart.
- Mengganti tema tampilan.
- Impor dan ekspor.
- Memulihkan konfigurasi yang rusak.
- Bekerja pada banyak monitor.
- Penskalaan Windows 100%, 125%, 150% dan 200%.
- Bekerja dengan 500 kartu.
- Menginstal dan menghapus aplikasi.

Tambahkan pengujian otomatis untuk model data, validasi, migrasi, penyimpanan konfigurasi, dan operasi kartu dasar.

Skenario sistem yang memerlukan Windows asli harus diperiksa secara terpisah.

---

## Pintasan ke program dan situs di versi 1.1

Formulir Tambahkan Pintasan menerima jalur lengkap ke EXE lokal atau alamat HTTP/HTTPS. Tombol "Pilih EXE..." membuka dialog sistem. Saat Anda mengklik kartu yang disimpan, QuickSpace meluncurkan EXE tanpa argumen atau meneruskan alamat ke browser default. Memilih file, menyimpan, memeriksa ketersediaan, dan mengimpor tidak dengan sendirinya memicu target. Pintasan mendukung pengeditan, kategori, pencarian, favorit, dan riwayat seperti halnya folder.

Bidang `kind` di elemen `folders` menerima `folder`, `program`, atau `website`. Tidak adanya kolom menunjukkan folder dengan format sebelumnya. Untuk situs web, bidang `path` menyimpan alamat lengkap beserta parameter dan fragmen.

## 31. Keterbatasan versi 1.0

Jangan terapkan di versi pertama:

- Sinkronisasi awan.
- Pendaftaran pengguna.
- Luncurkan program sewenang-wenang.
- Membuka situs.
- Membuka file individual.
- Ruang kerja dari berbagai sumber.
- Kategori bersarang.
- Manajer file yang lengkap.
- Integrasi ke dalam menu konteks Explorer.
- Cari seluruh sistem file.
- Plugin.
- Pembaruan otomatis.
- Telemetri.
- Kecerdasan buatan.

Arsitektur harus memungkinkan kemampuan ini ditambahkan nanti tanpa mengerjakan ulang aplikasi sepenuhnya.

---

## 32. Tahapan perkembangan

### Tahap 1. Inisialisasi

- Buat proyek Tauri 2.
- Siapkan Vite dan Vanilla JavaScript.
- Siapkan struktur proyek.
- Siapkan bangunannya.
- Periksa peluncuran aplikasi.

### Tahap 2. Integrasi sistem

- Buat jendela pop-up.
- Menerapkan baki sistem.
- Daftarkan hotkey global.
- Menerapkan menampilkan dan menyembunyikan jendela.
- Menerapkan pembukaan folder.
- Tambahkan perlindungan terhadap banyak kejadian.

### Tahap 3. Model data

- Buat model Rust.
- Menerapkan penyimpanan JSON.
- Tambahkan validasi.
- Terapkan pencadangan.
- Siapkan mekanisme migrasi.

### Tahap 4. Antarmuka utama

- Panel atas.
- Mencari.
- Kategori.
- Kotak kartu.
- Negara bagian kosong.
- Pemberitahuan.

### Tahap 5. Manajemen kartu

- Tambahan.
- Mengedit.
- Menghapus.
- Menu konteks.
- Pilih ikon dan warna.
- Seret dan lepas.

### Tahap 6. Fitur tambahan

- Favorit.
- Baru-baru ini.
- Mode tampilan.
- Memeriksa ketersediaan folder.
- Navigasi papan ketik.

### Tahap 7. Pengaturan

- Tema antarmuka.
- Mulai otomatis.
- Perilaku jendela.
- Tombol pintas.
- Impor dan ekspor.

### Tahap 8. Penyelesaian

- Pengujian.
- Perbaikan bug.
- Optimasi.
- Dokumentasi.
- Perakitan pemasang.

Setiap tahap harus diakhiri dengan status kerja proyek.

---

## 33. Kriteria kesiapan

QuickSpace 1.0 dianggap siap jika:

- Aplikasi ini diinstal pada Windows 11.
- Aplikasi berjalan tanpa lingkungan pengembangan.
- Peluncur dipanggil dengan tombol pintas global.
- Baki sistem berfungsi dengan benar.
- Kartu dibuat, diedit, dan dihapus.
- Kategori berfungsi dengan benar.
- Folder terbuka di Explorer standar.
- Pencarian berfungsi tanpa penundaan yang nyata.
- Pengaturan disimpan di antara proses yang berjalan.
- Autorun berfungsi setelah diaktifkan oleh pengguna.
- Impor dan ekspor berfungsi dengan benar.
- Folder yang tidak dapat diakses tidak menyebabkan hang.
- Aplikasi ini bekerja tanpa internet.
- File dan folder pengguna yang sebenarnya tidak diubah.
- Tidak ada kesalahan kritis yang diketahui.
- Dokumentasi dan installer disiapkan.

---

## 34. Petunjuk Kodeks

Anda adalah pengembang aplikasi desktop berpengalaman yang berspesialisasi dalam Tauri 2, Rust, JavaScript, dan Windows.

Aplikasi QuickSpace perlu dikembangkan sesuai dengan spesifikasi teknis ini.

Sebelum implementasi:

1. Pelajari kerangka acuan secara lengkap.
2. Periksa konten proyek yang ada.
3. Periksa alat dan dependensi yang diinstal.
4. Identifikasi kemungkinan keterbatasan teknis.
5. Siapkan rencana implementasi yang koheren.
6. Catat keputusan arsitektur dalam dokumentasi.

Selama pengembangan:

- Tetap berpegang pada prinsip KISS, DRY dan YAGNI.
- Gunakan arsitektur modular sederhana.
- Jangan mempersulit kode Anda jika tidak perlu.
- Jangan menambahkan fungsionalitas yang tidak ada dalam spesifikasi teknis.
- Gunakan nama yang jelas untuk variabel dan fungsi.
- Bagikan tanggung jawab modul.
- Periksa kompatibilitas ketergantungan.
- Gunakan dokumentasi resmi Tauri 2.
- Jangan gunakan API Tauri 1 yang sudah ketinggalan zaman.
- Jangan ganti fungsi kerja dengan stub.
- Jangan sembunyikan kesalahan pembuatan dan pengujian.
- Jangan mengubah file pengguna yang ada kecuali diperlukan.
- Jangan menjalankan perintah yang merusak.
- Setelah setiap tahap, jalankan pemeriksaan yang tersedia.
- Perbarui dokumentasi seiring kemajuan pengembangan.

Buat dokumen berikut:

- [README.md](../docs/readme/README.id.md) - deskripsi, instalasi, peluncuran dan perakitan.
- [CHANGELOG.md](CHANGELOG.id.md) — sejarah perubahan.
- [docs/SPEC.md](../docs/translations/SPEC.id.md)—spesifikasi teknis.
- [docs/ARCHITECTURE.md](../docs/translations/ARCHITECTURE.id.md)—arsitektur aplikasi.
- [docs/ROADMAP.md](../docs/translations/ROADMAP.id.md) — tahapan pengembangan.
- [docs/TESTING.md](../docs/translations/TESTING.id.md) — skenario dan hasil pengujian.
- [AGENTS.md](AGENTS.id.md) — instruksi permanen untuk agen pengkodean.

Jika persyaratan tersebut tidak dapat dilaksanakan dengan cara yang dipilih, jelaskan alasannya dan tawarkan alternatifnya. Jangan mengubah persyaratan penting tanpa persetujuan.

Jangan mengklaim pengujian atau pembangunan berhasil jika tidak benar-benar dijalankan.

Mulailah dengan menganalisis kerangka acuan dan menyiapkan rencana. Kemudian dilanjutkan ke pelaksanaan tahap pertama.
