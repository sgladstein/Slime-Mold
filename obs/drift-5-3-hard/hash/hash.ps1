# One-off (2026-12-12): f) the drift hunt, after part e (runner PID 7460) ends. lw-drift.exe (cd77a44d5, storm5's build) plays
# main 5:3 Hard twice, one at a time, with the drift check's command (cmd.txt) plus LARDER_HASH=1; diffs the HASH lines to the
# first tick and the buffers that differ. Then both again with LARDER_HASH_PASSES=T-30:T+1 (and LARDER_HASH=1), and the PASS lines
# diffed to the first pass that differs. Holds set, owner-playing and 2 GB RAM waits; 3 h cap a run. Pushes to obs/drift-5-3-hard/hash/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-drift\hash'; $dir = 'D:\slime-moves5'; $exe = 'D:\slime-drift\lw-drift.exe'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) drift-hash: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\hash.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
function Short($l) { (@('how', 'won', 'secs', 'alive', 'killed', 'mould') | ForEach-Object { if ($l -match " $_=(\S+)") { "$_=$($Matches[1])" } }) -join ' ' }
foreach ($e in 'STRAT_DBG', 'LARDER_HASH', 'LARDER_HASH_PASSES', 'LARDER_FILM', 'LARDER_FILM_AT', 'LARDER_OBS') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }
Mile "waiting for part e (runner PID 7460) to end"
while (Get-Process -Id 7460 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
$dl = @(Get-Content 'D:\slime-storm5-out\dry-storm5.txt' | Where-Object { $_ -match '^dry: main 5 3 hard :: ' })
$argline = ($dl[0] -split ' :: ', 2)[1]; $argline = $argline.Substring($argline.IndexOf(' league=') + 1)
$null = $argline -match '^(league=5:3:3600:hard decided=\S+) (.*?)plan=(.+)$'
$args2 = @($Matches[1] -split ' ') + @(($Matches[2].Trim() -split ' ') | Where-Object { $_ }) + @("`"plan=$($Matches[3])`"")
"exe $exe (cd77a44d5), MD5 $((Get-FileHash $exe -Algorithm MD5).Hash.ToLower()), run from $dir`r`nSTRAT_DBG=1 LARDER_HASH=1 [LARDER_HASH_PASSES=...] $exe $($args2 -join ' ')" | Set-Content "$x\cmd.txt" -Encoding utf8
function Play($run, $passes) {
    while (OwnerPlaying) { Start-Sleep -Seconds 30 }
    while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    $env:STRAT_DBG = '1'; $env:LARDER_HASH = '1'; if ($passes) { $env:LARDER_HASH_PASSES = $passes }
    $t0 = Get-Date
    try { $proc = Start-Process $exe -ArgumentList $args2 -WorkingDirectory $dir -WindowStyle Hidden -RedirectStandardOutput "$x\$run.stdout.log" -RedirectStandardError "$x\$run.stderr.log" -PassThru }
    finally { foreach ($e in 'STRAT_DBG', 'LARDER_HASH', 'LARDER_HASH_PASSES') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue } }
    $null = $proc.Handle
    if (-not $proc.WaitForExit(3 * 3600 * 1000)) { Stop-Process -Id $proc.Id -Force; Mile "run $run killed after 3 h" }
    $lg = @(Get-Content "$x\$run.stdout.log", "$x\$run.stderr.log" | Where-Object { $_ -match '^league ' } | Select-Object -First 1)
    $h = @(Select-String "$x\$run.stdout.log" -Pattern '^HASH tick ').Count; $pp = @(Select-String "$x\$run.stdout.log" -Pattern '^PASS tick ').Count
    Mile "run $run$(if ($passes) { " (passes $passes)" }): exit $($proc.ExitCode), wall $([int]((Get-Date) - $t0).TotalSeconds) s; $h HASH lines, $pp PASS lines; $(if ($lg.Count) { Short $lg[0] } else { '(no league line)' })"
}
function Bufs($l) { $d = @{}; $w = $l -split ' '; for ($i = 0; $i -lt $w.Count - 1; $i++) { if ($w[$i + 1] -match '^[0-9a-f]{16}$') { $d[$w[$i]] = $w[$i + 1] } }; $d }
function FirstDiff($fa, $fb, $pat) {
    $a = @(Get-Content $fa | Where-Object { $_ -match $pat }); $b = @(Get-Content $fb | Where-Object { $_ -match $pat })
    for ($i = 0; $i -lt [Math]::Min($a.Count, $b.Count); $i++) {
        if ($a[$i] -ne $b[$i]) {
            $da = Bufs $a[$i]; $db = Bufs $b[$i]; $names = @($da.Keys | Where-Object { $da[$_] -ne $db[$_] } | Sort-Object)
            $head = ($a[$i] -split ' walkers ')[0]
            return @{ i = $i; line = $a[$i]; head = $head; bufs = $names; prev = $(if ($i) { ($a[$i - 1] -split ' walkers ')[0] } else { '' }); other = ($b[$i] -split ' walkers ')[0] }
        }
    }
    return @{ i = -1; n = [Math]::Min($a.Count, $b.Count); na = $a.Count; nb = $b.Count }
}
$out = @()
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Play 'hash-a' $null; Play 'hash-b' $null
    $d = FirstDiff "$x\hash-a.stdout.log" "$x\hash-b.stdout.log" '^HASH tick '
    if ($d.i -lt 0) { $out += "HASH: all $($d.n) common lines match (a $($d.na), b $($d.nb))"; Mile "HASH lines match to the end; no pass probe" }
    else {
        $t = if ($d.head -match '^HASH tick (\d+)') { [int64]$Matches[1] } else { 0 }
        $out += "HASH: first differing line #$($d.i): [$($d.head)] (b: [$($d.other)]), buffers that differ: $($d.bufs -join ', '); the line before: [$($d.prev)]"
        Mile "first HASH difference at tick $t (line #$($d.i)), buffers $($d.bufs -join ', ')"
        $win = "$([Math]::Max(0, $t - 30)):$($t + 1)"
        Play 'pass-a' $win; Play 'pass-b' $win
        $p = FirstDiff "$x\pass-a.stdout.log" "$x\pass-b.stdout.log" '^PASS tick '
        if ($p.i -lt 0) { $out += "PASS ($win): all $($p.n) common PASS lines match (a $($p.na), b $($p.nb)): the two did not part inside the window this time" }
        else { $out += "PASS ($win): first differing pass line #$($p.i): [$($p.head)] (b: [$($p.other)]), buffers that differ: $($p.bufs -join ', '); the pass before: [$($p.prev)]" }
        $d2 = FirstDiff "$x\pass-a.stdout.log" "$x\pass-b.stdout.log" '^HASH tick '
        $out += if ($d2.i -lt 0) { "HASH in the pass runs: all $($d2.n) common lines match" } else { "HASH in the pass runs: first differing [$($d2.head)], buffers $($d2.bufs -join ', ')" }
    }
} finally { foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue } }
$out | Set-Content "$x\summary.txt" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\drift-5-3-hard\hash"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $x -File | ForEach-Object { if ($_.Length -gt 5MB) { & gzip -kf $_.FullName; Copy-Item "$($_.FullName).gz" $dst -Force } else { Copy-Item $_.FullName $dst -Force } }
    Copy-Item 'D:\slime-drift\hash.ps1' $dst -Force
    git -C $gitDir add obs/drift-5-3-hard/hash 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Drift hunt: HASH and PASS probes, main 5:3 Hard twice on cd77a44d5 from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/drift-5-3-hard/hash).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: $($out -join ' || '); pushed obs/drift-5-3-hard/hash/, commit $commit"
