# agy-top

Monitor kuota dan aktivitas *real-time* (TUI) untuk **Google Antigravity CLI (`agy`)** & **AI Studio** multi-project, dirancang ringan untuk panel samping (*split-pane*) Windows Terminal.

## Fitur Utama (`v0.0.1`)
- Pemantauan *real-time* log `agy` CLI (`%USERPROFILE%\.gemini\antigravity-cli\log\cli-*.log`) dan *fallback* log Desktop App.
- Deteksi model aktif langsung dari log (`glog`).
- *Live countdown* reset kuota harian AI Studio (00:00 Pacific Time / 15:00 WIB dengan dukungan DST).
- Sparkline **RPM** dan status warna untuk model Free Tier (`3.8 Flash`, `3.7 Flash`, `3.6 Flash`, `4 Hydrogen`).
- Manajemen multi-project key PowerShell bersih di `scripts/agy-profile.ps1`.

## Prasyarat (Apa yang Perlu Diinstal)

### Untuk Pengguna Biasa (Pakai Binary Rilis `.exe`)
Tidak perlu menginstal Rust atau compiler di PC. Cukup pastikan sudah ada:
- **OS:** Windows 10 atau Windows 11 (64-bit).
- **Terminal:** Windows Terminal (disarankan agar fitur *split-pane* `Alt + Shift + D` dan rendering warna/ikon optimal).
- **PowerShell:** PowerShell 7 (`pwsh`) atau Windows PowerShell 5.1 bawaan Windows.
- **Antigravity CLI (`agy`):** Terinstal dan sudah pernah dijalankan minimal sekali agar folder log terbentuk.
- **API Key Google AI Studio:** Minimal 1 API Key aktif (gratis atau berbayar).
- *(Opsional)* **Notepad++:** Jika tidak terinstal, perintah `agy-edit` otomatis menggunakan `notepad.exe` bawaan Windows.

### Tambahan untuk Developer / Kontributor (Build dari Source)
- **Git** & **GitHub CLI (`gh`)** untuk clone dan mengelola repositori.
- **Rust Toolchain** terbaru (`rustup` + `cargo`, minimal mendukung dependensi `ratatui` 0.30 dan `notify` 9.0).
- **Visual Studio Build Tools** (*Desktop development with C++*) khusus jika ingin compile di Windows lokal.

## Instalasi Cepat
1. Unduh `agy-top.exe` terbaru dari halaman **Releases** dan letakkan di folder yang terdaftar di `PATH`.
2. Pasang helper PowerShell:
   ```powershell
   .\scripts\install-profile.ps1
   ```
3. Muat ulang terminal atau jalankan `. $PROFILE`.
4. Daftarkan project AI Studio:
   ```powershell
   agy-set 1
   ```
5. Jalankan `agy1` di panel kiri Windows Terminal, tekan `Alt + Shift + D`, lalu jalankan `agy-top` di panel kanan.

## Navigasi Keyboard
- `Q` — Keluar
- `R` — Reset hitungan lokal
- `1`–`5` — Intip detail slot project
- `0` — Kembali ke sesi aktif

## Keamanan
File `aistudio-keys.json` dan `active-session.json` hanya disimpan secara lokal di `%USERPROFILE%\.gemini\antigravity-cli\` dan tidak pernah dikirim ke luar PC. Lihat [.github/SECURITY.md](.github/SECURITY.md).

## Kontribusi & Kode Etik
Kontribusi sangat terbuka. Silakan baca panduan di [.github/CONTRIBUTING.md](.github/CONTRIBUTING.md) dan patuhi [.github/CODE_OF_CONDUCT.md](.github/CODE_OF_CONDUCT.md).

## Lisensi
[MIT](LICENSE)
