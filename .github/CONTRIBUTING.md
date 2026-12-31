# Panduan Kontribusi

Terima kasih sudah tertarik berkontribusi ke **agy-top**!

## Alur Kerja
1. Fork repositori ini dan buat branch baru dari `main`.
2. Pastikan kode rapi dan lolos pengecekan:
   ```powershell
   cargo fmt -- --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
3. Gunakan format pesan commit yang jelas (disarankan Conventional Commits: `feat:`, `fix:`, `docs:`, `chore:`).
4. Buat Pull Request ke `main`.
