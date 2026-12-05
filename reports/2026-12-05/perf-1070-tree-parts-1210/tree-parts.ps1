# One-off (2026-12-05): tree-draw parts timing for team A, PR #1210's head b31df788a, after the eco-cost cull run (eco-cull-run.ps1,
# PID 19748) ends. No code changes: shader variants only, via LARDER_VIEW_WGSL. Builds b31df788a in the D:\slime-t-trees worktree
# (D:\slime-t-trees-repo, CARGO_TARGET_DIR D:\slime-t-trees-target) as D:\slime-t-trees-bins\lw-cull1210.exe. Variants are that
# checkout's src\world\view.wgsl normalised to LF with exact text replaced (stop if any find-text is missing): v-cull (unchanged),
# v-noself, v-noleaf, v-noshadow, v-notrees. Under our holds, solo, 60 s cool-down, then 2 rounds, each view by view through the
# 5 variants, eco-cost.ps1's style and view arguments (4K, detail=50). Pushes to curve-out reports/2026-12-05/perf-1070-tree-parts-1210/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\tree-parts-1210'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) tree-parts-1210: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\tree-parts.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Remove-Item Env:LARDER_VIEW_WGSL -ErrorAction SilentlyContinue
Mile "waiting for the eco-cost cull run (PID 19748) to end"
while (Get-Process -Id 19748 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
$dir = Join-Path $x (Get-Date -Format 'yyyyMMdd-HHmmss'); New-Item -ItemType Directory -Force $dir | Out-Null

# Build.
git -C $Repo fetch --quiet origin '+refs/pull/1210/head:refs/remotes/origin/pr1210' 2>&1 | ForEach-Object { Mile "fetch: $_" }
git -C $Tree checkout --quiet --detach b31df788a 2>&1 | ForEach-Object { Mile "checkout: $_" }
$sha8 = (git -C $Tree rev-parse --short=8 HEAD).Trim(); $prHead = (git -C $Repo rev-parse --short=9 origin/pr1210).Trim()
$env:CARGO_TARGET_DIR = "$Tree-target"; $env:CARGO_BUILD_JOBS = '2'
$bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$dir\build.out" -RedirectStandardError "$dir\build.err" -PassThru
try { $bp.PriorityClass = 'BelowNormal' } catch {}
$null = $bp.Handle; $bp.WaitForExit()
$exe = "$bins\lw-cull1210.exe"
if ($bp.ExitCode -eq 0) { Copy-Item "$env:CARGO_TARGET_DIR\release\larder-world.exe" $exe -Force }
"$sha8 $(git -C $Tree log -1 --format='%s') (refs/pull/1210/head is $prHead)" | Set-Content "$dir\shas.txt" -Encoding utf8
Mile "SHA=$sha8 ($(git -C $Tree log -1 --format='%s')); refs/pull/1210/head is $prHead; build rc $($bp.ExitCode); $(Get-Content "$dir\build.err" -Tail 1)"
if ($sha8 -ne 'b31df788' -or $bp.ExitCode -ne 0 -or -not (Test-Path $exe)) { Mile "DONE: not b31df788 or build failed; nothing run"; exit 1 }

# Variants.
$src = (Get-Content -Raw "$Tree\src\world\view.wgsl") -replace "`r`n", "`n"
$edits = [ordered]@{
    'v-cull'     = @()
    'v-noself'   = @(, @('let sgate = smoothstep(10.0, 18.0, P.zoom * r * 0.3);', 'let sgate = 0.0;'))
    'v-noleaf'   = @(@('let zfade = smoothstep(5.0, 10.0, P.zoom * lsz)', 'let zfade = 0.0 * smoothstep(5.0, 10.0, P.zoom * lsz)'), @('let bfade = smoothstep(4.0, 9.0, P.zoom * bsz)', 'let bfade = 0.0 * smoothstep(4.0, 9.0, P.zoom * bsz)'))
    'v-noshadow' = @(, @("hid all of it but the crowns).`n    if (tree_ground || tree_slime) {", "hid all of it but the crowns).`n    if (false) {"))
    'v-notrees'  = @(, @('fn tree_site() -> u32 { if (P.plant_at < 64u) { return 0u; } return news[P.plant_at - 64u + 32u]; }', 'fn tree_site() -> u32 { return 0u; }'))
}
$md5 = @(); $missing = @()
foreach ($v in $edits.Keys) {
    $t = $src
    foreach ($ed in $edits[$v]) {
        $n = ([regex]::Matches($t, [regex]::Escape($ed[0]))).Count
        if ($n -ne 1) { $missing += "$v : '$($ed[0])' found $n times" } else { $t = $t.Replace($ed[0], $ed[1]) }
    }
    [IO.File]::WriteAllText("$dir\$v.wgsl", $t, (New-Object System.Text.UTF8Encoding($false)))
    $md5 += "$v $((Get-FileHash "$dir\$v.wgsl" -Algorithm MD5).Hash.ToLower())"
}
$md5 | Set-Content "$dir\md5.txt" -Encoding utf8
Mile "variant MD5s: $($md5 -join '; ') (v-cull expected b66f49f2db82ae1a3ee260fa314d25a5)"
if ($missing.Count) { Mile "DONE: find-text missing or not unique: $($missing -join ' | '); nothing run"; exit 1 }

$views = [ordered]@{
    'valley-z6'  = 'map=planet:4:1 bench=3 hand=farm screen=3840x2160 centre=530,140,6 viewpasses=120 detail=50'
    'valley-z12' = 'map=planet:4:1 bench=3 hand=farm screen=3840x2160 centre=530,140,12 viewpasses=120 detail=50'
    'fen-z6'     = 'map=planet:3:1 bench=3 hand=farm screen=3840x2160 centre=60,240,6 viewpasses=120 detail=50'
    'jungle-z6'  = 'map=planet:5:1 bench=3 hand=farm screen=3840x2160 centre=630,220,6 viewpasses=120 detail=50'
}
$summary = "$dir\summary.txt"; $t0 = Get-Date
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0 -or (FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    while (OwnerPlaying) { Start-Sleep -Seconds 30 }
    Mile "holds set; free RAM $([math]::Round((FreeGB), 1)) GB; cool-down 60 s, then 2 rounds x 4 views x 5 variants"
    Start-Sleep -Seconds 60
    for ($r = 1; $r -le 2; $r++) {
        foreach ($v in $views.Keys) {
            foreach ($var in $edits.Keys) {
                while (OwnerPlaying) { Start-Sleep -Seconds 30 }
                $name = "r$r-$v-$var"
                $env:LARDER_VIEW_WGSL = "$dir\$var.wgsl"
                $file = "$dir\$name.txt"
                "== $name" | Set-Content $file
                Push-Location $Tree
                cmd /c "`"$exe`" $($views[$v]) 2>&1" | Add-Content $file
                Pop-Location
                $lines = Get-Content $file | Select-String -Pattern "machine at the start|view, every pass|^\s+(base|prep|marks|compose|specks|drain)\s"
                "== $name" | Add-Content $summary
                $lines | ForEach-Object { $_.Line } | Add-Content $summary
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
# Base ms table.
$rows = @{}; $cur = $null
foreach ($l in (Get-Content $summary)) { if ($l -match '^== r(\d)-(\S+)-(v-\S+)$') { $cur = "$($Matches[2])|$($Matches[3])|$($Matches[1])" } elseif ($cur -and $l -match '^\s+base\s+([\d.]+) ms') { $rows[$cur] = $Matches[1] } }
$tab = @("view | " + (@($edits.Keys) -join ' | ') + "   (base ms, r1 / r2)")
foreach ($v in $views.Keys) { $tab += "$v | " + ((@($edits.Keys) | ForEach-Object { "$($rows["$v|$_|1"]) / $($rows["$v|$_|2"])" }) -join ' | ') }
$tab | Set-Content "$dir\base-table.txt" -Encoding utf8
Mile "runs done: wall $wall s; base ms (r1 / r2): $($tab -join ' ;; ')"
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\reports\2026-12-05\perf-1070-tree-parts-1210"; New-Item -ItemType Directory -Force $dst | Out-Null
    Copy-Item "$dir\*" $dst -Force; Copy-Item "$x\tree-parts.ps1" $dst -Force
    git -C $gitDir add reports 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Tree-draw parts (#1210 b31df788, 5 shader variants, 4K detail=50) on the 1070 from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- reports/2026-12-05/perf-1070-tree-parts-1210).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: pushed reports/2026-12-05/perf-1070-tree-parts-1210/ ($dir), commit $commit"
