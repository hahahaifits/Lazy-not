<#
.SYNOPSIS
    Orkestrator loop planner <-> eksekusi untuk Target Harian.

.DESCRIPTION
    Membaca docs/planner/STATE.md lalu menjalankan giliran agen yang sesuai
    lewat `opencode run`. Orkestrator ini pemegang kenaikan `cycle`
    (docs/planner/.counter) dan pemegang gerbang verifikasi otomatis.

    Jalankan dari terminal PowerShell terpisah, bukan dari dalam sesi TUI.

    status  : tampilkan STATE, counter, STOP, dan giliran berikutnya.
    next    : jalankan satu giliran.
    loop    : jalankan giliran sampai actor=owner, phase=done, batas siklus, atau STOP.
    stop    : pasang docs/planner/STOP (menghentikan loop sebelum giliran berikutnya).
    resume  : cabut docs/planner/STOP.

    Kunci proses: docs/planner/.lock dipegang eksklusif selama next/loop.
    Counter: docs/planner/.counter adalah sumber kebenaran `cycle`; STATE.md
    hanya cermin tampilan. Berkas rusak atau hilang = berhenti (fail-closed).

.EXAMPLE
    powershell -File scripts/ai-loop.ps1 status
    powershell -File scripts/ai-loop.ps1 next
    powershell -File scripts/ai-loop.ps1 loop -MaxCycles 12
    powershell -File scripts/ai-loop.ps1 loop -Standalone
#>
[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet('status', 'next', 'loop', 'stop', 'resume')]
    [string]$Action = 'status',

    # Batas jumlah giliran per pemanggilan `loop`. Bukan batas siklus bagian;
    # batas siklus bagian ada di docs/planner/.counter (max_cycles).
    [int]$MaxCycles = 12,

    [switch]$DryRun,

    # Minta server privat per giliran bila CLI mendukung --standalone.
    [switch]$Standalone
)

$ErrorActionPreference = 'Stop'
$OutputEncoding = [System.Text.UTF8Encoding]::new($false)

$RepoRoot = Split-Path -Parent $PSScriptRoot
$PlannerDir = Join-Path $RepoRoot 'docs/planner'
$StatePath = Join-Path $PlannerDir 'STATE.md'
$StopPath = Join-Path $PlannerDir 'STOP'
$LockPath = Join-Path $PlannerDir '.lock'
$CounterPath = Join-Path $PlannerDir '.counter'
$LogDir = Join-Path $PlannerDir 'logs'
$Empty = '-'   # placeholder, ASCII agar STATE aman dibaca alat apa pun

$script:CliFlags = $null

# Giliran agen mewarisi PATH proses ini. rustup memasang cargo di profil user,
# yang belum tentu sudah terbaca shell ini.
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if ((Test-Path -LiteralPath (Join-Path $cargoBin 'cargo.exe')) -and ($env:PATH -notlike "*$cargoBin*")) {
    $env:PATH = "$cargoBin;$env:PATH"
}

function Read-State {
    # Parser key/value: pisahkan pada ':' PERTAMA saja, maksimal 2 bagian,
    # supaya nilai yang memuat titik dua (mis. verify_summary) tetap utuh.
    if (-not (Test-Path -LiteralPath $StatePath)) {
        throw "STATE tidak ditemukan: $StatePath"
    }

    $state = @{}
    foreach ($line in Get-Content -LiteralPath $StatePath -Encoding UTF8) {
        $idx = $line.IndexOf(':')
        if ($idx -lt 1) { continue }
        $key = $line.Substring(0, $idx).Trim()
        if ($key -notmatch '^[A-Za-z_]+$') { continue }
        $value = $line.Substring($idx + 1).Trim()
        if ($value -eq $Empty -or $value -eq '-' -or $value -eq ([string][char]0x2014)) { $value = '' }
        $state[$key] = $value
    }

    foreach ($key in 'actor', 'phase', 'section', 'cycle', 'max_cycles', 'plan') {
        if (-not $state.ContainsKey($key) -or [string]::IsNullOrWhiteSpace($state[$key])) {
            throw "STATE tidak lengkap: kunci '$key' kosong."
        }
    }

    return $state
}

