# One-off (2026-12-12): frame night part b again, after part h (runner PID 18936) ends. The first frame night lost its
# "$away = WaitAway" line in an edit, so part b opened no windows and only benched. This reruns part b as specified: #1279 before
# 2e7106971 / after 99d4bde7c (lw-fn-2e71.exe, lw-fn-99d4.exe), a real 4K window (vsync, World detail Auto through a scratch
# LARDER_SETTINGS file), run=1:8 and 1:3, about 185 s each, closed after; counts frames lines at detail=40 and gpu= mean/most.
# Before each window: no Slime Mold game and no input for 10 min (checked every 10 min, up to 2 h, else the bench stands in).
# Holds set, PAUSE left. Adds a "b) rerun" section to obs/frame-night-2026-12-11/table.md.
# 12-16: b2's windows opened at 1600x1000, the game's own cap; this run maximises each and counts only lines 3000+ px wide.
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class WinMax { [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c); }'
$x = 'D:\slime-perf-out\frame-night'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) frame-night-b3: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\b2\part-b3.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastIn { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return -1; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function IdleMin { [LastIn]::IdleMinutes() }
function WaitAway($what) { $said = $false; $w0 = Get-Date; while ((OwnerPlaying) -or (IdleMin) -lt 10) { if (((Get-Date) - $w0).TotalMinutes -ge 120) { Mile "$what`: Scott still on the PC after 2 h of checks; the bench stands in"; return $false }; if (-not $said) { $said = $true; Mile "$what waits: Scott is on the PC (playing $(OwnerPlaying), last input $([math]::Round((IdleMin), 1)) min ago); checking every 10 min, up to 2 h" }; Start-Sleep -Seconds 600 }; return $true }
function WaitIdle($what) { $said = $false; while ((OwnerPlaying) -or (IdleMin) -lt 10) { if (-not $said) { $said = $true; Mile "$what waits for an idle PC (playing $(OwnerPlaying), last input $([math]::Round((IdleMin), 1)) min ago); checking every 10 min" }; Start-Sleep -Seconds 600 } }
function Card { try { (nvidia-smi --query-gpu=clocks.gr,clocks.mem,temperature.gpu,power.draw,utilization.gpu --format=csv,noheader) -join ' ' } catch { 'nvidia-smi failed' } }
function Bench($c, $name, $argline) {
    WaitIdle "bench $name"
    while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }; WaitGpu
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
$x = 'D:\slime-perf-out\frame-night'; $dir = "$x\b3"; New-Item -ItemType Directory -Force $dir | Out-Null
$exe = @{ '2e7106971' = "$bins\lw-fn-2e71.exe"; '99d4bde7c' = "$bins\lw-fn-99d4.exe" }
function WaitGpu { $ok = 0; $said = $false; while ($ok -lt 3) { $u = 100; try { $u = [int]((nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits) | Select-Object -First 1) } catch {}; if ($u -lt 5) { $ok++ } else { $ok = 0; if (-not $said) { $said = $true; Mile "waiting for the GPU under 5% (now $u%)" } }; Start-Sleep -Seconds 3 } }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
$tabB = @('| build | run | how | px | seconds logged | seconds at detail=40 | detail seconds by value | gpu mean / most (ms) | wait mean |', '|---|---|---|---|---|---|---|---|---|')
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Mile "holds set; b) windows for 2e7106971 and 99d4bde7c, each after 10 min with no input"
    $settings = "$x\settings-auto.txt"
    if ($true) {
        $settings = "$x\settings-auto.txt"
        foreach ($c in '2e7106971', '99d4bde7c') {
            git -C $Tree checkout --quiet --detach $c 2>&1 | Out-Null
            foreach ($run in '1:8', '1:3') {
                while (OwnerPlaying) { Start-Sleep -Seconds 30 }
                $name = "b-$($c.Substring(0, 4))-run$($run -replace ':', '-')"
                $away = WaitAway "b) $name"; while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }; WaitGpu
                $settings = "$dir\set-$name\settings.txt"; New-Item -ItemType Directory -Force (Split-Path $settings) | Out-Null; "detail=Auto" | Set-Content $settings -Encoding ascii   # its own folder: the run and planet saves go beside it
                $env:LARDER_SETTINGS = $settings
                $logs = @("$bins\play-logs", "$Tree\play-logs")
                $before = @(foreach ($pl in $logs) { Get-ChildItem $pl -File -ErrorAction SilentlyContinue | ForEach-Object FullName })
                "== $name ($(Split-Path $exe[$c] -Leaf) = $c): window run=$run, LARDER_SETTINGS detail=Auto; card before: $(Card)" | Set-Content "$dir\$name.txt"
                if ($away) { $p = Start-Process $exe[$c] -ArgumentList "run=$run" -WorkingDirectory $Tree -RedirectStandardOutput "$dir\$name.stdout.txt" -RedirectStandardError "$dir\$name.stderr.txt" -PassThru
                Remove-Item Env:LARDER_SETTINGS -ErrorAction SilentlyContinue
                $null = $p.Handle; for ($q = 0; $q -lt 60; $q++) { Start-Sleep -Milliseconds 500; $p.Refresh(); if ($p.MainWindowHandle -ne 0) { break } }; $mx = [WinMax]::ShowWindow($p.MainWindowHandle, 3); "== maximised: handle $($p.MainWindowHandle), $mx" | Add-Content "$dir\$name.txt"; Start-Sleep -Seconds 185
                $null = $p.CloseMainWindow(); if (-not $p.WaitForExit(20000)) { Stop-Process -Id $p.Id -Force; "== killed after close was ignored" | Add-Content "$dir\$name.txt" } } else { Remove-Item Env:LARDER_SETTINGS -ErrorAction SilentlyContinue; "== no window: Scott on the PC for 2 h of checks" | Add-Content "$dir\$name.txt" }
                "== card after: $(Card)" | Add-Content "$dir\$name.txt"
                $new = @(foreach ($pl in $logs) { Get-ChildItem $pl -File -ErrorAction SilentlyContinue | Where-Object { $before -notcontains $_.FullName } })
                $fl = @(); $flAll = 0; foreach ($nf in $new) { Copy-Item $nf.FullName "$dir\$name.playlog-$($nf.Name)" -Force; $fl += @(Get-Content $nf.FullName | Where-Object { $_ -match 'frames px=' }) }; $flAll = $fl.Count; $big = @($fl | Where-Object { $_ -match 'px=(\d+)x' -and [int]$Matches[1] -ge 3000 }); "== px of all lines: $(($fl | ForEach-Object { if ($_ -match 'px=(\S+)') { $Matches[1] } } | Group-Object | ForEach-Object { "$($_.Name) x$($_.Count)" }) -join ', ')" | Add-Content "$dir\$name.txt"; if ($big.Count) { $fl = $big }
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
    }
} finally {
    Remove-Item Env:LARDER_SETTINGS -ErrorAction SilentlyContinue
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
    Mile "holds released"
}
$md = @("", "## b) at 4K, windows maximised (2026-12-16): Auto detail #1279, before 2e7106971 and after 99d4bde7c (window about 185 s, vsync, Auto). The rerun above was at 1600x1000, the size the game opens at; this one replaces it.", "") + $tabB
$md | Set-Content "$dir\table-b3.md" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\frame-night-2026-12-11\b3"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $dir -File | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    Copy-Item "$x\part-b3.ps1" $dst -Force
    $tm = "$gitDir\obs\frame-night-2026-12-11\table.md"; if (-not (Select-String $tm -SimpleMatch '## b) at 4K')) { $md | Add-Content $tm -Encoding utf8 }
    git -C $gitDir add obs/frame-night-2026-12-11 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "1070 frame night part b rerun (#1279 windows) from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/frame-night-2026-12-11).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: pushed obs/frame-night-2026-12-11/b3 (table.md b rerun), commit $commit; $($tabB[2..($tabB.Count-1)] -join ' ;; ')"
