# One-off (2026-12-05): tree profile "noarr" for team A, after the fight film (fight.ps1, PID 13228) ends. No code changes: shader
# variants via LARDER_VIEW_WGSL. Builds 5a64a1945 (claude/project-thread-hy26hm; main bc1f04b62 plus one view.wgsl commit) in the
# D:\slime-t-trees worktree (CARGO_TARGET_DIR D:\slime-t-trees-target) as D:\slime-t-trees-bins\lw-noarr.exe. Variants A-D from
# `git show <rev>:src/world/view.wgsl`, read and written as UTF-8 (no BOM), by noarr-variants.ps1: A = 5a64a1945 as is, B = bc1f04b62,
# C = A with tree_one(...) -> o.key = max(o.key, r + burn);, D = A with both `let n = u32(lay.x);` -> `/ 2u`. Stops on a wrong find
# count or a variant that fails to compile. Under our holds, solo, 60 s cool-down, 2 rounds view by view through A, B, C, D, 4K detail=50
# (tree-parts' 4 views). Pushes to curve-out reports/2026-12-05/perf-1070-tree-noarr/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\tree-noarr'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) tree-noarr: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\noarr.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Remove-Item Env:LARDER_VIEW_WGSL -ErrorAction SilentlyContinue
Mile "waiting for the fight film (PID 13228) to end"
while (Get-Process -Id 13228 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
$dir = Join-Path $x (Get-Date -Format 'yyyyMMdd-HHmmss'); New-Item -ItemType Directory -Force $dir | Out-Null

git -C $Repo fetch --quiet origin '+refs/heads/claude/project-thread-hy26hm:refs/remotes/origin/claude/project-thread-hy26hm' main 2>&1 | ForEach-Object { Mile "fetch: $_" }
git -C $Tree checkout --quiet --detach 5a64a1945 2>&1 | ForEach-Object { Mile "checkout: $_" }
$sha9 = (git -C $Tree rev-parse --short=9 HEAD).Trim()
$env:CARGO_TARGET_DIR = "$Tree-target"; $env:CARGO_BUILD_JOBS = '2'
$bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$dir\build.out" -RedirectStandardError "$dir\build.err" -PassThru
try { $bp.PriorityClass = 'BelowNormal' } catch {}
$null = $bp.Handle; $bp.WaitForExit()
$exe = "$bins\lw-noarr.exe"
if ($bp.ExitCode -eq 0) { Copy-Item "$env:CARGO_TARGET_DIR\release\larder-world.exe" $exe -Force }
"$sha9 $(git -C $Tree log -1 --format='%s') (parent $((git -C $Tree rev-parse --short=9 HEAD~1).Trim()))" | Set-Content "$dir\shas.txt" -Encoding utf8
Mile "SHA=$sha9 ($(git -C $Tree log -1 --format='%s')); build rc $($bp.ExitCode); $(Get-Content "$dir\build.err" -Tail 1)"
if ($sha9 -ne '5a64a1945' -or $bp.ExitCode -ne 0 -or -not (Test-Path $exe)) { Mile "DONE: not 5a64a1945 or build failed; nothing run"; exit 1 }

$vout = & powershell -ExecutionPolicy Bypass -File "$x\noarr-variants.ps1" -Out $dir 2>&1 | ForEach-Object { "$_" }; $vrc = $LASTEXITCODE
$vout | Set-Content "$dir\md5.txt" -Encoding utf8
Mile "variants: $($vout -join '; ')"
if ($vrc -ne 0) { Mile "DONE: find-text count wrong; nothing run"; exit 1 }

$variants = @('A', 'B', 'C', 'D')
$views = [ordered]@{
    'valley-z6'  = 'map=planet:4:1 bench=3 hand=farm screen=3840x2160 centre=530,140,6 viewpasses=120 detail=50'
    'valley-z12' = 'map=planet:4:1 bench=3 hand=farm screen=3840x2160 centre=530,140,12 viewpasses=120 detail=50'
    'fen-z6'     = 'map=planet:3:1 bench=3 hand=farm screen=3840x2160 centre=60,240,6 viewpasses=120 detail=50'
    'jungle-z6'  = 'map=planet:5:1 bench=3 hand=farm screen=3840x2160 centre=630,220,6 viewpasses=120 detail=50'
}
$summary = "$dir\summary.txt"; $t0 = Get-Date; $failed = ''
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0 -or (FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    while (OwnerPlaying) { Start-Sleep -Seconds 30 }
    Mile "holds set; free RAM $([math]::Round((FreeGB), 1)) GB; cool-down 60 s, then 2 rounds x 4 views x A-D"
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
foreach ($l in (Get-Content $summary -ErrorAction SilentlyContinue)) { if ($l -match '^== r(\d)-(\S+)-([A-D])$') { $cur = "$($Matches[2])|$($Matches[3])|$($Matches[1])" } elseif ($cur -and $l -match '^\s+base\s+([\d.]+) ms') { $rows[$cur] = $Matches[1] } }
$tab = @("view | A | B | C | D   (base ms, r1 / r2)")
foreach ($v in $views.Keys) { $tab += "$v | " + (($variants | ForEach-Object { "$($rows["$v|$_|1"]) / $($rows["$v|$_|2"])" }) -join ' | ') }
$tab | Set-Content "$dir\base-table.txt" -Encoding utf8
Mile "runs $(if ($failed) { 'STOPPED' } else { 'done' }): wall $wall s; base ms (r1 / r2): $($tab -join ' ;; ')"
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\reports\2026-12-05\perf-1070-tree-noarr"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $dir -File | Where-Object { $_.Name -notlike 'src-*' } | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    Copy-Item "$x\noarr.ps1", "$x\noarr-variants.ps1" $dst -Force
    git -C $gitDir add reports 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Tree profile noarr (5a64a1945, variants A-D, 4K detail=50) on the 1070 from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- reports/2026-12-05/perf-1070-tree-noarr).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: $(if ($failed) { "STOPPED: $failed; " })pushed reports/2026-12-05/perf-1070-tree-noarr/ ($dir), commit $commit"
