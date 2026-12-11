# One-off (2026-12-11): soft-lock check, step 9 Fair seed 2, after the 6:3 storm film (runner PID 6704) ends and before the frame
# night. Current origin/main, built in the D:\slime-t-trees worktree (target D:\slime-t-trees-target); runs
#   larder-world league=9:2:0:fair "plan=<first non-# line of scripts/run-bot-plan.txt>"  with STRAT_DBG=1
# keeping stdout and stderr. Stops it if the game passes 3780 s or the wall passes 60 min. Holds as for the films.
# Pushes to curve-out obs/sweep-9-2-fair/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-sweep-92'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) sweep-9-2: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\sweep.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Mile "waiting for the 6:3 storm film (runner PID 6704) to end"
while (Get-Process -Id 6704 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
git -C $Repo fetch --quiet origin main 2>&1 | ForEach-Object { Mile "fetch: $_" }
$want = (git -C $Repo rev-parse --short=9 origin/main).Trim()
git -C $Tree checkout --quiet --detach $want 2>&1 | ForEach-Object { Mile "checkout: $_" }
$sha9 = (git -C $Tree rev-parse --short=9 HEAD).Trim()
$env:CARGO_TARGET_DIR = "$Tree-target"
$bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$x\build.out" -RedirectStandardError "$x\build.err" -PassThru
try { $bp.PriorityClass = 'BelowNormal' } catch {}
$null = $bp.Handle; $bp.WaitForExit()
Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
$exe = "$x\lw-sweep.exe"
if ($bp.ExitCode -eq 0) { Copy-Item "$Tree-target\release\larder-world.exe" $exe -Force }
Mile "SHA=$sha9 (main; $(git -C $Tree log -1 --format='%s')): build rc $($bp.ExitCode); $(Get-Content "$x\build.err" -Tail 1)"
if ($bp.ExitCode -ne 0 -or $sha9 -ne $want) { Mile "DONE: STOPPED: build failed or wrong SHA"; exit 1 }
$plan = @(Get-Content "$Tree\scripts\run-bot-plan.txt" | Where-Object { $_.Trim() -and $_ -notmatch '^\s*#' })[0].Trim()
$args2 = @('league=9:2:0:fair', "`"plan=$plan`"")
"STRAT_DBG=1 $exe $($args2 -join ' ')   (run from $Tree at $sha9)" | Set-Content "$x\cmd.txt" -Encoding utf8
$why = ''; $line = ''
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    while (OwnerPlaying) { Start-Sleep -Seconds 30 }
    while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    $env:STRAT_DBG = '1'
    $t0 = Get-Date
    try { $proc = Start-Process $exe -ArgumentList $args2 -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$x\stdout.log" -RedirectStandardError "$x\stderr.log" -PassThru }
    finally { Remove-Item Env:STRAT_DBG -ErrorAction SilentlyContinue }
    $null = $proc.Handle
    Mile "STARTED at $sha9, PID $($proc.Id): league=9:2:0:fair, main's run-bot plan, STRAT_DBG=1"
    while (-not $proc.WaitForExit(30000)) {
        $last = Get-Content "$x\stderr.log" -Tail 400 -ErrorAction SilentlyContinue | Where-Object { $_ -match '^STRAT t ([\d.]+)' } | Select-Object -Last 1
        $gt = if ($last -match '^STRAT t ([\d.]+)') { [double]$Matches[1] } else { 0 }
        if ($gt -gt 3780) { $why = "game time passed 3780 s"; break }
        if (((Get-Date) - $t0).TotalMinutes -ge 60) { $why = "wall passed 60 min"; break }
    }
    if ($why) { Stop-Process -Id $proc.Id -Force; Start-Sleep -Seconds 2 }
    $wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 0)
    $lg = @(Get-Content "$x\stdout.log", "$x\stderr.log" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^league ' } | Select-Object -First 1)
    $short = if ($lg.Count) { (@('how', 'ended', 'won', 'secs', 'alive', 'mould', 'bank', 'pumps') | ForEach-Object { if ($lg[0] -match " $_=(\S+)") { "$_=$($Matches[1])" } }) -join ' ' } else { '(no league line)' }
    $strat = @(Get-Content "$x\stderr.log" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^STRAT t ' } | Select-Object -Last 3)
    $line = "$(if ($why) { "STOPPED ($why)" } else { "ended, exit $($proc.ExitCode)" }); wall $wall s; league: $short; last STRAT: $($strat -join ' || ')"
    Mile $line
} finally {
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
}
$line | Set-Content "$x\summary.txt" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\sweep-9-2-fair"; New-Item -ItemType Directory -Force $dst | Out-Null
    foreach ($f in Get-ChildItem $x -File | Where-Object { $_.Extension -ne '.exe' }) {
        if ($f.Length -gt 5MB) { $inS = [IO.File]::OpenRead($f.FullName); $outS = [IO.File]::Create("$dst\$($f.Name).gz"); $gz = New-Object IO.Compression.GZipStream($outS, [IO.Compression.CompressionMode]::Compress); $inS.CopyTo($gz); $gz.Close(); $outS.Close(); $inS.Close() }
        else { Copy-Item $f.FullName $dst -Force }
    }
    git -C $gitDir add obs/sweep-9-2-fair 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Soft-lock check: step 9 Fair seed 2 on $sha9 (STRAT_DBG) from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/sweep-9-2-fair).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: pushed obs/sweep-9-2-fair/, commit $commit"
