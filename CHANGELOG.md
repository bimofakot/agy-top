# Changelog

Semua perubahan penting pada proyek ini akan didokumentasikan dalam file ini.

Format mengacu pada [Keep a Changelog](https://keepachangelog.com/id/1.1.0/),
dan proyek ini mengikuti [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.0.1] - 2026-12-31

### Added
- Antarmuka TUI 3 panel vertikal berbasis `ratatui` + `crossterm` yang adaptif untuk panel sempit (*split-pane* Windows Terminal).
- Panel Atas: Info sesi aktif (`agy1`–`agyN`), Nama Project, Akun Google, Model aktif *real-time* dari log CLI, dan *live countdown* reset harian AI Studio (00:00 Pacific Time / 15:00 WIB dengan dukungan DST).
- Panel Tengah: Sparkline **RPM** serta indikator warna status untuk 4 model Free Tier (`Gemini 3.8 Flash`, `Gemini 3.7 Flash`, `Gemini 3.6 Flash`, `Gemini 4 Hydrogen`).
- Panel Bawah: *Live event feed* dari log `agy` CLI (`glog` format) dan navigasi keyboard (`[Q]` Keluar, `[R]` Reset hitungan lokal, `[1-5]` Intip detail slot).
- *File watcher* dinamis berbasis `notify` yang memantau direktori `%USERPROFILE%\.gemini\antigravity-cli\log\` dan otomatis berpindah ke file `cli-*.log` terbaru, dilengkapi *fallback* pemantauan `language_server.log` milik Antigravity Desktop.
- Skrip PowerShell modular bersih di `scripts/agy-profile.ps1` (auto-write & cleanup `active-session.json` + fallback Notepad++ ke Notepad) dan installer otomatis `scripts/install-profile.ps1`.
- Template konfigurasi aman `examples/aistudio-keys.example.json`.
- Workflow GitHub Actions (`ci.yml` dan `release.yml`) untuk build binary portabel `agy-top.exe` di `windows-latest` lengkap dengan checksum SHA256.