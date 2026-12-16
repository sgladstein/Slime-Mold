# One-off (2026-12-12): g) the planet-8 frame regression check, after the drift hunt (runner PID 15500) ends. Builds 68402e8b6
# (main on 11-24, #800) and today's main (origin/main when g starts) in D:\slime-t-trees; on each, twice, alternating:
#   bench=150 run=1:8 hand=idle screen=3840x2004 centre=larder,6 detail=40 viewpasses=120   (viewpasses for the view base)
# Timing rules: holds, PAUSE left, idle PC (no input 10 min, no Slime Mold game) and 2 GB RAM before each run, nvidia-smi.
# Adds a "g)" table to obs/frame-night-2026-12-11/table.md.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\frame-night\g'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) frame-night-g: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\part-g.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInG { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return -1; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function Card { try { (nvidia-smi --query-gpu=clocks.gr,clocks.mem,temperature.gpu,power.draw,utilization.gpu --format=csv,noheader) -join ' ' } catch { 'nvidia-smi failed' } }
function WaitGpu { $ok = 0; $said = $false; while ($ok -lt 3) { $u = 100; try { $u = [int]((nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits) | Select-Object -First 1) } catch {}; if ($u -lt 5) { $ok++ } else { $ok = 0; if (-not $said) { $said = $true; Mile "waiting for the GPU under 5% (now $u%)" } }; Start-Sleep -Seconds 3 } }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
git -C $Repo fetch --quiet origin main 2>&1 | ForEach-Object { Mile "fetch: $_" }
$today = (git -C $Repo rev-parse --short=9 origin/main).Trim()
Mile "old = 68402e8b6 (main on 11-24); today's main = $today"
$env:CARGO_TARGET_DIR = "$Tree-target"
$exe = @{}; $built = @()
foreach ($c in '68402e8b6', $today) {
    $f = "$bins\lw-g-$($c.Substring(0, 4)).exe"
    git -C $Tree checkout --quiet --detach $c 2>&1 | ForEach-Object { Mile "checkout $c`: $_" }
    $sha9 = (git -C $Tree rev-parse --short=9 HEAD).Trim()
    $bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$x\build-$c.out" -RedirectStandardError "$x\build-$c.err" -PassThru
    try { $bp.PriorityClass = 'BelowNormal' } catch {}
    $null = $bp.Handle; $bp.WaitForExit()
    if ($bp.ExitCode -eq 0 -and $sha9 -eq $c) { Copy-Item "$env:CARGO_TARGET_DIR\release\larder-world.exe" $f -Force; $exe[$c] = $f }
    $built += "lw-g-$($c.Substring(0, 4)).exe = $sha9 $(git -C $Tree log -1 --format='%ad %s' --date=short); build rc $($bp.ExitCode)"
    Mile "SHA=$sha9 ($(git -C $Tree log -1 --format='%s')); build rc $($bp.ExitCode); $(Get-Content "$x\build-$c.err" -Tail 1)"
}
Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
$built | Set-Content "$x\exes.txt" -Encoding utf8
if ($exe.Count -ne 2) { Mile "DONE: STOPPED: a build failed; nothing run"; exit 1 }
$hdrRow = @('| build | run | frames (game s) | frame p50 | frame p95 | frame max after 1 s | view base | CPU prepare p50 / p95 | step p50 / p95 (frames with a step) | GPU line | world detail |', '|---|---|---|---|---|---|---|---|---|---|---|')
$gpuText = @(); $short = @()
function RunOne($c, $name, $argline) {
    git -C $Tree checkout --quiet --detach $c 2>&1 | Out-Null
    $said = $false; while ((OwnerPlaying) -or [LastInG]::IdleMinutes() -lt 10) { if (-not $said) { $said = $true; Mile "$name waits for an idle PC" }; Start-Sleep -Seconds 600 }
    while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }; WaitGpu
    $file = "$x\$name.txt"
    @("== $name ($(Split-Path $exe[$c] -Leaf) = $c): $argline", "== card before: $(Card)") | Set-Content $file
    Push-Location $Tree
    $p = Start-Process cmd -ArgumentList '/c', "`"`"$($exe[$c])`" $argline >> `"$file`" 2>&1`"" -WindowStyle Hidden -PassThru
    $null = $p.Handle
    if (-not $p.WaitForExit(1800 * 1000)) { foreach ($g in Games) { if ($g.ExecutablePath -eq $exe[$c]) { Stop-Process -Id $g.ProcessId -Force } }; "== KILLED after 30 min" | Add-Content $file }
    Pop-Location
    "== card after: $(Card)" | Add-Content $file
    $o = @{ gpu = ''; n = 0 }
    foreach ($l in Get-Content $file) {
        if ($l -match 'every frame \((\d+) of them\), ms: frame p50 ([\d.]+) p95 ([\d.]+) max [\d.]+; step\s+p50 [\d.]+ p95 [\d.]+ max [\d.]+; prepare\s+p50 ([\d.]+) p95 ([\d.]+)') { $o.n = [int]$Matches[1]; $o.p50 = $Matches[2]; $o.p95 = $Matches[3]; $o.prep = "$($Matches[4]) / $($Matches[5])" }
        elseif ($l -match 'frames with a step \(\d+ of them\), ms: frame p50 [\d.]+ p95 [\d.]+ max [\d.]+; step\s+p50 ([\d.]+) p95 ([\d.]+)') { $o.st = "$($Matches[1]) / $($Matches[2])" }
        elseif ($l -match '^\s+after the first game second .*frame max ([\d.]+)') { $o.max = $Matches[1] }
        elseif ($l -match '^\s+base\s+([\d.]+) ms') { $o.base = $Matches[1] }
        elseif ($l -match '^\s+world detail \(([^)]*)\): (.*)$') { $o.det = "$($Matches[1]): $($Matches[2])" }
        elseif ($l -match '^\s+GPU( \(timestamps|: no)') { $o.gpu = $l.Trim(); $script:gpuText += "$name`: $($l.Trim())" }
        elseif ($l -match '^\s+view, every pass timed alone \(median of (\d+) frames\)') { $o.vn = $Matches[1] }
    }
    $o.row = "| $(if ($c -eq '68402e8b6') { 'old 68402e8b6 (11-24)' } else { "today $today" }) | $name | $($o.n) ($([math]::Round($o.n / 60, 1)) s) | $($o.p50) | $($o.p95) | $($o.max) | $(if ($o.base) { $o.base } else { "- ($($o.vn) view frames)" }) | $($o.prep) | $($o.st) | $($o.gpu) | $($o.det) |"
    Mile "$name done: $($o.n) frames; frame p50 $($o.p50) p95 $($o.p95); base $($o.base); prepare $($o.prep); step $($o.st); $($o.gpu)"
    $o
}
$base = 'bench=150 run=1:8 hand=HAND screen=3840x2004 centre=larder,6 detail=40 viewpasses=120'
$tabIdle = $hdrRow; $tabBoom = @(); $tabSpread = $hdrRow; $hand = 'idle'
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Mile "holds set; cool-down 60 s; 2 runs each of 68402e8b6 and $today (hand=idle; hand=boom on both if either idle game ends before 120 game s), then one spread=0 run each"
    Start-Sleep -Seconds 60
    foreach ($r in 1, 2) { foreach ($c in '68402e8b6', $today) {
        $o = RunOne $c "g-$($c.Substring(0, 4))-idle-r$r" $base.Replace('HAND', 'idle'); $tabIdle += $o.row
        if ($o.n -lt 7200) { $short += "$c run $r ended at $([math]::Round($o.n / 60, 1)) game s" }
    } }
    if ($short.Count) {
        $hand = 'boom'; $tabBoom = $hdrRow
        Mile "idle game ended before 120 game s ($($short -join '; ')): hand=boom on both builds"
        foreach ($r in 1, 2) { foreach ($c in '68402e8b6', $today) { $o = RunOne $c "g-$($c.Substring(0, 4))-boom-r$r" $base.Replace('HAND', 'boom'); $tabBoom += $o.row } }
    }
    foreach ($c in '68402e8b6', $today) { $o = RunOne $c "g-$($c.Substring(0, 4))-$hand-spread0" "$($base.Replace('HAND', $hand)) spread=0"; $tabSpread += $o.row }
} finally { foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }; Mile "holds released" }
$md = @("", "## g) planet 8 frame regression check: old 68402e8b6 (main on 11-24) and today's main $today, bench=150 run=1:8 hand=idle|boom screen=3840x2004 centre=larder,6 detail=40 viewpasses=120, twice each, alternating (ms); hand=$hand for the comparison. Both builds take spread= (68402e8b6 too, main.rs:2808), so both normal runs spread steps over frames.", "", "### hand=idle", "") + $tabIdle + $(if ($tabBoom.Count) { @("", "### hand=boom (used for the comparison: an idle game ended before 120 game s: $($short -join '; '))", "") + $tabBoom } else { @() }) + @("", "### extra: one spread=0 run a build, hand=$hand (steps whole in a frame, so the GPU step timestamps print; not part of the comparison)", "") + $tabSpread
$md | Set-Content "$x\table-g.md" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\frame-night-2026-12-11\g"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $x -File | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    Copy-Item "$x\..\part-g.ps1" $dst -Force
    $tm = "$gitDir\obs\frame-night-2026-12-11\table.md"; if (-not (Select-String $tm -SimpleMatch '## g) planet 8')) { $md | Add-Content $tm -Encoding utf8 }
    git -C $gitDir add obs/frame-night-2026-12-11 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "1070 frame night part g: planet 8 at detail 40, 11-24 against today's main, from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/frame-night-2026-12-11).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: pushed obs/frame-night-2026-12-11/g (table.md g), commit $commit; hand used: $hand; idle: $($tabIdle[2..($tabIdle.Count-1)] -join ' ;; ')$(if ($tabBoom.Count) { " || boom: $($tabBoom[2..($tabBoom.Count-1)] -join ' ;; ')" }) || spread=0: $($tabSpread[2..($tabSpread.Count-1)] -join ' ;; ') || GPU lines: $($gpuText -join ' ;; ')"