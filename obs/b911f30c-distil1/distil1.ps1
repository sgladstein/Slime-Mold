# One-off (2026-12-08): distil1 for the bot thread (#1245 on main at b911f30c9). In D:\slime-moves5: checks b911f30c9 is on
# origin/main, checks it out, builds (below-normal), makes the log-keeping copy of that checkout's pc-curve.ps1 (as for obs1:
# RowOf's per-game Remove-Item becomes a Move-Item into D:\slime-distil1-out\games), dry-runs it and checks the arms are exactly
# main and distil (24 games each, Secs 1800, distil=0.01 on distil only), then runs, with
# LARDER_OBS=C:\Users\Scott\Code\slime-curve-out\obs-distil1,
#   pc-curve-keep.ps1 -Commit b911f30c9 -Name distil1 -ArmFile research/drills/distil1-arms.txt -Steps 5,6 -Seeds 1-6
#                     -Pips fair,hard -Secs 1800 -Decided 0.01:30 -Parallel 4 -MinFreeGB 2 -Push
# Logs the projection after 8 played games; flags a STALL if no row lands for 60 min and LOW DISK under 10 GB free on D:.
# At the end pushes the kept .out/.err files (gzipped if over 5 MB) and the obs CSVs to curve-out obs/b911f30c-distil1/.
$ErrorActionPreference = "Continue"
$tree = 'D:\slime-moves5'; $x = 'D:\slime-distil1-out'; $o = 'C:\Users\Scott\Code\slime-curve-out'; $g = "$o\git"
$ms = 'C:\Users\Scott\Code\milestones.log'; $keep = "$x\games"; $obsDir = "$o\obs-distil1"; $want = 'b911f30c9'
function Say($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) $m" | Add-Content "$x\distil1.log" -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
function Mile($m) { Say $m; for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) distil1: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
New-Item -ItemType Directory -Force $keep, $obsDir | Out-Null
while (@(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'").Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 30 }
git -C $tree fetch --quiet origin main 2>&1 | Out-Null
git -C $tree merge-base --is-ancestor $want origin/main 2>$null
if ($LASTEXITCODE -ne 0) { Mile "ENDED: $want is not on origin/main; not starting"; Mile "DONE"; exit 1 }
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
$base = "-Tree '$tree' -Out '$o' -Commit $sha9 -Name distil1 -ArmFile '$tree\research\drills\distil1-arms.txt' -Steps 5,6 -Seeds 1,2,3,4,5,6 -Pips fair,hard -Secs 1800 -Decided 0.01:30 -Parallel 4 -MinFreeGB 2"
$dry = powershell -ExecutionPolicy Bypass -Command "& '$script' -DryRun -Play '$tree' $base" 2>&1 | ForEach-Object { "$_" }
$lines = @($dry | Where-Object { $_ -match '^dry:' }); $lines | Set-Content "$x\dry.txt" -Encoding utf8
$problems = @()
$arms = @($lines | ForEach-Object { ($_ -split ' ')[1] } | Sort-Object -Unique)
if (($arms -join ',') -ne 'distil,main') { $problems += "arms are $($arms -join ',')" }
foreach ($a in 'main', 'distil') { $c = @($lines | Where-Object { $_ -match "^dry: $a " }).Count; if ($c -ne 24) { $problems += "$a has $c games" } }
if (@($lines | Where-Object { $_ -notmatch 'league=\d+:\d+:1800:' }).Count) { $problems += 'not every game has Secs 1800' }
if (@($lines | Where-Object { $_ -match '^dry: distil ' -and $_ -notmatch 'distil=0\.01(?![\d])' }).Count) { $problems += 'a distil game lacks distil=0.01' }
if (@($lines | Where-Object { $_ -match '^dry: main ' -and $_ -match 'distil=' }).Count) { $problems += 'a main game has distil=' }
$ok = $lines.Count -gt 0 -and -not $problems.Count
$ex = @($lines | Where-Object { $_ -match '^dry: distil 5 1 ' } | Select-Object -First 1)
Mile "dry run: $($lines.Count) games, arms $($arms -join ','); check (main and distil, 24 each, Secs 1800, distil=0.01 on distil only) $(if ($ok) { 'OK' } else { "FAILED: $($problems -join '; ')$(if (-not $lines.Count) { "; last: $(($dry | Select-Object -Last 2) -join ' | ')" })" }); distil 5:1 line: $(if ($ex.Count) { $ex[0].Substring(0, [Math]::Min(300, $ex[0].Length)) })"
if (-not $ok) { Mile "ENDED: dry check failed; not starting"; Mile "DONE"; exit 1 }

$rowsFile = "$o\curve-$sha-distil1.txt"
function Played { @(Get-Content $rowsFile -ErrorAction SilentlyContinue | Where-Object { $_ -match '^CURVE ' -and $_ -match ' secs=' }) }
function Rows { @(Get-Content $rowsFile -ErrorAction SilentlyContinue | Where-Object { $_ -match '^CURVE ' }) }
$env:LARDER_OBS = $obsDir
$p = Start-Process powershell -ArgumentList '-ExecutionPolicy', 'Bypass', '-Command', "`"& '$script' $base -Push`"" -WindowStyle Hidden -RedirectStandardOutput "$x\run.log" -RedirectStandardError "$x\run.err" -PassThru
Remove-Item Env:LARDER_OBS -ErrorAction SilentlyContinue
$null = $p.Handle; $t0 = Get-Date
Mile "STARTED distil1 at $sha, PID $($p.Id), $($lines.Count) games (main, distil), -Secs 1800, -Parallel 4, MinFreeGB 2; LARDER_OBS $obsDir; rows curve-$sha-distil1.txt; game logs kept in $keep"
$judged = $false; $lastN = 0; $lastAt = Get-Date; $stallSaid = $false; $diskSaid = $false
while (-not $p.HasExited) {
    Start-Sleep -Seconds 60
    $n = (Rows).Count
    if ($n -ne $lastN) { $lastN = $n; $lastAt = Get-Date; $stallSaid = $false }
    elseif (-not $stallSaid -and ((Get-Date) - $lastAt).TotalMinutes -ge 60) { $stallSaid = $true; Mile "STALL: no new row for 60 min ($n rows so far); last run.log line: $(Get-Content "$x\run.log" -Tail 1)" }
    $free = (Get-PSDrive D).Free / 1GB
    if (-not $diskSaid -and $free -lt 10) { $diskSaid = $true; Mile "LOW DISK: D: has $([math]::Round($free, 1)) GB free" }
    if (-not $judged) { $pn = (Played).Count; if ($pn -ge 8) { $judged = $true; $el = ((Get-Date) - $t0).TotalMinutes; Mile "first $pn games played in $([math]::Round($el, 1)) min; projected $([math]::Round($el / $pn * $lines.Count, 0)) min for $($lines.Count) games" } }
}
$wall = [int]((Get-Date) - $t0).TotalSeconds
$all = Rows; $pl = @($all | Where-Object { $_ -match ' secs=' })
$tab = foreach ($a in 'main', 'distil') {
    $r = @($pl | Where-Object { $_ -match "^CURVE arm=$a " })
    $cells = foreach ($st in 5, 6) { foreach ($pp in 'fair', 'hard') { $rs = @($r | Where-Object { $_ -match " step=$st " -and $_ -match " pip=$pp " }); if ($rs.Count) { "s$st $pp $(@($rs | Where-Object { $_ -match ' how=won' }).Count)/$(@($rs | Where-Object { $_ -match ' how=(won|lost)' }).Count) of $($rs.Count)" } } }
    "$a $(@($r | Where-Object { $_ -match ' how=won' }).Count)/$(@($r | Where-Object { $_ -match ' how=(won|lost)' }).Count) of $($r.Count) ($($cells -join ', '))"
}
$tab | Set-Content "$x\distil1-table.txt" -Encoding utf8
$rowsCommit = (git -C $g log -1 --format=%h -- "curve-$sha-distil1.txt").Trim()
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
    $dst = "$g\obs\$sha-distil1"; New-Item -ItemType Directory -Force "$dst\games" | Out-Null
    foreach ($f in $kept) {
        if ($f.Length -gt 5MB) {
            $inS = [System.IO.File]::OpenRead($f.FullName); $outS = [System.IO.File]::Create("$dst\games\$($f.Name).gz")
            $gz = New-Object System.IO.Compression.GZipStream($outS, [System.IO.Compression.CompressionMode]::Compress)
            $inS.CopyTo($gz); $gz.Close(); $outS.Close(); $inS.Close()
        } else { Copy-Item $f.FullName "$dst\games" -Force }
    }
    foreach ($f in $csvs) { Copy-Item $f.FullName $dst -Force }
    Copy-Item "$x\pc-curve-keep.ps1", "$x\distil1.ps1", "$x\dry.txt" $dst -Force
    git -C $g add "obs/$sha-distil1" 2>&1 | Out-Null
    if (@(git -C $g diff --cached --name-only).Count -eq 0) { $commit = 'nothing new'; break }
    git -C $g commit --quiet -m "distil1 game logs and obs CSVs from $env:COMPUTERNAME on $sha" 2>&1 | Out-Null
    git -C $g push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $g log -1 --format=%h -- "obs/$sha-distil1").Trim(); break }
    git -C $g pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "ENDED distil1: $($all.Count) rows ($($pl.Count) played); wall $wall s; rows commit $rowsCommit; won/decided: $($tab -join ' ; '); obs CSVs: $($obsCsvs.Count) obs-*.csv with $obsRows rows ($($csvs.Count) csv files, $allRows rows in all); game logs $($kept.Count) files ($keptOut .out), $keptMB MB; pushed obs/$sha-distil1/, commit $commit; last line: $(Get-Content "$x\run.log" -Tail 1)"
Mile "DONE"
