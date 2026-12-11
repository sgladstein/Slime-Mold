# One-off (2026-12-11): frame night part d, after the frame night (runner PID 11424) ends and before storm5. Times Slime fights'
# PR #1319 (the slow front on planet 1) on the 1070: before 5b5ccd84c, after #1319's merge on main if it has landed by then, else
# its head (refs/pull/1319/head, 3b1dccba4 or newer). Both built in the D:\slime-t-trees worktree (target D:\slime-t-trees-target).
# Each build twice: bench=60 run=1:1 hand=boom screen=3840x2004 centre=squad,6 detail=50 passes=60. Same rules as the frame night:
# holds set, PAUSE left, nvidia-smi at each run's head, an idle PC (no input for 10 min, no Slime Mold game) and 2 GB free RAM
# before each run. Adds a "d)" table to obs/frame-night-2026-12-11/table.md and pushes the raw files there.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\frame-night\d'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) frame-night-d: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\part-d.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInD { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return -1; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function Card { try { (nvidia-smi --query-gpu=clocks.gr,clocks.mem,temperature.gpu,power.draw,utilization.gpu --format=csv,noheader) -join ' ' } catch { 'nvidia-smi failed' } }
Mile "waiting for the frame night (runner PID 11424) to end"
while (Get-Process -Id 11424 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
git -C $Repo fetch --quiet origin main '+refs/pull/1319/head:refs/remotes/pr/1319' 2>&1 | ForEach-Object { Mile "fetch: $_" }
$merge = @(git -C $Repo log --format=%h --abbrev=9 origin/main --grep='Merge pull request #1319 ' -1)
$after = if ($merge.Count -and $merge[0]) { $merge[0].Trim() } else { (git -C $Repo rev-parse --short=9 pr/1319).Trim() }
$afterWhat = if ($merge.Count -and $merge[0]) { "#1319's merge on main" } else { "#1319's head (not merged yet)" }
Mile "after = $after ($afterWhat); before = 5b5ccd84c"
$env:CARGO_TARGET_DIR = "$Tree-target"
$exe = @{}; $built = @()
foreach ($c in '5b5ccd84c', $after) {
    git -C $Tree checkout --quiet --detach $c 2>&1 | ForEach-Object { Mile "checkout $c`: $_" }
    $sha9 = (git -C $Tree rev-parse --short=9 HEAD).Trim()
    $bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$x\build-$c.out" -RedirectStandardError "$x\build-$c.err" -PassThru
    try { $bp.PriorityClass = 'BelowNormal' } catch {}
    $null = $bp.Handle; $bp.WaitForExit()
    $f = "$bins\lw-d-$($c.Substring(0, 4)).exe"
    if ($bp.ExitCode -eq 0 -and $sha9 -eq $c) { Copy-Item "$env:CARGO_TARGET_DIR\release\larder-world.exe" $f -Force; $exe[$c] = $f }
    $built += "lw-d-$($c.Substring(0, 4)).exe = $sha9 $(git -C $Tree log -1 --format='%s'); build rc $($bp.ExitCode)"
    Mile "SHA=$sha9 ($(git -C $Tree log -1 --format='%s')); build rc $($bp.ExitCode); $(Get-Content "$x\build-$c.err" -Tail 1)"
}
Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
$built | Set-Content "$x\exes.txt" -Encoding utf8
if ($exe.Count -ne 2) { Mile "DONE: STOPPED: a build failed; nothing run"; exit 1 }
$tab = @('| build | run | sense (GPU ms a step, median) | sense ms a run | sim step (GPU ticks) | frame p95 | frame p50 |', '|---|---|---|---|---|---|---|')
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Mile "holds set; cool-down 60 s; 2 runs each of 5b5ccd84c and $after"
    Start-Sleep -Seconds 60
    foreach ($r in 1, 2) { foreach ($c in '5b5ccd84c', $after) {
        git -C $Tree checkout --quiet --detach $c 2>&1 | Out-Null
        $said = $false; while ((OwnerPlaying) -or [LastInD]::IdleMinutes() -lt 10) { if (-not $said) { $said = $true; Mile "run $r $c waits for an idle PC" }; Start-Sleep -Seconds 600 }
        while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
        $name = "d-$($c.Substring(0, 4))-r$r"; $file = "$x\$name.txt"
        @("== $name ($(Split-Path $exe[$c] -Leaf) = $c): bench=60 run=1:1 hand=boom screen=3840x2004 centre=squad,6 detail=50 passes=60", "== card before: $(Card)") | Set-Content $file
        Push-Location $Tree
        cmd /c "`"$($exe[$c])`" bench=60 run=1:1 hand=boom screen=3840x2004 centre=squad,6 detail=50 passes=60 2>&1" | Add-Content $file
        Pop-Location
        "== card after: $(Card)" | Add-Content $file
        $o = @{}
        foreach ($l in Get-Content $file) {
            if ($l -match 'every frame \(\d+ of them\), ms: frame p50 ([\d.]+) p95 ([\d.]+)') { $o.p50 = $Matches[1]; $o.p95 = $Matches[2] }
            elseif ($l -match "GPU \(timestamps, median of \d+ steps\): the step's ticks ([\d.]+) ms") { $o.sim = $Matches[1] }
            elseif ($l -match '^\s+sense\s+(\d+) a step\s+([\d.]+) ms a step\s+([\d.]+) ms a run') { $o.sense = $Matches[2]; $o.senseRun = $Matches[3] }
        }
        $tab += "| $(if ($c -eq '5b5ccd84c') { 'before 5b5ccd84c' } else { "after $after" }) | $r | $($o.sense) | $($o.senseRun) | $($o.sim) | $($o.p95) | $($o.p50) |"
        Mile "$name done: sense $($o.sense) ms a step, sim $($o.sim), frame p95 $($o.p95)"
    } }
} finally { foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }; Mile "holds released" }
$md = @("", "## d) Slime fights' #1319 (the slow front on planet 1), before 5b5ccd84c and after $after ($afterWhat): bench=60 run=1:1 hand=boom screen=3840x2004 centre=squad,6 detail=50 passes=60, twice each (ms)", "") + $tab
$md | Set-Content "$x\table-d.md" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\frame-night-2026-12-11"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $x -File | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    Copy-Item "$x\..\part-d.ps1" $dst -Force
    if (Test-Path "$dst\table.md") { if (-not (Select-String "$dst\table.md" -SimpleMatch '## d) Slime fights')) { $md | Add-Content "$dst\table.md" -Encoding utf8 } } else { (@('# 1070 frame night, 2026-12-11') + $md) | Set-Content "$dst\table.md" -Encoding utf8 }
    git -C $gitDir add obs/frame-night-2026-12-11 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "1070 frame night part d: #1319 before/after from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/frame-night-2026-12-11).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: pushed obs/frame-night-2026-12-11/ (table.md part d), commit $commit; $($tab[2..($tab.Count-1)] -join ' ;; ')"
