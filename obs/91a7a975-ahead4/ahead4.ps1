# One-off (2026-12-11): ahead4 for the bot thread. Waits for go.flag (set by D:\slime-perf-out\queue.ps1 after hard4: before or after
# the frame night, by whether the PC is idle). In D:\slime-moves5: fetches origin main every 15 min until main's scripts/pc-curve.ps1
# knows the ahead600 arm (PR #1308), takes that main, builds it (below-normal), makes the log-keeping copy of main's own pc-curve.ps1,
# dry-runs and checks exactly main and ahead600 (24 games each, Fair and Hard, Secs 3600; ahead600's command differs from main's),
# then runs, with LARDER_OBS=C:\Users\Scott\Code\slime-curve-out\obs-ahead4,
#   pc-curve-keep.ps1 -Commit <sha> -Name ahead4 -Arms main,ahead600 -Steps 5,6 -Seeds 1-6 -Pips fair,hard -Secs 3600
#                     -Decided 0.01:30 -Parallel 4 -MinFreeGB 2 -Push
# After 8 played games it projects the total; past 8 h it stops and reruns the same Name with -Pips hard (the resume keeps the
# rows played). STALL after 90 min with no row; LOW DISK under 10 GB on D:. Pushes kept logs and obs CSVs to obs/<sha8>-ahead4/.
$ErrorActionPreference = "Continue"
$tree = 'D:\slime-moves5'; $x = 'D:\slime-ahead4-out'; $o = 'C:\Users\Scott\Code\slime-curve-out'; $g = "$o\git"
$ms = 'C:\Users\Scott\Code\milestones.log'; $keep = "$x\games"; $obsDir = "$o\obs-ahead4"; $want = ''
function Say($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) $m" | Add-Content "$x\ahead4.log" -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
function Mile($m) { Say $m; for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) ahead4: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
New-Item -ItemType Directory -Force $keep, $obsDir | Out-Null
while (@(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'").Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 30 }
Mile "rerun after the arm fix: first in the queue, then the 6:3 film, then the frame night"
while (-not (Test-Path "$x\go.flag")) { Start-Sleep -Seconds 30 }
while (@(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'").Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 30 }
$said = $false
while ($true) { git -C $tree fetch --quiet origin main 2>&1 | Out-Null; if (@(git -C $tree show origin/main:scripts/pc-curve.ps1 2>$null | Select-String -SimpleMatch 'ahead600').Count) { break }; if (-not $said) { $said = $true; Mile "main's pc-curve.ps1 has no ahead600 arm yet (PR #1308); checking every 15 min" }; Start-Sleep -Seconds 900 }
$want = (git -C $tree rev-parse --short=9 origin/main).Trim()
Mile "main $want has ahead600 in pc-curve.ps1: $((git -C $tree show origin/main:scripts/pc-curve.ps1 | Select-String -SimpleMatch 'ahead600' | ForEach-Object { $_.Line.Trim() }) -join ' | ')"
git -C $tree checkout --quiet --detach $want 2>&1 | ForEach-Object { Say "checkout: $_" }
$sha9 = (git -C $tree rev-parse --short=9 HEAD).Trim(); $sha = $sha9.Substring(0, 8)
$bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $tree -WindowStyle Hidden -RedirectStandardOutput "$x\build.out" -RedirectStandardError "$x\build.err" -PassThru
try { $bp.PriorityClass = 'BelowNormal' } catch {}
$null = $bp.Handle; $bp.WaitForExit()
Mile "SHA=$sha9 ($(git -C $tree log -1 --format='%s')): build rc $($bp.ExitCode); $(Get-Content "$x\build.err" -Tail 1)"
if ($bp.ExitCode -ne 0 -or $sha9 -ne $want) { Mile "ENDED: build failed or wrong SHA; not starting"; Mile "DONE"; exit 1 }
$orig = [System.IO.File]::ReadAllText("$tree\scripts\pc-curve.ps1")
$needle = 'Remove-Item $j.o, $j.e -ErrorAction SilentlyContinue'
$count = ([regex]::Matches($orig, [regex]::Escape($needle))).Count
if ($count -ne 1) { Mile "ENDED: pc-curve.ps1 at $sha9 has $count copies of the per-game Remove-Item, not 1; not starting"; Mile "DONE"; exit 1 }
[System.IO.File]::WriteAllText("$x\pc-curve-keep.ps1", $orig.Replace($needle, "Move-Item `$j.o, `$j.e -Destination '$keep' -Force -ErrorAction SilentlyContinue"), (New-Object System.Text.UTF8Encoding($true)))
# #1308 added ahead600 to $ArmKeys only, and the arm check reads $ArmDials (base1's built-in ahead has both), so the copy adds
# $ArmDials["ahead600"] = "" (main's plan, nothing more) before that check, as scav1's copy did for its off/on arms.
$kc = [System.IO.File]::ReadAllText("$x\pc-curve-keep.ps1"); $armLine = 'foreach ($a in $Arms) { if (-not $ArmDials.ContainsKey($a)'
if (([regex]::Matches($kc, [regex]::Escape($armLine))).Count -ne 1) { Mile "ENDED: pc-curve.ps1 at $sha9 has no single arm-check line; not starting"; Mile "DONE"; exit 1 }
[System.IO.File]::WriteAllText("$x\pc-curve-keep.ps1", $kc.Replace($armLine, "# ahead4 (copy only): ahead600 is main's plan; its game key comes from `$ArmKeys.`r`n`$ArmDials[`"ahead600`"] = `"`"`r`n" + $armLine), (New-Object System.Text.UTF8Encoding($true)))
$script = "$x\pc-curve-keep.ps1"
$armNames = @('main', 'ahead600')
function Dry([string]$pips) {
    $base = "-Tree '$tree' -Out '$o' -Commit $sha9 -Name ahead4 -Arms main,ahead600 -Steps 5,6 -Seeds 1,2,3,4,5,6 -Pips $pips -Secs 3600 -Decided 0.01:30 -Parallel 4 -MinFreeGB 2"
    $dry = powershell -ExecutionPolicy Bypass -Command "& '$script' -DryRun -Play '$tree' $base" 2>&1 | ForEach-Object { "$_" }
    $lines = @($dry | Where-Object { $_ -match '^dry:' }); $lines | Set-Content "$x\dry-$($pips -replace ',', '-').txt" -Encoding utf8
    $per = if ($pips -eq 'hard') { 12 } else { 24 }
    $problems = @()
    $arms = @($lines | ForEach-Object { ($_ -split ' ')[1] } | Sort-Object -Unique)
    if (($arms -join ',') -ne 'ahead600,main') { $problems += "arms are $($arms -join ',')" }
    foreach ($a in $armNames) { $c = @($lines | Where-Object { $_ -match "^dry: $a " }).Count; if ($c -ne $per) { $problems += "$a has $c games" } }
    if (@($lines | Where-Object { $_ -notmatch "league=\d+:\d+:3600:($($pips -replace ',', '|')) " }).Count) { $problems += "not every game is $pips at Secs 3600" }
    $m = @($lines | Where-Object { $_ -match '^dry: main 5 3 ' } | ForEach-Object { ($_ -split ' :: ', 2)[1] }); $a6 = @($lines | Where-Object { $_ -match '^dry: ahead600 5 3 ' } | ForEach-Object { ($_ -split ' :: ', 2)[1] })
    if (-not $m.Count -or -not $a6.Count -or $m[0] -eq $a6[0]) { $problems += "ahead600's command is not apart from main's" }
    $ok = $lines.Count -gt 0 -and -not $problems.Count
    Mile "dry run ($pips): $($lines.Count) games, arms $($arms -join ','); check (main and ahead600, $per each, $pips, Secs 3600, ahead600 apart from main) $(if ($ok) { 'OK' } else { "FAILED: $($problems -join '; ')$(if (-not $lines.Count) { "; last: $(($dry | Select-Object -Last 2) -join ' | ')" })" }); ahead600 5:3 line: $(if ($a6.Count) { $a6[0].Substring(0, [Math]::Min(200, $a6[0].Length)) })"
    return [pscustomobject]@{ Ok = $ok; Base = $base; Count = $lines.Count; Name = $pips -replace ',', '-' }
}
function Tree-Of([int]$root) { $all = @(Get-CimInstance Win32_Process); $ids = @($root); $grow = $true; while ($grow) { $grow = $false; foreach ($pr in $all) { if ($ids -contains [int]$pr.ParentProcessId -and $ids -notcontains [int]$pr.ProcessId) { $ids += [int]$pr.ProcessId; $grow = $true } } }; $ids }
$runName = 'ahead4'
function Played { @(Get-Content "$o\curve-$sha-ahead4.txt" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^CURVE ' -and $_ -match ' secs=' }) }
function Rows { @(Get-Content "$o\curve-$sha-ahead4.txt" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^CURVE ' }) }
function Launch($d) {
    $env:LARDER_OBS = $obsDir
    $pp = Start-Process powershell -ArgumentList '-ExecutionPolicy', 'Bypass', '-Command', "`"& '$script' $($d.Base) -Push`"" -WindowStyle Hidden -RedirectStandardOutput "$x\run-$($d.Name).log" -RedirectStandardError "$x\run-$($d.Name).err" -PassThru
    Remove-Item Env:LARDER_OBS -ErrorAction SilentlyContinue
    $null = $pp.Handle; $pp
}
$d = Dry 'fair,hard'
if (-not $d.Ok) { Mile "ENDED: dry check failed; not starting"; Mile "DONE"; exit 1 }
$tStart = Get-Date; $t0 = $tStart; $restarted = $false; $runTag = $d.Name
$p = Launch $d
Mile "STARTED ahead4 at $sha, PID $($p.Id), $($d.Count) games (main, ahead600; Fair and Hard; Secs 3600), -Parallel 4, MinFreeGB 2; LARDER_OBS $obsDir; rows curve-$sha-ahead4.txt; game logs kept in $keep"
$judged = $false; $lastN = 0; $lastAt = Get-Date; $stallSaid = $false; $diskSaid = $false
while (-not $p.HasExited) {
    Start-Sleep -Seconds 60
    $n = (Rows).Count
    if ($n -ne $lastN) { $lastN = $n; $lastAt = Get-Date; $stallSaid = $false }
    elseif (-not $stallSaid -and ((Get-Date) - $lastAt).TotalMinutes -ge 90) { $stallSaid = $true; Mile "STALL: no new row for 90 min ($n rows so far); last run log line: $(Get-Content "$x\run-$runTag.log" -Tail 1)" }
    $free = (Get-PSDrive D).Free / 1GB
    if (-not $diskSaid -and $free -lt 10) { $diskSaid = $true; Mile "LOW DISK: D: has $([math]::Round($free, 1)) GB free" }
    if (-not $judged) {
        $pn = (Played).Count
        if ($pn -ge 8) {
            $judged = $true; $el = ((Get-Date) - $t0).TotalMinutes; $proj = $el / $pn * $d.Count
            Mile "first $pn games played in $([math]::Round($el, 1)) min; projected $([math]::Round($proj, 0)) min for $($d.Count) games (early games are the short ones, so this reads low)"
            if ($proj -gt 480) {
                foreach ($id in (Tree-Of $p.Id | Sort-Object -Descending)) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue }
                Start-Sleep -Seconds 3
                foreach ($gp in @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'")) { if ($gp.ExecutablePath -like "$tree\*") { Stop-Process -Id $gp.ProcessId -Force -ErrorAction SilentlyContinue } }
                Mile "over 8 h projected: stopped with $((Played).Count) played rows; Fair dropped, rerunning Hard only under the same Name (played Hard rows kept)"
                $d = Dry 'hard'
                if (-not $d.Ok) { Mile "ENDED: Hard-only dry check failed; not restarting"; break }
                $restarted = $true; $runTag = $d.Name; $p = Launch $d
                Mile "STARTED ahead4 Hard only at $sha, PID $($p.Id), $($d.Count) games"
            }
        }
    }
}
$wall = [int]((Get-Date) - $tStart).TotalSeconds
function Res($l) { if ($l -match ' how=won') { 'W' } elseif ($l -match ' how=lost') { 'L' } elseif ($l -match ' how=decided') { if ($l -match ' won=1') { 'W' } else { 'L' } } else { 'O' } }
$all = Rows; $pl = @($all | Where-Object { $_ -match ' secs=' })
$tab = foreach ($a in $armNames) {
    $r = @($pl | Where-Object { $_ -match "^CURVE arm=$a " })
    $cells = foreach ($st in 5, 6) { foreach ($pp in 'fair', 'hard') { $res = @($r | Where-Object { $_ -match " step=$st " -and $_ -match " pip=$pp " } | ForEach-Object { Res $_ }); if ($res.Count) { "s$st $pp $(@($res | Where-Object { $_ -eq 'W' }).Count)/$(@($res | Where-Object { $_ -ne 'O' }).Count) of $($res.Count)" } } }
    $res = @($r | ForEach-Object { Res $_ })
    "$a $(@($res | Where-Object { $_ -eq 'W' }).Count)/$(@($res | Where-Object { $_ -ne 'O' }).Count) of $($r.Count) ($($cells -join ', '))"
}
$tab | Set-Content "$x\ahead4-table.txt" -Encoding utf8
$rowsCommit = (git -C $g log -1 --format=%h -- "curve-$sha-$runName.txt").Trim()
$csvs = @(Get-ChildItem $obsDir -File -Filter *.csv -ErrorAction SilentlyContinue)
$obsCsvs = @($csvs | Where-Object { $_.Name -like 'obs-*' })
$obsRows = 0; foreach ($f in $obsCsvs) { $obsRows += @(Get-Content $f.FullName | Where-Object { $_ -match '^\d' }).Count }
$allRows = 0; foreach ($f in $csvs) { $allRows += @(Get-Content $f.FullName | Where-Object { $_ -match '^\d' }).Count }
$kept = @(Get-ChildItem $keep -File -ErrorAction SilentlyContinue)
$keptOut = @($kept | Where-Object { $_.Extension -eq '.out' }).Count
$keptMB = [math]::Round((($kept | Measure-Object Length -Sum).Sum) / 1MB, 1)
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$g\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $g pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$g\obs\$sha-ahead4"; New-Item -ItemType Directory -Force "$dst\games" | Out-Null
    foreach ($f in $kept) {
        if ($f.Length -gt 5MB) {
            $inS = [System.IO.File]::OpenRead($f.FullName); $outS = [System.IO.File]::Create("$dst\games\$($f.Name).gz")
            $gz = New-Object System.IO.Compression.GZipStream($outS, [System.IO.Compression.CompressionMode]::Compress)
            $inS.CopyTo($gz); $gz.Close(); $outS.Close(); $inS.Close()
        } else { Copy-Item $f.FullName "$dst\games" -Force }
    }
    foreach ($f in $csvs) { Copy-Item $f.FullName $dst -Force }
    Copy-Item "$x\pc-curve-keep.ps1", "$x\ahead4.ps1" $dst -Force
    Get-ChildItem $x -Filter 'dry-*.txt' | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    git -C $g add "obs/$sha-ahead4" 2>&1 | Out-Null
    if (@(git -C $g diff --cached --name-only).Count -eq 0) { $commit = 'nothing new'; break }
    git -C $g commit --quiet -m "ahead4 game logs and obs CSVs from $env:COMPUTERNAME on $sha" 2>&1 | Out-Null
    git -C $g push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $g log -1 --format=%h -- "obs/$sha-ahead4").Trim(); break }
    git -C $g pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "ENDED ahead4$(if ($restarted) { ' (Fair dropped after the projection; Hard only)' }): $($all.Count) rows ($($pl.Count) played); wall $wall s; rows commit $rowsCommit; won/decided (how=decided by won=): $($tab -join ' ; '); obs CSVs: $($obsCsvs.Count) obs-*.csv with $obsRows rows ($($csvs.Count) csv files, $allRows rows in all); game logs $($kept.Count) files ($keptOut .out), $keptMB MB; pushed obs/$sha-ahead4/, commit $commit; last line: $(Get-Content "$x\run-$runTag.log" -Tail 1)"
Mile "DONE"