# One-off (2026-12-08): wildlife timing for PR #1243 (72e929b60, claude/project-thread-n651e0) on the 1070. One exe,
# D:\slime-t-trees-bins\lw-wild.exe (built in the D:\slime-t-trees worktree), its own view.wgsl (no LARDER_VIEW_WGSL).
# A/B: LARDER_WILDLIFE=0 (off) vs unset (on), both with LARDER_WILDLIFE_LOG=1. Views at 4K, detail=50, bench=20 (so the
# every-300-frames wildlife line prints), viewpasses=120; cameras on animals from a probe run (shoals, herds, tree flocks):
# p4-z6 / p4-z12 centre 400,150 on planet 4 seed 1; p5-z6 centre 400,280 on planet 5 seed 1. Under our holds, solo,
# 60 s cool-down, 2 rounds (round 1 off then on, round 2 on then off). Pushes to curve-out reports/2026-12-09/perf-1070-wildlife/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\wildlife'; $Tree = 'D:\slime-t-trees'; $exe = 'D:\slime-t-trees-bins\lw-wild.exe'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) wildlife: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\wild.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Remove-Item Env:LARDER_VIEW_WGSL, Env:LARDER_WILDLIFE -ErrorAction SilentlyContinue
$env:LARDER_WILDLIFE_LOG = '1'
$dir = Join-Path $x (Get-Date -Format 'yyyyMMdd-HHmmss'); New-Item -ItemType Directory -Force $dir | Out-Null
"lw-wild.exe = $((git -C $Tree rev-parse --short=9 HEAD).Trim()) $(git -C $Tree log -1 --format='%s'); MD5 $((Get-FileHash $exe -Algorithm MD5).Hash.ToLower())" | Set-Content "$dir\shas.txt" -Encoding utf8
$views = [ordered]@{
    'p4-z6'  = 'map=planet:4:1 bench=20 hand=farm screen=3840x2160 centre=400,150,6 viewpasses=120 detail=50'
    'p4-z12' = 'map=planet:4:1 bench=20 hand=farm screen=3840x2160 centre=400,150,12 viewpasses=120 detail=50'
    'p5-z6'  = 'map=planet:5:1 bench=20 hand=farm screen=3840x2160 centre=400,280,6 viewpasses=120 detail=50'
}
$summary = "$dir\summary.txt"; $t0 = Get-Date; $failed = ''
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0 -or (FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    while (OwnerPlaying) { Start-Sleep -Seconds 30 }
    Mile "holds set; free RAM $([math]::Round((FreeGB), 1)) GB; cool-down 60 s, then 2 rounds x 3 views x off/on"
    Start-Sleep -Seconds 60
    :rounds for ($r = 1; $r -le 2; $r++) {
        $arms = if ($r -eq 1) { @('off', 'on') } else { @('on', 'off') }
        foreach ($v in $views.Keys) {
            foreach ($a in $arms) {
                while (OwnerPlaying) { Start-Sleep -Seconds 30 }
                if ($a -eq 'off') { $env:LARDER_WILDLIFE = '0' } else { Remove-Item Env:LARDER_WILDLIFE -ErrorAction SilentlyContinue }
                $name = "r$r-$v-$a"; $file = "$dir\$name.txt"
                "== $name (LARDER_WILDLIFE=$(if ($a -eq 'off') { '0' } else { 'unset' }), LARDER_WILDLIFE_LOG=1)" | Set-Content $file
                Push-Location $Tree
                cmd /c "`"$exe`" $($views[$v]) 2>&1" | Add-Content $file
                Pop-Location
                $lines = Get-Content $file | Select-String -Pattern "machine at the start|every frame \(|view, every pass|^\s+(base|prep|marks|compose|specks|drain|ripple|trees)\s|^wildlife"
                "== $name" | Add-Content $summary
                $lines | ForEach-Object { $_.Line } | Add-Content $summary
                if (-not @($lines | Where-Object { $_.Line -match 'view, every pass' }).Count) { $failed = "$name gave no view timing: $((Get-Content $file -Tail 4) -join ' | ')"; Mile "STOP: $failed"; break rounds }
            }
        }
        Mile "round $r done"
    }
} finally {
    Remove-Item Env:LARDER_WILDLIFE, Env:LARDER_WILDLIFE_LOG -ErrorAction SilentlyContinue
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
    Mile "holds released"
}
$wall = [int]((Get-Date) - $t0).TotalSeconds
# Table
$rows = @{}
foreach ($f in Get-ChildItem $dir -Filter 'r?-*.txt') {
    $k = $f.BaseName; $t = Get-Content $f.FullName; $o = @{}
    foreach ($l in $t) {
        if (-not $o.p50 -and $l -match 'every frame \(\d+ of them\), ms: frame p50 ([\d.]+) p95 ([\d.]+)') { $o.p50 = [double]$Matches[1]; $o.p95 = [double]$Matches[2] }
        elseif ($l -match 'view, every pass.*: ([\d.]+) ms in all') { $o.total = [double]$Matches[1] }
        elseif ($l -match '^\s+(base|marks|compose|trees)\s+([\d.]+) ms') { $o[$Matches[1]] = [double]$Matches[2] }
        elseif ($l -match '^wildlife t ([\d.]+): ([\d.]+) ms a frame mean, ([\d.]+) most.*?; (\d+) grazers, (\d+) birds, (\d+) fish; drawn (\d+) \+ (\d+)') { $o.wmean = [double]$Matches[2]; $o.wmax = [math]::Max([double]$o.wmax, [double]$Matches[3]); $o.counts = "$($Matches[4])g/$($Matches[5])b/$($Matches[6])f, drawn $($Matches[7])+$($Matches[8])"; $o.wl = 1 + [int]$o.wl }
        elseif ($l -match '^wildlife: (\d+) grazers, (\d+) birds, (\d+) fish') { $o.made = "$($Matches[1])g/$($Matches[2])b/$($Matches[3])f" }
    }
    $rows[$k] = $o
}
$tab = @("view | arm | round | frame p50 | frame p95 | base | marks | compose | trees | view total | wildlife ms mean / max (lines) | animals")
foreach ($v in $views.Keys) { foreach ($a in 'off', 'on') { foreach ($r in 1, 2) {
    $o = $rows["r$r-$v-$a"]; if (-not $o) { continue }
    $tab += "$v | $a | r$r | $($o.p50) | $($o.p95) | $($o.base) | $($o.marks) | $($o.compose) | $($o.trees) | $($o.total) | $(if ($o.wl) { "$($o.wmean) / $($o.wmax) ($($o.wl))" } else { '-' }) | $(if ($o.counts) { $o.counts } elseif ($o.made) { "made $($o.made)" } else { '-' })"
} } }
$tab += ""; $tab += "on minus off (mean of the 2 rounds), ms: view | marks | compose | view total | frame p50"
foreach ($v in $views.Keys) {
    $dl = foreach ($m in 'marks', 'compose', 'total', 'p50') {
        $on = @(1, 2 | ForEach-Object { $rows["r$_-$v-on"].$m } | Where-Object { $null -ne $_ }); $off = @(1, 2 | ForEach-Object { $rows["r$_-$v-off"].$m } | Where-Object { $null -ne $_ })
        if ($on.Count -and $off.Count) { '{0:+0.000;-0.000;0.000}' -f (($on | Measure-Object -Average).Average - ($off | Measure-Object -Average).Average) } else { '-' }
    }
    $tab += "$v | $($dl -join ' | ')"
}
$tab | Set-Content "$dir\wildlife-table.txt" -Encoding utf8
Mile "runs $(if ($failed) { 'STOPPED' } else { 'done' }): wall $wall s; $($tab -join ' ;; ')"
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\reports\2026-12-09\perf-1070-wildlife"; New-Item -ItemType Directory -Force "$dst\probe" | Out-Null
    Get-ChildItem $dir -File | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    Get-ChildItem "$x\probe" -File | ForEach-Object { Copy-Item $_.FullName "$dst\probe" -Force }
    Copy-Item "$x\wild.ps1" $dst -Force
    git -C $gitDir add reports 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Wildlife timing (#1243 72e929b60: LARDER_WILDLIFE off vs on, 4K detail=50) on the 1070 from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- reports/2026-12-09/perf-1070-wildlife).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: $(if ($failed) { "STOPPED: $failed; " })pushed reports/2026-12-09/perf-1070-wildlife/ ($dir), commit $commit"
