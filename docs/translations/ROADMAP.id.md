# Tahapan pengembangan

[English](ROADMAP.en.md) · [普通话](ROADMAP.cmn.md) · [हिन्दी](ROADMAP.hi.md) · [Español](ROADMAP.es.md) · [العربية الفصحى](ROADMAP.ar.md) · [Français](ROADMAP.fr.md) · [বাংলা](ROADMAP.bn.md) · [Português](ROADMAP.pt.md) · [Bahasa Indonesia](ROADMAP.id.md) · [اردو](ROADMAP.ur.md) · [Русский](ROADMAP.ru.md) · [Deutsch](ROADMAP.de.md) · [日本語](ROADMAP.ja.md) · [Naijá](ROADMAP.pcm.md) · [مصرى](ROADMAP.arz.md)

[QuickSpace README](../readme/README.id.md)

Urutannya sesuai dengan §32 [spesifikasi proyek](SPEC.id.md). Untuk melanjutkan ke tahap berikutnya, diperlukan perakitan kerja dan hasil pemeriksaan pada [catatan pengujian](TESTING.id.md).

| Panggung | Tugas | Kriteria Penyelesaian |
|---|---|---|
| 1. Inisialisasi | Periksa Windows dan alatnya, komit arsitekturnya, buat jendela dasar Tauri 2 dengan Vite, sambungkan sumber daya lokal dan konfigurasikan dev/release. | Dependensi diinstal menggunakan file kunci. Vite mengumpulkan sumber daya. Tauri meluncurkan jendela pengembang. EXE yang dirakit membuka halaman Rusia di WebView2 setelah menghentikan Vite. |
| 2. Integrasi sistem | Jendela pop-up tanpa batas, di atas jendela, di luar bilah tugas. Baki, global Ctrl+Alt+Space, dekat baki, aktifkan instance yang ada, buka direktori di explorer. | Mengklik pada baki dan mengulangi kombinasi tersebut akan mengalihkan jendela. Menjalankannya lagi akan mengaktifkan satu proses. "Keluar" menyelesaikannya. Memilih folder yang ada akan membuka File Explorer. Kesalahan membuat jendela terlihat. Posisi dan ukurannya sesuai dengan area kerja monitor aktif. |
| 3. Model data | Model Rust, Perintah yang Diketik, UUID, Validasi, Versi Skema dan Migrasi, Katalog Data Tauri, Ubah Serialisasi, Penggantian Aman dan Redundansi JSON. | Tes otomatis mencakup konfigurasi kosong, validasi dan migrasi, perekaman, perubahan dan pemulihan secara bersamaan. File yang rusak disimpan. Penulisan diblokir untuk versi skema masa depan yang tidak diketahui. Memulai ulang akan menghemat data. |
| 4. Antarmuka utama | Bilah atas, cari dengan kliring, tab, kelola kategori dan urutannya, kisi, bilah bawah, status kosong, dan pemberitahuan. Tindakan terhubung segera setelah perintah terkait siap. | Peluncuran pertama tanpa contoh. Kategori dibuat dan diubah, menghapus kartu yang tidak tertaut. Pencarian berdasarkan nama, jalur, dan kategori berfungsi antar tab dengan Sirilik, Latin, huruf besar dan spasi. Menghapus akan memulihkan tab. Fokus terlihat, daftar digulir. |
| 5. Manajemen kartu | Pemilihan folder berdasarkan dialog sistem, jalur manual, drop eksternal Tauri, formulir dengan pratinjau, ikon dan palet Lucide, pengeditan, penghapusan pintasan, menu dan penyortiran SortableJS. | Ketiga metode penambahan berfungsi. Jalur duplikat dan untuk sementara tidak tersedia memerlukan konfirmasi. Satu klik membuka katalog. Seret dan lepas menjaga ketertiban tanpa pembukaan yang tidak disengaja, pencarian menonaktifkan penyortiran. CRUD ditutupi dengan tes. Menghapus pintasan akan mempertahankan folder sebenarnya. |
| 6. Fitur tambahan | Favorit, terkini, nonaktifkan dan hapus riwayat, tiga jenis kartu, pemeriksaan jalur asinkron, tombol pintas lokal, dan navigasi keyboard. | Favorit mempertahankan kategori utama. Menampilkan hingga 10 pembukaan sukses terbaru. Mode tampilan dipulihkan. Removable drive yang tidak dapat diakses dan UNC memiliki indikator, UI tetap responsif. Kunci §13 berfungsi dengan mempertimbangkan konteks formulir. |
| 7. Pengaturan | Grup §16, tema, ukuran, posisi jendela dan opacity, persetujuan untuk autorun, mengubah kombinasi, impor dan ekspor JSON, reset, informasi program. Selesaikan tindakan baki dan peluncuran pertama. | Pengaturannya valid dan bertahan saat dimulai ulang. Autorun diaktifkan dengan persetujuan dan diverifikasi dengan masuk ke Windows. Konflik kombinasi mempertahankan kombinasi aslinya. Selama dialog sistem dan pengeditan, jendela tetap terlihat. Kesalahan atau pembatalan impor akan menyimpan data. Mengekspor dan mengimpor ulang mereproduksi konfigurasi. |
| 8. Penyelesaian | Matriks §30, koreksi kesalahan, pengukuran §26, dokumentasi instalasi dan perakitan, ikon baki, NSIS untuk Windows x64, pemeriksaan distribusi. | Penginstal, diluncurkan tanpa alat pengembang dan penghapusan instalasi diuji pada Windows 11. Diuji secara offline, beberapa monitor dan DPI 100-200%. Tampilan aktual dan waktu pencarian untuk 500 kartu dicatat. Kriteria §33 telah dipenuhi, kesalahan kritis yang diketahui telah dihilangkan. |

## Status

Tahap 1 selesai pada 6 Desember 2026, tahap 2–7 pada 7 Desember. Tahap 8 merakit penginstal NSIS x64, menguji instalasi dan penghapusan di Windows 11 tanpa jaringan, masuk ke Windows dengan autorun diaktifkan, menyambungkan dan memutuskan sambungan volume, tiga monitor, dan koleksi 500 kartu. Target waktu tampilan jendela dan respons pencarian terpenuhi dalam uji coba.

Tahap 8 selesai pada 8 Desember 2026. Monitor fisik mengonfirmasi asli 96, 120, 144, dan 192 DPI. Pada setiap skala, sebuah jendela terbuka di tengah area kerja, tombol pencarian dan pengaturan berfungsi. Kedelapan tahap versi 1.0 telah selesai. [catatan pengujian](TESTING.id.md).

## 1.2.0 · 2026-12-09

Pilih salah satu dari 15 bahasa pada layar pertama penginstal. Bahasa Inggris dipilih secara default. Bahasa dapat diubah kemudian di pengaturan.
