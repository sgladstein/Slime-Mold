# One-off (2026-12-12): frame night part h, after wave1 (runner PID 15316) ends and before the part b rerun. Times PR #1343
# (animal shading) on the 1070: before 87cf0c4da, after #1343's merge on main if it has landed by then, else refs/pull/1343/head.
# For STEP 4,5 and ZOOM 6,12, each build twice, alternating builds:
#   bench=60 run=1:STEP hand=boom screen=3840x2004 centre=squad,ZOOM detail=50 viewpasses=120
# Timing rules (holds, PAUSE left, idle PC, 2 GB RAM, nvidia-smi). Animals are drawn in the view's marks pass (draw_marks,
# animal_at) and compose (animal_whole), so the table keeps every view pass. Adds an "h)" section to table.md.
$ErrorActionPreference = "Continue"
# The coordinator's g follow-up (12-16 18:30Z) runs first, between f2 and h.
powershell -ExecutionPolicy Bypass -File 'D:\slime-perf-out\frame-night\part-g2.ps1' | Out-Null
$x = 'D:\slime-perf-out\frame-night\h'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) frame-night-h: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\part-h.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInH { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return -1; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function Card { try { (nvidia-smi --query-gpu=clocks.gr,clocks.mem,temperature.gpu,power.draw,utilization.gpu --format=csv,noheader) -join ' ' } catch { 'nvidia-smi failed' } }
function WaitGpu { $ok = 0; $said = $false; while ($ok -lt 3) { $u = 100; try { $u = [int]((nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits) | Select-Object -First 1) } catch {}; if ($u -lt 5) { $ok++ } else { $ok = 0; if (-not $said) { $said = $true; Mile "waiting for the GPU under 5% (now $u%)" } }; Start-Sleep -Seconds 3 } }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
git -C $Repo fetch --quiet origin main '+refs/pull/1343/head:refs/remotes/pr/1343' 2>&1 | ForEach-Object { Mile "fetch: $_" }
$merge = @(git -C $Repo log --format=%h --abbrev=9 origin/main --grep='Merge pull request #1343 ' -1)
$after = if ($merge.Count -and $merge[0]) { $merge[0].Trim() } else { (git -C $Repo rev-parse --short=9 pr/1343).Trim() }
$afterWhat = if ($merge.Count -and $merge[0]) { "#1343's merge on main" } else { "#1343's head (not merged yet)" }
Mile "after = $after ($afterWhat); before = 87cf0c4da"
$env:CARGO_TARGET_DIR = "$Tree-target"
$exe = @{}; $built = @()
foreach ($c in '87cf0c4da', $after) {
    git -C $Tree checkout --quiet --detach $c 2>&1 | ForEach-Object { Mile "checkout $c`: $_" }
    $sha9 = (git -C $Tree rev-parse --short=9 HEAD).Trim()
    $bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$x\build-$c.out" -RedirectStandardError "$x\build-$c.err" -PassThru
    try { $bp.PriorityClass = 'BelowNormal' } catch {}
    $null = $bp.Handle; $bp.WaitForExit()
    $f = "$bins\lw-h-$($c.Substring(0, 4)).exe"
    if ($bp.ExitCode -eq 0 -and $sha9 -eq $c) { Copy-Item "$env:CARGO_TARGET_DIR\release\larder-world.exe" $f -Force; $exe[$c] = $f }
    $built += "lw-h-$($c.Substring(0, 4)).exe = $sha9 $(git -C $Tree log -1 --format='%s'); build rc $($bp.ExitCode)"
    Mile "SHA=$sha9 ($(git -C $Tree log -1 --format='%s')); build rc $($bp.ExitCode); $(Get-Content "$x\build-$c.err" -Tail 1)"
}
Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
$built | Set-Content "$x\exes.txt" -Encoding utf8
$passNames = @('base', 'marks', 'compose', 'specks', 'prep', 'drain', 'ripple', 'wade', 'trees')
$tab = @("| build | step | zoom | run | frame p50 | frame p95 | view total | $($passNames -join ' | ') |", "|---|---|---|---|---|---|---|$(($passNames | ForEach-Object { '---' }) -join '|')|")
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Mile "holds set; cool-down 60 s; steps 4,5 x zoom 6,12 x 2 runs, alternating 87cf0c4da and $after"
    Start-Sleep -Seconds 60
    foreach ($st in 4, 5) { foreach ($z in 6, 12) { foreach ($r in 1, 2) { foreach ($c in '87cf0c4da', $after) {
        git -C $Tree checkout --quiet --detach $c 2>&1 | Out-Null
        $said = $false; while ((OwnerPlaying) -or [LastInH]::IdleMinutes() -lt 10) { if (-not $said) { $said = $true; Mile "s$st z$z r$r $c waits for an idle PC" }; Start-Sleep -Seconds 600 }
        while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }; WaitGpu
        $name = "h-$($c.Substring(0, 4))-s$st-z$z-r$r"; $file = "$x\$name.txt"
        $argline = "bench=60 run=1:$st hand=boom screen=3840x2004 centre=squad,$z detail=50 viewpasses=120"
        @("== $name ($(Split-Path $exe[$c] -Leaf) = $c): $argline", "== card before: $(Card)") | Set-Content $file
        Push-Location $Tree
        $p = Start-Process cmd -ArgumentList '/c', "`"`"$($exe[$c])`" $argline >> `"$file`" 2>&1`"" -WindowStyle Hidden -PassThru
        $null = $p.Handle
        if (-not $p.WaitForExit(1800 * 1000)) { foreach ($g in Games) { if ($g.ExecutablePath -eq $exe[$c]) { Stop-Process -Id $g.ProcessId -Force } }; "== KILLED after 30 min" | Add-Content $file }
        Pop-Location
        "== card after: $(Card)" | Add-Content $file
        $o = @{}; $inView = $false
        foreach ($l in Get-Content $file) {
            if ($l -match 'every frame \((\d+) of them\), ms: frame p50 ([\d.]+) p95 ([\d.]+)') { $o.n = $Matches[1]; $o.p50 = $Matches[2]; $o.p95 = $Matches[3] }
            elseif ($l -match '^\s+view, every pass timed alone \(median of (\d+) frames\): ([\d.]+) ms in all') { $inView = $true; $o.vn = $Matches[1]; $o.vtot = $Matches[2] }
            elseif ($inView -and $l -match '^\s{4}(\w+)\s+([\d.]+) ms') { $o["p_$($Matches[1])"] = $Matches[2] }
            elseif ($inView) { $inView = $false }
        }
        $tab += "| $(if ($c -eq '87cf0c4da') { 'before 87cf0c4da' } else { "after $after" }) | $st | $z | $r | $($o.p50) | $($o.p95) | $($o.vtot) ($($o.vn) fr) | $(($passNames | ForEach-Object { $o["p_$_"] }) -join ' | ') |"
        Mile "$name done: $($o.n) frames; frame p50 $($o.p50) p95 $($o.p95); view $($o.vtot) ms in all, base $($o['p_base']), marks $($o['p_marks']), compose $($o['p_compose'])"
    } } } }
} finally { foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }; Mile "holds released" }
$md = @("", "## h) #1343 (animal shading), before 87cf0c4da and after $after ($afterWhat): bench=60 run=1:STEP hand=boom screen=3840x2004 centre=squad,ZOOM detail=50 viewpasses=120, twice each, alternating (ms; view passes timed alone, median; animals are drawn in marks (draw_marks) and compose)", "") + $tab
$md | Set-Content "$x\table-h.md" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\frame-night-2026-12-11\h"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $x -File | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    Copy-Item "$x\..\part-h.ps1" $dst -Force
    $tm = "$gitDir\obs\frame-night-2026-12-11\table.md"; if (-not (Select-String $tm -SimpleMatch '## h) #1343')) { $md | Add-Content $tm -Encoding utf8 }
    git -C $gitDir add obs/frame-night-2026-12-11 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "1070 frame night part h: #1343 before/after from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/frame-night-2026-12-11).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: pushed obs/frame-night-2026-12-11/h (table.md h), commit $commit"
