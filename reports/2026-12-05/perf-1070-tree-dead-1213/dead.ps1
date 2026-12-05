# One-off (2026-12-05): tree timing "dead" for team A, ~5 min, before base1's games. No build, no code changes: lw-cut.exe from
# tree-cut-1213 (f7a8f8a8a) with LARDER_VIEW_WGSL. Variant E-dead = f7a8f8a8a's view.wgsl (git show, UTF-8, written UTF-8 no BOM)
# with the tree_one(...) line replaced by a comment line and `if (P.zoom < -1.0) { tree_one(...); }`; cut and notrees are the
# tree-cut-1213 variant files. Under our holds, solo, 60 s cool-down, 2 rounds over valley-z6 and jungle-z6 (4K, detail=50), each
# view through E-dead, cut, notrees. Pushes to curve-out reports/2026-12-05/perf-1070-tree-dead-1213/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\tree-dead-1213'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $exe = 'D:\slime-t-trees-bins\lw-cut.exe'
$cutDir = 'D:\slime-perf-out\tree-cut-1213\20261205-011401'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) tree-dead-1213: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\dead.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Remove-Item Env:LARDER_VIEW_WGSL -ErrorAction SilentlyContinue
$dir = Join-Path $x (Get-Date -Format 'yyyyMMdd-HHmmss'); New-Item -ItemType Directory -Force $dir | Out-Null
$utf8 = New-Object System.Text.UTF8Encoding($false)
cmd /c "git -C $Repo show f7a8f8a8a:src/world/view.wgsl > `"$dir\src-f7a8f8a8a.wgsl`""
$src = [IO.File]::ReadAllText("$dir\src-f7a8f8a8a.wgsl", [Text.Encoding]::UTF8)
$find = '            tree_one(&o, p, tr, r, burn, form, (t >> 28u) & 7u, aa);'
$repl = "            // Variant E (timing only): tree_one compiled in but never run.`n            if (P.zoom < -1.0) { tree_one(&o, p, tr, r, burn, form, (t >> 28u) & 7u, aa); }"
$n = ([regex]::Matches($src, [regex]::Escape($find))).Count
[IO.File]::WriteAllText("$dir\v-E-dead.wgsl", $src.Replace($find, $repl), $utf8)
Copy-Item "$cutDir\v-cut.wgsl", "$cutDir\v-notrees.wgsl" $dir -Force
$md5 = foreach ($v in 'E-dead', 'cut', 'notrees') { "v-$v $((Get-FileHash "$dir\v-$v.wgsl" -Algorithm MD5).Hash.ToLower())" }
$md5 | Set-Content "$dir\md5.txt" -Encoding utf8
"lw-cut.exe = f7a8f8a8a (built for tree-cut-1213); exe MD5 $((Get-FileHash $exe -Algorithm MD5).Hash.ToLower())" | Set-Content "$dir\shas.txt" -Encoding utf8
Mile "find count $n; variants: $($md5 -join '; ') (E-dead expected 4e82a8170f7173eaf5a3eec2e1d0f5ed)"
if ($n -ne 1) { Mile "DONE: find-text found $n times; nothing run"; exit 1 }

$variants = @('E-dead', 'cut', 'notrees')
$views = [ordered]@{
    'valley-z6' = 'map=planet:4:1 bench=3 hand=farm screen=3840x2160 centre=530,140,6 viewpasses=120 detail=50'
    'jungle-z6' = 'map=planet:5:1 bench=3 hand=farm screen=3840x2160 centre=630,220,6 viewpasses=120 detail=50'
}
$summary = "$dir\summary.txt"; $t0 = Get-Date; $failed = ''
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0 -or (FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    while (OwnerPlaying) { Start-Sleep -Seconds 30 }
    Mile "holds set; free RAM $([math]::Round((FreeGB), 1)) GB; cool-down 60 s, then 2 rounds x 2 views x E-dead, cut, notrees"
    Start-Sleep -Seconds 60
    :rounds for ($r = 1; $r -le 2; $r++) {
        foreach ($v in $views.Keys) {
            foreach ($var in $variants) {
                while (OwnerPlaying) { Start-Sleep -Seconds 30 }
                $name = "r$r-$v-$var"
                $env:LARDER_VIEW_WGSL = "$dir\v-$var.wgsl"
                $file = "$dir\$name.txt"
                "== $name" | Set-Content $file
                Push-Location $Tree
                cmd /c "`"$exe`" $($views[$v]) 2>&1" | Add-Content $file
                Pop-Location
                $lines = Get-Content $file | Select-String -Pattern "machine at the start|view, every pass|^\s+(base|prep|marks|compose|specks|drain)\s"
                "== $name" | Add-Content $summary
                $lines | ForEach-Object { $_.Line } | Add-Content $summary
                if (-not @($lines | Where-Object { $_.Line -match 'view, every pass' }).Count) { $failed = "$name gave no view timing (compile failure?): $((Get-Content $file -Tail 4) -join ' | ')"; Mile "STOP: $failed"; break rounds }
            }
        }
        Mile "round $r done"
    }
} finally {
    Remove-Item Env:LARDER_VIEW_WGSL -ErrorAction SilentlyContinue
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
    Mile "holds released"
}
$wall = [int]((Get-Date) - $t0).TotalSeconds
$rows = @{}; $cur = $null
foreach ($l in (Get-Content $summary -ErrorAction SilentlyContinue)) { if ($l -match '^== r(\d)-(\S+-z\d+)-(E-dead|cut|notrees)$') { $cur = "$($Matches[2])|$($Matches[3])|$($Matches[1])" } elseif ($cur -and $l -match '^\s+base\s+([\d.]+) ms') { $rows[$cur] = $Matches[1] } }
$tab = @("view | E-dead | cut | notrees   (base ms, r1 / r2)")
foreach ($v in $views.Keys) { $tab += "$v | " + (($variants | ForEach-Object { "$($rows["$v|$_|1"]) / $($rows["$v|$_|2"])" }) -join ' | ') }
$tab | Set-Content "$dir\base-table.txt" -Encoding utf8
Mile "runs $(if ($failed) { 'STOPPED' } else { 'done' }): wall $wall s; base ms (r1 / r2): $($tab -join ' ;; ')"
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\reports\2026-12-05\perf-1070-tree-dead-1213"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $dir -File | Where-Object { $_.Name -notlike 'src-*' } | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    Copy-Item "$x\dead.ps1" $dst -Force
    git -C $gitDir add reports 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Tree timing dead (#1213 f7a8f8a8a: E-dead, cut, notrees, 4K detail=50) on the 1070 from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- reports/2026-12-05/perf-1070-tree-dead-1213).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: $(if ($failed) { "STOPPED: $failed; " })pushed reports/2026-12-05/perf-1070-tree-dead-1213/ ($dir), commit $commit"
