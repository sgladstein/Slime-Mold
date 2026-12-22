# One-off (2026-12-22): g7 for the Look lane (coordinator relay, 12-22 16:50Z, after Scott's 'you can resume gpu use'): the wood floor split.
# Main 87f2b544d with v-noferns / v-noflowers from obs/base-cost-2026-12-22 of claude/base-cost-shaders-1222 (d5733730c), each twice after a
# v-today run; then 87f2b544d v-today against de935f7cb's build (lw-g6-de93.exe, from g6) with its own shader, twice each. Control first.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\frame-night\g7'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'; New-Item -ItemType Directory -Force $x | Out-Null
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) frame-night-g7: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\part-g7.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInG7 { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return -1; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function Card { try { (nvidia-smi --query-gpu=clocks.gr,clocks.mem,temperature.gpu,power.draw,utilization.gpu --format=csv,noheader) -join ' ' } catch { 'nvidia-smi failed' } }
function WaitGpu { $ok = 0; $said = $false; while ($ok -lt 3) { $u = 100; try { $u = [int]((nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits) | Select-Object -First 1) } catch {}; if ($u -lt 5) { $ok++ } else { $ok = 0; if (-not $said) { $said = $true; Mile "waiting for the GPU under 5% (now $u%)" } }; Start-Sleep -Seconds 3 } }
$today = '87f2b544d'; $old = 'de935f7cb'; $script:waited = 0.0
$exe = @{ $today = "$bins\lw-g7-87f2.exe"; $old = "$bins\lw-g6-de93.exe" }; $rows = @(); $bis = @(); $notes = @()
function Ready($what) {
    $w0 = Get-Date; $said = $false
    while ((OwnerPlaying) -or [LastInG7]::IdleMinutes() -lt 10) { if (-not $said) { $said = $true; Mile "$what waits for an idle PC" }; Start-Sleep -Seconds 600 }
    while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    $script:waited += ((Get-Date) - $w0).TotalMinutes
}
function RunV($c, $name, $extra) {
    Ready $name; WaitGpu
    $file = "$x\$name.txt"; $argline = "bench=15 run=1:8 hand=boom screen=3840x2004 centre=larder,6 detail=40 viewpasses=120"; $wg = if ($extra -eq 'own') { '' } else { "$x\shaders\$extra.wgsl" }
    if ($wg -and -not (Test-Path $wg)) { Mile "$name`: no shader file $wg"; return @{ c = $c; name = $name; extra = $extra; pass = @{}; vn = 0 } }
    @("== $name ($(Split-Path $exe[$c] -Leaf) = $c): $argline", $(if ($wg) { "== LARDER_VIEW_WGSL=$wg MD5 $((Get-FileHash $wg -Algorithm MD5).Hash.ToLower()) $((Get-Item $wg).Length) bytes" } else { "== no LARDER_VIEW_WGSL: the build's own shader" }), "== card before: $(Card)") | Set-Content $file; if ($wg) { $env:LARDER_VIEW_WGSL = $wg } else { Remove-Item Env:LARDER_VIEW_WGSL -ErrorAction SilentlyContinue }
    $p = Start-Process cmd -ArgumentList '/c', "`"`"$($exe[$c])`" $argline >> `"$file`" 2>&1`"" -WorkingDirectory $Tree -WindowStyle Hidden -PassThru; Remove-Item Env:LARDER_VIEW_WGSL -ErrorAction SilentlyContinue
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
$fp = ''
try {
    Ready 'the build'
    git -C $Repo fetch --quiet origin main 2>&1 | Out-Null; git -C $Tree checkout --quiet --detach $today 2>&1 | Out-Null
    $at = (git -C $Tree rev-parse --short=9 HEAD).Trim(); $env:CARGO_TARGET_DIR = "$Tree-target"
    $bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '-j', '2', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$x\build.out" -RedirectStandardError "$x\build.err" -PassThru
    try { $bp.PriorityClass = 'BelowNormal' } catch {}
    $null = $bp.Handle; $bp.WaitForExit(); Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
    Mile "SHA=$at ($(git -C $Tree log -1 --format='%s')): build rc $($bp.ExitCode)"
    if ($bp.ExitCode -ne 0 -or $at -ne $today) { Mile 'DONE: STOPPED: build failed or wrong SHA; nothing run'; exit 1 }
    Copy-Item "$Tree-target\release\larder-world.exe" $exe[$today] -Force
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Mile 'holds set; cool-down 30 s'; Start-Sleep -Seconds 30
    $ctl = RunV $today 'g7-control-broken' 'control-broken'
    $swapOk = $ctl.vn -eq 0 -and $ctl.rc -ne 0 -and [bool](Select-String "$x\g7-control-broken.txt" -Pattern 'this line is not|parsing error|validation error' -Quiet)
    Mile "control: rc $($ctl.rc), $($ctl.vn) view frames: $(if ($swapOk) { 'the broken shader was read and refused, so LARDER_VIEW_WGSL works' } else { 'UNEXPECTED: the swap is not proven' })"
    if (-not (Test-Path $exe[$old])) { Mile 'no de935f7cb build'; exit 1 }
    foreach ($r in 1, 2) { $b = 0; foreach ($v in 'v-noferns', 'v-noflowers') { $b++; $rows += RunV $today "g7-v-today-r$r-$b" 'v-today'; $rows += RunV $today "g7-$v-r$r" $v } }
    foreach ($r in 1, 2) { $rows += RunV $today "g7-87f2-today-r$r" 'v-today'; $rows += RunV $old "g7-de93-own-r$r" 'own' }
} finally { Remove-Item Env:CARGO_TARGET_DIR, Env:LARDER_VIEW_WGSL -ErrorAction SilentlyContinue; foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }; Mile "holds released" }
$md = @("", "## g7) planet 8's base pass by shader variant (obs/base-cost-2026-12-22 of d5733730c, LARDER_VIEW_WGSL) on $today, bench=15 run=1:8 hand=boom screen=3840x2004 centre=larder,6 detail=40 viewpasses=120 (ms, each pass timed alone, median)", "") + (& $hd 'run' 'variant') + @($rows | ForEach-Object { Row $_ $_.name $_.extra }) + @('', "Control (a broken copy of v-today): rc $($ctl.rc), $($ctl.vn) view frames; swap proven: $swapOk")
$md | Set-Content "$x\table-g7.md" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\frame-night-2026-12-11\g7"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $x -File | ForEach-Object { Copy-Item $_.FullName $dst -Force }; Copy-Item 'D:\slime-perf-out\frame-night\part-g7.ps1' $dst -Force
    $tm = "$gitDir\obs\frame-night-2026-12-11\table.md"; if (-not (Select-String $tm -SimpleMatch '## g7) planet 8')) { $md | Add-Content $tm -Encoding utf8 }
    git -C $gitDir add obs/frame-night-2026-12-11 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "1070 frame night part g7: planet 8's base pass, floor shader variants and de935f7cb, from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/frame-night-2026-12-11/g7).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: pushed obs/frame-night-2026-12-11/g7, commit $commit"