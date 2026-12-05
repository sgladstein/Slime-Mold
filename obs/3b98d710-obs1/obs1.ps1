# One-off (2026-12-05): obs1 for the bot thread, after base1 (runner PID 14164) ends. In D:\slime-moves5: fetches origin main,
# which must include #1220 (git log --oneline origin/main | grep -m1 "#1220"; re-checked every 10 min), checks it out, builds
# (below-normal), makes the log-keeping copy of that checkout's pc-curve.ps1 (pc-curve-keep.ps1: RowOf's per-game Remove-Item
# becomes a Move-Item into D:\slime-obs1-out\games, as for ahead1), dry-runs it and checks the arm is exactly ahead (24 games,
# Secs 1800, ahead=30), then runs, with LARDER_OBS=C:\Users\Scott\Code\slime-curve-out\obs-obs1,
#   pc-curve-keep.ps1 -Commit <sha> -Name obs1 -Arms ahead -Steps 5,6 -Seeds 7-12 -Pips fair,hard -Secs 1800 -Decided 0.01:30
#                     -Parallel 4 -MinFreeGB 2 -Push
# After 8 played games it projects the total; past 5 h it stops and restarts with -Pips hard, same Name (played rows kept and
# not replayed). At the end pushes the kept .out/.err files (gzipped if over 5 MB) and the obs CSVs to curve-out obs/<sha8>-obs1/.
$ErrorActionPreference = "Continue"
$tree = 'D:\slime-moves5'; $x = 'D:\slime-obs1-out'; $o = 'C:\Users\Scott\Code\slime-curve-out'; $g = "$o\git"
$ms = 'C:\Users\Scott\Code\milestones.log'; $keep = "$x\games"; $obsDir = "$o\obs-obs1"
function Say($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) $m" | Add-Content "$x\obs1.log" -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
function Mile($m) { Say $m; for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) obs1: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
function Tree-Of([int]$root) { $all = @(Get-CimInstance Win32_Process); $ids = @($root); $grow = $true; while ($grow) { $grow = $false; foreach ($p in $all) { if ($ids -contains [int]$p.ParentProcessId -and $ids -notcontains [int]$p.ProcessId) { $ids += [int]$p.ProcessId; $grow = $true } } }; $ids }
New-Item -ItemType Directory -Force $keep, $obsDir | Out-Null
Mile "waiting for base1 (runner PID 14164) to end"
while (Get-Process -Id 14164 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
$said = $false
while ($true) {
    git -C $tree fetch --quiet origin main 2>&1 | Out-Null
    $hit = @(git -C $tree log --oneline origin/main | Select-String -Pattern '#1220' | Select-Object -First 1)
    if ($hit.Count) { break }
    if (-not $said) { Mile "origin/main ($((git -C $tree rev-parse --short=9 origin/main).Trim())) has no #1220 yet; checking every 10 min"; $said = $true }
    Start-Sleep -Seconds 600
}
$full = (git -C $tree rev-parse origin/main).Trim(); $sha9 = $full.Substring(0, 9); $sha = $full.Substring(0, 8)
git -C $tree checkout --quiet --detach $full 2>&1 | ForEach-Object { Say "checkout: $_" }
$bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $tree -WindowStyle Hidden -RedirectStandardOutput "$x\build.out" -RedirectStandardError "$x\build.err" -PassThru
try { $bp.PriorityClass = 'BelowNormal' } catch {}
$null = $bp.Handle; $bp.WaitForExit()
Mile "SHA=$sha9 ($(git -C $tree log -1 --format='%s'); has $($hit[0].Line)): build rc $($bp.ExitCode); $(Get-Content "$x\build.err" -Tail 1)"
if ($bp.ExitCode -ne 0) { Mile "ENDED: build failed; not starting"; Mile "DONE"; exit 1 }

$orig = [System.IO.File]::ReadAllText("$tree\scripts\pc-curve.ps1")
$needle = 'Remove-Item $j.o, $j.e -ErrorAction SilentlyContinue'
$count = ([regex]::Matches($orig, [regex]::Escape($needle))).Count
if ($count -ne 1) { Mile "ENDED: pc-curve.ps1 at $sha9 has $count copies of the per-game Remove-Item, not 1; not starting"; Mile "DONE"; exit 1 }
[System.IO.File]::WriteAllText("$x\pc-curve-keep.ps1", $orig.Replace($needle, "Move-Item `$j.o, `$j.e -Destination '$keep' -Force -ErrorAction SilentlyContinue"), (New-Object System.Text.UTF8Encoding($true)))
$script = "$x\pc-curve-keep.ps1"

function Dry([string]$pips) {
    $base = "-Tree '$tree' -Out '$o' -Commit $sha9 -Name obs1 -Arms ahead -Steps 5,6 -Seeds 7,8,9,10,11,12 -Pips $pips -Secs 1800 -Decided 0.01:30 -Parallel 4 -MinFreeGB 2"
    $dry = powershell -ExecutionPolicy Bypass -Command "& '$script' -DryRun -Play '$tree' $base" 2>&1 | ForEach-Object { "$_" }
    $lines = @($dry | Where-Object { $_ -match '^dry:' }); $lines | Set-Content "$x\dry-$($pips -replace ',', '-').txt" -Encoding utf8
    $want = if ($pips -eq 'hard') { 12 } else { 24 }
    $problems = @()
    $arms = @($lines | ForEach-Object { ($_ -split ' ')[1] } | Sort-Object -Unique)
    if (($arms -join ',') -ne 'ahead') { $problems += "arms are $($arms -join ',')" }
    if ($lines.Count -ne $want) { $problems += "$($lines.Count) games, not $want" }
    if (@($lines | Where-Object { $_ -notmatch 'league=\d+:\d+:1800:' }).Count) { $problems += 'not every game has Secs 1800' }
    if (@($lines | Where-Object { $_ -notmatch 'ahead=30(?![\d.])' }).Count) { $problems += 'not every game has ahead=30' }
    $ok = $lines.Count -gt 0 -and -not $problems.Count
    Mile "dry run ($pips): $($lines.Count) games, arms $($arms -join ','); check (exactly ahead, $want games, Secs 1800, ahead=30) $(if ($ok) { 'OK' } else { "FAILED: $($problems -join '; ')$(if (-not $lines.Count) { "; last: $(($dry | Select-Object -Last 2) -join ' | ')" })" })"
    return [pscustomobject]@{ Ok = $ok; Base = $base; Count = $lines.Count }
}
function Played { @(Get-Content "$o\curve-$sha-obs1.txt" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^CURVE ' -and $_ -match ' secs=' }) }
function Launch($d, [string]$tag) {
    $env:LARDER_OBS = $obsDir
    $p = Start-Process powershell -ArgumentList '-ExecutionPolicy', 'Bypass', '-Command', "`"& '$script' $($d.Base) -Push`"" -WindowStyle Hidden -RedirectStandardOutput "$x\run-$tag.log" -RedirectStandardError "$x\run-$tag.err" -PassThru
    Remove-Item Env:LARDER_OBS -ErrorAction SilentlyContinue
    $null = $p.Handle; $p
}

$d = Dry 'fair,hard'
if (-not $d.Ok) { Mile "ENDED: dry check failed; not starting"; Mile "DONE"; exit 1 }
$tStart = Get-Date; $t0 = $tStart; $restarted = $false
$p = Launch $d 'fairhard'
Mile "STARTED obs1 at $sha, PID $($p.Id), $($d.Count) games (ahead only), -Secs 1800, -Parallel 4, MinFreeGB 2; LARDER_OBS $obsDir; rows curve-$sha-obs1.txt; game logs kept in $keep"
$judged = $false
while (-not $p.HasExited) {
    Start-Sleep -Seconds 60
    if ($judged) { continue }
    $n = (Played).Count
    if ($n -ge 8) {
        $judged = $true; $el = ((Get-Date) - $t0).TotalMinutes; $proj = $el / $n * $d.Count
        Mile "first $n games played in $([math]::Round($el, 1)) min; projected $([math]::Round($proj, 0)) min for $($d.Count) games"
        if ($proj -gt 300) {
            foreach ($id in (Tree-Of $p.Id | Sort-Object -Descending)) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue }
            Start-Sleep -Seconds 3
            foreach ($gp in @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'")) { if ($gp.ExecutablePath -like "$tree\*") { Stop-Process -Id $gp.ProcessId -Force -ErrorAction SilentlyContinue } }
            $partial = (Played).Count
            Mile "over 5 h projected: stopped with $partial played rows kept in curve-$sha-obs1.txt; restarting as obs1 with -Pips hard (played rows are not replayed)"
            $d = Dry 'hard'
            if (-not $d.Ok) { Mile "ENDED: hard-only dry check failed; not restarting"; break }
            $restarted = $true; $p = Launch $d 'hard'
            Mile "STARTED obs1 (hard only) at $sha, PID $($p.Id), $($d.Count) games in plan"
        }
    }
}
$wall = [int]((Get-Date) - $tStart).TotalSeconds
$all = @(Get-Content "$o\curve-$sha-obs1.txt" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^CURVE ' }); $pl = @($all | Where-Object { $_ -match ' secs=' })
$cells = foreach ($st in 5, 6) { foreach ($pp in 'fair', 'hard') { $rs = @($pl | Where-Object { $_ -match " step=$st " -and $_ -match " pip=$pp " }); if ($rs.Count) { "s$st $pp $(@($rs | Where-Object { $_ -match ' how=won' }).Count)/$(@($rs | Where-Object { $_ -match ' how=(won|lost)' }).Count) of $($rs.Count)" } } }
$tab = "ahead $(@($pl | Where-Object { $_ -match ' how=won' }).Count)/$(@($pl | Where-Object { $_ -match ' how=(won|lost)' }).Count) of $($pl.Count) ($($cells -join ', '))"
$tab | Set-Content "$x\obs1-table.txt" -Encoding utf8
$rowsCommit = (git -C $g log -1 --format=%h -- "curve-$sha-obs1.txt").Trim()
$csvs = @(Get-ChildItem $obsDir -File -Filter *.csv -ErrorAction SilentlyContinue)
$obsCsvs = @($csvs | Where-Object { $_.Name -like 'obs-*' })
$obsRows = 0; foreach ($f in $obsCsvs) { $obsRows += @(Get-Content $f.FullName | Where-Object { $_ -match '^\d' }).Count }
$allRows = 0; foreach ($f in $csvs) { $allRows += @(Get-Content $f.FullName | Where-Object { $_ -match '^\d' }).Count }
$kept = @(Get-ChildItem $keep -File -ErrorAction SilentlyContinue)
$keptMB = [math]::Round((($kept | Measure-Object Length -Sum).Sum) / 1MB, 1)
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$g\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $g pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$g\obs\$sha-obs1"; New-Item -ItemType Directory -Force "$dst\games" | Out-Null
    foreach ($f in $kept) {
        if ($f.Length -gt 5MB) {
            $inS = [System.IO.File]::OpenRead($f.FullName); $outS = [System.IO.File]::Create("$dst\games\$($f.Name).gz")
            $gz = New-Object System.IO.Compression.GZipStream($outS, [System.IO.Compression.CompressionMode]::Compress)
            $inS.CopyTo($gz); $gz.Close(); $outS.Close(); $inS.Close()
        } else { Copy-Item $f.FullName "$dst\games" -Force }
    }
    foreach ($f in $csvs) { Copy-Item $f.FullName $dst -Force }
    Copy-Item "$x\pc-curve-keep.ps1", "$x\obs1.ps1" $dst -Force
    Get-ChildItem $x -Filter 'dry-*.txt' | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    git -C $g add "obs/$sha-obs1" 2>&1 | Out-Null
    if (@(git -C $g diff --cached --name-only).Count -eq 0) { $commit = 'nothing new'; break }
    git -C $g commit --quiet -m "obs1 game logs and obs CSVs from $env:COMPUTERNAME on $sha" 2>&1 | Out-Null
    git -C $g push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $g log -1 --format=%h -- "obs/$sha-obs1").Trim(); break }
    git -C $g pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "ENDED obs1$(if ($restarted) { ' (restarted hard only)' }): $($all.Count) rows ($($pl.Count) played); wall $wall s; rows commit $rowsCommit; won/decided: $tab; obs CSVs: $($obsCsvs.Count) obs-*.csv with $obsRows rows ($($csvs.Count) csv files, $allRows rows in all); game logs $($kept.Count) files, $keptMB MB; pushed obs/$sha-obs1/, commit $commit; last line: $(Get-Content "$x\run-$(if ($restarted) { 'hard' } else { 'fairhard' }).log" -Tail 1)"
Mile "DONE"