function Write-State($state) {
    $order = 'actor', 'phase', 'section', 'cycle', 'max_cycles', 'verdict', 'verify_status',
        'verify_summary', 'plan', 'diag', 'report', 'review', 'updated', 'note'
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

function Read-Counter {
    # Fail-closed: berkas hilang atau rusak menghentikan loop. Tidak pernah
    # jatuh ke 0, karena 0 akan menghapus riwayat siklus secara senyap.
    if (-not (Test-Path -LiteralPath $CounterPath)) {
        throw 'counter tidak ditemukan: ' + $CounterPath + '. Buat berkas itu dengan format {"cycle":<n>,"max_cycles":70} (mis. {"cycle":43,"max_cycles":70}); jangan menulis cycle 0 karena itu menghapus riwayat siklus.'
    }

    try {
        $raw = Get-Content -LiteralPath $CounterPath -Raw -Encoding UTF8
        $data = $raw | ConvertFrom-Json -ErrorAction Stop
    }
    catch {
        throw "counter rusak (JSON tidak terbaca): $CounterPath"
    }

    foreach ($key in 'cycle', 'max_cycles') {
        if ($null -eq $data.$key) { throw "counter tidak lengkap: kunci '$key' kosong ($CounterPath)." }
    }

    $cycle = 0
    $maxCycles = 0
    if (-not [int]::TryParse([string]$data.cycle, [ref]$cycle)) { throw "counter rusak: 'cycle' bukan bilangan bulat ($CounterPath)." }
    if (-not [int]::TryParse([string]$data.max_cycles, [ref]$maxCycles)) { throw "counter rusak: 'max_cycles' bukan bilangan bulat ($CounterPath)." }
    if ($cycle -lt 0) { throw "counter rusak: 'cycle' negatif ($CounterPath)." }
    if ($maxCycles -le 0) { throw "counter rusak: 'max_cycles' harus > 0 ($CounterPath)." }

    return [pscustomobject]@{ cycle = $cycle; max_cycles = $maxCycles }
}

function Write-Counter($counter) {
    $json = [ordered]@{ cycle = [int]$counter.cycle; max_cycles = [int]$counter.max_cycles } | ConvertTo-Json -Compress
    $dir = Split-Path -Parent $CounterPath
    if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
    [System.IO.File]::WriteAllText($CounterPath, $json + "`n", [System.Text.UTF8Encoding]::new($false))
}

function Open-LoopLock {
    # Handle ditahan terbuka sampai finally. Windows melepas lock otomatis bila
    # proses mati paksa, jadi tidak perlu (dan tidak boleh) menghapus stale lock
    # dari proses lain.
    $dir = Split-Path -Parent $LockPath
    if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }

    try {
        $stream = [System.IO.File]::Open($LockPath, 'OpenOrCreate', 'ReadWrite', 'Read')
    }
    catch [System.IO.IOException] {
        $holder = 'tidak terbaca'
        try {
            $readOnly = [System.IO.File]::Open($LockPath, 'Open', 'Read', 'ReadWrite')
            try {
                $reader = New-Object System.IO.StreamReader($readOnly)
                $holder = $reader.ReadToEnd().Trim() -replace '[\r\n]+', ' '
                if ([string]::IsNullOrWhiteSpace($holder)) { $holder = 'tidak terbaca' }
                $reader.Dispose()
            }
            finally { $readOnly.Dispose() }
        }
        catch { }
        throw "lock dipegang proses lain ($LockPath). Pemegang: $holder. Tidak ada berkas yang diubah."
    }

    $stamp = (Get-Date).ToString('o')
    $bytes = [System.Text.Encoding]::UTF8.GetBytes("pid=$PID`nstarted=$stamp`n")
    $stream.SetLength(0)
    $stream.Write($bytes, 0, $bytes.Length)
    $stream.Flush()
    return $stream
}

function Close-LoopLock($stream) {
    # Hanya melepas lock milik proses ini. Bila lock tidak pernah didapat,
    # berkas milik proses lain tidak disentuh.
    if ($null -eq $stream) { return }
    try { $stream.Flush(); $stream.Dispose() } catch { }
    if (Test-Path -LiteralPath $LockPath) {
        Remove-Item -LiteralPath $LockPath -Force -ErrorAction SilentlyContinue
    }
}

function Get-StopReason($state, $counter) {
    if (Test-Path -LiteralPath $StopPath) { return 'STOP terpasang di docs/planner/STOP' }
    if ($state.actor -eq 'owner') { return 'actor=owner: menunggu keputusan pemilik' }
    if ($state.phase -eq 'done') { return 'phase=done: semua bagian selesai' }
    # Aturan batas: berhenti bila siklus yang SUDAH terpakai >= max_cycles.
    # (Konsisten memakai -ge di sini dan di dokumentasi; bukan -gt.)
    if ([int]$counter.cycle -ge [int]$counter.max_cycles) {
        return "cycle $($counter.cycle) mencapai max_cycles $($counter.max_cycles)"
    }
    return $null
}

