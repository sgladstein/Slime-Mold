# One-off (2026-12-16): g4 for the Look lane (coordinator relay, 12-16 23:28Z): g3's bisect again, after the import: e4ae063be..d275fa9ed
# (102 first-parent commits) by planet 8's base pass, bad above 11.5 ms (g3: 10.435 at e4ae063be, 12.71 at d275fa9ed). Cap 2 h.
# Called at the top of D:\slime-drift\passes.ps1 (f3), so it runs between h2 and f3.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\frame-night\g4'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'; New-Item -ItemType Directory -Force $x | Out-Null
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) frame-night-g4: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\part-g4.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInG4 { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return -1; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function Card { try { (nvidia-smi --query-gpu=clocks.gr,clocks.mem,temperature.gpu,power.draw,utilization.gpu --format=csv,noheader) -join ' ' } catch { 'nvidia-smi failed' } }
function WaitGpu { $ok = 0; $said = $false; while ($ok -lt 3) { $u = 100; try { $u = [int]((nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits) | Select-Object -First 1) } catch {}; if ($u -lt 5) { $ok++ } else { $ok = 0; if (-not $said) { $said = $true; Mile "waiting for the GPU under 5% (now $u%)" } }; Start-Sleep -Seconds 3 } }
$today = 'd275fa9ed'; $old = '68402e8b6'; $limit = 11.5; $capMin = 120; $script:waited = 0.0
$exe = @{ $today = "$bins\lw-g-d275.exe" }; $rows = @(); $bis = @(); $notes = @()
function Ready($what) {
    $w0 = Get-Date; $said = $false
    while ((OwnerPlaying) -or [LastInG4]::IdleMinutes() -lt 10) { if (-not $said) { $said = $true; Mile "$what waits for an idle PC" }; Start-Sleep -Seconds 600 }
    while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    $script:waited += ((Get-Date) - $w0).TotalMinutes
}
function RunV($c, $name, $extra) {
    Ready $name; WaitGpu
    $file = "$x\$name.txt"; $argline = "bench=15 run=1:8 hand=boom screen=3840x2004 centre=larder,6 detail=40 viewpasses=120 $extra".Trim()
    @("== $name ($(Split-Path $exe[$c] -Leaf) = $c): $argline", "== card before: $(Card)") | Set-Content $file
    $p = Start-Process cmd -ArgumentList '/c', "`"`"$($exe[$c])`" $argline >> `"$file`" 2>&1`"" -WorkingDirectory $Tree -WindowStyle Hidden -PassThru
    $null = $p.Handle
    if (-not $p.WaitForExit(900 * 1000)) { foreach ($q in Games) { if ($q.ExecutablePath -eq $exe[$c]) { Stop-Process -Id $q.ProcessId -Force } }; "== KILLED after 15 min" | Add-Content $file }
    "== card after: $(Card)" | Add-Content $file
    $o = @{ c = $c; name = $name; extra = $extra; pass = @{}; rc = $p.ExitCode; vn = 0 }; $in = $false
    foreach ($l in Get-Content $file) {
        if ($l -match 'every frame \((\d+) of them\), ms: frame p50 ([\d.]+) p95 ([\d.]+)') { $o.n = $Matches[1]; $o.p50 = $Matches[2]; $o.p95 = $Matches[3] }
        elseif ($l -match '^\s+view: (zoom .*)$') { $o.cam = $Matches[1] }
        elseif ($l -match 'GPU buffers: .* for (\d+ x \d+) cells') { $o.cells = $Matches[1] }
        elseif ($l -match '^\s+view, every pass timed alone \(median of (\d+) frames\): ([\d.]+) ms') { $in = $true; $o.vn = [int]$Matches[1]; $o.tot = $Matches[2] }
        elseif ($in -and $l -match '^\s{4}(\w+)\s+([\d.]+) ms') { $o.pass[$Matches[1]] = $Matches[2] }
        elseif ($in) { $in = $false }
    }
    Mile "$name done: p50 $($o.p50) p95 $($o.p95); $($o.cells) cells, $($o.cam); view $($o.tot) ms over $($o.vn) frames: base $($o.pass.base), prep $($o.pass.prep), trees $($o.pass.trees), compose $($o.pass.compose)$(if ($o.vn -eq 0) { "; last line: $(Get-Content $file | Select-Object -Last 2 | Select-Object -First 1)" })"
    $o
}
function Row($o, $label, $note) { "| $label | $($o.cells) | $($o.cam) | $($o.p50) | $($o.p95) | $($o.vn) | $($o.tot) | $($o.pass.base) | $($o.pass.prep) | $(if ($o.pass.trees) { $o.pass.trees } else { '-' }) | $($o.pass.compose) | $note |" }
$hd = { param($first, $last) "| $first | cells | camera | frame p50 | frame p95 | view frames | view total | base | prep | trees | compose | $last |", '|---|---|---|---|---|---|---|---|---|---|---|---|' }
function Test-Commit([string]$c) {   # 'good', 'bad', or 'skip'
    Ready "build $c"
    git -C $Tree checkout --quiet --detach $c 2>&1 | Out-Null
    $at = (git -C $Tree rev-parse --short=9 HEAD).Trim(); $subj = (git -C $Tree log -1 --format='%ad %s' --date=short)
    if ($at -ne $c) { Mile "skip $c`: checkout gave $at"; $script:bis += "| $c $subj | | | | | | | | | | | skipped: checkout failed |"; return 'skip' }
    $env:CARGO_TARGET_DIR = "$Tree-target"
    $bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$x\build-$c.out" -RedirectStandardError "$x\build-$c.err" -PassThru
    try { $bp.PriorityClass = 'BelowNormal' } catch {}
    $null = $bp.Handle; $bp.WaitForExit(); Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
    if ($bp.ExitCode -ne 0) { Mile "skip $c ($subj): build rc $($bp.ExitCode)"; $script:bis += "| $c $subj | | | | | | | | | | | skipped: does not build |"; return 'skip' }
    $exe[$c] = "$bins\lw-g4-$c.exe"; Copy-Item "$Tree-target\release\larder-world.exe" $exe[$c] -Force
    $o = RunV $c "g4-bisect-$c" ''
    $v = if ($o.vn -eq 0 -or -not $o.pass.base) { 'skip' } elseif ([double]$o.pass.base -gt $limit) { 'bad' } else { 'good' }
    $script:bis += (Row $o "$c $subj" $v); $script:baseOf[$c] = $o.pass.base
    Mile "bisect: $c is $v (base $($o.pass.base)); $subj"; $v
}
$baseOf = @{}
function Bisect($good, $bad, $label) {
    $list = @($good) + @(git -C $Repo rev-list --first-parent --reverse --abbrev-commit --abbrev=9 "$good..$bad"); $lo = 0; $hi = $list.Count - 1; $skips = @{}
    Mile "bisect $label`: $($list.Count - 1) first-parent commits, $good good, $bad bad"
    while ($hi - $lo -gt 1) {
        if (((Get-Date) - $tB).TotalMinutes - ($script:waited - $w00) -gt $capMin) { $script:notes += "$label`: stopped at the $capMin min cap; the first bad commit is after $($list[$lo]) and no later than $($list[$hi]) ($($hi - $lo) commits left)"; return }
        $m = [int][math]::Floor(($lo + $hi) / 2); $pick = -1
        foreach ($off in 0..($hi - $lo)) { foreach ($k in ($m + $off), ($m - $off)) { if ($pick -lt 0 -and $k -gt $lo -and $k -lt $hi -and -not $skips[$k]) { $pick = $k } }; if ($pick -ge 0) { break } }
        if ($pick -lt 0) { $script:notes += "$label`: only skipped commits are left between $($list[$lo]) (good) and $($list[$hi]) (bad)"; return }
        $r = Test-Commit $list[$pick]
        if ($r -eq 'bad') { $hi = $pick } elseif ($r -eq 'good') { $lo = $pick } else { $skips[$pick] = $true }
    }
    $script:notes += "$label`: first bad is $($list[$hi]) ($(git -C $Repo log -1 --format='%ad %s' --date=short $list[$hi])), base $($baseOf[$list[$hi]]) ms; the one before, $($list[$lo]), base $($baseOf[$list[$lo]]) ms"
}
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Mile "holds set; cool-down 30 s"; Start-Sleep -Seconds 30
    $baseOf['e4ae063be'] = '10.435 (g3)'; $baseOf[$today] = '12.71 (g3)'; $tB = Get-Date; $w00 = $script:waited
    Bisect 'e4ae063be' $today "after the import (e4ae063be..$today), limit $limit ms"
    foreach ($n in $notes) { Mile "RESULT: $n" }
} finally { Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue; foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }; Mile "holds released" }
$md = @("", "## g4) planet 8's base pass, bisect after the import: e4ae063be (10.435 ms in g3) to $today (12.71), bad above $limit ms, one run a commit (bench=15 run=1:8 hand=boom screen=3840x2004 centre=larder,6 detail=40 viewpasses=120; ms, each pass timed alone, median)", "") + (& $hd 'commit' 'verdict') + $bis + @('') + @($notes | ForEach-Object { "- $_" })
$md | Set-Content "$x\table-g4.md" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\frame-night-2026-12-11\g4"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $x -File | ForEach-Object { Copy-Item $_.FullName $dst -Force }; Copy-Item 'D:\slime-perf-out\frame-night\part-g4.ps1' $dst -Force
    $tm = "$gitDir\obs\frame-night-2026-12-11\table.md"; if (-not (Select-String $tm -SimpleMatch '## g4) planet 8')) { $md | Add-Content $tm -Encoding utf8 }
    git -C $gitDir add obs/frame-night-2026-12-11 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "1070 frame night part g4: planet 8's base pass, bisect after the import, from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/frame-night-2026-12-11/g4).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: pushed obs/frame-night-2026-12-11/g4, commit $commit"