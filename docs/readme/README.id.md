# QuickSpace

[English](README.en.md) · [普通话](README.cmn.md) · [हिन्दी](README.hi.md) · [Español](README.es.md) · [العربية الفصحى](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md) · [اردو](README.ur.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Naijá](README.pcm.md) · [مصرى](README.arz.md)

Dengan QuickSpace, Anda bisa membuka folder, aplikasi, dan situs yang sering digunakan dari satu jendela di Windows 11 x64.

- Tekan `Ctrl+Alt+Space` untuk menampilkan peluncur, lalu cari pintasan berdasarkan nama, lokasi, atau kategori.
- Kelompokkan pintasan menurut tugas. Gunakan warna dan ikon agar kartu yang Anda cari mudah dikenali.

![Jendela QuickSpace kosong dengan tombol untuk menambahkan folder pertama](../screenshots/demo-1.jpg)

![QuickSpace dengan kategori dan empat kartu pintasan](../screenshots/demo-2.jpg)

README terakhir diperbarui pada 9 Desember 2026.

## Instalasi pada Windows 11 x64

1. Jalankan [QuickSpace_1.2.0_x64-setup.exe](../../src-tauri/target/release/bundle/nsis/QuickSpace_1.2.0_x64-setup.exe). Panduan instalasi memasang aplikasi untuk pengguna saat ini. Paket mencakup pemasang luring Microsoft Edge WebView2 Runtime. QuickSpace belum memiliki tanda tangan digital. Pilih salah satu dari 15 bahasa pada layar pertama penginstal. Bahasa Inggris dipilih secara default. Bahasa dapat diubah kemudian di pengaturan.
2. Buka QuickSpace dari menu Mulai dan pilih apakah aplikasi akan berjalan saat Windows dimulai. Klik «Tambah folder», pilih direktori, lalu simpan kartu. Untuk menampilkan jendela berikutnya, tekan `Ctrl+Alt+Space`.
3. Untuk menghapus aplikasi, pilih «Keluar» di area notifikasi, lalu buka Pengaturan → Aplikasi → Aplikasi terinstal → QuickSpace → Hapus instalan. Penghapusan data pengguna dapat dipilih terpisah. Ekspor koleksi ke JSON jika ingin memindahkannya.

## Data lokal

Saat pertama dijalankan, QuickSpace membuat konfigurasi kosong di `%LOCALAPPDATA%\app.quickspace.launcher\config.json`. Berkas `config.backup.json` di direktori yang sama menyimpan keadaan valid terakhir sebelum perubahan. Jika berkas utama rusak, aplikasi menyimpan bita aslinya sebagai `config.corrupt-<UUID>.json` lalu memulihkan salinan yang valid. Pesan kesalahan muncul jika tidak ada cadangan yang valid atau versi skema tidak didukung.

## Menggunakan peluncur

Saat menambahkan folder atau pintasan, pilih ikon dari kisi dan salah satu dari 24 warna. Editor kategori memakai palet yang sama. Saat mengganti nama, biarkan pilihan warna kosong untuk mempertahankan warna kustom lama.

«Tambah pintasan» di sebelah «Tambah folder» menerima jalur program atau alamat situs. Klik «Pilih EXE…» atau masukkan tautan berawalan `https://` atau `http://`. Beri nama kartu lalu simpan. Klik kartu untuk menjalankan program atau membuka situs di peramban bawaan.

