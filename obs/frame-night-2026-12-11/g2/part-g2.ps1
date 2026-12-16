# One-off (2026-12-16): g2, the follow-up to g (the coordinator's ask, 12-16 18:30Z): which view pass grew on planet 8. g's two exes,
# bench=15 so the view passes are timed while today's game still lives: run=1:8 hand=boom screen=3840x2004 detail=40 viewpasses=120,
# centre=larder,6 twice a build, alternating, then centre=squad,6 once a build. Called at the top of part-h.ps1. Timing rules as g.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\frame-night\g2'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'; New-Item -ItemType Directory -Force $x | Out-Null
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) frame-night-g2: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\part-g2.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInG2 { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return -1; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function Card { try { (nvidia-smi --query-gpu=clocks.gr,clocks.mem,temperature.gpu,power.draw,utilization.gpu --format=csv,noheader) -join ' ' } catch { 'nvidia-smi failed' } }
function WaitGpu { $ok = 0; $said = $false; while ($ok -lt 3) { $u = 100; try { $u = [int]((nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits) | Select-Object -First 1) } catch {}; if ($u -lt 5) { $ok++ } else { $ok = 0; if (-not $said) { $said = $true; Mile "waiting for the GPU under 5% (now $u%)" } }; Start-Sleep -Seconds 3 } }
$today = 'd275fa9ed'; $exe = @{ '68402e8b6' = "$bins\lw-g-6840.exe"; 'd275fa9ed' = "$bins\lw-g-d275.exe" }
$rows = @(); $names = @()
function RunV($c, $name, $centre) {
    git -C $Tree checkout --quiet --detach $c 2>&1 | Out-Null
    $said = $false; while ((OwnerPlaying) -or [LastInG2]::IdleMinutes() -lt 10) { if (-not $said) { $said = $true; Mile "$name waits for an idle PC" }; Start-Sleep -Seconds 600 }
    while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }; WaitGpu
    $file = "$x\$name.txt"; $argline = "bench=15 run=1:8 hand=boom screen=3840x2004 centre=$centre detail=40 viewpasses=120"
    @("== $name ($(Split-Path $exe[$c] -Leaf) = $c): $argline", "== card before: $(Card)") | Set-Content $file
    $p = Start-Process cmd -ArgumentList '/c', "`"`"$($exe[$c])`" $argline >> `"$file`" 2>&1`"" -WorkingDirectory $Tree -WindowStyle Hidden -PassThru
    $null = $p.Handle
    if (-not $p.WaitForExit(900 * 1000)) { foreach ($q in Games) { if ($q.ExecutablePath -eq $exe[$c]) { Stop-Process -Id $q.ProcessId -Force } }; "== KILLED after 15 min" | Add-Content $file }
    "== card after: $(Card)" | Add-Content $file
    $o = @{ c = $c; name = $name; centre = $centre; pass = [ordered]@{} }; $in = $false
    foreach ($l in Get-Content $file) {
        if ($l -match 'every frame \((\d+) of them\), ms: frame p50 ([\d.]+) p95 ([\d.]+)') { $o.n = $Matches[1]; $o.p50 = $Matches[2]; $o.p95 = $Matches[3] }
        elseif ($l -match '^\s+view: (zoom .*)$') { $o.cam = $Matches[1] }
        elseif ($l -match '^\s+view, every pass timed alone \(median of (\d+) frames\): ([\d.]+) ms') { $in = $true; $o.vn = $Matches[1]; $o.tot = $Matches[2] }
        elseif ($in -and $l -match '^\s{4}(\w+)\s+([\d.]+) ms') { $o.pass[$Matches[1]] = $Matches[2] }
        elseif ($in) { $in = $false }
    }
    $script:rows += $o; foreach ($k in $o.pass.Keys) { if ($script:names -notcontains $k) { $script:names += $k } }
    Mile "$name done: $($o.n) frames, p50 $($o.p50) p95 $($o.p95); $($o.cam); view $($o.tot) ms over $($o.vn) frames: $(($o.pass.Keys | ForEach-Object { "$_ $($o.pass[$_])" }) -join ', ')"
}
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Mile "holds set; cool-down 30 s"; Start-Sleep -Seconds 30
    foreach ($r in 1, 2) { foreach ($c in '68402e8b6', $today) { RunV $c "g2-$($c.Substring(0, 4))-larder-r$r" 'larder,6' } }
    foreach ($c in '68402e8b6', $today) { RunV $c "g2-$($c.Substring(0, 4))-squad" 'squad,6' }
} finally { foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }; Mile "holds released" }
$md = @("", "## g2) planet 8's view passes while the game lives: old 68402e8b6 and d275fa9ed, bench=15 run=1:8 hand=boom screen=3840x2004 centre=larder,6 or squad,6 detail=40 viewpasses=120 (ms, each pass timed alone, median)", "",
    "| build | centre | camera | frames | frame p50 | frame p95 | view frames | view total | $($names -join ' | ') |", "|---|---|---|---|---|---|---|---|$(($names | ForEach-Object { '---' }) -join '|')|")
foreach ($o in $rows) { $md += "| $($o.c) | $($o.centre) | $($o.cam) | $($o.n) | $($o.p50) | $($o.p95) | $($o.vn) | $($o.tot) | $(($names | ForEach-Object { if ($o.pass.Contains($_)) { $o.pass[$_] } else { '-' } }) -join ' | ') |" }
$md | Set-Content "$x\table-g2.md" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\frame-night-2026-12-11\g2"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $x -File | ForEach-Object { Copy-Item $_.FullName $dst -Force }; Copy-Item 'D:\slime-perf-out\frame-night\part-g2.ps1' $dst -Force
    $tm = "$gitDir\obs\frame-night-2026-12-11\table.md"; if (-not (Select-String $tm -SimpleMatch '## g2) planet 8')) { $md | Add-Content $tm -Encoding utf8 }
    git -C $gitDir add obs/frame-night-2026-12-11 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "1070 frame night part g2: planet 8's view passes, 11-24 against 12-16, from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/frame-night-2026-12-11/g2).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: pushed obs/frame-night-2026-12-11/g2, commit $commit"