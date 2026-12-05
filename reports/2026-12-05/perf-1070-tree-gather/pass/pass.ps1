# One-off (2026-12-05): follow-on to gather.ps1, run before base1 resumes. Suspends the base1 runner (PID 14164) once more (the
# suspend count nests, so gather.ps1's resume leaves it suspended), waits for gather.ps1 (PID 12420) to end, builds 799065a25 (head
# of claude/project-thread-hy26hm, child of e52e58855: its own `trees` view pass, view.rs + view.wgsl) in D:\slime-t-trees as
# D:\slime-t-trees-bins\lw-pass.exe, then times lw-pass.exe against lw-gather.exe, each with its own built-in view.wgsl (no
# LARDER_VIEW_WGSL), interleaved, 2 rounds over valley-z6 and jungle-z6 (4K, detail=50), under our holds with a 60 s cool-down.
# Reports base, trees, base+trees and the view total per view, per exe, per round. Pushes to
# curve-out reports/2026-12-05/perf-1070-tree-gather/pass/, then resumes base1.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\tree-gather'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-t-trees'; $bins = 'D:\slime-t-trees-bins'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) tree-pass: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\pass.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Add-Type -Namespace W -Name Nt -MemberDefinition '[DllImport("ntdll.dll")] public static extern int NtSuspendProcess(System.IntPtr h); [DllImport("ntdll.dll")] public static extern int NtResumeProcess(System.IntPtr h);'
$b1 = Get-Process -Id 14164 -ErrorAction SilentlyContinue; $b1Susp = $false
if ($b1) { [void][W.Nt]::NtSuspendProcess($b1.Handle); $b1Susp = $true; Mile "base1 runner (PID 14164) suspended a second time (held through this step)" } else { Mile "base1 runner (PID 14164) not found" }
$failed = ''; $dir = $null
try {
    Mile "waiting for gather.ps1 (PID 12420) to end"
    while (Get-Process -Id 12420 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 10 }
    Remove-Item Env:LARDER_VIEW_WGSL -ErrorAction SilentlyContinue
    while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
    $dir = Join-Path $x ("pass-" + (Get-Date -Format 'yyyyMMdd-HHmmss')); New-Item -ItemType Directory -Force $dir | Out-Null
    git -C $Repo fetch --quiet origin '+refs/heads/claude/project-thread-hy26hm:refs/remotes/origin/claude/project-thread-hy26hm' 2>&1 | ForEach-Object { Mile "fetch: $_" }
    git -C $Tree checkout --quiet --detach 799065a25 2>&1 | ForEach-Object { Mile "checkout: $_" }
    $sha9 = (git -C $Tree rev-parse --short=9 HEAD).Trim()
    $env:CARGO_TARGET_DIR = "$Tree-target"
    $bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$dir\build.out" -RedirectStandardError "$dir\build.err" -PassThru
    $null = $bp.Handle; $bp.WaitForExit()
    $exe = @{ 'pass' = "$bins\lw-pass.exe"; 'gather' = "$bins\lw-gather.exe" }
    if ($bp.ExitCode -eq 0) { Copy-Item "$env:CARGO_TARGET_DIR\release\larder-world.exe" $exe['pass'] -Force }
    $sh = foreach ($k in 'gather', 'pass') { "lw-$k.exe MD5 $(if (Test-Path $exe[$k]) { (Get-FileHash $exe[$k] -Algorithm MD5).Hash.ToLower() })" }
    @("lw-pass.exe = $sha9 $(git -C $Tree log -1 --format='%s') (parent $((git -C $Tree rev-parse --short=9 HEAD~1).Trim())); lw-gather.exe = e52e58855 (built by gather.ps1)") + $sh | Set-Content "$dir\shas.txt" -Encoding utf8
    Mile "SHA=$sha9 ($(git -C $Tree log -1 --format='%s')); build rc $($bp.ExitCode); $(Get-Content "$dir\build.err" -Tail 1); $($sh -join '; ')"
    if ($sha9 -ne '799065a25' -or $bp.ExitCode -ne 0 -or -not (Test-Path $exe['pass'])) { $failed = 'not 799065a25 or build failed; nothing run'; Mile "STOP: $failed" }
    else {
        $exes = @('gather', 'pass')
        $views = [ordered]@{
            'valley-z6' = 'map=planet:4:1 bench=3 hand=farm screen=3840x2160 centre=530,140,6 viewpasses=120 detail=50'
            'jungle-z6' = 'map=planet:5:1 bench=3 hand=farm screen=3840x2160 centre=630,220,6 viewpasses=120 detail=50'
        }
        $summary = "$dir\summary.txt"; $t0 = Get-Date
        try {
            foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
            while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0 -or (FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
            while (OwnerPlaying) { Start-Sleep -Seconds 30 }
            Mile "holds set; free RAM $([math]::Round((FreeGB), 1)) GB; cool-down 60 s, then 2 rounds x 2 views x lw-gather, lw-pass (built-in shaders)"
            Start-Sleep -Seconds 60
            :rounds for ($r = 1; $r -le 2; $r++) {
                foreach ($v in $views.Keys) {
                    foreach ($e in $exes) {
                        while (OwnerPlaying) { Start-Sleep -Seconds 30 }
                        $name = "r$r-$v-$e"; $file = "$dir\$name.txt"
                        "== $name" | Set-Content $file
                        Push-Location $Tree
                        cmd /c "`"$($exe[$e])`" $($views[$v]) 2>&1" | Add-Content $file
                        Pop-Location
                        $lines = Get-Content $file | Select-String -Pattern "machine at the start|view, every pass|^\s+(base|prep|marks|compose|specks|drain|trees)\s"
                        "== $name" | Add-Content $summary
                        $lines | ForEach-Object { $_.Line } | Add-Content $summary
                        if (-not @($lines | Where-Object { $_.Line -match 'view, every pass' }).Count) { $failed = "$name gave no view timing: $((Get-Content $file -Tail 4) -join ' | ')"; Mile "STOP: $failed"; break rounds }
                    }
                }
                Mile "round $r done"
            }
        } finally {
            foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
            Mile "holds released"
        }
        $wall = [int]((Get-Date) - $t0).TotalSeconds
        $rows = @{}; $cur = $null
        foreach ($l in (Get-Content $summary -ErrorAction SilentlyContinue)) {
            if ($l -match '^== r(\d)-(\S+-z\d+)-(gather|pass)$') { $cur = "$($Matches[2])|$($Matches[3])|$($Matches[1])" }
            elseif ($cur -and $l -match 'view, every pass.*: ([\d.]+) ms in all') { $rows["$cur|total"] = [double]$Matches[1] }
            elseif ($cur -and $l -match '^\s+(base|trees)\s+([\d.]+) ms') { $rows["$cur|$($Matches[1])"] = [double]$Matches[2] }
        }
        $tab = @("view | exe | round | base | trees | base+trees | view total   (ms)")
        foreach ($v in $views.Keys) { foreach ($e in $exes) { foreach ($r in 1, 2) {
            $k = "$v|$e|$r"; $b = $rows["$k|base"]; $t = $rows["$k|trees"]
            $tab += "$v | lw-$e | r$r | $b | $(if ($null -ne $t) { $t } else { '-' }) | $(if ($null -ne $b) { [math]::Round($b + $(if ($null -ne $t) { $t } else { 0 }), 3) }) | $($rows["$k|total"])"
        } } }
        $tab | Set-Content "$dir\pass-table.txt" -Encoding utf8
        Mile "runs $(if ($failed) { 'STOPPED' } else { 'done' }): wall $wall s; $($tab -join ' ;; ')"
    }
} finally {
    if ($b1Susp) { [void][W.Nt]::NtResumeProcess($b1.Handle); Mile "base1 runner (PID 14164) resumed" }
}
$commit = 'FAILED'
if ($dir) {
    for ($i = 1; $i -le 5; $i++) {
        while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
        git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
        $dst = "$gitDir\reports\2026-12-05\perf-1070-tree-gather\pass"; New-Item -ItemType Directory -Force $dst | Out-Null
        Get-ChildItem $dir -File | ForEach-Object { Copy-Item $_.FullName $dst -Force }
        Copy-Item "$x\pass.ps1" $dst -Force
        git -C $gitDir add reports 2>&1 | Out-Null
        git -C $gitDir commit --quiet -m "Tree timing pass (799065a25 lw-pass vs e52e58855 lw-gather, 4K detail=50) on the 1070 from $env:COMPUTERNAME" 2>&1 | Out-Null
        git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
        if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- reports/2026-12-05/perf-1070-tree-gather/pass).Trim(); break }
        git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
    }
}
Mile "DONE: $(if ($failed) { "STOPPED: $failed; " })pushed reports/2026-12-05/perf-1070-tree-gather/pass/ ($dir), commit $commit"
