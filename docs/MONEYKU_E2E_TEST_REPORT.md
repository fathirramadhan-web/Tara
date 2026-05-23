# Laporan Audit Test Case & Hasil Pengujian End-to-End (E2E) Aplikasi Moneyku

Dokumen ini merangkum hasil audit menyeluruh terhadap dokumen skenario uji asli [Moneyku_test.pdf](file:///C:/Users/fathi/.gemini/antigravity/brain/1c3ae412-fdfe-4704-8ff5-b205da1c45fa/.user_uploaded/media_1796501246995_2586b3eb.pdf) (22 halaman), perbaikan dan penambahan skenario uji (*edge case*), hasil eksekusi langsung pada emulator MuMu menggunakan **Appium 4.0.2** & platform **TARA**, serta daftar lengkap temuan defek (*bug*) dan inkonsistensi UI yang ditemukan selama pengujian.

---

## 1. Ringkasan Eksekutif & Lingkungan Pengujian

| Parameter | Detail Terverifikasi |
| :--- | :--- |
| **Aplikasi Target** | **Moneyku** (`app.moneyku.moneyku/.MainActivity`) |
| **Emulator / Perangkat** | MuMu Player Android 15 (API 35, model `SM_A156E`, resolusi `1080x1920`, ADB `127.0.0.1:16384`) |
| **Platform Otomasi** | **TARA** (`http://127.0.0.1:8080`, `version: 0.1.0`) + **Appium `4.0.2`** (`UiAutomator2`, port `4723`) |
| **Suite YAML Terotomasi** | [moneyku_e2e_suite.yaml](file:///f:/QA/samples/moneyku_e2e_suite.yaml) |
| **Hasil Run TARA Terakhir** | Run ID `5d2ef83e-e304-4c9f-ab51-96b0306debce` — **`6 / 6 PASSED`** (`failed: 0`, durasi **`41.460s`**) |
| **Ekspor Laporan TARA** | [HTML Report](file:///C:/Users/fathi/.gemini/antigravity/brain/1c3ae412-fdfe-4704-8ff5-b205da1c45fa/scratch/e2e_evidence/tara_run_5d2ef83e-e304-4c9f-ab51-96b0306debce.html) · [JUnit XML](file:///C:/Users/fathi/.gemini/antigravity/brain/1c3ae412-fdfe-4704-8ff5-b205da1c45fa/scratch/e2e_evidence/tara_run_5d2ef83e-e304-4c9f-ab51-96b0306debce.junit.xml) |
| **Verifikasi Internal Repo (`f:/Moneyku`)** | `cargo test --offline`: **`6 passed; 0 failed`** · `flutter analyze`: **`No issues found!`** (`63.4s`) · `flutter test --no-pub`: **`+6: All tests passed!`** |

```mermaid
flowchart LR
    A["Audit Moneyku_test.pdf (22 Halaman)"] --> B["Perbaikan Prasyarat, Label & Alur"]
    B --> C["Penambahan 6 Skenario Edge Case (E2E-12.9 .. E2E-12.14)"]
    C --> D["Eksekusi Live Appium di MuMu (E2E-01 .. E2E-12.14)"]
    C --> E["Suite Regresi Otomatis TARA (6 Kasus Uji)"]
    D --> F["Dokumentasi Defek & Laporan Akhir QA"]
    E --> F
```

---

## 2. Bagian A — Audit & Perbaikan Dokumen Test Case (`Moneyku_test.pdf`)

Selama validasi langsung terhadap perilaku aktual aplikasi Moneyku di MuMu Emulator, ditemukan beberapa ketidaksesuaian antara asumsi di `Moneyku_test.pdf` dengan implementasi nyata di aplikasi, serta celah *state-coupling* dan skenario *negative/edge case* yang belum tercakup.

### 2.1 Ketidaksesuaian Dokumen Asli vs Implementasi Aplikasi Aktual

| ID Skenario Asli | Asumsi / Langkah pada `Moneyku_test.pdf` | Kondisi Aktual yang Teramati | Perbaikan yang Diterapkan |
| :--- | :--- | :--- | :--- |
| **`E2E-02.1`** | Memeriksa kenaikan XP (`+15 XP`) langsung di Beranda atau `/streak`, serta navigasi kembali dengan tombol *Back*. | XP (`1450 -> 1465 XP`) **tidak tampil** di Beranda maupun `/streak`, melainkan hanya di halaman `/profile` (`Streak saat ini / 23 hari / Level 5 · Penjaga Hemat / Terpanjang 31 hari · 1465 XP`). Selain itu, *Hardware Back* dari `/streak` atau `/settings` langsung keluar dari Moneyku ke Launcher. | Arahkan verifikasi XP ke `/profile` (`Avatar -> Profil`) dan gunakan navigasi in-app / dock bawah alih-alih *Hardware Back* pada `/streak` dan `/settings`. |
| **`E2E-02.4`** | Menekan tombol `"Isi Contoh Struk"` langsung mengisi input struk agar `Ekstrak Struk` membaca `Rp 86.350`. | Menekan `"Isi Contoh Struk"` **tidak mengisi** `EditText.text` (teks `'KOPI SENJA\nEs Kopi Susu 50.000\nTOTAL 86.350'` tetap sebagai *hint* dengan `text=''`), sehingga `Ekstrak Struk` mengembalikan `Rp 0`. | Catat sebagai *bug* P1; dalam skenario uji manual/otomatis tambahkan langkah input manual `"KOPI SENJA\nTOTAL 86.350"` untuk memverifikasi parser OCR (`Rp 86.350`). |
| **`E2E-03.1`** | Switch `'Hitung di total saldo'` untuk akun `Kartu Kredit` diasumsikan nonaktif (*unchecked*) secara default. | Saat membuat `Mandiri Visa` (`Kartu Kredit`, saldo `0`, limit `15.000.000`), switch `'Hitung di total saldo'` terbaca `checked: True` oleh UI tree. | Eksplisit memeriksa status switch dan memverifikasi dampak total saldo & kekayaan bersih secara terpisah lewat kartu `Rincian saldo tercatat`. |
| **`E2E-04.2`** | Perpindahan bulan di `Laporan` dianggap terisolasi dan ter-reset otomatis oleh `Reset Data Demo`. | Mengubah bulan aktif ke `Januari 2027` pada `/reports` mengubah *global active month state* yang **bertahan melewati `Pengaturan > Reset Data Demo`** (Beranda tetap menampilkan `Pengeluaran Jan` & `Skor 80/100 (Sehat)` hingga app di-*cold restart*). Pada `Jan`, Ringkasan juga menampilkan `15 hari tersisa`. | Ubah urutan grup sehingga pengujian lintas-bulan `Januari 2027` selalu ditutup dengan `force-stop` + relaunch sebelum suite lain berjalan. |
| **`E2E-05.1`** | Memverifikasi berkurangnya kartu carousel `"Dapat dibelanjakan"` di Beranda setelah fitur `Kunci` target diaktifkan. | **Beranda tidak memiliki kartu `"Dapat dibelanjakan"`**; indikator tersebut bernama **`Dana bebas`** dan **hanya muncul di halaman `/goals`** (`Rp 20.354.500 -> Rp 19.354.500` saat target `Rp 1.000.000` dikunci). | Perbarui target asersi lokasi dan label dari Beranda (`"Dapat dibelanjakan"`) ke halaman `/goals` (`"Dana bebas"`). |
| **`E2E-06.2`** | Pada data demo awal `Patungan`, peserta `Dina` dan `Andi` dianggap sama-sama belum lunas. | Pada baseline bersih, **`Dina Rp 106.667` sudah berstatus `Lunas`** (`Fathir Ramadhan (Kamu) Rp 106.667 Lunas`, hanya `Andi Rp 106.666` yang bertombol `Tandai Lunas`, dan `Belum kembali ke kamu Rp 106.666`). | Perbarui baseline ekspektasi awal `Patungan` sesuai data demo aktual agar tidak menimbulkan *false failure*. |
| **`E2E-08.1` & `E2E-10.1`** | Mengasumsikan tanggal `2026-12-06` kosong dari transaksi agar `'Hari ini tanpa belanja'` dapat ditandai, atau cukup menghapus pengeluaran Personal. | `default_seed()` sudah memiliki 2 pengeluaran Personal di `2026-12-06` (`Kopi Senja Rp 86.350` & `Makan siang nasi padang Rp 45.000`) plus `Gojek ke kantor Rp 23.000` di `2026-12-05`. Bahkan setelah seluruh pengeluaran Personal `2026-12-06` dihapus, aplikasi **tetap menolak** karena transaksi *pending* dari workspace Bisnis (`'Ada Lisensi Software Desain Tim Rp 1.250.000 di tanggal itu, jadi tidak bisa ditandai.'`). | Pisahkan ekspektasi prasyarat prapengujian dan dokumentasikan kebocoran validasi lintas-workspace sebagai *bug* P0. |
| **`E2E-08.2`** | Mengetuk sel tanggal pada kalender `/streak` untuk membuka detail / menandai hari tanpa belanja. | Mengetuk langsung sel kalender (`3` atau `5`) di `/streak` tidak memunculkan modal apa pun meskipun node memiliki `click=True` di *Semantics*. | Tandai perilaku tersebut sebagai *bug* P2 (dead tap target pada kalender `/streak`). |
| **`E2E-11.2`** | Mengecek angka badge `"2"` di ikon lonceng notifikasi pada Beranda. | Tidak terdapat teks angka `"2"` di ikon lonceng Beranda; yang tampil hanya titik indikator hijau sebelum notifikasi dibaca (`2` item di dalam modal Notifikasi). | Ubah verifikasi visual menjadi pengecekan hilangnya indikator dot hijau serta kemunculan item di modal `Notifikasi`. |
| **`E2E-12.7`** | Memeriksa filter `Minggu` di `Laporan -> Ringkasan` mengubah agregasi menjadi mingguan. | Memilih `Minggu` tetap menampilkan header `'Desember 2026'` dan angka penuh bulanan `'Arus bersih Des Rp 11.340.650'`. | Tandai sebagai *bug* P2 pada cakupan agregasi filter `Minggu`. |

### 2.2 Skenario Tambahan yang Dilengkapi (`E2E-12.9` s.d. `E2E-12.14`)

Untuk menutup celah validasi input batas (*boundary*), keamanan autentikasi, dan stabilitas siklus hidup aplikasi Android, ditambahkan 6 skenario uji baru berikut:

| ID Baru | Nama Skenario | Tujuan & Langkah Pengujian | Hasil Observasi Aktual |
| :--- | :--- | :--- | :--- |
| **`E2E-12.9`** | Validasi Batas Panjang Minimum `PIN Aplikasi` | Menginput PIN kurang dari 6 digit (`"123"`, 3 digit) saat mengaktifkan `PIN Aplikasi` di Pengaturan. | **BUG (P1)** — Aplikasi menerima dan menyimpan PIN 3 digit `"123"` menjadi status `Aktif` tanpa penolakan minimal panjang. |
| **`E2E-12.10`** | Pengeluaran Melebihi Saldo Dompet (*Over-balance*) | Mencatat pengeluaran `Rp 999.000.000` dari `Tunai Dompet` yang hanya bersaldo `Rp 650.000`. | **GAP UX (P2)** — Diizinkan tersimpan tanpa dialog peringatan/konfirmasi; saldo menjadi `-Rp 998.350.000` dan Rapor turun ke `33/100 (Perlu Perhatian)`. |
| **`E2E-12.11`** | Pembayaran Piutang Melebihi Sisa Tagihan (*Overpayment*) | Membayar `Rp 150.000` pada piutang `Raka` yang tersisa `Rp 100.000` (tujuan `Tunai Dompet`). | **PASS** — `Sisa` terklamp aman ke `Rp 0` dan penambahan saldo `Tunai Dompet` dibatasi tepat `+Rp 100.000` (`Rp 650.000` kembali utuh). |
| **`E2E-12.12`** | Pembuatan `Patungan` Tanpa Item / Nominal `Rp 0` | Menekan `Lanjut` di Langkah 2 dengan 0 item (`Rp 0`), lalu mencoba `Simpan Patungan` di Langkah 3. | **PASS (Catatan UX)** — Langkah 2 mengizinkan `Lanjut` dalam kondisi kosong, tetapi Langkah 3 berhasil memblokir `Simpan Patungan` pada `Total Rp 0`. |
| **`E2E-12.13`** | Simulasi Cicilan/Pinjaman dengan Tenor `0` | Mengisi pinjaman `Rp 24.000.000`, bunga `8%`, tenor `0` bulan untuk menguji potensi *division-by-zero*. | **PASS** — Tenor `0` diklamp ke perhitungan bunga 1 bulan (`24.000.000 × 8% / 12 = Rp 160.000`), total `Rp 24.160.000`, tanpa *crash*. |
| **`E2E-12.14`** | Siklus Hidup Aplikasi (*Background & Resume*) | Menekan Android Home (`keyevent 3`), menunggu `1.5 detik`, lalu kembali membuka aplikasi Moneyku. | **PASS** — State Beranda (`Rp 35.354.500`) tetap utuh tanpa *crash* maupun gangguan tampilan. |

---

## 3. Bagian B — Hasil Eksekusi Pengujian End-to-End Lengkap

### 3.1 Matriks Eksekusi Fungsional (`E2E-01` s.d. `E2E-12.14` di MuMu)

| Grup | Cakupan Skenario | Status Akhir | Ringkasan Bukti & Angka Aktual Teramati |
| :--- | :--- | :---: | :--- |
| **`E2E-01`** | Baseline Beranda, Aktivasi/Unlock PIN `654321`, Nonaktif PIN, & `Reset Data Demo` | **PASS** *(Catatan P1 PIN pendek)* | Beranda baseline: `Rp 35.354.500`, `23 hari`, `Pengeluaran Des Rp 1.159.350`, `Kekayaan Bersih Rp 90.675.000`. Cold restart meminta PIN, salah PIN ditolak, `654321` membuka Beranda, nonaktif & reset pulih normal. |
| **`E2E-02`** | Catat Kalkulator `25000+15000×2`, Income, Transfer, Batch NLP, OCR Struk, Filter/Edit/Hapus | **PASS dengan BUG** (`E2E-02.4`, `E2E-12.1`) | `25000+15000×2` -> `= Rp 55.000`, `BCA = Rp 18.365.000`, Total `Rp 35.299.500`, XP di `/profile` naik `1450 -> 1465 XP`. Income `+500.000` -> `Rp 35.799.500`. Transfer `BCA->GoPay 300.000 + admin 2.500` -> `Rp 35.797.000` (`BCA 18.562.500`, `GoPay & OVO 1.584.500`). Batch `"Kopi kenangan 24rb, Gojek 18rb, Terima cashback 50rb"` -> `"3 transaksi berhasil dicatat!"` (`+Rp 8.000 -> Rp 35.805.000`). OCR manual `"KOPI SENJA\nTOTAL 86.350"` -> `Rp 86.350` (`Rp 35.718.650`). Edit `55rb -> 75rb` (`-Rp 20.000`), single delete (`+Rp 86.350`), dan batch `Pilih` (`1 dipilih`, `+Rp 18.000`) berfungsi. *Defek: tombol `"Isi Contoh Struk"` gagal mengisi input & `10000÷0` menghasilkan `Rp 100.000`.* |
| **`E2E-03`** | Kelola Dompet (DANA, Kartu Kredit), Balik Kartu, Reorder/Exclude Eye, Rincian, Simulator Transfer | **PASS** | Tambah `DANA` & `Mandiri Visa` (`Kartu Kredit`, limit `15.000.000`) -> `7 dompet`. Balik kartu (`Tap untuk balik / Saldo 30 hari`), rename `Tabungan Mandiri -> Mandiri Prioritas`, toggle mata exclude mengurangi Total `Rp 35.354.500 -> Rp 20.354.500` dan Kekayaan Bersih `-> Rp 75.675.000`. Simulator `2.500.000`: `BI-FAST: Rp 2.500 · Total: Rp 2.502.500 · Transfer Online: Rp 6.500 · RTGS: Rp 25.000`. `Dompet Cepat` (`6 dompet`) & `'Buka Halaman Dompet'` terverifikasi. |
| **`E2E-04`** | Laporan 5 Tab (`Ringkasan`, `Kategori`, `Tren`, `Anggaran`, `Kalender`), Kategori Baru, Ekspor CSV | **PASS dengan BUG** (`E2E-04.2`, `E2E-12.7`) | Tambah kategori `'Kesehatan'` di `'Kebutuhan'`; Tren `Jan – Des`; Kustom DateRangePicker `Jan 1 to Jan 31, 2027`; Anggaran `Makan & Minum` `1.500.000 -> 2.000.000` (total `3.700.000 -> 4.200.000`, aman/hari `Rp 200.710`); `Terapkan Default` di bulan kosong `Jan` membuat `Rp 3.000.000` (`aman Rp 480.000`, `15 hari tersisa`); Kalender `2026-12-05` mencatat `Rp 30.000` menaikkan pengeluaran `1.159.350 -> 1.189.350`; Ekspor CSV menyalin ke clipboard (`'Data CSV berhasil disalin ke papan klip!'`). *Defek: filter `Minggu` & persistensi bulan `Jan 2027` melewati reset.* |
| **`E2E-05`** | Target Tabungan (`Dana Mobil`), Auto-cap, Lock `Dana bebas`, Rasio `3× -> 6×` Dana Darurat | **PASS** *(Catatan PDF)* | Buat `'Dana Mobil'` `1.000.000`, `Nabung` `2.000.000` terklamp ke `Rp 1.000.000 / Rp 1.000.000 (100%)`, `Kunci` menurunkan `Dana bebas` di `/goals` dari `Rp 20.354.500` ke `Rp 19.354.500`. Hapus target melepaskan kembali ke `Rp 20.354.500`. Pengaturan Dana Darurat berganti `3× -> 6× Pengeluaran Bulan Lalu`. |
| **`E2E-06`** | Hutang & Piutang (`Raka`), Pengingat, Overpay, Arsip, serta `Patungan` Multi-Item & Pelunasan | **PASS dengan BUG** (`E2E-06.2` P0) | Piutang `Raka` `Rp 200.000` menaikkan `Total piutang` `1.200.000 -> Rp 1.400.000`; bayar parsial `100.000 -> sisa Rp 100.000`; `Salin Pengingat` bekerja; overpay `150.000` diklamp ke sisa `100.000`; `Arsipkan` selesai. Di `Patungan`, menandai lunas `Budi` & `Ani` memindahkan patungan ke `Selesai · 1`. *Defek P0: Langkah 3 Patungan hanya menjumlah `Ayam Bakar Rp 120.000` dan mengabaikan `Es Teh Rp 30.000` (`Rp 40.000/orang`, bukan `Rp 50.000/orang`). Defek P1: piutang `Rp 0` lolos dibuat.* |
| **`E2E-07`** | Rutin (`iCloud 2TB`, toggle `Spotify Duo`), Pinjaman (`12jt, 10%, 12 bln`), Aset (`Kamera` & `BBRI`), Mode Privasi | **PASS** | Tambah `'iCloud 2TB'` `Rp 149.000` menaikkan `Keluar rutin` `632.500 -> Rp 781.500`; toggle OFF `Spotify Duo` turun `-> Rp 710.000`. Pinjaman `12.000.000`, `10%`, `12 bln` -> `Rp 1.100.000/bln`, `Total pengembalian Rp 13.200.000 (Bunga Rp 1.200.000)`; `Bayar Bulan Ini` mengubah `0 / 12 bln -> 1 / 12 bln` (`BCA Everyday Card -Rp 3.550.000`, Utang `/assets` `2.700.000 -> Rp 3.800.000`, Kekayaan bersih `Rp 89.575.000`). Tambah Aset Tetap `10.000.000` & Investasi `BBRI` `1000 x 5000` -> Kekayaan bersih `Rp 104.575.000` (`33% Likuid / 30% Investasi / 37% Aset tetap`). Toggle mata privasi menutupi nominal (`Rp ••••••`) secara persisten di `/assets` & `Beranda`. |
| **`E2E-08`** | Rapor Kesehatan (`100`, `A/C/A/A/A`), Streak Shields, Showcase Badge, Poster `Bagikan rapor`, Reset Streak | **PARTIAL / BUG P0** (`E2E-08.1`, `08.2`) | Rapor bersih: `Rapor Desember · Naik kelas · 100 · Segar (Luar Biasa)`, `Kehadiran 6 dari 6 hari`, `Catatan wali kelas: Paling perlu dirawat: Target`. Shields `Pakai (2)` -> `(1)` -> `'0 sisa'` (`click=False`), Streak naik `23 -> 25`. Badge `'A · Rapor Biru'` menggeser showcase FIFO `[1,7,14] -> [7,14,A]`; `'365 · Satu Tahun'` terkunci. Poster `Rapor/Feed/Mint`, `Tampilkan health OFF` (`6 HARI HADIR`), caption `'MOKU ON FIRE!'` bekerja. `Reset Streak` mengembalikan `0 hari / Level 1 · Telur Baru / 1450 XP` dengan `Lencana 5/15` tetap utuh. *Defek P0: tombol `'Hari ini tanpa belanja'` gagal akibat transaksi Bisnis pending.* |
| **`E2E-09`** | Chat `Moku AI` (Chip Cepat, Kekayaan Bersih, Skor Kesehatan) & `Memori Moku` | **PASS** *(UI P3 `**`)* | Kedua chip (`Belanja Rp 640.000`, `aman Rp 179.666/hari`), `"Berapa total kekayaan bersihku?"` (`Rp 90.829.350`), dan `"Halo Moku"` (`Skor kesehatan keuanganmu 100 / 100 (Luar Biasa)`) terjawab akurat. `Memori Moku` menyimpan `"Target menikah tahun 2027"`, bertahan antar-navigasi, dan dapat dihapus via `X`. *Defek UI: tanda `**` Markdown mentah tampil pada teks balasan.* |
| **`E2E-10`** | Isolasi Workspace (`Personal` / `Couple` / `Bisnis`), Persetujuan Couple & Bisnis, Prive, Tim & Peran | **PASS** | `Couple` awal `Rp 12.500.000`; `Konfirmasi Couple` menyetujui `Belanja bulanan supermarket` (`-Rp 420.000`, `Dina Putri`) -> `Rp 12.080.000` (`Semua sudah dikonfirmasi`); rename ke `'Fathir & Dina Rumah Tangga'`. `Bisnis` awal `Rp 85.000.000`; pengeluaran `-Rp 100.000` -> `Rp 84.900.000` tanpa mengubah `Personal` (`Rp 35.354.500`); `Persetujuan Bisnis` menyetujui `'Lisensi Software Desain Tim'` (`-Rp 1.250.000`, `Andi Wijaya`); `Prive Pemilik` mencatat `Rp 500.000`; `Tim & Peran` mengundang `'Sari Finance'` (`'sari@studio.id'`, `'STAFF'`). |
| **`E2E-11`** | Notifikasi, Langganan Pro, Referral, Pusat Bantuan, Pengaturan Tema/Navbar & Profil | **PASS** *(Catatan P1 Reset)* | Lonceng `Notifikasi` (`2` item -> `Tandai Semua Dibaca`), `Langganan Pro` (`Lisensi Lokal Aktif`), `Referral` (`MONEYKU-MOKU26` disalin), `Bantuan` (cari `"OCR"`, topik `'Catat & transaksi'`, kirim tiket `'Saran fitur'` -> `'Terkirim'`, tiket kosong diblokir), `Pengaturan` (`Dua warna`, aksen, Ticker `Diam`, Navbar `Kaca`, Profil `'Fathir QA'` / `'qa@moneyku.app'`). *Defek UX P1: `Reset Data Demo` langsung tereksekusi tanpa dialog konfirmasi.* |
| **`E2E-12`** | Skenario Negatif, Nilai Batas (`12.1`–`12.14`) & Pengujian Internal Kode Sumber (`12.8`) | **PARTIAL / PASS** | Rincian edge case `12.1`–`12.7` dan tambahan `12.9`–`12.14` terdokumentasi di Bagian A & C; verifikasi kode sumber `12.8` lulus penuh tanpa error. |

### 3.2 Hasil Eksekusi Suite Regresi Otomatis TARA (`Run 5d2ef83e-e304-4c9f-ab51-96b0306debce`)

Suite otomatis diimpor dari [moneyku_e2e_suite.yaml](file:///f:/QA/samples/moneyku_e2e_suite.yaml) ke platform **TARA** dan dieksekusi penuh terhadap emulator MuMu (`127.0.0.1:16384`) setelah perbaikan scroll halaman Pengaturan (`s9b` pada `E2E-11-R` agar tombol `Reset Data Demo` bergeser di atas dock navigasi bawah):

| Kasus Uji Otomatis TARA | Status | Durasi | Cakupan Verifikasi Otomatis |
| :--- | :---: | :---: | :--- |
| `E2E-01-R Baseline Beranda dan Status Keamanan` | **PASSED** | `3.352s` | Cold launch, validasi `Saldo tercatat = Rp 35.354.500`, `23 hari`, `Kekayaan Bersih Rp 90.675.000` |
| `E2E-02-R Validasi Rp 0 Kalkulator 55rb dan Verifikasi XP Profil` | **PASSED** | `6.102s` | Blokir submit `Rp 0`, hitung numpad `25000+15000×2`, simpan ke BCA, validasi `Rp 35.299.500` & `1465 XP` di `/profile` |
| `E2E-03-R Rincian Saldo Tercatat Simulator Biaya dan Dompet Cepat` | **PASSED** | `6.328s` | Buka `Rincian saldo tercatat`, jalankan simulator transfer `2.500.000`, verifikasi `Dompet Cepat` |
| `E2E-04-09-R Navigasi Laporan 5 Tab dan Asisten Moku AI` | **PASSED** | `5.741s` | Verifikasi tab Laporan & kirim pertanyaan ke `Moku AI` beserta validasi respons |
| `E2E-10-R Isolasi Data Multi-Workspace Personal Couple dan Bisnis` | **PASSED** | `7.962s` | Beralih `Personal -> Couple (Rp 12.500.000) -> Bisnis (Rp 85.000.000) -> Personal (Rp 35.299.500)` |
| `E2E-11-R Teardown Pengaturan dan Reset Data Demo ke Baseline Bersih` | **PASSED** | `11.479s` | Buka `Pengaturan`, scroll melampaui dock (`s9b`), tap `Reset Data Demo`, verifikasi snackbar & pulih ke `Rp 35.354.500` |
| **TOTAL SUITE** | **6 / 6 PASSED** | **`41.460s`** | `failures="0"` pada laporan JUnit XML |

### 3.3 Hasil Pengujian Otomatis Internal Repository Moneyku (`E2E-12.8`)

| Komando Pengujian | Direktori | Hasil Aktual | Catatan |
| :--- | :---: | :--- | :--- |
| `cargo test --offline` | `f:\Moneyku\native` | **`6 passed; 0 failed`** | `test_format_idr`, `test_math_eval`, `test_receipt_parser`, `test_health_report_computes_net_worth`, `test_transaction_updates_wallet_balance`, `test_ffi_dispatch_roundtrip` |
| `flutter.bat analyze` | `f:\Moneyku` | **`No issues found!`** (`63.4s`) | 0 error, 0 warning statis |
| `flutter.bat test --no-pub` | `f:\Moneyku` | **`+6: All tests passed!`** | Seluruh kasus pada `widget_test.dart` lulus |

---

## 4. Bagian C — Daftar Temuan Bug & Defek QA Aplikasi Moneyku

| ID Bug | Tingkat | Modul / Skenario | Deskripsi Defek & Dampak | Langkah Reproduksi Singkat |
| :---: | :---: | :--- | :--- | :--- |
| **BUG-01** | **P0** *(Kritis)* | Streak / No-Spend Check (`E2E-08.1`, `E2E-10.1`) | **Kebocoran data lintas-workspace pada validasi `'Hari ini tanpa belanja'`**: Menghapus semua transaksi Personal pada `2026-12-06` tetap memblokir tombol `'Ya, hari ini tanpa belanja'` (`clickable=False`) dengan pesan penolakan menyebut pengajuan Bisnis berstatus *pending* (`'Ada Lisensi Software Desain Tim Rp 1.250.000 di tanggal itu, jadi tidak bisa ditandai.'`). | 1. Hapus semua pengeluaran Personal di `2026-12-06`.<br>2. Buka halaman `/streak` -> tap `'Hari ini tanpa belanja'`. |
| **BUG-02** | **P0** *(Kritis)* | Patungan (`E2E-06.2`) | **Penjumlahan multi-item Patungan gagal menghitung item kedua**: Pada Langkah 2 ditampilkan `"Ayam Bakar"` `Rp 120.000` dan `"Es Teh"` `Rp 30.000`, namun pada Langkah 3 total hanya dihitung `Rp 120.000` (`dibagi 3 orang = Rp 40.000 / orang`), sehingga `Rp 30.000` hilang dari tagihan patungan. | 1. Buka `Patungan -> Buat Patungan Baru`.<br>2. Langkah 2 tambah `"Ayam Bakar"` `120.000` + `"Es Teh"` `30.000`.<br>3. Lanjut ke Langkah 3 -> cek total tagihan. |
| **BUG-03** | **P0** *(Kritis)* | Kalkulator Catat Transaksi (`E2E-12.1`) | **Ekspresi pembagian nol `10000÷0` gagal ditolak dan tercatat sebagai `Rp 100.000`**: Operator `÷` tidak ditolak maupun dievaluasi sebagai error pembagian nol; pratinjau justru menampilkan `= Rp 100.000` dan menekan `Simpan` benar-benar memotong saldo `Rp 100.000`. | 1. Buka `Catat transaksi`.<br>2. Tekan `10000`, operator `÷`, lalu `0`.<br>3. Amati pratinjau nominal & simpan. |
| **BUG-04** | **P1** *(Tinggi)* | OCR Struk (`E2E-02.4`) | **Tombol `"Isi Contoh Struk"` tidak mengisi teks input (`EditText.text` tetap kosong)**: Contoh teks hanya muncul sebagai *hint* sehingga menekan `Ekstrak Struk` menghasilkan `Rp 0`. | 1. Buka `Catat transaksi` -> ikon kamera OCR.<br>2. Tap `"Isi Contoh Struk"` lalu tap `Ekstrak Struk`. |
| **BUG-05** | **P1** *(Tinggi)* | Laporan / Manajemen State Global (`E2E-04.1`, `E2E-04.2`) | **State bulan aktif dari `Laporan` bertahan melewati `Reset Data Demo`**: Setelah membuka `Januari 2027` di `/reports` lalu menekan `Reset Data Demo`, Beranda tetap menampilkan `Pengeluaran Jan` dan `Skor 80/100 (Sehat)` sebelum app di-*cold restart*. | 1. Buka `/reports`, pilih bulan `Januari 2027`.<br>2. Buka `/settings` -> tap `Reset Data Demo` -> kembali ke Beranda. |
| **BUG-06** | **P1** *(Tinggi)* | Pengaturan (`E2E-11.1`) | **`Reset Data Demo` langsung menghapus & mereset database dalam 1 ketukan tanpa dialog konfirmasi**: Berisiko tinggi kehilangan data akibat ketukan tidak sengaja. | 1. Buka `Pengaturan` -> scroll ke bawah -> tap `Reset Data Demo`. |
| **BUG-07** | **P1** *(Tinggi)* | Keamanan / PIN Aplikasi (`E2E-12.9`) | **Tidak ada validasi panjang minimum PIN**: Input PIN 3 digit `"123"` langsung disimpan dan berstatus `Aktif`. | 1. Buka `Pengaturan -> PIN Aplikasi`.<br>2. Aktifkan dengan mengetik `"123"` -> simpan. |
| **BUG-08** | **P1** *(Tinggi)* | Hutang & Piutang (`E2E-06.1`) | **Tidak ada validasi nominal `> Rp 0` saat membuat piutang baru**: Mengisi nama dengan nominal `Rp 0` tetap tersimpan dalam daftar piutang aktif. | 1. Buka `Hutang & Piutang -> Tambah`.<br>2. Isi nama kontak dengan nominal `Rp 0` -> simpan. |
| **BUG-09** | **P2** *(Sedang)* | Validasi Saldo Dompet (`E2E-12.10`) | **Pengeluaran melebihi saldo jauh (`-Rp 998.350.000`) diizinkan tanpa konfirmasi**: Mencatat `Rp 999.000.000` dari `Tunai Dompet` (`Rp 650.000`) langsung diterima. | 1. Catat pengeluaran `999000000` pada dompet `Tunai Dompet`. |
| **BUG-10** | **P2** *(Sedang)* | Laporan (`E2E-12.7`) | **Filter `Minggu` pada `Laporan -> Ringkasan` tidak mengubah data**: Tetap menampilkan `'Desember 2026'` dan `'Arus bersih Des Rp 11.340.650'`. | 1. Buka `Laporan -> Ringkasan` -> pilih chip `Minggu`. |
| **BUG-11** | **P2** *(Sedang)* | Streak / Kalender (`E2E-08.2`) | **Sel tanggal kalender `/streak` tidak merespons ketukan**: Elemen `3` dan `5` bertanda `click=True` di *Semantics*, namun mengetuknya tidak membuka detail harian. | 1. Buka `/streak` (`Hari tanpa belanja`).<br>2. Ketuk angka tanggal `3` atau `5` di kalender. |
| **BUG-12** | **P2** *(Sedang)* | Navigasi Android (`E2E-02.1`, `E2E-11`) | **Tombol *Hardware Back* dari `/streak` dan `/settings` langsung keluar ke Launcher**: Tidak kembali ke halaman Beranda/Jelajah. | 1. Masuk ke `/streak` atau `/settings`.<br>2. Tekan tombol Android *Back*. |
| **BUG-13** | **P2** *(Sedang)* | Hutang & Piutang (`E2E-06.1`) | **Toggle `Arsip` tetap mencampur item aktif ke daftar**: Setelah mengaktifkan filter `Arsip`, item aktif (`Siti Rahma`) masih tampil bersama item terarsip (`Raka`). | 1. Arsipkan 1 piutang (`Raka`), pertahankan 1 piutang aktif (`Siti Rahma`).<br>2. Aktifkan toggle `Arsip`. |
| **BUG-14** | **P3** *(Rendah)* | Chat `Moku AI` (`E2E-09.1`) | **Sintaks Markdown mentah `**` tampak di gelembung chat**: Teks tebal dirender mentah beserta tanda asterisknya. | 1. Buka `Moku AI` -> kirim `"Halo Moku"`. |
| **BUG-15** | **P3** *(Aksesibilitas)* | Navigasi & Tombol Aksi | **Sejumlah tombol ikon dock navigasi & aksi kekurangan `content-desc` (`NAF="true"`)**: Menyulitkan pembaca layar (*screen reader*) dan otomasi UI berbasis `accessibility_id`. | 1. Lakukan *dump* XML UI Automator pada halaman Beranda/Pengaturan. |
| **BUG-16** | **P3** *(UX)* | Patungan (`E2E-12.12`) | **Wizard `Patungan` mengizinkan `Lanjut` dari Langkah 2 dengan 0 item**: Penjagaan `Total Rp 0` baru muncul saat menekan `Simpan Patungan` di Langkah 3. | 1. Buka `Patungan -> Buat Patungan Baru -> Lanjut` tanpa menambah item di Langkah 2. |

---

## 5. Kesimpulan & Rekomendasi Perbaikan Prioritas

1. **Perbaikan Backend Rust (`BUG-01`, `BUG-02`, `BUG-03`, `BUG-05`)**: Prioritaskan pemfilteran workspace aktif + status `approved` pada kueri *no-spend day*, agregasi seluruh item pada `Patungan` langkah 2 -> 3, penolakan ekspresi matematika dengan penyebut `0`, serta reset global active month state ketika `Reset Data Demo` dipicu.
2. **Validasi Form & Konfirmasi Destruktif (`BUG-04`, `BUG-06`, `BUG-07`, `BUG-08`)**: Isi nilai `TextEditingController.text` saat `"Isi Contoh Struk"` ditekan, tambahkan `AlertDialog` konfirmasi untuk `Reset Data Demo`, terapkan validasi panjang minimum 4–6 digit pada `PIN Aplikasi`, dan tolak nominal `<= 0` pada tambah piutang.
3. **Kualitas UX & Aksesibilitas (`BUG-10`–`BUG-16`)**: Lengkapi *Semantics label* (`Semantics(label: ...)`) untuk seluruh tombol dock navigasi & ikon aksi, aktifkan agregasi mingguan pada filter `Minggu`, perbaiki rute navigasi *Back*, serta gunakan renderer Markdown atau hapus `**` mentah di `Moku AI`.
