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

* **Status Sesi & Reset Kuota Live** — Menampilkan slot aktif (`agy1`–`agyN`), nama project, akun/label, model aktif *real-time* dari log CLI, dan *countdown* reset harian (00:00 Pacific Time — otomatis `15:00 WIB` saat PST / `14:00 WIB` saat PDT).
* **Grafik RPM Braille Resolusi Tinggi** — Memantau laju request per menit dengan kurva halus bergradasi warna otomatis (hijau → kuning → merah).
* **Monitor Model Free Tier & Kuota** — Indikator status (`READY`, `503`, `429`), durasi blokir akurat dari `retryDelay`, serta tampilan `req:X/Y` dan mini progress bar saat batas kuota harian (`quotaValue`) terdeteksi.
* **Event Feed Interaktif** — Pewarnaan otomatis per jenis event (`[429]`, `[503]`, `[MDL]`, `[INF]`, `[SYS]`), filter cepat (`ALL` / `ERR` / `MDL`), dan jeda sementara (`LIVE` / `PAUSED`).
* **Multi-Tema & Adaptif** — 3 tema warna (`Midnight`, `Nord`, `Classic`) dengan *border* membulat, spinner *live*, sorotan panel aktif, dan peringatan ukuran minimum terminal agar tampilan tetap rapi.
* **Watcher Dinamis & Aman** — Otomatis mengikuti file `cli-*.log` terbaru (dengan *fallback* ke `language_server.log`), menyimpan API key secara lokal di `api-keys.json` tanpa pernah dikirim ke mana pun.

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
| `Q` / `Esc` | Keluar dari `agy-top` (menutup popup bantuan jika sedang terbuka) |
| `R` | Reset hitungan & status lokal |
| `1`–`5` / `0` | Intip detail slot `agy1`–`agy5` / kembali ke mode `Live` |
| `Tab` | Pindah fokus panel `Models` / `Events` |
| `j` / `k` atau `↑` / `↓` | Pilih baris model |
| `F` | Filter event feed: `ALL` → `ERR` → `MDL` |
| `Space` | Jeda / lanjutkan tampilan feed (`LIVE` / `PAUSED`) |
| `T` | Ganti tema (`Midnight` / `Nord` / `Classic`) |
| `?` | Buka / tutup popup bantuan lengkap |

## Konfigurasi Lokal

Seluruh data lokal disimpan di `%USERPROFILE%\.gemini\antigravity-cli\`:

| File | Keterangan |
| :--- | :--- |
| `api-keys.json` | Daftar slot `Project`, `Akun` / label, dan `Key` (diabaikan oleh Git) |
| `active-session.json` | Metadata sesi slot yang sedang berjalan (dibersihkan otomatis saat keluar) |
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
