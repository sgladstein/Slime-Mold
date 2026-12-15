# One-off (2026-12-12, resumed 12-15): wave1 for the bot thread, the first job after the 12-12 pause. In D:\slime-moves5:
# fetches origin main every 15 min until it holds research/drills/wave1-arms.txt (PR #1338), takes that main, builds it (below-normal),
# makes the log-keeping copy of its pc-curve.ps1, dry-runs and checks: main among the arms, 12 Hard games each at Secs 3600, each other
# arm's plan apart from main's; then runs, with LARDER_OBS=C:\Users\Scott\Code\slime-curve-out\obs-wave1,
#   pc-curve-keep.ps1 -Commit <sha> -Name wave1 -ArmFile research/drills/wave1-arms.txt -Steps 5,6 -Seeds 1-6 -Pips hard
#                     -Secs 3600 -Decided 0.01:30 -Parallel 2 -MinFreeGB 2 -Push
# Reports the projection and the least free RAM over the first 8 played games (no restart). STALL after 90 min with no row.
$ErrorActionPreference = "Continue"
$tree = 'D:\slime-moves5'; $x = 'D:\slime-wave1-out'; $o = 'C:\Users\Scott\Code\slime-curve-out'; $g = "$o\git"
$ms = 'C:\Users\Scott\Code\milestones.log'; $keep = "$x\games"; $obsDir = "$o\obs-wave1"; $want = ''
function Say($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) $m" | Add-Content "$x\wave1.log" -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
function Mile($m) { Say $m; for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) wave1: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
New-Item -ItemType Directory -Force $keep, $obsDir | Out-Null
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInW { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return 0; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function WhyWait { if (@(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'" | Where-Object { $_.ExecutablePath -notlike 'D:\*' }).Count) { return 'Scott is playing' }; $f = (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB; if ($f -lt 2) { return "$([math]::Round($f, 2)) GB RAM free, under the 2 GB floor" }; $null }
function WaitClear($what) { $last = ''; while ($true) { $w = WhyWait; if (-not $w) { if ($last) { Mile "$what may go ahead now" }; return }; $kind = $w -replace '[\d.]+', '#'; if ($kind -ne $last) { $last = $kind; Mile "$what WAITS: $w; checking every minute (no idle wait for this start: Scott asked, 12-15 15:09Z)" }; Start-Sleep -Seconds 60 } }
WaitClear 'the build'
while (@(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'").Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 30 }
$said = $false
while ($true) { git -C $tree fetch --quiet origin main 2>&1 | Out-Null; git -C $tree cat-file -e origin/main:research/drills/wave1-arms.txt 2>$null; $hasArms = $LASTEXITCODE -eq 0; if ($hasArms) { break }; if (-not $said) { $said = $true; Mile "main has no research/drills/wave1-arms.txt yet (PR #1338); checking every 15 min" }; Start-Sleep -Seconds 900 }
$want = (git -C $tree rev-parse --short=9 origin/main).Trim()
Mile "main $want holds wave1-arms.txt; arms: $((git -C $tree show origin/main:research/drills/wave1-arms.txt | Where-Object { $_ -notmatch '^\s*#' -and $_.Trim() }) -join ' | ')"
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
$script = "$x\pc-curve-keep.ps1"
# In this copy only: the RAM floor holds for the first game too, and no game starts within 10 min of Scott's last input.
$kp = [System.IO.File]::ReadAllText($script); $n1 = '    if ($running -gt 0) {'; $n2 = "    if (Test-Path `$lock) { return 'gpu-timing.lock' }"
$c1 = ([regex]::Matches($kp, [regex]::Escape($n1))).Count; $c2 = ([regex]::Matches($kp, [regex]::Escape($n2))).Count
if ($c1 -ne 1 -or $c2 -ne 1) { Mile "ENDED: pc-curve.ps1's Busy is not as expected ($c1, $c2); not starting"; Mile "DONE"; exit 1 }
$idleType = ([System.IO.File]::ReadAllLines($PSCommandPath) | Where-Object { $_ -like "Add-Type -TypeDefinition 'using System;*" } | Select-Object -First 1)
$kp = $kp.Replace($n1, '    if ($true) {').Replace($n2, "$n2`r`n    if ((`$running -gt 0 -or `$script:played -gt 0) -and [LastInW]::IdleMinutes() -lt 10) { return 'Scott is active' }").Replace('function Busy([int]$running) {', "$idleType`r`nfunction Busy([int]`$running) {")
[System.IO.File]::WriteAllText($script, $kp, (New-Object System.Text.UTF8Encoding($true)))
$e = $null; [void][System.Management.Automation.Language.Parser]::ParseFile($script, [ref]$null, [ref]$e); if ($e.Count) { Mile "ENDED: the pc-curve copy does not parse: $($e[0].Message)"; Mile "DONE"; exit 1 }
$armNames = @()
function Dry([string]$name, [int]$secs) {
    $base = "-Tree '$tree' -Out '$o' -Commit $sha9 -Name $name -ArmFile '$tree\research\drills\wave1-arms.txt' -Steps 5,6 -Seeds 1,2,3,4,5,6 -Pips hard -Secs $secs -Decided 0.01:30 -Parallel 2 -MinFreeGB 2"
    $dry = powershell -ExecutionPolicy Bypass -Command "& '$script' -DryRun -Play '$tree' $base" 2>&1 | ForEach-Object { "$_" }
    $lines = @($dry | Where-Object { $_ -match '^dry:' }); $lines | Set-Content "$x\dry-$name.txt" -Encoding utf8
    $problems = @()
    $arms = @($lines | ForEach-Object { ($_ -split ' ')[1] } | Sort-Object -Unique)
    if ($arms -notcontains 'main' -or $arms.Count -lt 2) { $problems += "arms are $($arms -join ',')" }; $script:armNames = @('main') + @($arms | Where-Object { $_ -ne 'main' })
    foreach ($a in $arms) { $c = @($lines | Where-Object { $_ -match "^dry: $a " }).Count; if ($c -ne 12) { $problems += "$a has $c games" } }
    if (@($lines | Where-Object { $_ -notmatch "league=\d+:\d+:${secs}:hard " }).Count) { $problems += "not every game is Hard at Secs $secs" }
    $mp = @($lines | Where-Object { $_ -match '^dry: main 5 1 ' } | ForEach-Object { ($_ -split ' plan=', 2)[1] })
    foreach ($a in @($arms | Where-Object { $_ -ne 'main' })) { $ap = @($lines | Where-Object { $_ -match "^dry: $a 5 1 " } | ForEach-Object { ($_ -split ' plan=', 2)[1] }); if (-not $mp.Count -or -not $ap.Count -or $ap[0] -eq $mp[0]) { $problems += "$a's plan is not apart from main's" } }
    $ok = $lines.Count -gt 0 -and -not $problems.Count
    $ex = @($lines | Where-Object { $_ -match '^dry: ' -and $_ -notmatch '^dry: main ' } | Select-Object -First 1)
    Mile "dry run ($name, Secs $secs): $($lines.Count) games, arms $($arms -join ','); check (main among the arms, 12 each, Hard, Secs $secs, each plan apart from main) $(if ($ok) { 'OK' } else { "FAILED: $($problems -join '; ')$(if (-not $lines.Count) { "; last: $(($dry | Select-Object -Last 2) -join ' | ')" })" }); first other-arm line: $(if ($ex.Count) { $ex[0].Substring(0, [Math]::Min(200, $ex[0].Length)) })"
    return [pscustomobject]@{ Ok = $ok; Base = $base; Count = $lines.Count; Name = $name }
}
function Tree-Of([int]$root) { $all = @(Get-CimInstance Win32_Process); $ids = @($root); $grow = $true; while ($grow) { $grow = $false; foreach ($pr in $all) { if ($ids -contains [int]$pr.ParentProcessId -and $ids -notcontains [int]$pr.ProcessId) { $ids += [int]$pr.ProcessId; $grow = $true } } }; $ids }
$runName = 'wave1'
function Played { @(Get-Content "$o\curve-$sha-$runName.txt" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^CURVE ' -and $_ -match ' secs=' }) }
function Rows { @(Get-Content "$o\curve-$sha-$runName.txt" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^CURVE ' }) }
function Launch($d) {
    $env:LARDER_OBS = $obsDir
    $pp = Start-Process powershell -ArgumentList '-ExecutionPolicy', 'Bypass', '-Command', "`"& '$script' $($d.Base) -Push`"" -WindowStyle Hidden -RedirectStandardOutput "$x\run-$($d.Name).log" -RedirectStandardError "$x\run-$($d.Name).err" -PassThru
    Remove-Item Env:LARDER_OBS -ErrorAction SilentlyContinue
    $null = $pp.Handle; $pp
}
$d = Dry 'wave1' 3600
if (-not $d.Ok) { Mile "ENDED: dry check failed; not starting"; Mile "DONE"; exit 1 }
$tStart = Get-Date; $t0 = $tStart; $restarted = $false; $runTag = 'wave1'
$p = Launch $d
Mile "STARTED wave1 at $sha, PID $($p.Id), $($d.Count) games (arms $($armNames -join ', '); Hard; Secs 3600), -Parallel 2, MinFreeGB 2; LARDER_OBS $obsDir; rows curve-$sha-wave1.txt; game logs kept in $keep"
$judged = $false; $lastN = 0; $lastAt = Get-Date; $stallSaid = $false; $diskSaid = $false
while (-not $p.HasExited) {
    Start-Sleep -Seconds 60
    $n = (Rows).Count
    if ($n -ne $lastN) { $lastN = $n; $lastAt = Get-Date; $stallSaid = $false }
    elseif (-not $stallSaid -and ((Get-Date) - $lastAt).TotalMinutes -ge 90) { $stallSaid = $true; Mile "STALL: no new row for 90 min ($n rows so far, $(@(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'").Count) games running); last run log line: $(Get-Content "$x\run-$runTag.log" -Tail 1)" }
    $free = (Get-PSDrive D).Free / 1GB
    if (-not $diskSaid -and $free -lt 10) { $diskSaid = $true; Mile "LOW DISK: D: has $([math]::Round($free, 1)) GB free" }
    if (-not $judged) {
        $pn = (Played).Count; $fg = (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB; if ($null -eq $script:minFree -or $fg -lt $script:minFree) { $script:minFree = $fg }
        if ($pn -ge 8) {
            $judged = $true; $el = ((Get-Date) - $t0).TotalMinutes; $proj = $el / $pn * $d.Count
            Mile "first $pn games played in $([math]::Round($el, 1)) min; projected $([math]::Round($proj, 0)) min for $($d.Count) games (early games are the short ones, so this reads low; no restart for wave1); least free RAM so far $([math]::Round($script:minFree, 2)) GB (checked each poll)"
            if ($false) {
                foreach ($id in (Tree-Of $p.Id | Sort-Object -Descending)) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue }
                Start-Sleep -Seconds 3
                foreach ($gp in @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'")) { if ($gp.ExecutablePath -like "$tree\*") { Stop-Process -Id $gp.ProcessId -Force -ErrorAction SilentlyContinue } }
                Mile "over 4 h projected: stopped with $((Played).Count) played rows kept in curve-$sha-wave1.txt; rerunning at -Secs 2700 as wave1b"
                $d = Dry 'wave1b' 2700
                if (-not $d.Ok) { Mile "ENDED: wave1b dry check failed; not restarting"; break }
                $restarted = $true; $runTag = 'wave1b'; $runName = 'wave1b'; $t0 = Get-Date; $p = Launch $d
                Mile "STARTED wave1b at $sha, PID $($p.Id), $($d.Count) games (Secs 2700); rows curve-$sha-wave1b.txt"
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
$tab | Set-Content "$x\wave1-table.txt" -Encoding utf8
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
    $dst = "$g\obs\$sha-wave1"; New-Item -ItemType Directory -Force "$dst\games" | Out-Null
    foreach ($f in $kept) {
        if ($f.Length -gt 5MB) {
            $inS = [System.IO.File]::OpenRead($f.FullName); $outS = [System.IO.File]::Create("$dst\games\$($f.Name).gz")
            $gz = New-Object System.IO.Compression.GZipStream($outS, [System.IO.Compression.CompressionMode]::Compress)
            $inS.CopyTo($gz); $gz.Close(); $outS.Close(); $inS.Close()
        } else { Copy-Item $f.FullName "$dst\games" -Force }
    }
    foreach ($f in $csvs) { Copy-Item $f.FullName $dst -Force }
    Copy-Item "$x\pc-curve-keep.ps1", "$x\wave1.ps1" $dst -Force
    Get-ChildItem $x -Filter 'dry-*.txt' | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    git -C $g add "obs/$sha-wave1" 2>&1 | Out-Null
    if (@(git -C $g diff --cached --name-only).Count -eq 0) { $commit = 'nothing new'; break }
    git -C $g commit --quiet -m "wave1 game logs and obs CSVs from $env:COMPUTERNAME on $sha" 2>&1 | Out-Null
    git -C $g push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $g log -1 --format=%h -- "obs/$sha-wave1").Trim(); break }
    git -C $g pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "ENDED wave1$(if ($restarted) { ' (rerun at Secs 2700 as wave1b)' }): $($all.Count) rows ($($pl.Count) played); wall $wall s; rows commit $rowsCommit; won/decided (how=decided by won=): $($tab -join ' ; '); obs CSVs: $($obsCsvs.Count) obs-*.csv with $obsRows rows ($($csvs.Count) csv files, $allRows rows in all); game logs $($kept.Count) files ($keptOut .out), $keptMB MB; pushed obs/$sha-wave1/, commit $commit; last line: $(Get-Content "$x\run-$runTag.log" -Tail 1)"
Mile "DONE"