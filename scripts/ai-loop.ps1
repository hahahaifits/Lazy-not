<#
.SYNOPSIS
    Orkestrator loop planner <-> eksekusi untuk Target Harian.

.DESCRIPTION
    Membaca docs/planner/STATE.md lalu menjalankan giliran agen yang sesuai
    lewat `opencode run`. Orkestrator ini juga pemegang kenaikan `cycle`.

    status  : tampilkan STATE, STOP, dan giliran berikutnya.
    next    : jalankan satu giliran.
    loop    : jalankan giliran sampai actor=owner, phase=done, batas siklus, atau STOP.
    stop    : pasang docs/planner/STOP (menghentikan loop sebelum giliran berikutnya).
    resume  : cabut docs/planner/STOP.

.EXAMPLE
    powershell -File scripts/ai-loop.ps1 status
    powershell -File scripts/ai-loop.ps1 next
    powershell -File scripts/ai-loop.ps1 loop -MaxCycles 12
#>
[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet('status', 'next', 'loop', 'stop', 'resume')]
    [string]$Action = 'status',

    [int]$MaxCycles = 12,

    [switch]$DryRun
)

$ErrorActionPreference = 'Stop'
$OutputEncoding = [System.Text.UTF8Encoding]::new($false)

$RepoRoot = Split-Path -Parent $PSScriptRoot
$StatePath = Join-Path $RepoRoot 'docs/planner/STATE.md'
$StopPath = Join-Path $RepoRoot 'docs/planner/STOP'
$Empty = '-'   # placeholder, ASCII agar STATE aman dibaca alat apa pun

# Giliran agen mewarisi PATH proses ini. rustup memasang cargo di profil user,
# yang belum tentu sudah terbaca shell ini.
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if ((Test-Path -LiteralPath (Join-Path $cargoBin 'cargo.exe')) -and ($env:PATH -notlike "*$cargoBin*")) {
    $env:PATH = "$cargoBin;$env:PATH"
}

function Read-State {
    if (-not (Test-Path -LiteralPath $StatePath)) {
        throw "STATE tidak ditemukan: $StatePath"
    }

    $state = @{}
    foreach ($line in Get-Content -LiteralPath $StatePath -Encoding UTF8) {
        if ($line -match '^\s*([A-Za-z_]+)\s*:\s*(.*)$') {
            $value = $Matches[2].Trim()
            if ($value -eq $Empty -or $value -eq '-' -or $value -eq ([string][char]0x2014)) { $value = '' }
            $state[$Matches[1]] = $value
        }
    }

    foreach ($key in 'actor', 'phase', 'section', 'cycle', 'max_cycles', 'plan') {
        if (-not $state.ContainsKey($key) -or [string]::IsNullOrWhiteSpace($state[$key])) {
            throw "STATE tidak lengkap: kunci '$key' kosong."
        }
    }

    return $state
}

function Write-State($state) {
    $order = 'actor', 'phase', 'section', 'cycle', 'max_cycles', 'plan', 'diag', 'report', 'review', 'verdict', 'updated'
    $lines = New-Object System.Collections.Generic.List[string]

    $lines.Add('# STATE')
    $lines.Add('')

    foreach ($key in $order) {
        $value = $Empty
        if ($state.ContainsKey($key) -and -not [string]::IsNullOrWhiteSpace($state[$key])) {
            $value = $state[$key]
        }
        $lines.Add("${key}: $value")
    }

    foreach ($key in $state.Keys) {
        if ($order -notcontains $key -and -not [string]::IsNullOrWhiteSpace($state[$key])) {
            $lines.Add("${key}: $($state[$key])")
        }
    }

    $text = ($lines -join "`n") + "`n"
    [System.IO.File]::WriteAllText($StatePath, $text, [System.Text.UTF8Encoding]::new($false))
}

function Get-StopReason($state) {
    if (Test-Path -LiteralPath $StopPath) { return 'STOP terpasang di docs/planner/STOP' }
    if ($state.actor -eq 'owner') { return 'actor=owner: menunggu keputusan pemilik' }
    if ($state.phase -eq 'done') { return 'phase=done: semua bagian selesai' }
    if ([int]$state.cycle -gt [int]$state.max_cycles) { return "cycle $($state.cycle) melewati max_cycles $($state.max_cycles)" }
    return $null
}

function Invoke-Turn($state) {
    $agent = $null
    switch ($state.actor) {
        'executor' { $agent = 'executor' }
        'fixer' { $agent = 'fixer' }
        'planner' { $agent = 'planner' }
        default { throw "actor '$($state.actor)' tidak dikenal; hentikan loop." }
    }

    if ($agent -ne 'planner') {
        $planPath = Join-Path $RepoRoot $state.plan
        if (-not (Test-Path -LiteralPath $planPath)) {
            throw "PLAN belum ada: $($state.plan). Jalankan giliran planner lebih dulu."
        }
    }

    $prompt = "Jalankan giliranmu. Baca docs/planner/STATE.md, lalu patuhi konstitusi peranmu. Bagian: $($state.section)."
    $runArgs = @('run', '--agent', $agent, '--auto', '--title', "loop $($state.section) / $agent / siklus $($state.cycle)")

    if ($DryRun) {
        Write-Host ('[dry-run] opencode ' + ($runArgs -join ' ') + ' "' + $prompt + '"') -ForegroundColor Yellow
        return 0
    }

    Write-Host ">> opencode run --agent $agent (bagian $($state.section), siklus $($state.cycle))" -ForegroundColor Cyan
    Push-Location -LiteralPath $RepoRoot
    try {
        # Out-Host keeps the turn transcript on the console instead of turning it
        # into the function's return value, which would corrupt the exit code.
        # stderr is deliberately not merged: with ErrorActionPreference=Stop every
        # stderr line from a native command becomes a terminating error.
        & opencode @runArgs $prompt | Out-Host
        $code = $LASTEXITCODE
    }
    finally {
        Pop-Location
    }

    if ($code -ne 0) {
        Write-Host "!! giliran $agent keluar dengan kode $code" -ForegroundColor Red
    }
    return $code
}

