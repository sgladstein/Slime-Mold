# One-off (2026-12-11): the 1070 drift check, after storm5 (runner PID 6204) ends. storm5's build (D:\slime-moves5 exe, copied
# to lw-drift.exe) plays main 5:3 Hard twice, one at a time, with storm5's exact main command line from its dry run and
# STRAT_DBG=1, from D:\slime-moves5. Reports the first STRAT tick where the two runs differ, or that they match to the end, and the
# two league lines. Pushes to curve-out obs/drift-5-3-hard/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-drift'; $dir = 'D:\slime-moves5'; $exe = "$x\lw-drift.exe"
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) drift: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\drift.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
function Short($l) { (@('how', 'won', 'secs', 'alive', 'killed', 'mould', 'origin') | ForEach-Object { if ($l -match " $_=(\S+)") { "$_=$($Matches[1])" } }) -join ' ' }
foreach ($e in 'STRAT_DBG', 'LARDER_FILM', 'LARDER_FILM_AT', 'LARDER_OBS', 'LARDER_VIEW_WGSL') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }
Mile "waiting for storm5 (runner PID 6204) to end"
while (Get-Process -Id 6204 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
$head = (git -C $dir rev-parse --short=9 HEAD).Trim()
Copy-Item "$dir\target\release\larder-world.exe" $exe -Force
"exe: storm5's build at $head, MD5 $((Get-FileHash $exe -Algorithm MD5).Hash.ToLower()); run from $dir" | Set-Content "$x\sha.txt" -Encoding utf8
$dl = @(Get-Content 'D:\slime-storm5-out\dry-storm5.txt' -ErrorAction SilentlyContinue | Where-Object { $_ -match '^dry: main 5 3 hard :: ' })
if ($dl.Count -ne 1) { Mile "DONE: STOPPED: no single main 5:3 Hard dry line from storm5"; exit 1 }
$argline = ($dl[0] -split ' :: ', 2)[1]; $argline = $argline.Substring($argline.IndexOf(' league=') + 1)
if ($argline -notmatch '^(league=5:3:3600:hard decided=\S+) (.*?)plan=(.+)$') { Mile "DONE: STOPPED: dry line not as expected: $($argline.Substring(0, 120))"; exit 1 }
$args2 = @($Matches[1] -split ' ') + @(($Matches[2].Trim() -split ' ') | Where-Object { $_ }) + @("`"plan=$($Matches[3])`"")
"STRAT_DBG=1 $exe $($args2 -join ' ')" | Set-Content "$x\cmd.txt" -Encoding utf8
$res = @{}
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    foreach ($run in 'a', 'b') {
        while (OwnerPlaying) { Start-Sleep -Seconds 30 }
        while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
        $env:STRAT_DBG = '1'; $t0 = Get-Date
        try { $proc = Start-Process $exe -ArgumentList $args2 -WorkingDirectory $dir -WindowStyle Hidden -RedirectStandardOutput "$x\run-$run.stdout.log" -RedirectStandardError "$x\run-$run.stderr.log" -PassThru }
        finally { Remove-Item Env:STRAT_DBG -ErrorAction SilentlyContinue }
        $null = $proc.Handle; $proc.WaitForExit()
        $lg = @(Get-Content "$x\run-$run.stdout.log", "$x\run-$run.stderr.log" | Where-Object { $_ -match '^league ' } | Select-Object -First 1)
        $res[$run] = if ($lg.Count) { Short $lg[0] } else { '(no league line)' }
        Mile "run $run`: exit $($proc.ExitCode), wall $([int]((Get-Date) - $t0).TotalSeconds) s; $($res[$run])"
    }
} finally { foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue } }
$sa = @(Get-Content "$x\run-a.stderr.log" | Where-Object { $_ -match '^STRAT t ' }); $sb = @(Get-Content "$x\run-b.stderr.log" | Where-Object { $_ -match '^STRAT t ' })
for ($i = 0; $i -lt [Math]::Min($sa.Count, $sb.Count); $i++) { if ($sa[$i] -ne $sb[$i]) {
    $diff = "first differing STRAT line #${i}: a [$($sa[$i])] | b [$($sb[$i])]" + $(if ($i) { " | the line before: [$($sa[$i-1])]" } else { "" }); break } }
if (-not $diff) { $diff = if ($sa.Count -eq $sb.Count) { "all $($sa.Count) STRAT lines match to the end" } else { "the first $([Math]::Min($sa.Count, $sb.Count)) STRAT lines match; a has $($sa.Count), b has $($sb.Count)" } }
$line = "main 5:3 Hard twice at $head`: $diff; league a: $($res['a']) | b: $($res['b']) | $(if ($res['a'] -eq $res['b']) { 'same league result' } else { 'league results differ' })"
$line | Set-Content "$x\summary.txt" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\drift-5-3-hard"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $x -File | Where-Object { $_.Extension -ne '.exe' } | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    git -C $gitDir add obs/drift-5-3-hard 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Drift check: main 5:3 Hard twice on $head from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/drift-5-3-hard).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: $line; pushed obs/drift-5-3-hard/, commit $commit"