function Get-CliFlags {
    # Probe `opencode run --help` sekali per proses. Bila CLI berubah, flag
    # yang hilang dilewati, bukan ditebak.
    if ($null -ne $script:CliFlags) { return $script:CliFlags }

    $help = ''
    $prev = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $help = (& opencode run --help 2>&1 | ForEach-Object { [string]$_ }) -join "`n"
    }
    catch { $help = '' }
    finally { $ErrorActionPreference = $prev }

    $script:CliFlags = [pscustomobject]@{
        Archived   = ($help -match '--archived')
        JsonFormat = ($help -match '--format')
        Title      = ($help -match '--title')
        Standalone = ($help -match '--standalone')
    }
    return $script:CliFlags
}

function Invoke-Captured($exe, [string[]]$arguments) {
    # Menangkap stdout+stderr native tanpa membuat setiap baris stderr menjadi
    # terminating error (ErrorActionPreference=Stop).
    $prev = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $text = (& $exe @arguments 2>&1 | ForEach-Object { [string]$_ }) -join "`n"
        $code = $LASTEXITCODE
    }
    finally { $ErrorActionPreference = $prev }

    return [pscustomobject]@{ text = $text; code = $code }
}

function Get-FailureLines($text) {
    # Bersihkan ANSI, ambil baris kegagalan nyata, buang peringatan unused.
    $clean = [regex]::Replace([string]$text, '\x1b\[[0-9;?]*[ -/]*[@-~]', '')
    return @(
        ($clean -split "`r?`n") |
            Where-Object { $_ -match 'error\[|error:|FAILED|panicked|test result: FAILED' } |
            Where-Object { $_ -notmatch 'warning: unused' } |
            ForEach-Object { $_.Trim() } |
            Where-Object { $_.Length -gt 0 }
    )
}

function Limit-Summary($text) {
    $flat = ([string]$text -replace "`r?`n", ' ' -replace '\s+', ' ').Trim()
    if ($flat.Length -le 200) { return $flat }
    return $flat.Substring(0, 199).TrimEnd() + [char]0x2026
}

function Invoke-Gate {
    # Gerbang verifikasi otomatis: check lalu test (berurutan, bukan paralel),
    # agar kegagalan kompilasi tidak menyamar sebagai kegagalan tes.
    $fails = New-Object System.Collections.Generic.List[string]

    $check = Invoke-Captured 'cargo' @('check', '--workspace', '-j', '1', '--color', 'never')
    if ($check.code -ne 0) {
        foreach ($line in (Get-FailureLines $check.text) | Select-Object -First 3) { $fails.Add($line) }
        if ($fails.Count -eq 0) { $fails.Add("cargo check keluar dengan kode $($check.code)") }
        return [pscustomobject]@{ status = 'fail'; summary = (Limit-Summary ('check: ' + ($fails -join ' | '))) }
    }

    $test = Invoke-Captured 'cargo' @('test', '--workspace', '-j', '1', '--color', 'never')
    if ($test.code -ne 0) {
        foreach ($line in (Get-FailureLines $test.text) | Select-Object -First 3) { $fails.Add($line) }
        if ($fails.Count -eq 0) { $fails.Add("cargo test keluar dengan kode $($test.code)") }
        return [pscustomobject]@{ status = 'fail'; summary = (Limit-Summary ('test: ' + ($fails -join ' | '))) }
    }

    return [pscustomobject]@{ status = 'pass'; summary = 'check 0, test 0' }
}

function Test-PauseAfter($since) {
    if ($null -eq $since) { return $false }
    $items = @(Get-ChildItem -LiteralPath $PlannerDir -Filter 'PAUSE-*.md' -File -ErrorAction SilentlyContinue)
    foreach ($item in $items) {
        if ($item.LastWriteTime -gt $since) { return $true }
    }
    return $false
}

function Read-RunMeta($text, $code) {
    # Parse defensif keluaran --format json. Skema bisa berubah: apa pun yang
    # gagal dibaca jatuh ke kode keluar + delta STATE.md.
    $meta = [pscustomobject]@{ status = ''; error = ''; session_id = ''; parsed = $false }
    if ([string]::IsNullOrWhiteSpace($text)) { return $meta }

    $candidates = New-Object System.Collections.Generic.List[string]
    $candidates.Add($text.Trim())
    $lines = @($text -split "`r?`n" | Where-Object { $_.Trim().Length -gt 0 })
    if ($lines.Count -gt 0) { $candidates.Add($lines[$lines.Count - 1].Trim()) }

    foreach ($candidate in $candidates) {
        if (-not ($candidate.StartsWith('{') -or $candidate.StartsWith('['))) { continue }
        try {
            $obj = $candidate | ConvertFrom-Json -ErrorAction Stop
        }
        catch { continue }

        $meta.parsed = $true
        foreach ($name in 'status', 'state', 'result') {
            if ($obj.PSObject.Properties.Name -contains $name) { $meta.status = [string]$obj.$name; break }
        }
        foreach ($name in 'error', 'message') {
            if ($obj.PSObject.Properties.Name -contains $name) { $meta.error = [string]$obj.$name; break }
        }
        foreach ($name in 'session_id', 'sessionID', 'session') {
            if ($obj.PSObject.Properties.Name -contains $name) { $meta.session_id = [string]$obj.$name; break }
        }
        return $meta
    }

    return $meta
}

