$scriptPath = Join-Path $PSScriptRoot "agy-profile.ps1"
if (-not (Test-Path $scriptPath)) {
    Write-Host "File $scriptPath tidak ditemukan." -ForegroundColor Red
    exit 1
}

$profileDir = Split-Path $PROFILE -Parent
if (-not (Test-Path $profileDir)) {
    New-Item -ItemType Directory -Force -Path $profileDir | Out-Null
}
if (-not (Test-Path $PROFILE)) {
    New-Item -ItemType File -Force -Path $PROFILE | Out-Null
}

$sourceLine = ". `"$scriptPath`""
$content = Get-Content $PROFILE -Raw -ErrorAction SilentlyContinue
if ($content -and $content.Contains($scriptPath)) {
    Write-Host "agy-profile.ps1 sudah terpasang di `$PROFILE." -ForegroundColor Yellow
} else {
    Add-Content -Path $PROFILE -Value "`n# Antigravity CLI Multi-Key Manager (agy-top)`n$sourceLine"
    Write-Host "Berhasil ditambahkan ke `$PROFILE. Muat ulang terminal atau jalankan: . `$PROFILE" -ForegroundColor Green
}