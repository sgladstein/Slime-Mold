# One-off (2026-12-10): the 1070 frame night, started by go.flag from D:\slime-perf-out\queue.ps1 (after hard4, before or after ahead4); the benches also wait for an idle PC. Builds main 11ea7881d, and #1279's before
# (2e7106971) and after (99d4bde7c), in the D:\slime-t-trees worktree (target D:\slime-t-trees-target) as lw-fn-<sha4>.exe.
# Holds as before: gpu-timing.lock, recheck-running.flag and perf-hold.flag set for the runs and deleted after; the league PAUSE file
# left alone; nvidia-smi's clocks, temperature, power and load at the head of each run's file; the owner-playing wait between runs.
# a) 11ea7881d: for STEP 1..12 and DETAIL 100,67,50,40,auto:
#      bench=120 run=1:STEP hand=idle screen=3840x2004 centre=larder,6 detail=DETAIL viewpasses=120
#    then a second pass, detail=auto hand=boom centre=squad,6, all 12 steps. Frame p50/p95, step-frame p95, view base, sim step.
# b) #1279 before/after: a real window on the 4K screen (vsync as it plays), World detail Auto (a scratch settings file through
#    LARDER_SETTINGS, so the owner's settings are untouched), run=1:8 and run=1:3, about 180 s each, closed after; counts the
#    play log's frames lines at detail=40, and gpu= mean/most. If a window gives no frames lines, the bench stands in
#    (bench=180, detail=auto, hand=idle, centre=larder,6) and the table says so. Before each window: no larder-world.exe from
#    Slime Mold and no keyboard or mouse input for 10 min (GetLastInputInfo), else wait and check every 10 min.
# c) Look's #1306: before 1d246ef78, after the PR head (655bf4978 or newer); ZOOM 3,5 x DETAIL 100,auto:
#      bench=90 run=1:1 hand=idle screen=3840x2004 centre=larder,ZOOM detail=DETAIL viewpasses=120 (run after a, before b).
# Raw files and table.md to curve-out obs/frame-night-2026-12-11/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\frame-night'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) frame-night: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\frame-night.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastIn { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return -1; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function IdleMin { [LastIn]::IdleMinutes() }
function WaitAway($what) { $said = $false; $w0 = Get-Date; while ((OwnerPlaying) -or (IdleMin) -lt 10) { if (((Get-Date) - $w0).TotalMinutes -ge 120) { Mile "$what`: Scott still on the PC after 2 h of checks; the bench stands in"; return $false }; if (-not $said) { $said = $true; Mile "$what waits: Scott is on the PC (playing $(OwnerPlaying), last input $([math]::Round((IdleMin), 1)) min ago); checking every 10 min, up to 2 h" }; Start-Sleep -Seconds 600 }; return $true }
function WaitIdle($what) { $said = $false; while ((OwnerPlaying) -or (IdleMin) -lt 10) { if (-not $said) { $said = $true; Mile "$what waits for an idle PC (playing $(OwnerPlaying), last input $([math]::Round((IdleMin), 1)) min ago); checking every 10 min" }; Start-Sleep -Seconds 600 } }
function Card { try { (nvidia-smi --query-gpu=clocks.gr,clocks.mem,temperature.gpu,power.draw,utilization.gpu --format=csv,noheader) -join ' ' } catch { 'nvidia-smi failed' } }
Mile "waiting for the ahead4 rerun (runner PID 18540; after the 6:3 film and the 9:2 check) to end"
while (Get-Process -Id 18540 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
$dir = Join-Path $x 'raw'; New-Item -ItemType Directory -Force $dir | Out-Null
git -C $Repo fetch --quiet origin main 2>&1 | ForEach-Object { Mile "fetch: $_" }
$env:CARGO_TARGET_DIR = "$Tree-target"
$exe = @{}; $built = @()
git -C $Repo fetch --quiet origin claude/project-thread-at365h 2>&1 | ForEach-Object { Mile "fetch PR: $_" }
$prHead = (git -C $Repo rev-parse --short=9 FETCH_HEAD).Trim()
Mile "PR #1306 head (claude/project-thread-at365h) is $prHead$(if ($prHead -ne '655bf4978') { ', moved on from 655bf4978' })"
foreach ($c in '1d246ef78', $prHead, '2e7106971', '99d4bde7c', '11ea7881d') {
    git -C $Repo merge-base --is-ancestor $c origin/main 2>$null; $onMain = $LASTEXITCODE -eq 0
    git -C $Tree checkout --quiet --detach $c 2>&1 | ForEach-Object { Mile "checkout $c`: $_" }
    $sha9 = (git -C $Tree rev-parse --short=9 HEAD).Trim()
    $bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$dir\build-$c.out" -RedirectStandardError "$dir\build-$c.err" -PassThru
    try { $bp.PriorityClass = 'BelowNormal' } catch {}
    $null = $bp.Handle; $bp.WaitForExit()
    $f = "$bins\lw-fn-$($c.Substring(0, 4)).exe"
    if ($bp.ExitCode -eq 0 -and $sha9 -eq $c) { Copy-Item "$env:CARGO_TARGET_DIR\release\larder-world.exe" $f -Force; $exe[$c] = $f }
    $built += "lw-fn-$($c.Substring(0, 4)).exe = $sha9 (on main: $onMain) $(git -C $Tree log -1 --format='%s'); build rc $($bp.ExitCode); MD5 $(if (Test-Path $f) { (Get-FileHash $f -Algorithm MD5).Hash.ToLower() })"
    Mile "SHA=$sha9 on main $onMain ($(git -C $Tree log -1 --format='%s')); build rc $($bp.ExitCode); $(Get-Content "$dir\build-$c.err" -Tail 1)"
}
Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
$built | Set-Content "$dir\exes.txt" -Encoding utf8
if ($exe.Count -ne 5) { Mile "DONE: STOPPED: a build failed; nothing run"; exit 1 }
Remove-Item Env:LARDER_VIEW_WGSL, Env:LARDER_WILDLIFE, Env:LARDER_WILDLIFE_LOG, Env:LARDER_SETTINGS -ErrorAction SilentlyContinue
function Bench($c, $name, $argline) {
    WaitIdle "bench $name"
    while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    $file = "$dir\$name.txt"
    @("== $name ($(Split-Path $exe[$c] -Leaf) = $c): $argline", "== card before: $(Card)") | Set-Content $file
    Push-Location $Tree
    $p = Start-Process cmd -ArgumentList '/c', "`"`"$($exe[$c])`" $argline >> `"$file`" 2>&1`"" -WindowStyle Hidden -PassThru
    $null = $p.Handle
    if (-not $p.WaitForExit(1800 * 1000)) { foreach ($g in Games) { if ($g.ExecutablePath -eq $exe[$c]) { Stop-Process -Id $g.ProcessId -Force } }; "== KILLED after 30 min" | Add-Content $file }
    Pop-Location
    "== card after: $(Card)" | Add-Content $file
    $file
}
function Parse($file) {
    $o = @{}
    foreach ($l in (Get-Content $file)) {
        if ($l -match 'every frame \(\d+ of them\), ms: frame p50 ([\d.]+) p95 ([\d.]+)') { $o.p50 = $Matches[1]; $o.p95 = $Matches[2]; if ($l -match 'prepare\s+p50 ([\d.]+) p95 ([\d.]+)') { $o.cprep = "$($Matches[1]) / $($Matches[2])" } }
        elseif ($l -match '^\s+prep\s+([\d.]+) ms') { $o.vprep = $Matches[1] }
        elseif ($l -match 'frames with a step \(\d+ of them\), ms: frame p50 ([\d.]+) p95 ([\d.]+)') { $o.sp95 = $Matches[2] }
        elseif ($l -match "GPU \(timestamps, median of \d+ steps\): the step's ticks ([\d.]+) ms") { $o.sim = $Matches[1] }
        elseif ($l -match '^\s+base\s+([\d.]+) ms') { $o.base = $Matches[1] }
        elseif ($l -match '^\s+world detail \(([^)]*)\): (.*)$') { $o.det = "$($Matches[1]): $($Matches[2])" }
        elseif ($l -match '^\s+after the first game second .*frame max ([\d.]+)') { $o.max = $Matches[1] }
    }
    $o
}
$t0 = Get-Date; $failed = ''
$tabA = @('| step | detail | frame p50 | frame p95 | step-frame p95 | view base | sim step (GPU ticks) | frame max | world detail |', '|---|---|---|---|---|---|---|---|---|')
$tabA2 = @('| step | frame p50 | frame p95 | step-frame p95 | view base | sim step (GPU ticks) | frame max | world detail |', '|---|---|---|---|---|---|---|---|')
$tabC = @('| build | zoom | detail | view prep pass (GPU) | CPU prepare p50 / p95 | view base | frame p50 | frame p95 |', '|---|---|---|---|---|---|---|---|')
$tabB = @('| build | run | how | px | seconds logged | seconds at detail=40 | detail seconds by value | gpu mean / most (ms) | wait mean |', '|---|---|---|---|---|---|---|---|---|')
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    while (@(Games).Count -gt 0) { Start-Sleep -Seconds 10 }
    Mile "holds set (gpu-timing.lock, recheck flag, perf-hold.flag; PAUSE left as is); free RAM $([math]::Round((FreeGB), 1)) GB; cool-down 60 s; a) 60 bench runs + 12 boom runs at 11ea7881d"
    Start-Sleep -Seconds 60
    git -C $Tree checkout --quiet --detach 11ea7881d 2>&1 | Out-Null
    :a for ($s = 1; $s -le 12; $s++) {
        foreach ($d in '100', '67', '50', '40', 'auto') {
            $f = Bench '11ea7881d' "a-s$s-d$d" "bench=120 run=1:$s hand=idle screen=3840x2004 centre=larder,6 detail=$d viewpasses=120"
            $o = Parse $f
            if (-not $o.p50) { $failed = "a-s$s-d$d gave no frame line: $((Get-Content $f -Tail 3) -join ' | ')"; Mile "STOP: $failed"; break a }
            $tabA += "| $s | $d | $($o.p50) | $($o.p95) | $($o.sp95) | $($o.base) | $($o.sim) | $($o.max) | $($o.det) |"
        }
        Mile "a) step $s done"
    }
    if (-not $failed) {
        for ($s = 1; $s -le 12; $s++) {
            $f = Bench '11ea7881d' "a2-s$s-boom" "bench=120 run=1:$s hand=boom screen=3840x2004 centre=squad,6 detail=auto viewpasses=120"
            $o = Parse $f
            $tabA2 += "| $s | $($o.p50) | $($o.p95) | $($o.sp95) | $($o.base) | $($o.sim) | $($o.max) | $($o.det) |"
        }
        Mile "a) boom pass done"
        foreach ($c in '1d246ef78', $prHead) {
            git -C $Tree checkout --quiet --detach $c 2>&1 | Out-Null
            foreach ($z in '3', '5') { foreach ($d in '100', 'auto') {
                $f = Bench $c "c-$($c.Substring(0, 4))-z$z-d$d" "bench=90 run=1:1 hand=idle screen=3840x2004 centre=larder,$z detail=$d viewpasses=120"
                $o = Parse $f
                $tabC += "| $(if ($c -eq '1d246ef78') { 'before 1d246ef78' } else { "after $c" }) | $z | $d | $($o.vprep) | $($o.cprep) | $($o.base) | $($o.p50) | $($o.p95) |"
            } }
        }
        Mile "c) #1306 before/after done"
        $settings = "$x\settings-auto.txt"
        foreach ($c in '2e7106971', '99d4bde7c') {
            git -C $Tree checkout --quiet --detach $c 2>&1 | Out-Null
            foreach ($run in '1:8', '1:3') {
                while (OwnerPlaying) { Start-Sleep -Seconds 30 }
                $name = "b-$($c.Substring(0, 4))-run$($run -replace ':', '-')"
                "detail=Auto" | Set-Content $settings -Encoding ascii
                $env:LARDER_SETTINGS = $settings
                $logs = @("$bins\play-logs", "$Tree\play-logs")
                $before = @(foreach ($pl in $logs) { Get-ChildItem $pl -File -ErrorAction SilentlyContinue | ForEach-Object FullName })
                "== $name ($(Split-Path $exe[$c] -Leaf) = $c): window run=$run, LARDER_SETTINGS detail=Auto; card before: $(Card)" | Set-Content "$dir\$name.txt"
                if ($away) { $p = Start-Process $exe[$c] -ArgumentList "run=$run" -WorkingDirectory $Tree -RedirectStandardOutput "$dir\$name.stdout.txt" -RedirectStandardError "$dir\$name.stderr.txt" -PassThru
                Remove-Item Env:LARDER_SETTINGS -ErrorAction SilentlyContinue
                $null = $p.Handle; Start-Sleep -Seconds 185
                $null = $p.CloseMainWindow(); if (-not $p.WaitForExit(20000)) { Stop-Process -Id $p.Id -Force; "== killed after close was ignored" | Add-Content "$dir\$name.txt" } } else { Remove-Item Env:LARDER_SETTINGS -ErrorAction SilentlyContinue; "== no window: Scott on the PC for 2 h of checks" | Add-Content "$dir\$name.txt" }
                "== card after: $(Card)" | Add-Content "$dir\$name.txt"
                $new = @(foreach ($pl in $logs) { Get-ChildItem $pl -File -ErrorAction SilentlyContinue | Where-Object { $before -notcontains $_.FullName } })
                $fl = @(); foreach ($nf in $new) { Copy-Item $nf.FullName "$dir\$name.playlog-$($nf.Name)" -Force; $fl += @(Get-Content $nf.FullName | Where-Object { $_ -match 'frames px=' }) }
                "== play logs: $(($new | ForEach-Object FullName) -join ', '); $($fl.Count) frames lines" | Add-Content "$dir\$name.txt"
                if ($fl.Count) {
                    $dv = @{}; $gm = @(); $gx = 0.0; $wm = @(); $px = ''
                    foreach ($l in $fl) {
                        if ($l -match 'px=(\S+) detail=(\d+)') { $px = $Matches[1]; $dv[$Matches[2]] = 1 + [int]$dv[$Matches[2]] }
                        if ($l -match ' gpu=([\d.]+)/([\d.]+)') { $gm += [double]$Matches[1]; $gx = [Math]::Max($gx, [double]$Matches[2]) }
                        if ($l -match ' wait=([\d.]+)/') { $wm += [double]$Matches[1] }
                    }
                    $g = if ($gm.Count) { "$([math]::Round(($gm | Measure-Object -Average).Average, 2)) / $gx" } else { 'no gpu= (not in this build)' }
                    $tabB += "| $c | $run | window, vsync | $px | $($fl.Count) | $([int]$dv['40']) | $(($dv.Keys | Sort-Object { [int]$_ } -Descending | ForEach-Object { "$_`:$($dv[$_])" }) -join ' ') | $g | $(if ($wm.Count) { [math]::Round(($wm | Measure-Object -Average).Average, 1) }) |"
                } else {
                    $f = Bench $c "$name-bench" "bench=180 run=$run hand=idle screen=3840x2004 centre=larder,6 detail=auto"
                    $o = Parse $f
                    $tabB += "| $c | $run | $(if ($away) { 'BENCH (the window gave no frames lines)' } else { 'BENCH (Scott on the PC, no window)' }) | 3840x2004 | 180 game s | see detail steps | $($o.det) | - | - |"
                }
                Mile "b) $name done"
            }
        }
        git -C $Tree checkout --quiet --detach 11ea7881d 2>&1 | Out-Null
    }
} finally {
    Remove-Item Env:LARDER_SETTINGS -ErrorAction SilentlyContinue
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
    Mile "holds released (lock deleted)"
}
$wall = [int]((Get-Date) - $t0).TotalSeconds
$md = @("# 1070 frame night, 2026-12-11", "", "GTX 1070, 4K screen (3840x2160 at 60 Hz). Exes:", "") + ($built | ForEach-Object { "- $_" }) + @("", "## a) 11ea7881d, bench=120 run=1:STEP hand=idle screen=3840x2004 centre=larder,6 viewpasses=120 (ms)", "") + $tabA + @("", "## a) second pass: detail=auto hand=boom centre=squad,6 (ms)", "") + $tabA2 + @("", "## c) Look's #1306 (slime at map scale), before 1d246ef78 and after ${prHead}: bench=90 run=1:1 hand=idle screen=3840x2004 centre=larder,ZOOM viewpasses=120 (ms)", "") + $tabC + @("", "## b) Auto detail #1279, before 2e7106971 and after 99d4bde7c (window about 180 s, vsync, Auto)", "") + $tabB + @("", "wall $wall s$(if ($failed) { "; STOPPED: $failed" })")
$md | Set-Content "$dir\table.md" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\frame-night-2026-12-11"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $dir -File | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    Copy-Item "$x\frame-night.ps1" $dst -Force
    git -C $gitDir add obs/frame-night-2026-12-11 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "1070 frame night 2026-12-11 (11ea7881d detail sweep, #1279 before/after) from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/frame-night-2026-12-11).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: $(if ($failed) { "STOPPED: $failed; " })wall $wall s; pushed obs/frame-night-2026-12-11/ ($dir), commit $commit"