- Tab «Favorit» dan «Terbaru» awalnya tersembunyi. Di Pengaturan → Data, aktifkan «Tampilkan tab Favorit» untuk melihat kartu yang ditandai melalui menu konteks. «Simpan riwayat pembukaan» mengaktifkan «Terbaru» secara terpisah dan menampilkan sepuluh pintasan terakhir yang dibuka. Menyembunyikan tab mempertahankan tanda dan riwayat. Ada tombol tersendiri untuk menghapus riwayat.
- Klik roda gigi atau tekan `Ctrl+,` untuk memilih tampilan kartu. Daftar menampilkan jalur lengkap, sedangkan tampilan ringkas menempatkan nama di samping ikon. Pilihan tersimpan setelah aplikasi dimulai ulang. Folder yang tidak dapat diakses diberi tanda «Tidak tersedia».
- `Ctrl+F` memindahkan fokus ke pencarian, `Ctrl+N` membuka formulir penambahan, dan `Ctrl+1` hingga `Ctrl+9` memilih tab dari kiri ke kanan. Tekan ↓ dari kolom pencarian untuk memilih hasil. Tombol panah berpindah antarkartu, Enter membuka pilihan, dan Tab menuju kontrol berikutnya.
- «Kelola kategori» di bagian atas membuka editor nama dan warna. Seret pegangan di kiri untuk mengubah urutan. Saat kategori dihapus, kartunya tetap ada di tab «Semua».
- Klik «Tambah folder». Tempel jalur, klik «Pilih folder…», atau seret direktori dari File Explorer ke jendela. Periksa nama, kategori, ikon, dan warna sebelum menyimpan. Jalur duplikat atau yang tidak dapat diakses memerlukan konfirmasi tambahan.
- Klik kartu untuk membuka folder. Klik kanan untuk menyalin jalur, menyunting kartu, memindahkannya ke kategori lain, atau menghapus pintasan. Isi folder pada disk tetap tersimpan.
- Seret kartu untuk menyimpan posisi baru. Pada tab kategori, hanya kartu dalam kategori tersebut yang berubah urutan. Kosongkan pencarian sebelum mengurutkan.
- Tekan `Ctrl+Alt+Space` atau klik ikon QuickSpace di area notifikasi untuk menampilkan atau menyembunyikan jendela. Windows mungkin meletakkan ikon di menu ikon tersembunyi.
- Jika Windows gagal mendaftarkan kombinasi tombol, klik «Ubah kombinasi» di bagian bawah jendela. Atur kombinasi seperti `Ctrl+Alt+F8` atau pulihkan `Ctrl+Alt+Space`. Kombinasi yang berfungsi akan tetap tersimpan.
- Tombol panah, Esc, dan perintah tutup jendela menyembunyikan jendela. Menjalankan kembali EXE akan menampilkan aplikasi yang sudah berjalan. Untuk berhenti, pilih «Keluar» dari menu konteks ikon.

## Pengaturan dan pemindahan data

Saat pertama dibuka, aplikasi menawarkan opsi untuk berjalan bersama Windows. Setelah itu, ubah pilihan di «Umum» atau menu area notifikasi. Jika mulai tersembunyi diaktifkan, setelah peluncuran pertama hanya ikon yang muncul. Tampilkan jendela dengan kombinasi tombol, ikon, atau menjalankan kembali EXE.

Di «Tampilan», atur tema, tampilan kartu, lebar, tinggi maksimum, posisi, dan opasitas latar belakang. «Umum» juga mengatur penyembunyian jendela, pemulihan tab, dan konfirmasi penghapusan pintasan.

Di «Data», ekspor JSON, buka direktori konfigurasi, impor berkas, atau setel ulang pengaturan. Sebelum konfirmasi impor, QuickSpace memeriksa berkas, membuat cadangan, dan menampilkan jumlah kategori dan pintasan beserta status mulai otomatis setelah impor. Penyetelan ulang mempertahankan koleksi dan riwayat.

Di Pengaturan → Data, pilih «Kosongkan koleksi…» lalu konfirmasi. QuickSpace menyimpan ekspor JSON lengkap di subfolder `exports` dalam folder konfigurasi sebelum menghapus kartu dan kategori. Jika ekspor gagal, koleksi tetap utuh. Gunakan «Impor JSON…» untuk memulihkannya.

## Menyiapkan lingkungan pengembangan

