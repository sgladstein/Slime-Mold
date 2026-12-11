# One-off (2026-12-10): scav1 for Squad and arsenal (scavenging, PR #1274's branch claude/project-thread-8uelb3 at 255e0efbf).
# In D:\slime-moves5: fetches the branch, checks 255e0efbf is its head or on it, checks it out, builds (below-normal), makes the
# log-keeping copy of that checkout's pc-curve.ps1 (as for hard1/hard2) with two extra arms added in the copy only (no repo
# code): off = the plan as main plus the game key set=scavenge=0 after league=/decided= (as pc-curve's own ahead arm adds
# ahead=30), on = the plan as main, nothing added. Dry-runs and checks exactly off and on, 12 Hard games each at Secs 600, the key
# on off only; then runs, with LARDER_OBS=C:\Users\Scott\Code\slime-curve-out\obs-scav1,
#   pc-curve-keep.ps1 -Commit 255e0efbf -Name scav1 -Arms off,on -Steps 5,6 -Seeds 1-6 -Pips hard -Secs 600 -Decided 0.01:30
#                     -Parallel 4 -MinFreeGB 2 -Push
# Flags a STALL if no row lands for 60 min and LOW DISK under 10 GB on D:. Pushes kept logs and obs CSVs to obs/255e0efb-scav1/.
$ErrorActionPreference = "Continue"
$tree = 'D:\slime-moves5'; $x = 'D:\slime-scav1-out'; $o = 'C:\Users\Scott\Code\slime-curve-out'; $g = "$o\git"
$ms = 'C:\Users\Scott\Code\milestones.log'; $keep = "$x\games"; $obsDir = "$o\obs-scav1"; $want = '255e0efbf'; $branch = 'claude/project-thread-8uelb3'
function Say($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) $m" | Add-Content "$x\scav1.log" -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
function Mile($m) { Say $m; for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) scav1: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
New-Item -ItemType Directory -Force $keep, $obsDir | Out-Null
while (@(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'").Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 30 }
git -C $tree fetch --quiet origin "+refs/heads/${branch}:refs/remotes/origin/$branch" 2>&1 | Out-Null
git -C $tree merge-base --is-ancestor $want "origin/$branch" 2>$null
if ($LASTEXITCODE -ne 0) { Mile "ENDED: $want is not on origin/$branch; not starting"; Mile "DONE"; exit 1 }
git -C $tree checkout --quiet --detach $want 2>&1 | ForEach-Object { Say "checkout: $_" }
$sha9 = (git -C $tree rev-parse --short=9 HEAD).Trim(); $sha = $sha9.Substring(0, 8)
$bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $tree -WindowStyle Hidden -RedirectStandardOutput "$x\build.out" -RedirectStandardError "$x\build.err" -PassThru
try { $bp.PriorityClass = 'BelowNormal' } catch {}
$null = $bp.Handle; $bp.WaitForExit()
Mile "SHA=$sha9 ($(git -C $tree log -1 --format='%s')): build rc $($bp.ExitCode); $(Get-Content "$x\build.err" -Tail 1)"
if ($bp.ExitCode -ne 0 -or $sha9 -ne $want) { Mile "ENDED: build failed or wrong SHA; not starting"; Mile "DONE"; exit 1 }
$orig = [System.IO.File]::ReadAllText("$tree\scripts\pc-curve.ps1")
$needle = 'Remove-Item $j.o, $j.e -ErrorAction SilentlyContinue'
$armLine = 'foreach ($a in $Arms) { if (-not $ArmDials.ContainsKey($a)'
$c1 = ([regex]::Matches($orig, [regex]::Escape($needle))).Count; $c2 = ([regex]::Matches($orig, [regex]::Escape($armLine))).Count
if ($c1 -ne 1 -or $c2 -ne 1) { Mile "ENDED: pc-curve.ps1 at $sha9 has $c1 per-game Remove-Item and $c2 arm-check lines, not 1 each; not starting"; Mile "DONE"; exit 1 }
$add = "# scav1 (copy only): off = main's plan plus the game key set=scavenge=0; on = main's plan.`r`n`$ArmDials[`"off`"] = `"`"; `$ArmDials[`"on`"] = `"`"; `$ArmKeys[`"off`"] = `"set=scavenge=0`"`r`n"
$patched = $orig.Replace($needle, "Move-Item `$j.o, `$j.e -Destination '$keep' -Force -ErrorAction SilentlyContinue").Replace($armLine, $add + $armLine)
[System.IO.File]::WriteAllText("$x\pc-curve-keep.ps1", $patched, (New-Object System.Text.UTF8Encoding($true)))
$script = "$x\pc-curve-keep.ps1"
$base = "-Tree '$tree' -Out '$o' -Commit $sha9 -Name scav1 -Arms off,on -Steps 5,6 -Seeds 1,2,3,4,5,6 -Pips hard -Secs 600 -Decided 0.01:30 -Parallel 4 -MinFreeGB 2"
$dry = powershell -ExecutionPolicy Bypass -Command "& '$script' -DryRun -Play '$tree' $base" 2>&1 | ForEach-Object { "$_" }
$lines = @($dry | Where-Object { $_ -match '^dry:' }); $lines | Set-Content "$x\dry.txt" -Encoding utf8
$problems = @()
$arms = @($lines | ForEach-Object { ($_ -split ' ')[1] } | Sort-Object -Unique)
if (($arms -join ',') -ne 'off,on') { $problems += "arms are $($arms -join ',')" }
foreach ($a in 'off', 'on') { $c = @($lines | Where-Object { $_ -match "^dry: $a " }).Count; if ($c -ne 12) { $problems += "$a has $c games" } }
if (@($lines | Where-Object { $_ -notmatch 'league=\d+:\d+:600:hard ' }).Count) { $problems += 'not every game is Hard at Secs 600' }
if (@($lines | Where-Object { $_ -match '^dry: off ' -and $_ -notmatch ' set=scavenge=0 ' }).Count) { $problems += 'an off game lacks set=scavenge=0' }
if (@($lines | Where-Object { $_ -match '^dry: on ' -and $_ -match 'scavenge' }).Count) { $problems += 'an on game has scavenge' }
$planOff = @($lines | Where-Object { $_ -match '^dry: off 5 1 ' } | ForEach-Object { ($_ -split ' plan=', 2)[1] }); $planOn = @($lines | Where-Object { $_ -match '^dry: on 5 1 ' } | ForEach-Object { ($_ -split ' plan=', 2)[1] })
if ($planOff.Count -ne 1 -or $planOn.Count -ne 1 -or $planOff[0] -ne $planOn[0]) { $problems += 'off and on plans differ' }
$ok = $lines.Count -gt 0 -and -not $problems.Count
$ex = @($lines | Where-Object { $_ -match '^dry: off 5 1 ' } | Select-Object -First 1)
Mile "dry run: $($lines.Count) games, arms $($arms -join ','); check (off and on, 12 each, Hard, Secs 600, set=scavenge=0 on off only, same plan) $(if ($ok) { 'OK' } else { "FAILED: $($problems -join '; ')$(if (-not $lines.Count) { "; last: $(($dry | Select-Object -Last 2) -join ' | ')" })" }); off 5:1 line: $(if ($ex.Count) { $ex[0].Substring(0, [Math]::Min(220, $ex[0].Length)) })"
if (-not $ok) { Mile "ENDED: dry check failed; not starting"; Mile "DONE"; exit 1 }
$rowsFile = "$o\curve-$sha-scav1.txt"
function Rows { @(Get-Content $rowsFile -ErrorAction SilentlyContinue | Where-Object { $_ -match '^CURVE ' }) }
$env:LARDER_OBS = $obsDir
$p = Start-Process powershell -ArgumentList '-ExecutionPolicy', 'Bypass', '-Command', "`"& '$script' $base -Push`"" -WindowStyle Hidden -RedirectStandardOutput "$x\run.log" -RedirectStandardError "$x\run.err" -PassThru
Remove-Item Env:LARDER_OBS -ErrorAction SilentlyContinue
$null = $p.Handle; $t0 = Get-Date
Mile "STARTED scav1 at $sha, PID $($p.Id), $($lines.Count) games (off, on; Hard; Secs 600), -Parallel 4; LARDER_OBS $obsDir; rows curve-$sha-scav1.txt; game logs kept in $keep"
$lastN = 0; $lastAt = Get-Date; $stallSaid = $false; $diskSaid = $false
while (-not $p.HasExited) {
    Start-Sleep -Seconds 60
    $n = (Rows).Count
    if ($n -ne $lastN) { $lastN = $n; $lastAt = Get-Date; $stallSaid = $false }
    elseif (-not $stallSaid -and ((Get-Date) - $lastAt).TotalMinutes -ge 60) { $stallSaid = $true; Mile "STALL: no new row for 60 min ($n rows so far); last run.log line: $(Get-Content "$x\run.log" -Tail 1)" }
    $free = (Get-PSDrive D).Free / 1GB
    if (-not $diskSaid -and $free -lt 10) { $diskSaid = $true; Mile "LOW DISK: D: has $([math]::Round($free, 1)) GB free" }
}
$wall = [int]((Get-Date) - $t0).TotalSeconds
$all = Rows; $pl = @($all | Where-Object { $_ -match ' secs=' })
$rowsCommit = (git -C $g log -1 --format=%h -- "curve-$sha-scav1.txt").Trim()
$csvs = @(Get-ChildItem $obsDir -File -Filter *.csv -ErrorAction SilentlyContinue)
$kept = @(Get-ChildItem $keep -File -ErrorAction SilentlyContinue)
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$g\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $g pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$g\obs\$sha-scav1"; New-Item -ItemType Directory -Force "$dst\games" | Out-Null
    foreach ($f in $kept) { Copy-Item $f.FullName "$dst\games" -Force }
    foreach ($f in $csvs) { Copy-Item $f.FullName $dst -Force }
    Copy-Item "$x\pc-curve-keep.ps1", "$x\scav1.ps1", "$x\dry.txt" $dst -Force
    git -C $g add "obs/$sha-scav1" 2>&1 | Out-Null
    if (@(git -C $g diff --cached --name-only).Count -eq 0) { $commit = 'nothing new'; break }
    git -C $g commit --quiet -m "scav1 game logs and obs CSVs from $env:COMPUTERNAME on $sha" 2>&1 | Out-Null
    git -C $g push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $g log -1 --format=%h -- "obs/$sha-scav1").Trim(); break }
    git -C $g pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "ENDED scav1: $($all.Count) rows ($($pl.Count) played); wall $wall s; rows commit $rowsCommit; obs CSVs $($csvs.Count) files; game logs $($kept.Count) files; pushed obs/$sha-scav1/, commit $commit; last line: $(Get-Content "$x\run.log" -Tail 1)"
Mile "DONE"
