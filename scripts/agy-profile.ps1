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

function Resolve-AgyModelShortcut {
    param(
        [string]$Alias,
        [string]$Level
    )
    $a = $Alias.TrimStart('-').ToLowerInvariant()
    $lvl = if ($Level) { $Level.ToLowerInvariant() } else { "" }
    $validLevels = @("low", "medium", "high", "xhigh")

    $map = @{
        "helium"   = @{ Prefix = "gemini-helium";     Default = "medium" }
        "hydrogen" = @{ Prefix = "gemini-4-hydrogen"; Default = "medium" }
        "neon"     = @{ Prefix = "gemini-4-neon";     Default = "medium" }
        "carbon"   = @{ Prefix = "gemini-4-carbon";   Default = "medium" }
        "argon"    = @{ Prefix = "gemini-4-argon";    Default = "medium" }
        "3.8"      = @{ Prefix = "gemini-3.8-flash";  Default = "medium" }
        "3.7"      = @{ Prefix = "gemini-3.7-flash";  Default = "medium" }
        "3.6"      = @{ Prefix = "gemini-3.6-flash";  Default = "medium" }
        "flash"    = @{ Prefix = "gemini-3.8-flash";  Default = "medium" }
        "pro"      = @{ Prefix = "gemini-3.1-pro";    Default = "high" }
        "3.1"      = @{ Prefix = "gemini-3.1-pro";    Default = "high" }
    }

    if (-not $map.ContainsKey($a)) { return $null }

    $entry = $map[$a]
    $consumed = 1
    if ($lvl -and ($validLevels -contains $lvl)) {
        $chosenLevel = $lvl
        $consumed = 2
    } else {
        $chosenLevel = $entry.Default
    }

    return @{
        ModelId  = "$($entry.Prefix)-$chosenLevel"
        Consumed = $consumed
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
    $prevKey = $env:GEMINI_API_KEY
    $env:GEMINI_API_KEY = $item.Key

    # File JSON sementara agar lolos bug quoting PowerShell 5.1 tanpa mengubah settings.json
    $tmpSettings = Join-Path $env:TEMP "agy-provider-$PID.json"
    [IO.File]::WriteAllText($tmpSettings, '{"modelProvider":"gemini"}', (New-Object Text.UTF8Encoding $false))

    $cliArgs = @("--settings", $tmpSettings)
    $selectedLabel = "default"

    if ($ExtraArgs -and $ExtraArgs.Count -gt 0) {
        $first = $ExtraArgs[0]
        $second = if ($ExtraArgs.Count -gt 1) { $ExtraArgs[1] } else { "" }
        $resolved = Resolve-AgyModelShortcut -Alias $first -Level $second

        if ($resolved) {
            $cliArgs += @("--model", $resolved.ModelId)
            $selectedLabel = $resolved.ModelId
            if ($ExtraArgs.Count -gt $resolved.Consumed) {
                $cliArgs += $ExtraArgs[$resolved.Consumed..($ExtraArgs.Count - 1)]
            }
        } else {
            $cliArgs += $ExtraArgs
        }
    }

    Write-AgySession -Slot $Nomor -Item $item
    Write-Host "[Antigravity CLI] Aktif -> agy$Nomor | Project: $($item.Project) | Akun: $($item.Akun) | Model: $selectedLabel" -ForegroundColor Cyan
    if ($selectedLabel -match 'helium') { Write-Host '  [Info] Gemini Helium belum tersedia di jalur API key; agy akan fallback ke model default.' -ForegroundColor Yellow }

    try {
        agy @cliArgs
    } finally {
        Clear-AgySession -OwnerPid $PID
        Remove-Item $tmpSettings -Force -ErrorAction SilentlyContinue
        if ($null -eq $prevKey) {
            Remove-Item Env:GEMINI_API_KEY -ErrorAction SilentlyContinue
        } else {
            $env:GEMINI_API_KEY = $prevKey
        }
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