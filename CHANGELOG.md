# Changelog

Semua perubahan penting pada proyek ini akan didokumentasikan dalam file ini.

Format mengacu pada [Keep a Changelog](https://keepachangelog.com/id/1.1.0/),
dan proyek ini mengikuti [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.0.2] - 2027-01-01

### Added
- Grafik **Braille High-Res RPM** (dengan indikator `peak`) dan panel **Distribusi & Statistik** per model beserta *uptime*.
- Bar **siklus reset** harian menuju 00:00 Pacific Time.
- Sistem **8 tema warna** (`Midnight (Dark)`, `Daylight (Light)`, `Nord`, `Dracula`, `Gruvbox`, `Tokyo Night`, `Classic`, `Auto (Transparent)`) lewat popup pemilih `T` dengan *live preview*, dukungan `NO_COLOR`, dan penyimpanan preferensi di `agy-top-prefs.json`.
- Popup pemilih slot (`S`) dengan kotak pencarian langsung untuk mengelola banyak akun (`agy1`–`agyN`).
- Panel `LIVE Events` dengan pengelompokan duplikat (`(x2)`, `(x3)`), scroll riwayat (`↑`/`↓`/mouse scroll), filter cepat (`F`: `ALL`/`ERR`/`MDL`), jeda feed (`Space`: `LIVE`/`PAUSED`), dan popup bantuan (`?`).
- Peringatan ukuran minimum terminal agar layout tidak rusak saat panel *split-pane* diperkecil.
- Pembacaan batas kuota harian (`quotaValue`) dan format JSON/plain `retryDelay` dari log `429` dengan tampilan `req:X/Y` dan mini progress bar.
- Unit test `parse_glog_line` (`#[cfg(test)]`) di `src/watcher.rs` (6 test: `429`, JSON `retryDelay`, filter *false positive* `503`, `503` asli, request aktif, dan filter `http_helpers.go`).

### Fixed
- Memantau seluruh file `cli-*.log` sejak reset harian terakhir (bukan hanya 1 file terbaru).
- Mendeteksi panggilan API generasi `/v1internal:` dari `http_helpers.go` serta mengabaikan panggilan startup (`loadCodeAssist`, `fetchAvailableModels`).
- Mencegah spam duplikat event `[MDL]` dari `model_config_manager.go` saat startup.
- Memperketat deteksi error `503` agar tidak memicu *false positive* dari ID log percakapan.
- Membaca `retryDelay` langsung dari log `429` agar durasi blokir akurat (tidak lagi *hardcode* 1 jam) dengan format waktu yang lebih mudah dibaca (`13h14m05s`).
- Label waktu reset WIB kini dinamis mengikuti *Daylight Saving Time* (`15:00 WIB` saat PST, `14:00 WIB` saat PDT).
- Filter `KeyEventKind::Press` di Windows Terminal agar satu tekanan tombol tidak terpicu dua kali.

### Changed
- Versi header kini dibaca otomatis dari `Cargo.toml` (`env!("CARGO_PKG_VERSION")`).
- Penamaan & deskripsi diubah menjadi universal (`api-keys.json`, bebas menggunakan API key milikmu).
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
