<div align="center">

# agy-top

**Monitor terminal (TUI) real-time untuk Google Antigravity CLI & kuota API key multi-project**

[![CI](https://github.com/bimofakot/agy-top/actions/workflows/ci.yml/badge.svg)](https://github.com/bimofakot/agy-top/actions/workflows/ci.yml)
[![Release](https://github.com/bimofakot/agy-top/actions/workflows/release.yml/badge.svg)](https://github.com/bimofakot/agy-top/actions/workflows/release.yml)
[![Latest Release](https://img.shields.io/github/v/release/bimofakot/agy-top?style=flat-square)](https://github.com/bimofakot/agy-top/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows-0078D4?style=flat-square&logo=windows)](https://github.com/bimofakot/agy-top/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](LICENSE)

<br />

<img src=".github/demo.gif" alt="agy-top demo di Windows Terminal" width="760" />

</div>

---

## Ringkasan

`agy-top` adalah aplikasi TUI ringan berbasis **Rust** (`ratatui` + `crossterm`) yang dirancang khusus untuk berjalan di panel samping sempit (*split-pane*) **Windows Terminal** saat kamu menggunakan Google Antigravity CLI (`agy`). Semua badge, status rilis, dan versi mengikuti halaman Releases secara otomatis sehingga dokumentasi ini tetap akurat di setiap pembaruan.

## Fitur Utama

* **Status Sesi & Reset Kuota Live** — Menampilkan slot aktif (`agy1`–`agyN`), nama project, akun/label, model aktif *real-time* dari log CLI, *countdown* reset harian (00:00 Pacific Time — otomatis `15:00 WIB` saat PST / `14:00 WIB` saat PDT), serta bar **siklus reset** harian.
* **Grafik RPM Braille & Statistik Distribusi** — Memantau laju request per menit (beserta `peak`) dengan kurva halus bergradasi warna otomatis (hijau → kuning → merah), dilengkapi panel **Distribusi & Statistik** per model dan *uptime*.
* **Monitor Model Free Tier & Kuota** — Indikator status (`IDLE`, `OK`, `503`, `429`), durasi blokir akurat dari `retryDelay`, serta tampilan `req:X/Y` dan mini progress bar saat batas kuota harian (`quotaValue`) terdeteksi.
* **Event Feed Interaktif & Bebas Duplikat** — Pewarnaan otomatis per jenis event (`[429]`, `[503]`, `[MDL]`, `[INF]`, `[END]`, `[SYS]`), deduplikasi `[MDL]` berulang saat startup, pengelompokan event sama (`(x2)`, `(x3)`), filter cepat (`ALL` / `ERR` / `MDL`), scroll riwayat, dan jeda sementara (`LIVE` / `PAUSED`).
* **8 Tema Warna + Preferensi Tersimpan** — Mendukung `Midnight (Dark)`, `Daylight (Light)`, `Nord`, `Dracula`, `Gruvbox`, `Tokyo Night`, `Classic`, dan `Auto (Transparent)` lengkap dengan *live preview*, dukungan `NO_COLOR`, dan penyimpanan tema otomatis di `agy-top-prefs.json`.
* **Pemilih Slot Berpencarian (`S`)** — Kelola dan intip daftar slot (`agy1`–`agyN`) secara cepat lewat popup pencarian langsung (*live search*).
* **Watcher Multi-Log Dinamis & Aman** — Otomatis memantau seluruh `cli-*.log` sejak reset harian terakhir (dengan *fallback* ke `language_server.log`), mendeteksi panggilan API generasi `/v1internal:` dari `http_helpers.go`, dan menyimpan API key secara lokal di `api-keys.json` tanpa pernah dikirim ke mana pun.

## Prasyarat

* **Windows 10 / 11** dengan **Windows Terminal** (disarankan agar warna *truecolor* dan karakter Braille tampil tajam).
* **Google Antigravity CLI** (`agy`) sudah terpasang.
* **PowerShell** (5.1 atau 7+) untuk menggunakan helper multi-project.
* *(Opsional)* **Nerd Font** seperti *Cascadia Code NF* atau *JetBrainsMono Nerd Font* untuk ketajaman ikon tambahan.

## Instalasi Cepat

### 1. Unduh Binary Portabel

Unduh `agy-top.exe` terbaru dari halaman [**Releases**](https://github.com/bimofakot/agy-top/releases/latest), atau lewat GitHub CLI:

```powershell
gh release download --repo bimofakot/agy-top --pattern "agy-top.exe" --clobber
```

Pindahkan `agy-top.exe` ke folder yang terdaftar di `PATH` (misalnya `%LOCALAPPDATA%\agy\bin\`).

### 2. Pasang Helper Multi-Project (Opsional)

Agar `agy-top` dapat membaca slot project & akun aktif (`agy1`–`agyN`):

```powershell
.\scripts\install-profile.ps1
. $PROFILE
```

Tambahkan API key milikmu (bebas dari penyedia mana pun yang kamu gunakan):

```powershell
agy-set 1
```

Lihat template struktur file di [`examples/api-keys.example.json`](examples/api-keys.example.json).

## Cara Menggunakan

Buka **Windows Terminal** lalu jalankan:

```powershell
# Panel kiri: jalankan sesi agy pada slot 1
agy1

# Tekan Alt + Shift + D untuk split-pane, lalu di panel kanan:
agy-top
```

> **Tip agar tidak membuka jendela konsol biru klasik (`conhost.exe`):**  
> Di Windows Terminal, buka **Settings (`Ctrl + ,`) → Startup → Default terminal application**, lalu pilih **Windows Terminal**. Kamu juga bisa menjalankan langsung via `Win + R` → `wt agy-top`.

## Pintasan Keyboard

| Tombol | Fungsi |
| :--- | :--- |
| `Q` / `Esc` | Keluar dari `agy-top` (atau menutup popup yang sedang terbuka) |
| `S` | Buka pemilih slot (`agy1`–`agyN`) dengan pencarian langsung |
| `T` | Buka pemilih tema dengan *live preview* (8 tema) |
| `F` | Filter event feed: `ALL` → `ERR` → `MDL` |
| `Space` | Jeda / lanjutkan tampilan feed (`LIVE` / `PAUSED`) |
| `↑` / `↓` / *Scroll* | Geser riwayat `LIVE Events` |
| `R` | Reset hitungan & status lokal |
| `?` | Buka / tutup popup bantuan lengkap |

## Konfigurasi Lokal

Seluruh data lokal disimpan di `%USERPROFILE%\.gemini\antigravity-cli\`:

| File | Keterangan |
| :--- | :--- |
| `api-keys.json` | Daftar slot `Project`, `Akun` / label, dan `Key` (diabaikan oleh Git) |
| `active-session.json` | Metadata sesi slot yang sedang berjalan (dibersihkan otomatis saat keluar) |
| `agy-top-prefs.json` | Preferensi lokal pengguna (tema terakhir yang dipilih) |
| `log\cli-*.log` | Sumber log *real-time* yang dipantau `agy-top` |

## Build dari Source

Pastikan **Rust toolchain** (`stable`) sudah terpasang:

```powershell
git clone https://github.com/bimofakot/agy-top.git
cd agy-top
cargo test
cargo build --release
```

Binary portabel akan tersedia di `target\release\agy-top.exe`.

## Verifikasi Checksum

Setiap rilis dilengkapi file `checksums.txt` untuk memverifikasi integritas unduhan:

```powershell
Get-FileHash .\agy-top.exe -Algorithm SHA256
Get-Content .\checksums.txt
```

## Riwayat Perubahan & Lisensi

* Lihat [**CHANGELOG.md**](CHANGELOG.md) untuk daftar perubahan lengkap tiap rilis.
* Didistribusikan di bawah lisensi [**MIT**](LICENSE).
