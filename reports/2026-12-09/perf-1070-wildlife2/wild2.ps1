# One-off (2026-12-08): wildlife A/B 2 for PR #1246 (main e7c4611fe: the animals' slime read and making on worker threads), on
# the 1070, after distil1 (runner PID 16104) ends. Builds e7c4611fe in the D:\slime-t-trees worktree as
# D:\slime-t-trees-bins\lw-wild2.exe; its own view.wgsl (no LARDER_VIEW_WGSL). Same harness as the 12-09 wildlife job
# (f2a5827b5): 4K, detail=50, viewpasses=120, bench=20, LARDER_WILDLIFE_LOG=1, holds, solo, 60 s cool-down. View planet 5
# seed 1, centre 400,280, zoom 6. Arms: new-off (LARDER_WILDLIFE=0), new-on (unset), and old-on (lw-wild.exe from 72e929b60,
# unset) for a before/after. Round 1: new-off, new-on, old-on; round 2: old-on, new-on, new-off.
# Pushes to curve-out reports/2026-12-09/perf-1070-wildlife2/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\wildlife2'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) wildlife2: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\wild2.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Mile "waiting for distil1 (runner PID 16104) to end"
while (Get-Process -Id 16104 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
$dir = Join-Path $x (Get-Date -Format 'yyyyMMdd-HHmmss'); New-Item -ItemType Directory -Force $dir | Out-Null
git -C $Repo fetch --quiet origin main 2>&1 | ForEach-Object { Mile "fetch: $_" }
git -C $Tree checkout --quiet --detach e7c4611fe 2>&1 | ForEach-Object { Mile "checkout: $_" }
$sha9 = (git -C $Tree rev-parse --short=9 HEAD).Trim()
$env:CARGO_TARGET_DIR = "$Tree-target"
$bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$dir\build.out" -RedirectStandardError "$dir\build.err" -PassThru
$null = $bp.Handle; $bp.WaitForExit()
$exe = @{ 'new' = "$bins\lw-wild2.exe"; 'old' = "$bins\lw-wild.exe" }
if ($bp.ExitCode -eq 0) { Copy-Item "$env:CARGO_TARGET_DIR\release\larder-world.exe" $exe['new'] -Force }
@("lw-wild2.exe = $sha9 $(git -C $Tree log -1 --format='%s'); MD5 $(if (Test-Path $exe['new']) { (Get-FileHash $exe['new'] -Algorithm MD5).Hash.ToLower() })", "lw-wild.exe = 72e929b60 (built 12-08 for the first wildlife job); MD5 $((Get-FileHash $exe['old'] -Algorithm MD5).Hash.ToLower())") | Set-Content "$dir\shas.txt" -Encoding utf8
Mile "SHA=$sha9 ($(git -C $Tree log -1 --format='%s')); build rc $($bp.ExitCode); $(Get-Content "$dir\build.err" -Tail 1)"
if ($sha9 -ne 'e7c4611fe' -or $bp.ExitCode -ne 0 -or -not (Test-Path $exe['new'])) { Mile "DONE: STOPPED: not e7c4611fe or build failed; nothing run"; exit 1 }

Remove-Item Env:LARDER_VIEW_WGSL, Env:LARDER_WILDLIFE -ErrorAction SilentlyContinue
$env:LARDER_WILDLIFE_LOG = '1'
$view = 'map=planet:5:1 bench=20 hand=farm screen=3840x2160 centre=400,280,6 viewpasses=120 detail=50'
$summary = "$dir\summary.txt"; $t0 = Get-Date; $failed = ''
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0 -or (FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    while (OwnerPlaying) { Start-Sleep -Seconds 30 }
    Mile "holds set; free RAM $([math]::Round((FreeGB), 1)) GB; cool-down 60 s, then 2 rounds x new-off, new-on, old-on on p5-z6"
    Start-Sleep -Seconds 60
    :rounds for ($r = 1; $r -le 2; $r++) {
        $arms = if ($r -eq 1) { @('new-off', 'new-on', 'old-on') } else { @('old-on', 'new-on', 'new-off') }
        foreach ($a in $arms) {
            while (OwnerPlaying) { Start-Sleep -Seconds 30 }
            $which, $state = $a -split '-'
            if ($state -eq 'off') { $env:LARDER_WILDLIFE = '0' } else { Remove-Item Env:LARDER_WILDLIFE -ErrorAction SilentlyContinue }
            $name = "r$r-p5-z6-$a"; $file = "$dir\$name.txt"
            "== $name ($(Split-Path $exe[$which] -Leaf), LARDER_WILDLIFE=$(if ($state -eq 'off') { '0' } else { 'unset' }), LARDER_WILDLIFE_LOG=1)" | Set-Content $file
            Push-Location $Tree
            cmd /c "`"$($exe[$which])`" $view 2>&1" | Add-Content $file
            Pop-Location
            $lines = Get-Content $file | Select-String -Pattern "machine at the start|every frame \(|view, every pass|^\s+(base|prep|marks|compose|specks|drain|ripple|trees)\s|^wildlife"
            "== $name" | Add-Content $summary
            $lines | ForEach-Object { $_.Line } | Add-Content $summary
            if (-not @($lines | Where-Object { $_.Line -match 'view, every pass' }).Count) { $failed = "$name gave no view timing: $((Get-Content $file -Tail 4) -join ' | ')"; Mile "STOP: $failed"; break rounds }
        }
        Mile "round $r done"
    }
} finally {
    Remove-Item Env:LARDER_WILDLIFE, Env:LARDER_WILDLIFE_LOG -ErrorAction SilentlyContinue
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
    Mile "holds released"
}
$wall = [int]((Get-Date) - $t0).TotalSeconds
$rows = @{}
foreach ($f in Get-ChildItem $dir -Filter 'r?-*.txt') {
    $o = @{ win = @() }
    foreach ($l in (Get-Content $f.FullName)) {
        if (-not $o.p50 -and $l -match 'every frame \(\d+ of them\), ms: frame p50 ([\d.]+) p95 ([\d.]+)') { $o.p50 = [double]$Matches[1]; $o.p95 = [double]$Matches[2] }
        elseif ($l -match 'view, every pass.*: ([\d.]+) ms in all') { $o.total = [double]$Matches[1] }
        elseif ($l -match '^\s+(base|marks|compose)\s+([\d.]+) ms') { $o[$Matches[1]] = [double]$Matches[2] }
        elseif ($l -match '^wildlife t ([\d.]+): ([\d.]+) ms a frame mean, ([\d.]+) most.*?; (\d+) grazers, (\d+) birds, (\d+) fish') { $o.win += "t$([int][double]$Matches[1]) $($Matches[2])/$($Matches[3])"; $o.counts = "$($Matches[4])g/$($Matches[5])b/$($Matches[6])f" }
    }
    $rows[$f.BaseName] = $o
}
$tab = @("p5-z6 | arm | round | frame p50 | frame p95 | base | marks | compose | view total | wildlife mean/max ms a frame per window | animals")
foreach ($a in 'new-off', 'new-on', 'old-on') { foreach ($r in 1, 2) {
    $o = $rows["r$r-p5-z6-$a"]; if (-not $o) { continue }
    $tab += "p5-z6 | $a | r$r | $($o.p50) | $($o.p95) | $($o.base) | $($o.marks) | $($o.compose) | $($o.total) | $(if ($o.win.Count) { $o.win -join ', ' } else { '-' }) | $(if ($o.counts) { $o.counts } else { '-' })"
} }
$tab += ""; $tab += "difference (mean of the 2 rounds), ms: pair | marks | compose | view total | frame p50 | frame p95"
foreach ($pair in @(@('new-on', 'new-off'), @('old-on', 'new-off'), @('new-on', 'old-on'))) {
    $dl = foreach ($m in 'marks', 'compose', 'total', 'p50', 'p95') {
        $aa = @(1, 2 | ForEach-Object { $rows["r$_-p5-z6-$($pair[0])"].$m } | Where-Object { $null -ne $_ }); $bb = @(1, 2 | ForEach-Object { $rows["r$_-p5-z6-$($pair[1])"].$m } | Where-Object { $null -ne $_ })
        if ($aa.Count -and $bb.Count) { '{0:+0.000;-0.000;0.000}' -f (($aa | Measure-Object -Average).Average - ($bb | Measure-Object -Average).Average) } else { '-' }
    }
    $tab += "$($pair[0]) minus $($pair[1]) | $($dl -join ' | ')"
}
$tab | Set-Content "$dir\wildlife2-table.txt" -Encoding utf8
Mile "runs $(if ($failed) { 'STOPPED' } else { 'done' }): wall $wall s; $($tab -join ' ;; ')"
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\reports\2026-12-09\perf-1070-wildlife2"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $dir -File | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    Copy-Item "$x\wild2.ps1" $dst -Force
    git -C $gitDir add reports 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Wildlife timing 2 (#1246 e7c4611fe off/on, plus 72e929b60 on, 4K detail=50) on the 1070 from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- reports/2026-12-09/perf-1070-wildlife2).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: $(if ($failed) { "STOPPED: $failed; " })pushed reports/2026-12-09/perf-1070-wildlife2/ ($dir), commit $commit"