1. Pasang Node.js 24 LTS dengan npm atau versi lain yang memenuhi `engines.node` dalam `package.json`. Periksa `node --version` di terminal yang akan dipakai untuk membangun aplikasi.
2. Pasang Microsoft C++ Build Tools dengan beban kerja «Desktop development with C++», MSVC x64/x86, dan Windows SDK. Pastikan Microsoft Edge WebView2 Runtime tersedia.
3. Pasang Rust stabil versi 1.94 atau lebih baru melalui rustup, lalu pilih `stable-x86_64-pc-windows-msvc`. Pastikan `rustc -Vv` dan `cargo -V` berjalan di PowerShell. [Prasyarat Tauri untuk Windows](https://v2.tauri.app/start/prerequisites/).
4. Dari direktori utama proyek, pasang dependensi dan periksa lingkungan.

```powershell
npm.cmd ci
npm.cmd run tauri -- info
```

Unduhan pertama alat dan paket memerlukan internet. Antarmuka dan ikon sudah disertakan dalam aplikasi.

## Menjalankan aplikasi saat pengembangan

```powershell
npm.cmd run tauri -- dev
```

Tauri menjalankan Vite di `127.0.0.1:1420` dan membuka jendela native. Bebaskan port terlebih dahulu jika sedang dipakai. Untuk mengerjakan HTML dan CSS saja, jalankan `npm.cmd run dev` lalu buka alamat lokal yang ditampilkan. Versi aplikasi dapat dibaca melalui IPC dari dalam aplikasi.

## Membangun aplikasi

```powershell
npm.cmd run build
npm.cmd run tauri -- build --no-bundle
```

Perintah pertama memeriksa hasil build frontend di `dist/`. Perintah kedua menyematkan aset dan menghasilkan `src-tauri/target/release/quickspace.exe` dengan MSVC x64. Untuk menjalankan EXE, cukup gunakan Windows 11 x64 dan WebView2.

Jalankan `npm.cmd run tauri -- build --bundles nsis` untuk membuat pemasang. Pada build pertama, Tauri mengunduh NSIS dan paket luring WebView2. Pemasang tersedia di `src-tauri/target/release/bundle/nsis/`. [Dokumentasi distribusi Tauri untuk Windows](https://v2.tauri.app/distribute/windows-installer/).

<a id="support"></a>

## Dukung pengembang

Jika QuickSpace menghemat waktu Anda, Anda dapat mendukung pengembangannya melalui donasi sukarela. Terima kasih!

Saat mengirim USDT, pilih jaringan di dompet Anda sesuai dengan jaringan pada baris alamat tujuan.

| Mata uang | Jaringan | Alamat penerima |
|---|---|---|
| USDT | TON | `UQAPT3mmPg193faFVScymcMPNTx5CLhYv63y1b8TnhgLQe54` |
| USDT | Tron (TRC-20) | `TRTkLwjxXET66bApx7ncnsBqMDtgvsR3Eh` |
| USDT | Ethereum (ERC-20) | `0xbC3C33CeA120F0Cb181fB4700C88a79e8aAA8BD9` |
| USDT | Solana | `AnySNuzgcweAEnkvpZTwrbJVh1h1xArejkpPotefeS9F` |
| BTC | Bitcoin | `bc1qq4lfzz2ndj642l4q5rmcxx6cs6f8vkpfv3upcy` |

## Dokumentasi

QuickSpace menggunakan lisensi MIT. Anda boleh menggunakan, mengubah, dan mendistribusikan program, termasuk untuk keperluan komersial. Sertakan pemberitahuan hak cipta dan teks lisensi dalam salinan atau bagian substansial program. Komponen pihak ketiga mengikuti ketentuan pemegang hak masing-masing. [Lisensi lengkap QuickSpace](../../LICENSE.txt).

- [Spesifikasi proyek](../../translations/SPEC.id.md) dan [salinannya di dokumentasi](../translations/SPEC.id.md).
- [Arsitektur dan pembagian tanggung jawab](../translations/ARCHITECTURE.id.md).
- [Tahapan, tugas, dan kriteria penerimaan](../translations/ROADMAP.id.md).
- [Skenario pengujian, lingkungan, dan hasil aktual](../translations/TESTING.id.md).
- [Riwayat perubahan](../../translations/CHANGELOG.id.md) dan [panduan pengembangan](../../translations/AGENTS.id.md).
