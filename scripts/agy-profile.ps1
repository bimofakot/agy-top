# ==============================================================================
# Antigravity CLI (agy) — Dynamic Multi-Project Key Manager + agy-top Integration
# ==============================================================================
$script:AgyDir         = "$env:USERPROFILE\.gemini\antigravity-cli"
$script:AgyVaultPath   = "$script:AgyDir\api-keys.json"
$script:AgySessionPath = "$script:AgyDir\active-session.json"

function Get-AgyVault {
    if (-not (Test-Path $script:AgyVaultPath)) { return @{} }
    $raw = Get-Content $script:AgyVaultPath -Raw -ErrorAction SilentlyContinue
    if ([string]::IsNullOrWhiteSpace($raw)) { return @{} }
    $obj = $raw | ConvertFrom-Json
    $map = @{}
    foreach ($prop in $obj.PSObject.Properties) {
        $map[[int]$prop.Name] = $prop.Value
    }
    return $map
}

function Save-AgyVault($map) {
    if (-not (Test-Path $script:AgyDir)) {
        New-Item -ItemType Directory -Force -Path $script:AgyDir | Out-Null
    }
    $ordered = [ordered]@{}
    foreach ($k in ($map.Keys | Sort-Object)) {
        $ordered["$k"] = $map[$k]
    }
    $json = ($ordered | ConvertTo-Json -Depth 10) + "`n"
    [IO.File]::WriteAllText($script:AgyVaultPath, $json, (New-Object Text.UTF8Encoding $false))
}

function Write-AgySession {
    param([int]$Slot, $Item)
    if (-not (Test-Path $script:AgyDir)) {
        New-Item -ItemType Directory -Force -Path $script:AgyDir | Out-Null
    }
    $session = [ordered]@{
        slot       = $Slot
        project    = $Item.Project
        akun       = $Item.Akun
        pid        = $PID
        started_at = (Get-Date).ToUniversalTime().ToString("o")
    }
    $json = ($session | ConvertTo-Json -Depth 4) + "`n"
    [IO.File]::WriteAllText($script:AgySessionPath, $json, (New-Object Text.UTF8Encoding $false))
}

function Clear-AgySession {
    param([int]$OwnerPid = $PID)
    if (Test-Path $script:AgySessionPath) {
        try {
            $curr = Get-Content $script:AgySessionPath -Raw | ConvertFrom-Json
            if ($curr.pid -eq $OwnerPid) {
                Remove-Item $script:AgySessionPath -Force -ErrorAction SilentlyContinue
            }
        } catch {}
    }
}

function Register-AgyAliases {
    $map = Get-AgyVault
    foreach ($k in $map.Keys) {
        $num = [int]$k
        Set-Item -Path "Function:global:agy$num" -Value ([scriptblock]::Create("Start-AgyProject $num @args"))
    }
}

function Start-AgyProject {
    param(
        [int]$Nomor,
        [Parameter(ValueFromRemainingArguments = $true)]
        [string[]]$ExtraArgs
    )
    $map = Get-AgyVault
    if (-not $map.ContainsKey($Nomor) -or [string]::IsNullOrWhiteSpace($map[$Nomor].Key)) {
        Write-Host "Slot agy$Nomor belum terdaftar. Gunakan: agy-set $Nomor" -ForegroundColor Red
        return
    }
    $item = $map[$Nomor]
    $env:GEMINI_API_KEY = $item.Key
    Write-AgySession -Slot $Nomor -Item $item
    Write-Host "[Antigravity CLI] Aktif -> agy$Nomor | Project: $($item.Project) | Akun: $($item.Akun)" -ForegroundColor Cyan
    try {
        agy @ExtraArgs
    } finally {
        Clear-AgySession -OwnerPid $PID
    }
}

function agy-set {
    param(
        [Parameter(Mandatory = $true)][int]$Nomor,
        [string]$Project,
        [string]$Akun,
        [string]$Key
    )
    $map = Get-AgyVault
    $lama = if ($map.ContainsKey($Nomor)) { $map[$Nomor] } else { [PSCustomObject]@{ Project = ""; Akun = ""; Key = "" } }

    if (-not $Project) {
        $inProj = Read-Host "Nama Project [$($lama.Project)]"
        $Project = if ($inProj) { $inProj } else { $lama.Project }
    }
    if (-not $Akun) {
        $inAkun = Read-Host "Akun / Label [$($lama.Akun)]"
        $Akun = if ($inAkun) { $inAkun } else { $lama.Akun }
    }
    if (-not $Key) {
        $inKey = Read-Host "API Key (kosongkan jika tidak diubah)"
        $Key = if ($inKey) { $inKey.Trim() } else { $lama.Key }
    }

    if ([string]::IsNullOrWhiteSpace($Key)) {
        Write-Host "Batal: API Key tidak boleh kosong." -ForegroundColor Yellow
        return
    }

    $map[$Nomor] = [PSCustomObject]@{
        Project = if ($Project) { $Project } else { "Project-$Nomor" }
        Akun    = if ($Akun) { $Akun } else { "-" }
        Key     = $Key
    }
    Save-AgyVault $map
    Register-AgyAliases
    Write-Host "Tersimpan! Sekarang bisa langsung jalankan perintah: agy$Nomor" -ForegroundColor Green
}

function agy-del {
    param([Parameter(Mandatory = $true)][int]$Nomor)
    $map = Get-AgyVault
    if ($map.Remove($Nomor)) {
        Save-AgyVault $map
        Remove-Item "Function:global:agy$Nomor" -ErrorAction SilentlyContinue
        Write-Host "Slot agy$Nomor berhasil dihapus." -ForegroundColor Yellow
    } else {
        Write-Host "Slot agy$Nomor tidak ditemukan." -ForegroundColor DarkGray
    }
}

function agy-edit {
    if (-not (Test-Path $script:AgyVaultPath)) {
        $existing = Get-AgyVault
        Save-AgyVault $existing
    }
    $npp = "C:\Program Files\Notepad++\notepad++.exe"
    if (Test-Path $npp) {
        & $npp $script:AgyVaultPath
    } else {
        notepad.exe $script:AgyVaultPath
    }
}

function agy-help {
    Write-Host "`n=== ANTIGRAVITY CLI (MULTI-KEY MANAGER) ===" -ForegroundColor Cyan
    $map = Get-AgyVault
    if ($map.Count -eq 0) {
        Write-Host "  Belum ada key terdaftar. Ketik 'agy-set 1' untuk menambahkan." -ForegroundColor Yellow
    } else {
        $tabel = foreach ($k in ($map.Keys | Sort-Object)) {
            $item = $map[$k]
            $preview = if ($item.Key.Length -ge 10) { $item.Key.Substring(0, 10) + "..." } else { "***" }
            [PSCustomObject]@{
                Perintah    = "agy$k"
                NamaProject = $item.Project
                AkunLabel   = $item.Akun
                KeyPreview  = $preview
            }
        }
        $tabel | Format-Table -AutoSize
    }
    Write-Host "Perintah kelola: agy-set <no> | agy-del <no> | agy-edit (buka JSON)`n" -ForegroundColor DarkGray
}

Register-AgyAliases