function Invoke-Turn($state, $counter) {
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
    $flags = Get-CliFlags

    $runArgs = @('run', '--agent', $agent, '--auto')
    if ($flags.Archived) { $runArgs += '--archived' }
    if ($flags.JsonFormat) { $runArgs += @('--format', 'json') }
    if ($flags.Title) { $runArgs += @('--title', "loop $($state.section) / $agent / c$($counter.cycle)") }
    if ($Standalone -and $flags.Standalone) { $runArgs += '--standalone' }

    if ($DryRun) {
        Write-Host ('[dry-run] opencode ' + ($runArgs -join ' ') + ' "' + $prompt + '"') -ForegroundColor Yellow
        return [pscustomobject]@{ code = 0; log = ''; seconds = 0; started = $null; held = $false }
    }

    if (-not (Test-Path -LiteralPath $LogDir)) { New-Item -ItemType Directory -Path $LogDir -Force | Out-Null }
    $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
    $logPath = Join-Path $LogDir "turn-$stamp-$agent-c$($counter.cycle).log"

    # Tanda waktu diambil TEPAT sebelum proses agen mulai; dipakai gerbang
    # untuk mengenali PAUSE baru pada giliran yang sama.
    $started = Get-Date
    $clock = [System.Diagnostics.Stopwatch]::StartNew()

    Push-Location -LiteralPath $RepoRoot
    try {
        $run = Invoke-Captured 'opencode' ($runArgs + $prompt)
    }
    finally {
        Pop-Location
        $clock.Stop()
    }

    $meta = Read-RunMeta $run.text $run.code
    $log = New-Object System.Text.StringBuilder
    [void]$log.AppendLine("# turn $stamp agent=$agent section=$($state.section) cycle=$($counter.cycle)")
    [void]$log.AppendLine("# exit=$($run.code) parsed_json=$($meta.parsed) status=$($meta.status) session_id=$($meta.session_id)")
    if ($meta.error) { [void]$log.AppendLine("# error=$($meta.error)") }
    [void]$log.AppendLine('')
    [void]$log.Append($run.text)
    [System.IO.File]::WriteAllText($logPath, $log.ToString(), [System.Text.UTF8Encoding]::new($false))

    return [pscustomobject]@{
        code    = $run.code
        log     = $logPath
        seconds = [math]::Round($clock.Elapsed.TotalSeconds)
        started = $started
        held    = $true
    }
}