function Invoke-OneTurn {
    $state = Read-State

    $reason = Get-StopReason $state
    if ($reason) {
        Write-Host "berhenti: $reason" -ForegroundColor Yellow
        return $false
    }

    $actorBefore = $state.actor
    $phaseBefore = $state.phase
    $code = Invoke-Turn $state
    if ($code -ne 0) {
        # A turn can settle the mailbox and still exit non-zero (for example when
        # the agent hands over to the owner). Only treat it as failure when the
        # STATE was left untouched.
        $probe = Read-State
        if ($probe.actor -eq $actorBefore -and $probe.phase -eq $phaseBefore) {
            Write-Host "berhenti: giliran gagal (kode $code)" -ForegroundColor Red
            return $false
        }
        Write-Host "catatan: giliran $actorBefore keluar dengan kode $code, tetapi STATE sudah berpindah ke actor=$($probe.actor) phase=$($probe.phase)" -ForegroundColor Yellow
    }

    # Orkestrator pemegang kenaikan cycle: satu siklus = satu giliran eksekusi/fixer.
    $after = Read-State
    if ($DryRun) {
        Write-Host "STATE tidak disentuh (dry-run); giliran berikutnya: $($after.actor)" -ForegroundColor Yellow
        return $true
    }

    if ($actorBefore -eq 'executor' -or $actorBefore -eq 'fixer') {
        $after.cycle = [string]([int]$after.cycle + 1)
    }
    $after.updated = (Get-Date -Format 'yyyy-MM-dd')
    Write-State $after

    Write-Host "STATE sekarang: actor=$($after.actor) phase=$($after.phase) bagian=$($after.section) siklus=$($after.cycle)" -ForegroundColor Green
    return $true
}

if (-not (Get-Command opencode -ErrorAction SilentlyContinue) -and -not $DryRun) {
    throw 'opencode tidak ditemukan di PATH.'
}

switch ($Action) {
    'status' {
        $state = Read-State
        $show = {
            param($value)
            if ([string]::IsNullOrWhiteSpace($value)) { return $Empty }
            return $value
        }
        Write-Host "repo    : $RepoRoot"
        Write-Host "bagian  : $($state.section)"
        Write-Host "aktor   : $($state.actor)"
        Write-Host "fase    : $($state.phase)"
        Write-Host "siklus  : $($state.cycle) / $($state.max_cycles)"
        Write-Host "plan    : $(& $show $state.plan)"
        Write-Host "diag    : $(& $show $state.diag)"
        Write-Host "report  : $(& $show $state.report)"
        Write-Host "review  : $(& $show $state.review)"
        Write-Host "verdict : $(& $show $state.verdict)"
        if (Test-Path -LiteralPath $StopPath) { Write-Host 'STOP    : terpasang' -ForegroundColor Yellow }
        $reason = Get-StopReason $state
        if ($reason) { Write-Host "status  : berhenti, $reason" -ForegroundColor Yellow }
        else { Write-Host "status  : siap, giliran berikutnya: $($state.actor)" -ForegroundColor Green }
    }

    'next' {
        $ran = $false
        try { $ran = Invoke-OneTurn }
        catch { Write-Host "berhenti: $($_.Exception.Message)" -ForegroundColor Red }
        if ($ran) {
            $state = Read-State
            $reason = Get-StopReason $state
            if ($reason) { Write-Host "giliran selesai; berhenti: $reason" -ForegroundColor Yellow }
            else { Write-Host "giliran selesai; berikutnya: $($state.actor)" -ForegroundColor Green }
        }
    }

    'loop' {
        $turns = 0
        while ($true) {
            $state = Read-State
            $reason = Get-StopReason $state
            if ($reason) {
                Write-Host "loop selesai setelah $turns giliran: $reason" -ForegroundColor Green
                break
            }
            if ($turns -ge $MaxCycles) {
                Write-Host "loop berhenti: batas $MaxCycles giliran tercapai" -ForegroundColor Yellow
                break
            }
            $ran = $false
            try { $ran = Invoke-OneTurn }
            catch { Write-Host "berhenti: $($_.Exception.Message)" -ForegroundColor Red }
            if (-not $ran) { break }
            $turns++
        }
    }

    'stop' {
        [System.IO.File]::WriteAllText($StopPath, "STOP`n", [System.Text.UTF8Encoding]::new($false))
        Write-Host "STOP terpasang: $StopPath" -ForegroundColor Yellow
    }

    'resume' {
        if (Test-Path -LiteralPath $StopPath) {
            Remove-Item -LiteralPath $StopPath -Force
            Write-Host 'STOP dicabut.' -ForegroundColor Green
        }
        else {
            Write-Host 'Tidak ada STOP; tidak ada yang dicabut.'
        }
    }
}
