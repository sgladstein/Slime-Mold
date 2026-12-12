# One-off (2026-12-12): frame night part e, after the drift check (runner PID 3336) ends. Times the wildlife thread's PR #1335
# (wading grazers and the wing clatter) on the 1070: before 4e77eb021, after #1335's merge on main if it has landed by then, else
# refs/pull/1335/head. Built in D:\slime-t-trees. Each build twice, alternating: bench=90 run=1:1 hand=boom screen=3840x2004
# centre=squad,6 detail=50. Same rules as the frame night (holds, PAUSE left, idle PC, 2 GB RAM, nvidia-smi). Adds an "e)" table
# to obs/frame-night-2026-12-11/table.md and pushes the raw files there.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\frame-night\e'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) frame-night-e: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\part-e.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInE { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return -1; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function Card { try { (nvidia-smi --query-gpu=clocks.gr,clocks.mem,temperature.gpu,power.draw,utilization.gpu --format=csv,noheader) -join ' ' } catch { 'nvidia-smi failed' } }
Mile "waiting for the drift check (runner PID 3336) to end"
while (Get-Process -Id 3336 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
git -C $Repo fetch --quiet origin main '+refs/pull/1335/head:refs/remotes/pr/1335' 2>&1 | ForEach-Object { Mile "fetch: $_" }
$merge = @(git -C $Repo log --format=%h --abbrev=9 origin/main --grep='Merge pull request #1335 ' -1)
$after = if ($merge.Count -and $merge[0]) { $merge[0].Trim() } else { (git -C $Repo rev-parse --short=9 pr/1335).Trim() }
$afterWhat = if ($merge.Count -and $merge[0]) { "#1335's merge on main" } else { "#1335's head (not merged yet)" }
Mile "after = $after ($afterWhat); before = 4e77eb021"
$env:CARGO_TARGET_DIR = "$Tree-target"
$exe = @{}; $built = @()
foreach ($c in '4e77eb021', $after) {
    git -C $Tree checkout --quiet --detach $c 2>&1 | ForEach-Object { Mile "checkout $c`: $_" }
    $sha9 = (git -C $Tree rev-parse --short=9 HEAD).Trim()
    $bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$x\build-$c.out" -RedirectStandardError "$x\build-$c.err" -PassThru
    try { $bp.PriorityClass = 'BelowNormal' } catch {}
    $null = $bp.Handle; $bp.WaitForExit()
    $f = "$bins\lw-e-$($c.Substring(0, 4)).exe"
    if ($bp.ExitCode -eq 0 -and $sha9 -eq $c) { Copy-Item "$env:CARGO_TARGET_DIR\release\larder-world.exe" $f -Force; $exe[$c] = $f }
    $built += "lw-e-$($c.Substring(0, 4)).exe = $sha9 $(git -C $Tree log -1 --format='%s'); build rc $($bp.ExitCode)"
    Mile "SHA=$sha9 ($(git -C $Tree log -1 --format='%s')); build rc $($bp.ExitCode); $(Get-Content "$x\build-$c.err" -Tail 1)"
}
Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
$built | Set-Content "$x\exes.txt" -Encoding utf8
if ($exe.Count -ne 2) { Mile "DONE: STOPPED: a build failed; nothing run"; exit 1 }
$tab = @('| build | run | frame p50 | frame p95 | worst frame | CPU prepare p50 | CPU prepare p95 | step p50 (frames with a step) | step p95 (frames with a step) |', '|---|---|---|---|---|---|---|---|---|')
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Mile "holds set; cool-down 60 s; 2 runs each of 4e77eb021 and $after"
    Start-Sleep -Seconds 60
    foreach ($r in 1, 2) { foreach ($c in '4e77eb021', $after) {
        git -C $Tree checkout --quiet --detach $c 2>&1 | Out-Null
        $said = $false; while ((OwnerPlaying) -or [LastInE]::IdleMinutes() -lt 10) { if (-not $said) { $said = $true; Mile "run $r $c waits for an idle PC" }; Start-Sleep -Seconds 600 }
        while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
        $name = "e-$($c.Substring(0, 4))-r$r"; $file = "$x\$name.txt"
        @("== $name ($(Split-Path $exe[$c] -Leaf) = $c): bench=90 run=1:1 hand=boom screen=3840x2004 centre=squad,6 detail=50", "== card before: $(Card)") | Set-Content $file
        Push-Location $Tree
        cmd /c "`"$($exe[$c])`" bench=90 run=1:1 hand=boom screen=3840x2004 centre=squad,6 detail=50 2>&1" | Add-Content $file
        Pop-Location
        "== card after: $(Card)" | Add-Content $file
        $o = @{}
        foreach ($l in Get-Content $file) {
            if ($l -match 'every frame \(\d+ of them\), ms: frame p50 ([\d.]+) p95 ([\d.]+) max ([\d.]+); step\s+p50 [\d.]+ p95 [\d.]+ max [\d.]+; prepare\s+p50 ([\d.]+) p95 ([\d.]+)') { $o.p50 = $Matches[1]; $o.p95 = $Matches[2]; $o.max = $Matches[3]; $o.prep50 = $Matches[4]; $o.prep95 = $Matches[5] }
            elseif ($l -match 'frames with a step \(\d+ of them\), ms: frame p50 [\d.]+ p95 [\d.]+ max [\d.]+; step\s+p50 ([\d.]+) p95 ([\d.]+)') { $o.st50 = $Matches[1]; $o.st95 = $Matches[2] }
        }
        $tab += "| $(if ($c -eq '4e77eb021') { 'before 4e77eb021' } else { "after $after" }) | $r | $($o.p50) | $($o.p95) | $($o.max) | $($o.prep50) | $($o.prep95) | $($o.st50) | $($o.st95) |"
        Mile "$name done: frame p50 $($o.p50) p95 $($o.p95) max $($o.max); prepare p50 $($o.prep50); step p50 $($o.st50)"
    } }
} finally { foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }; Mile "holds released" }
$md = @("", "## e) the wildlife thread's #1335 (wading grazers and the wing clatter), before 4e77eb021 and after $after ($afterWhat): bench=90 run=1:1 hand=boom screen=3840x2004 centre=squad,6 detail=50, twice each, alternating (ms)", "") + $tab
$md | Set-Content "$x\table-d.md" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\frame-night-2026-12-11"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $x -File | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    Copy-Item "$x\..\part-e.ps1" $dst -Force
    if (Test-Path "$dst\table.md") { if (-not (Select-String "$dst\table.md" -SimpleMatch '## e) the wildlife thread')) { $md | Add-Content "$dst\table.md" -Encoding utf8 } } else { (@('# 1070 frame night, 2026-12-11') + $md) | Set-Content "$dst\table.md" -Encoding utf8 }
    git -C $gitDir add obs/frame-night-2026-12-11 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "1070 frame night part e: #1335 before/after from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/frame-night-2026-12-11).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: pushed obs/frame-night-2026-12-11/ (table.md part e), commit $commit; $($tab[2..($tab.Count-1)] -join ' ;; ')"