function Invoke-OneTurn {
    $counter = Read-Counter
    $state = Read-State

    $reason = Get-StopReason $state $counter
    if ($reason) {
        Write-Host "berhenti: $reason" -ForegroundColor Yellow
        return $false
    }

    $actorBefore = $state.actor
    $phaseBefore = $state.phase
    $turn = Invoke-Turn $state $counter

    if ($DryRun) {
        Write-Host "[dry-run] counter cycle=$($counter.cycle)/$($counter.max_cycles); STATE tidak disentuh" -ForegroundColor Yellow
        return $true
    }

    $after = Read-State
    if ($turn.code -ne 0) {
        # Giliran bisa menutup kotak surat lalu tetap keluar bukan-nol. Hanya
        # dianggap gagal bila STATE tidak berpindah.
        if ($after.actor -eq $actorBefore -and $after.phase -eq $phaseBefore) {
            Write-Host "[$($state.section)] $actorBefore c$($counter.cycle) | GAGAL exit $($turn.code) | $($turn.seconds)s | $($turn.log)" -ForegroundColor Red
            return $false
        }
    }

    # Gerbang verifikasi otomatis, hanya untuk serah-terima executor/fixer -> review.
    $verifyStatus = $Empty
    $verifySummary = $Empty
    $heldByGate = $false
    if (($actorBefore -eq 'executor' -or $actorBefore -eq 'fixer') -and $after.phase -eq 'review') {
        $gate = Invoke-Gate
        $verifyStatus = $gate.status
        $verifySummary = $gate.summary
        if ($gate.status -eq 'fail') {
            # Eskalasi tetap boleh lolos bila giliran ini menulis PAUSE-* baru
            # dan STATE memang beralih ke jalur pemilik/planner.
            $escalated = ($after.actor -eq 'owner') -or ($after.phase -in @('decide', 'blocked'))
            if (-not ($escalated -and (Test-PauseAfter $turn.started))) {
                $after.actor = 'fixer'
                $after.phase = 'verify'
                $heldByGate = $true
            }
        }
    }

    # Orkestrator pemegang kenaikan cycle: satu siklus = satu giliran eksekusi/fixer.
    if ($actorBefore -eq 'executor' -or $actorBefore -eq 'fixer') {
        $counter.cycle = [int]$counter.cycle + 1
        Write-Counter $counter
    }

    $after.cycle = [string]$counter.cycle
    $after.max_cycles = [string]$counter.max_cycles
    $after.verify_status = $verifyStatus
    $after.verify_summary = $verifySummary
    $after.updated = (Get-Date -Format 'yyyy-MM-dd')
    Write-State $after

    $next = 'owner'
    if (-not [string]::IsNullOrWhiteSpace($after.actor)) { $next = $after.actor }
    Write-Host "[$($state.section)] $actorBefore c$($counter.cycle) | verify=$verifyStatus | $($turn.seconds)s | $($turn.log)" -ForegroundColor Green
    Write-Host "  -> actor=$next phase=$($after.phase)" -ForegroundColor Green
    if ($heldByGate) {
        Write-Host "  -> gerbang MERAH: transisi ditahan ke fixer/verify ($verifySummary)" -ForegroundColor Red
    }
    return $true
}

if (-not (Get-Command opencode -ErrorAction SilentlyContinue) -and -not $DryRun) {
    throw 'opencode tidak ditemukan di PATH.'
}

switch ($Action) {
    'status' {
        $state = Read-State
        $counter = Read-Counter
        $show = {
            param($value)
            if ([string]::IsNullOrWhiteSpace($value)) { return $Empty }
            return $value
        }
        Write-Host "repo    : $RepoRoot"
        Write-Host "bagian  : $($state.section)"
        Write-Host "aktor   : $($state.actor)"
        Write-Host "fase    : $($state.phase)"
        Write-Host "siklus  : $($state.cycle) / $($state.max_cycles) (cermin STATE)"
        Write-Host "counter : $($counter.cycle) / $($counter.max_cycles)"
        if ([string]$state.cycle -ne [string]$counter.cycle) {
            Write-Host "selisih : STATE cycle $($state.cycle) != counter $($counter.cycle); counter yang berlaku" -ForegroundColor Yellow
        }
        Write-Host "verdict : $(& $show $state.verdict)"
        Write-Host "verify  : $(& $show $state.verify_status) $(& $show $state.verify_summary)"
        Write-Host "plan    : $(& $show $state.plan)"
        Write-Host "diag    : $(& $show $state.diag)"
        Write-Host "report  : $(& $show $state.report)"
        Write-Host "review  : $(& $show $state.review)"
        if (Test-Path -LiteralPath $StopPath) { Write-Host 'STOP    : terpasang' -ForegroundColor Yellow }
        $reason = Get-StopReason $state $counter
        if ($reason) { Write-Host "status  : berhenti, $reason" -ForegroundColor Yellow }
        else { Write-Host "status  : siap, giliran berikutnya: $($state.actor)" -ForegroundColor Green }
    }

    'next' {
        $lock = $null
        try {
            $lock = Open-LoopLock
            $ran = $false
            try { $ran = Invoke-OneTurn }
            catch { Write-Host "berhenti: $($_.Exception.Message)" -ForegroundColor Red }
            if ($ran) {
                $state = Read-State
                $counter = Read-Counter
                $reason = Get-StopReason $state $counter
                if ($reason) { Write-Host "giliran selesai; berhenti: $reason" -ForegroundColor Yellow }
            }
        }
        catch { Write-Host "berhenti: $($_.Exception.Message)" -ForegroundColor Red }
        finally { Close-LoopLock $lock }
    }

    'loop' {
        $lock = $null
        try {
            $lock = Open-LoopLock
            $turns = 0
            while ($true) {
                $state = Read-State
                $counter = Read-Counter
                $reason = Get-StopReason $state $counter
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
        catch { Write-Host "berhenti: $($_.Exception.Message)" -ForegroundColor Red }
        finally { Close-LoopLock $lock }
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
