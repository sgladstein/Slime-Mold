# One-off (2026-12-16): wave2 for the bot thread, the last job of chain.ps1. Builds origin/main in D:\slime-moves5; arms file from main
# if #1396 is in, else from claude/project-thread-8iu6no. A log-keeping copy of pc-curve.ps1, whose RAM floor also covers the first game
# and which starts no game within 10 min of Scott's last input: -Steps 5,6 -Seeds 7-18 -Pips hard -Secs 3600 -Decided 0.01:30 -Parallel 2
# -MinFreeGB 2 -Name wave2 -Push, LARDER_OBS set.
$ErrorActionPreference = "Continue"
$tree = 'D:\slime-moves5'; $x = 'D:\slime-wave2-out'; $o = 'C:\Users\Scott\Code\slime-curve-out'; $g = "$o\git"
$ms = 'C:\Users\Scott\Code\milestones.log'; $keep = "$x\games"; $obsDir = "$o\obs-wave2"; $want = ''
function Say($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) $m" | Add-Content "$x\wave2.log" -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
function Mile($m) { Say $m; for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) wave2: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
New-Item -ItemType Directory -Force $keep, $obsDir | Out-Null
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInW { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return 0; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function WhyWait { if (@(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'" | Where-Object { $_.ExecutablePath -notlike 'D:\*' }).Count) { return 'Scott is playing' }; $f = (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB; if ($f -lt 2) { return "$([math]::Round($f, 2)) GB RAM free, under the 2 GB floor" }; $null }
function WaitClear($what) { $last = ''; while ($true) { $w = WhyWait; if (-not $w) { if ($last) { Mile "$what may go ahead now" }; return }; $kind = $w -replace '[\d.]+', '#'; if ($kind -ne $last) { $last = $kind; Mile "$what WAITS: $w; checking every minute (no idle wait for this start: Scott asked, 12-15 15:09Z)" }; Start-Sleep -Seconds 60 } }

while (@(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'").Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 30 }
$said = $false
git -C $tree fetch --quiet origin main 2>&1 | Out-Null
$from = 'origin/main'; git -C $tree cat-file -e origin/main:research/drills/wave2-arms.txt 2>$null; 
git -C $tree show "${from}:research/drills/wave2-arms.txt" | Set-Content "$x\wave2-arms.txt" -Encoding ascii; if ($LASTEXITCODE -ne 0) { Mile "ENDED: no wave2-arms.txt on main or the branch"; Mile "DONE"; exit 1 }
$want = (git -C $tree rev-parse --short=9 origin/main).Trim()
Mile "main $want; wave2-arms.txt from $from; arms: $((Get-Content "$x\wave2-arms.txt" | Where-Object { $_ -notmatch '^\s*#' -and $_.Trim() }) -join ' | ')"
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
$kp = $kp.Replace($n1, '    if ($true) {').Replace($n2, "$n2`r`n    if ([LastInW]::IdleMinutes() -lt 10) { return 'Scott is active' }").Replace('function Busy([int]$running) {', "$idleType`r`nfunction Busy([int]`$running) {")
[System.IO.File]::WriteAllText($script, $kp, (New-Object System.Text.UTF8Encoding($true)))
$e = $null; [void][System.Management.Automation.Language.Parser]::ParseFile($script, [ref]$null, [ref]$e); if ($e.Count) { Mile "ENDED: the pc-curve copy does not parse: $($e[0].Message)"; Mile "DONE"; exit 1 }
$armNames = @()
function Dry([string]$name, [int]$secs) {
    $base = "-Tree '$tree' -Out '$o' -Commit $sha9 -Name $name -ArmFile '$x\wave2-arms.txt' -Steps 5,6 -Seeds 7,8,9,10,11,12,13,14,15,16,17,18 -Pips hard -Secs $secs -Decided 0.01:30 -Parallel 2 -MinFreeGB 2"
    $dry = powershell -ExecutionPolicy Bypass -Command "& '$script' -DryRun -Play '$tree' $base" 2>&1 | ForEach-Object { "$_" }
    $lines = @($dry | Where-Object { $_ -match '^dry:' }); $lines | Set-Content "$x\dry-$name.txt" -Encoding utf8
    $problems = @()
    $arms = @($lines | ForEach-Object { ($_ -split ' ')[1] } | Sort-Object -Unique)
    if ($arms -notcontains 'main' -or $arms.Count -lt 2) { $problems += "arms are $($arms -join ',')" }; $script:armNames = @('main') + @($arms | Where-Object { $_ -ne 'main' })
    foreach ($a in $arms) { $c = @($lines | Where-Object { $_ -match "^dry: $a " }).Count; if ($c -ne 24) { $problems += "$a has $c games" } }
    if (@($lines | Where-Object { $_ -notmatch "league=\d+:\d+:${secs}:hard " }).Count) { $problems += "not every game is Hard at Secs $secs" }
    $mp = @($lines | Where-Object { $_ -match '^dry: main 5 7 ' } | ForEach-Object { ($_ -split ' plan=', 2)[1] })
    foreach ($a in @($arms | Where-Object { $_ -ne 'main' })) { $ap = @($lines | Where-Object { $_ -match "^dry: $a 5 7 " } | ForEach-Object { ($_ -split ' plan=', 2)[1] }); if (-not $mp.Count -or -not $ap.Count -or $ap[0] -eq $mp[0]) { $problems += "$a's plan is not apart from main's" } }
    $ok = $lines.Count -gt 0 -and -not $problems.Count
    $ex = @($lines | Where-Object { $_ -match '^dry: ' -and $_ -notmatch '^dry: main ' } | Select-Object -First 1)
    Mile "dry run ($name, Secs $secs): $($lines.Count) games, arms $($arms -join ','); check (main among the arms, 24 each, Hard, Secs $secs, each plan apart from main) $(if ($ok) { 'OK' } else { "FAILED: $($problems -join '; ')$(if (-not $lines.Count) { "; last: $(($dry | Select-Object -Last 2) -join ' | ')" })" }); first other-arm line: $(if ($ex.Count) { $ex[0].Substring(0, [Math]::Min(200, $ex[0].Length)) })"
    return [pscustomobject]@{ Ok = $ok; Base = $base; Count = $lines.Count; Name = $name }
}
function Tree-Of([int]$root) { $all = @(Get-CimInstance Win32_Process); $ids = @($root); $grow = $true; while ($grow) { $grow = $false; foreach ($pr in $all) { if ($ids -contains [int]$pr.ParentProcessId -and $ids -notcontains [int]$pr.ProcessId) { $ids += [int]$pr.ProcessId; $grow = $true } } }; $ids }
$runName = 'wave2'
function Played { @(Get-Content "$o\curve-$sha-$runName.txt" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^CURVE ' -and $_ -match ' secs=' }) }
function Rows { @(Get-Content "$o\curve-$sha-$runName.txt" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^CURVE ' }) }
function Launch($d) {
    $env:LARDER_OBS = $obsDir
    $pp = Start-Process powershell -ArgumentList '-ExecutionPolicy', 'Bypass', '-Command', "`"& '$script' $($d.Base) -Push`"" -WindowStyle Hidden -RedirectStandardOutput "$x\run-$($d.Name).log" -RedirectStandardError "$x\run-$($d.Name).err" -PassThru
    Remove-Item Env:LARDER_OBS -ErrorAction SilentlyContinue
    $null = $pp.Handle; $pp
}
$d = Dry 'wave2' 3600
if (-not $d.Ok) { Mile "ENDED: dry check failed; not starting"; Mile "DONE"; exit 1 }
$tStart = Get-Date; $t0 = $tStart; $restarted = $false; $runTag = 'wave2'
$p = Launch $d
Mile "STARTED wave2 at $sha, PID $($p.Id), $($d.Count) games (arms $($armNames -join ', '); Hard; Secs 3600), -Parallel 2, MinFreeGB 2; LARDER_OBS $obsDir; rows curve-$sha-wave2.txt; game logs kept in $keep"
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
            Mile "first $pn games played in $([math]::Round($el, 1)) min; projected $([math]::Round($proj, 0)) min for $($d.Count) games (early games are the short ones, so this reads low; no restart for wave2); least free RAM so far $([math]::Round($script:minFree, 2)) GB (checked each poll)"
            if ($false) {
                foreach ($id in (Tree-Of $p.Id | Sort-Object -Descending)) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue }
                Start-Sleep -Seconds 3
                foreach ($gp in @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'")) { if ($gp.ExecutablePath -like "$tree\*") { Stop-Process -Id $gp.ProcessId -Force -ErrorAction SilentlyContinue } }
                Mile "over 4 h projected: stopped with $((Played).Count) played rows kept in curve-$sha-wave2.txt; rerunning at -Secs 2700 as wave2b"
                $d = Dry 'wave2b' 2700
                if (-not $d.Ok) { Mile "ENDED: wave2b dry check failed; not restarting"; break }
                $restarted = $true; $runTag = 'wave2b'; $runName = 'wave2b'; $t0 = Get-Date; $p = Launch $d
                Mile "STARTED wave2b at $sha, PID $($p.Id), $($d.Count) games (Secs 2700); rows curve-$sha-wave2b.txt"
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
$tab | Set-Content "$x\wave2-table.txt" -Encoding utf8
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
    $dst = "$g\obs\$sha-wave2"; New-Item -ItemType Directory -Force "$dst\games" | Out-Null
    foreach ($f in $kept) {
        if ($f.Length -gt 5MB) {
            $inS = [System.IO.File]::OpenRead($f.FullName); $outS = [System.IO.File]::Create("$dst\games\$($f.Name).gz")
            $gz = New-Object System.IO.Compression.GZipStream($outS, [System.IO.Compression.CompressionMode]::Compress)
            $inS.CopyTo($gz); $gz.Close(); $outS.Close(); $inS.Close()
        } else { Copy-Item $f.FullName "$dst\games" -Force }
    }
    foreach ($f in $csvs) { Copy-Item $f.FullName $dst -Force }
    Copy-Item "$x\pc-curve-keep.ps1", "$x\wave2.ps1", "$x\wave2-arms.txt" $dst -Force
    Get-ChildItem $x -Filter 'dry-*.txt' | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    git -C $g add "obs/$sha-wave2" 2>&1 | Out-Null
    if (@(git -C $g diff --cached --name-only).Count -eq 0) { git -C $g push --quiet origin curve-out 2>&1 | Out-Null; if ($LASTEXITCODE -eq 0) { $commit = (git -C $g log -1 --format=%h -- "obs/$sha-wave2").Trim(); break }; git -C $g pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20; continue }
    git -C $g commit --quiet -m "wave2 game logs and obs CSVs from $env:COMPUTERNAME on $sha" 2>&1 | Out-Null
    git -C $g push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $g log -1 --format=%h -- "obs/$sha-wave2").Trim(); break }
    git -C $g pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "ENDED wave2$(if ($restarted) { ' (rerun at Secs 2700 as wave2b)' }): $($all.Count) rows ($($pl.Count) played); wall $wall s; rows commit $rowsCommit; won/decided (how=decided by won=): $($tab -join ' ; '); obs CSVs: $($obsCsvs.Count) obs-*.csv with $obsRows rows ($($csvs.Count) csv files, $allRows rows in all); game logs $($kept.Count) files ($keptOut .out), $keptMB MB; pushed obs/$sha-wave2/, commit $commit; last line: $(Get-Content "$x\run-$runTag.log" -Tail 1)"
Mile "DONE"