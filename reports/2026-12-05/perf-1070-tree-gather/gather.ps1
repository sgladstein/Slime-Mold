# One-off (2026-12-05): tree timing "gather" for team A. base1 (runner PID 14164) is suspended first, while its build finishes, so
# its games wait; it is resumed after these runs. Builds e52e58855 (claude/project-thread-hy26hm) in the D:\slime-t-trees worktree
# (CARGO_TARGET_DIR D:\slime-t-trees-target) as D:\slime-t-trees-bins\lw-gather.exe. Variants via LARDER_VIEW_WGSL, from
# `git show <rev>:src/world/view.wgsl` (UTF-8 in, UTF-8 no BOM out): gather = e52e58855, pre = ff64838d4 (its parent),
# notrees = gather with tree_site() -> 0. Under our holds, solo, 60 s cool-down, 2 rounds over valley-z6, valley-z12, jungle-z6
# (4K, detail=50). Pushes to curve-out reports/2026-12-05/perf-1070-tree-gather/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\tree-gather'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) tree-gather: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\gather.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Add-Type -Namespace W -Name Nt -MemberDefinition '[DllImport("ntdll.dll")] public static extern int NtSuspendProcess(System.IntPtr h); [DllImport("ntdll.dll")] public static extern int NtResumeProcess(System.IntPtr h);'
$b1 = Get-Process -Id 14164 -ErrorAction SilentlyContinue; $b1Susp = $false
if ($b1) { [void][W.Nt]::NtSuspendProcess($b1.Handle); $b1Susp = $true; Mile "base1 runner (PID 14164) suspended; its build (cargo) carries on" } else { Mile "base1 runner (PID 14164) not found" }
try {
Remove-Item Env:LARDER_VIEW_WGSL -ErrorAction SilentlyContinue
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
$dir = Join-Path $x (Get-Date -Format 'yyyyMMdd-HHmmss'); New-Item -ItemType Directory -Force $dir | Out-Null
git -C $Repo fetch --quiet origin '+refs/heads/claude/project-thread-hy26hm:refs/remotes/origin/claude/project-thread-hy26hm' main 2>&1 | ForEach-Object { Mile "fetch: $_" }
git -C $Tree checkout --quiet --detach e52e58855 2>&1 | ForEach-Object { Mile "checkout: $_" }
$sha9 = (git -C $Tree rev-parse --short=9 HEAD).Trim()
$env:CARGO_TARGET_DIR = "$Tree-target"
$bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$dir\build.out" -RedirectStandardError "$dir\build.err" -PassThru
$null = $bp.Handle; $bp.WaitForExit()
$exe = "$bins\lw-gather.exe"
if ($bp.ExitCode -eq 0) { Copy-Item "$env:CARGO_TARGET_DIR\release\larder-world.exe" $exe -Force }
"$sha9 $(git -C $Tree log -1 --format='%s') (parent $((git -C $Tree rev-parse --short=9 HEAD~1).Trim())); exe MD5 $(if (Test-Path $exe) { (Get-FileHash $exe -Algorithm MD5).Hash.ToLower() })" | Set-Content "$dir\shas.txt" -Encoding utf8
Mile "SHA=$sha9 ($(git -C $Tree log -1 --format='%s')); build rc $($bp.ExitCode); $(Get-Content "$dir\build.err" -Tail 1)"
if ($sha9 -ne 'e52e58855' -or $bp.ExitCode -ne 0 -or -not (Test-Path $exe)) { Mile "STOP: not e52e58855 or build failed; nothing run"; Mile "DONE: build failed; nothing run"; return }

$utf8 = New-Object System.Text.UTF8Encoding($false)
function Blob([string]$rev, [string]$file) { cmd /c "git -C $Repo show ${rev}:src/world/view.wgsl > `"$file`""; [IO.File]::ReadAllText($file, [Text.Encoding]::UTF8) }
$gather = Blob 'e52e58855' "$dir\src-e52e58855.wgsl"; $pre = Blob 'ff64838d4' "$dir\src-ff64838d4.wgsl"
$f = 'fn tree_site() -> u32 { if (P.plant_at < 64u) { return 0u; } return news[P.plant_at - 64u + 32u]; }'
$n = ([regex]::Matches($gather, [regex]::Escape($f))).Count
$vs = [ordered]@{ 'gather' = $gather; 'pre' = $pre; 'notrees' = $gather.Replace($f, 'fn tree_site() -> u32 { return 0u; }') }
$md5 = foreach ($k in $vs.Keys) { [IO.File]::WriteAllText("$dir\v-$k.wgsl", $vs[$k], $utf8); "v-$k $((Get-FileHash "$dir\v-$k.wgsl" -Algorithm MD5).Hash.ToLower())" }
$md5 | Set-Content "$dir\md5.txt" -Encoding utf8
Mile "tree_site find count $n; variants: $($md5 -join '; ')"
if ($n -ne 1) { Mile "STOP: find count $n; nothing run"; Mile "DONE: find count wrong; nothing run"; return }

$variants = @('gather', 'pre', 'notrees')
$views = [ordered]@{
    'valley-z6'  = 'map=planet:4:1 bench=3 hand=farm screen=3840x2160 centre=530,140,6 viewpasses=120 detail=50'
    'valley-z12' = 'map=planet:4:1 bench=3 hand=farm screen=3840x2160 centre=530,140,12 viewpasses=120 detail=50'
    'jungle-z6'  = 'map=planet:5:1 bench=3 hand=farm screen=3840x2160 centre=630,220,6 viewpasses=120 detail=50'
}
$summary = "$dir\summary.txt"; $t0 = Get-Date; $failed = ''
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0 -or (FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    while (OwnerPlaying) { Start-Sleep -Seconds 30 }
    Mile "holds set; free RAM $([math]::Round((FreeGB), 1)) GB; cool-down 60 s, then 2 rounds x 3 views x gather, pre, notrees"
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
} finally {
    if ($b1Susp) { [void][W.Nt]::NtResumeProcess($b1.Handle); Mile "base1 runner (PID 14164) resumed" }
}
$wall = [int]((Get-Date) - $t0).TotalSeconds
$rows = @{}; $cur = $null
foreach ($l in (Get-Content $summary -ErrorAction SilentlyContinue)) { if ($l -match '^== r(\d)-(\S+-z\d+)-(gather|pre|notrees)$') { $cur = "$($Matches[2])|$($Matches[3])|$($Matches[1])" } elseif ($cur -and $l -match '^\s+base\s+([\d.]+) ms') { $rows[$cur] = $Matches[1] } }
$tab = @("view | gather | pre | notrees   (base ms, r1 / r2)")
foreach ($v in $views.Keys) { $tab += "$v | " + (($variants | ForEach-Object { "$($rows["$v|$_|1"]) / $($rows["$v|$_|2"])" }) -join ' | ') }
$tab | Set-Content "$dir\base-table.txt" -Encoding utf8
Mile "runs $(if ($failed) { 'STOPPED' } else { 'done' }): wall $wall s; base ms (r1 / r2): $($tab -join ' ;; ')"
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\reports\2026-12-05\perf-1070-tree-gather"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $dir -File | Where-Object { $_.Name -notlike 'src-*' } | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    Copy-Item "$x\gather.ps1" $dst -Force
    git -C $gitDir add reports 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Tree timing gather (e52e58855: gather, pre, notrees, 4K detail=50) on the 1070 from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- reports/2026-12-05/perf-1070-tree-gather).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: $(if ($failed) { "STOPPED: $failed; " })pushed reports/2026-12-05/perf-1070-tree-gather/ ($dir), commit $commit"
