# Changelog

Semua perubahan penting pada proyek ini akan didokumentasikan dalam file ini.

Format mengacu pada [Keep a Changelog](https://keepachangelog.com/id/1.1.0/),
dan proyek ini mengikuti [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.0.2] - 2027-01-01

### Added
- Grafik **Braille High-Res RPM** dengan gradasi warna otomatis (hijau → kuning → merah).
- Sistem 3 tema warna terpusat (`Midnight`, `Nord`, `Classic`) yang bisa diganti instan dengan tombol `T`.
- Navigasi & kontrol interaktif: sorotan panel aktif (`Tab`), pemilihan baris model (`j`/`k` atau `↑`/`↓`), filter event feed (`F`: `ALL`/`ERR`/`MDL`), jeda feed (`Space`: `LIVE`/`PAUSED`), dan popup bantuan keyboard (`?`).
- Peringatan ukuran minimum terminal agar layout tidak rusak saat panel *split-pane* diperkecil.
- Pembacaan batas kuota harian (`quotaValue`) dari log `429` dengan tampilan `req:X/Y` dan mini progress bar.
- Unit test `parse_glog_line` (`#[cfg(test)]`) di `src/watcher.rs` untuk validasi `429`, `retryDelay`, `quotaValue`, filter *false positive* `503`, dan event request aktif.

### Fixed
- Memperketat deteksi error `503` agar tidak memicu *false positive* dari ID log percakapan.
- Membaca `retryDelay` langsung dari log `429` agar durasi blokir akurat (tidak lagi *hardcode* 1 jam) dengan format waktu yang lebih mudah dibaca (`13h14m05s`).
- Mengaktifkan penghitung `RPM` dan `req` melalui event log request aktif.
- Label waktu reset WIB kini dinamis mengikuti *Daylight Saving Time* (`15:00 WIB` saat PST, `14:00 WIB` saat PDT).
- Filter `KeyEventKind::Press` di Windows Terminal agar satu tekanan tombol tidak terpicu dua kali.

### Changed
- Versi header kini dibaca otomatis dari `Cargo.toml` (`env!("CARGO_PKG_VERSION")`).
- Penamaan & deskripsi diubah menjadi universal (bebas menggunakan API key milikmu, tidak terikat satu penyedia tertentu).
- Workflow `release.yml` otomatis membaca versi dari `Cargo.toml`, membuat tag, dan menerbitkan rilis saat push ke `main`.

## [0.0.1] - 2026-12-31

### Added
- Antarmuka TUI 3 panel vertikal berbasis `ratatui` + `crossterm` yang adaptif untuk panel sempit (*split-pane* Windows Terminal).
- Panel Atas: Info sesi aktif (`agy1`–`agyN`), Nama Project, Akun, Model aktif *real-time* dari log CLI, dan *live countdown* reset kuota API key harian (00:00 Pacific Time / 15:00 WIB dengan dukungan DST).
- Panel Tengah: Sparkline **RPM** serta indikator warna status untuk 4 model Free Tier (`Gemini 3.8 Flash`, `Gemini 3.7 Flash`, `Gemini 3.6 Flash`, `Gemini 4 Hydrogen`).
- Panel Bawah: *Live event feed* dari log `agy` CLI (`glog` format) dan navigasi keyboard (`[Q]` Keluar, `[R]` Reset hitungan lokal, `[1-5]` Intip detail slot).
- *File watcher* dinamis berbasis `notify` yang memantau direktori `%USERPROFILE%\.gemini\antigravity-cli\log\` dan otomatis berpindah ke file `cli-*.log` terbaru, dilengkapi *fallback* pemantauan `language_server.log` milik Antigravity Desktop.
- Skrip PowerShell modular bersih di `scripts/agy-profile.ps1` (auto-write & cleanup `active-session.json` + fallback Notepad++ ke Notepad) dan installer otomatis `scripts/install-profile.ps1`.
- Template konfigurasi aman untuk daftar API key lokal.
- Workflow GitHub Actions (`ci.yml` dan `release.yml`) untuk build binary portabel `agy-top.exe` di `windows-latest` lengkap dengan checksum SHA256.