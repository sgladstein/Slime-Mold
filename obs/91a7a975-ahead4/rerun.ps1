# One-off (2026-12-11): ahead4's 4 failed ahead600 Hard games (5:5, 6:3, 6:4, 6:5; out of RAM at -Parallel 4) rerun at
# -Parallel 1, after the 9:2 Fair check (runner PID 19264) ends and before the frame night. Same 91a7a975e build in
# D:\slime-moves5 and the same patched copy (pc-curve-keep.ps1, with $ArmDials["ahead600"]). pc-curve counts failed rows as
# done, so the 4 failed rows move out of curve-91a7a975-ahead4.txt into failed-rows-removed.txt first; then
#   pc-curve-keep.ps1 -Commit 91a7a975e -Name ahead4 -Arms ahead600 -Steps 5,6 -Seeds 3,4,5 -Pips hard -Secs 3600
#                     -Decided 0.01:30 -Parallel 1 -MinFreeGB 2 -Push
# (5:3 and 5:4 already have played rows, so only the 4 run), LARDER_OBS and game logs as before; pushes to obs/91a7a975-ahead4/.
$ErrorActionPreference = "Continue"
$tree = 'D:\slime-moves5'; $x = 'D:\slime-ahead4-out'; $o = 'C:\Users\Scott\Code\slime-curve-out'; $g = "$o\git"
$ms = 'C:\Users\Scott\Code\milestones.log'; $keep = "$x\games"; $obsDir = "$o\obs-ahead4"; $rowsFile = "$o\curve-91a7a975-ahead4.txt"
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) ahead4-rerun: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\rerun.log" }
Mile "waiting for the 9:2 Fair check (runner PID 19264) to end"
while (Get-Process -Id 19264 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
while (@(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'").Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 30 }
$head = (git -C $tree rev-parse --short=9 HEAD).Trim()
if ($head -ne '91a7a975e') { Mile "DONE: STOPPED: D:\slime-moves5 is at $head, not 91a7a975e"; exit 1 }
$all = @(Get-Content $rowsFile)
$bad = @($all | Where-Object { $_ -match '^CURVE arm=ahead600 step=(5 seed=5|6 seed=3|6 seed=4|6 seed=5) pip=hard ' -and $_ -match ' failed ' })
if ($bad.Count -ne 4) { Mile "DONE: STOPPED: found $($bad.Count) failed ahead600 Hard rows, not 4"; exit 1 }
$bad | Set-Content "$x\failed-rows-removed.txt" -Encoding utf8
@($all | Where-Object { $bad -notcontains $_ }) | Set-Content $rowsFile -Encoding Unicode
Mile "moved the 4 failed rows out of curve-91a7a975-ahead4.txt ($($all.Count) lines, now $($all.Count - 4))"
$script = "$x\pc-curve-keep.ps1"
$base = "-Tree '$tree' -Out '$o' -Commit 91a7a975e -Name ahead4 -Arms ahead600 -Steps 5,6 -Seeds 3,4,5 -Pips hard -Secs 3600 -Decided 0.01:30 -Parallel 1 -MinFreeGB 2"
$dry = powershell -ExecutionPolicy Bypass -Command "& '$script' -DryRun -Play '$tree' $base" 2>&1 | ForEach-Object { "$_" }
$dl = @($dry | Where-Object { $_ -match '^dry:' }); $dl | Set-Content "$x\dry-rerun.txt" -Encoding utf8
$keys = @($dl | ForEach-Object { $p = $_ -split ' '; "$($p[2]):$($p[3])" } | Sort-Object)
# A dry run doesn't read the rows (it writes curve-dry-*), so it lists 5:3 and 5:4 too; the real run skips them as played.
$played = @(Get-Content $rowsFile | Where-Object { $_ -match '^CURVE arm=ahead600 step=5 seed=(3|4) pip=hard ' -and $_ -match ' secs=' }).Count
$ok = ($keys -join ',') -eq '5:3,5:4,5:5,6:3,6:4,6:5' -and $played -eq 2 -and @($dl | Where-Object { $_ -notmatch '^dry: ahead600 \d \d hard :: .* league=\d:\d:3600:hard decided=0\.01:30 ahead=30:30::600 plan=' }).Count -eq 0
Mile "dry run: $($dl.Count) games ($($keys -join ', ')); check (ahead600 Hard 5:3-5:5, 6:3-6:5, with 5:3 and 5:4 already played so skipped: $played of 2; ahead=30:30::600) $(if ($ok) { 'OK' } else { "FAILED; last: $(($dry | Select-Object -Last 2) -join ' | ')" })"
if (-not $ok) { @($all) | Set-Content $rowsFile -Encoding Unicode; Mile "DONE: STOPPED: dry check failed; the rows file is put back as it was"; exit 1 }
$env:LARDER_OBS = $obsDir
$p = Start-Process powershell -ArgumentList '-ExecutionPolicy', 'Bypass', '-Command', "`"& '$script' $base -Push`"" -WindowStyle Hidden -RedirectStandardOutput "$x\run-rerun.log" -RedirectStandardError "$x\run-rerun.err" -PassThru
Remove-Item Env:LARDER_OBS -ErrorAction SilentlyContinue
$null = $p.Handle; $t0 = Get-Date
Mile "STARTED the rerun, PID $($p.Id), 4 games at -Parallel 1"
$p.WaitForExit()
$wall = [int]((Get-Date) - $t0).TotalSeconds
$new = @(Get-Content $rowsFile | Where-Object { $_ -match '^CURVE arm=ahead600 step=(5 seed=5|6 seed=3|6 seed=4|6 seed=5) pip=hard ' })
$short = foreach ($l in $new) { if ($l -match 'step=(\d) seed=(\d)') { $sd = "$($Matches[1]):$($Matches[2])" }; "$sd $(if ($l -match ' secs=') { (@('how', 'won', 'secs', 'alive') | ForEach-Object { if ($l -match " $_=(\S+)") { "$_=$($Matches[1])" } }) -join ' ' } else { ($l -split ' par=\d+ ', 2)[1].Substring(0, 80) })" }
$rowsCommit = (git -C $g log -1 --format=%h -- 'curve-91a7a975-ahead4.txt').Trim()
$kept = @(Get-ChildItem $keep -File); $csvs = @(Get-ChildItem $obsDir -File -Filter *.csv)
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$g\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $g pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$g\obs\91a7a975-ahead4"; New-Item -ItemType Directory -Force "$dst\games" | Out-Null
    foreach ($f in $kept) { Copy-Item $f.FullName "$dst\games" -Force }
    foreach ($f in $csvs) { Copy-Item $f.FullName $dst -Force }
    Copy-Item "$x\rerun.ps1", "$x\failed-rows-removed.txt", "$x\dry-rerun.txt" $dst -Force
    git -C $g add obs/91a7a975-ahead4 2>&1 | Out-Null
    if (@(git -C $g diff --cached --name-only).Count -eq 0) { $commit = 'nothing new'; break }
    git -C $g commit --quiet -m "ahead4 rerun of 4 ahead600 Hard games at -Parallel 1: logs and obs from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $g push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $g log -1 --format=%h -- obs/91a7a975-ahead4).Trim(); break }
    git -C $g pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "ENDED: wall $wall s; rows: $($short -join ' ; '); rows commit $rowsCommit; obs commit $commit; last line: $(Get-Content "$x\run-rerun.log" -Tail 1)"
Mile "DONE"
