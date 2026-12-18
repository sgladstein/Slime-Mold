# One-off (2026-12-17): f4 for Slime fights (coordinator relay, 12-17 16:56Z): checks the drift fix in `born` from
# claude/project-thread-lse484. Starts after arms-swarmer3 (runner PID 13240) ends. Then waits for origin/main to merge that branch
# again after 07ae281f3 (#1405, its last merge before the fix): a "Merge pull request ... from claude/project-thread-lse484" in
# 07ae281f3..origin/main, checked every hour for up to 24 h. Builds that main in D:\slime-f2-tree (target D:\slime-f2-target) and
# plays main 5:3 Hard twice, one at a time, with f2's command and LARDER_HASH=1 LARDER_HASH_BUFS=news,walkers LARDER_HASH_CHUNK=65536.
# If they match to the end, one more pair. Before each game: Scott not playing, 10 min idle, 2 GB free. Pushes to obs/drift-5-3-hard/f4/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-drift\f4'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-f2-tree'; $Target = 'D:\slime-f2-target'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) drift-f4: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\f4.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInF4 { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return 0; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function WhyWait { if (OwnerPlaying) { return 'Scott is playing' }; if ([LastInF4]::IdleMinutes() -lt 10) { return 'Scott is active' }; if ((FreeGB) -lt 2) { return 'under 2 GB free' }; '' }
function Short($l) { (@('how', 'won', 'secs', 'alive', 'killed', 'mould') | ForEach-Object { if ($l -match " $_=(\S+)") { "$_=$($Matches[1])" } }) -join ' ' }
foreach ($e in 'STRAT_DBG', 'LARDER_HASH', 'LARDER_HASH_PASSES', 'LARDER_HASH_BUFS', 'LARDER_HASH_CHUNK', 'LARDER_FILM', 'LARDER_FILM_AT', 'LARDER_OBS') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }
$q = Get-Process -Id 13240 -ErrorAction SilentlyContinue; if ($q -and (Get-CimInstance Win32_Process -Filter 'ProcessId=13240').CommandLine -like '*arms.ps1*') { Mile 'waits for arms-swarmer3 to end'; $q.WaitForExit() }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
$deadline = (Get-Date).AddHours(24); $merge = @()
while ($true) { git -C $Repo fetch --quiet origin main 2>&1 | ForEach-Object { Mile "fetch: $_" }; $merge = @(git -C $Repo log --format=%h --abbrev=9 07ae281f3..origin/main --grep='^Merge pull request #[0-9]* from claude/project-thread-lse484$' -1 | Where-Object { $_ }); if ($merge.Count) { break }; if ((Get-Date) -gt $deadline) { Mile "DONE: STOPPED: main has not merged claude/project-thread-lse484 again after 07ae281f3 in 24 h (last checked origin/main $((git -C $Repo rev-parse --short=9 origin/main).Trim())); nothing played"; exit 1 }; Mile "main $((git -C $Repo rev-parse --short=9 origin/main).Trim()) has not merged the born fix (claude/project-thread-lse484 after 07ae281f3) yet; next check in 1 h"; Start-Sleep -Seconds 3600 }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
$want = (git -C $Repo rev-parse --short=9 origin/main).Trim()
$what = "main with the born fix merged ($($merge[0]): $((git -C $Repo log -1 --format=%s $merge[0]).Trim()))"
if (-not (Test-Path $Tree)) { git -C $Repo worktree add --detach $Tree $want 2>&1 | ForEach-Object { Mile "worktree: $_" } } else { git -C $Tree checkout --quiet --detach $want 2>&1 | ForEach-Object { Mile "checkout: $_" } }
$sha9 = (git -C $Tree rev-parse --short=9 HEAD).Trim()
$env:CARGO_TARGET_DIR = $Target
$bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$x\build.out" -RedirectStandardError "$x\build.err" -PassThru
try { $bp.PriorityClass = 'BelowNormal' } catch {}
$null = $bp.Handle; $bp.WaitForExit(); Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
Mile "SHA=$sha9 ($what); build rc $($bp.ExitCode); $(Get-Content "$x\build.err" -Tail 1)"
if ($bp.ExitCode -ne 0 -or $sha9 -ne $want) { Mile "DONE: STOPPED: build failed"; exit 1 }
$exe = "$x\lw-f4.exe"; Copy-Item "$Target\release\larder-world.exe" $exe -Force
$dl = @(Get-Content 'D:\slime-storm5-out\dry-storm5.txt' | Where-Object { $_ -match '^dry: main 5 3 hard :: ' })
$argline = ($dl[0] -split ' :: ', 2)[1]; $argline = $argline.Substring($argline.IndexOf(' league=') + 1)
$null = $argline -match '^(league=5:3:3600:hard decided=\S+) (.*?)plan=(.+)$'
$args2 = @($Matches[1] -split ' ') + @(($Matches[2].Trim() -split ' ') | Where-Object { $_ }) + @("`"plan=$($Matches[3])`"")
"exe $exe = $sha9 ($what), MD5 $((Get-FileHash $exe -Algorithm MD5).Hash.ToLower()), run from $Tree`r`nSTRAT_DBG=1 LARDER_HASH=1 LARDER_HASH_BUFS=news,walkers LARDER_HASH_CHUNK=65536 $exe $($args2 -join ' ')`r`n(the drift check's command: storm5's main 5:3 Hard dry line, cd77a44d5's plan)" | Set-Content "$x\cmd.txt" -Encoding utf8
function Play($run) {
    $w = WhyWait; if ($w) { Mile "$run waits: $w (re-checks every 10 min)"; while (WhyWait) { Start-Sleep -Seconds 600 } }
    $env:STRAT_DBG = '1'; $env:LARDER_HASH = '1'; $env:LARDER_HASH_BUFS = 'news,walkers'; $env:LARDER_HASH_CHUNK = '65536'
    $t0 = Get-Date
    try { $proc = Start-Process $exe -ArgumentList $args2 -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$x\$run.stdout.log" -RedirectStandardError "$x\$run.stderr.log" -PassThru }
    finally { foreach ($e in 'STRAT_DBG', 'LARDER_HASH', 'LARDER_HASH_BUFS', 'LARDER_HASH_CHUNK') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue } }
    $null = $proc.Handle
    if (-not $proc.WaitForExit(3 * 3600 * 1000)) { Stop-Process -Id $proc.Id -Force; Mile "run $run stopped after 3 h" }
    $lg = @(Get-Content "$x\$run.stderr.log" | Where-Object { $_ -match '^league ' } | Select-Object -First 1)
    if (-not $lg.Count) { $lg = @(Select-String "$x\$run.stdout.log" -Pattern '^league ' | Select-Object -First 1 | ForEach-Object { $_.Line }) }
    Mile "run $run`: exit $($proc.ExitCode), wall $([int]((Get-Date) - $t0).TotalSeconds) s, stdout $([math]::Round((Get-Item "$x\$run.stdout.log").Length / 1MB)) MB; $(if ($lg.Count) { Short $lg[0] } else { '(no league line)' })"
    $script:leagues[$run] = if ($lg.Count) { $lg[0] } else { '(no league line)' }
}
function Toks($l) { $d = [ordered]@{}; $w = $l -split ' '; for ($i = 0; $i -lt $w.Count - 1; $i++) { if ($w[$i + 1] -match '^[0-9a-f]{8}([0-9a-f]{8})?$' -and $w[$i] -match '^(walkers|news@\d+)$') { $d[$w[$i]] = $w[$i + 1] } }; $d }
function DiffNames($la, $lb) { $da = Toks $la; $db = Toks $lb; @($da.Keys | Where-Object { $da[$_] -ne $db[$_] }) }
function Compare-Pair($ta, $tb) {
    $ra = New-Object IO.StreamReader("$x\$ta.stdout.log"); $rb = New-Object IO.StreamReader("$x\$tb.stdout.log")
    $res = @{ map = ''; found = $false; lines = 0 }; $pos = @{}; $k = -1; $tFirst = -1; $after = @()
    try {
        while ($true) {
            $la = $ra.ReadLine(); while ($null -ne $la -and $la -notmatch '^HASH') { $la = $ra.ReadLine() }
            $lb = $rb.ReadLine(); while ($null -ne $lb -and $lb -notmatch '^HASH') { $lb = $rb.ReadLine() }
            if ($null -eq $la -or $null -eq $lb) { break }
            if ($la -match '^HASHMAP') { $res.map = $la; if ($lb -ne $la) { $res.mapb = $lb }; continue }
            $k++; $t = [int64](($la -split ' ')[2]); $pos[$t] = 1 + [int]$pos[$t]
            if (-not $res.found) {
                if ($la -ne $lb) { $res.found = $true; $tFirst = $t; $res.i = $k; $res.tick = $t; $res.pos = $pos[$t]; $res.headA = ($la -split ' walkers ')[0]; $res.headB = ($lb -split ' walkers ')[0]; $res.diff = DiffNames $la $lb }
            } elseif ($t -le $tFirst + 2) {
                $after += "tick $t line $($pos[$t]) of the tick: $(if ($la -eq $lb) { 'same' } else { (DiffNames $la $lb) -join ' ' })"
            } elseif ($t -gt $tFirst + 2) { break }
        }
    } finally { $ra.Close(); $rb.Close() }
    $res.after = $after; $res.lines = $k + 1
    if ($res.found) { $res.ofTick = @(Select-String "$x\$ta.stdout.log" -Pattern "^HASH tick $($res.tick) ").Count }
    $res
}
$script:leagues = @{}; $sum = @(); $pairs = @(@('a', 'b'), @('c', 'd')); $parted = $null
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    foreach ($pr in $pairs) {
        Play "run-$($pr[0])"; Play "run-$($pr[1])"
        foreach ($r in $pr) { $sum += "run-$r league: $($script:leagues["run-$r"])" }
        $c = Compare-Pair "run-$($pr[0])" "run-$($pr[1])"
        $sum += "pair $($pr -join '/'): HASHMAP: $($c.map)$(if ($c.mapb) { " (b: $($c.mapb))" })"
        if ($c.found) {
            $sum += "pair $($pr -join '/'): first differing HASH line #$($c.i): tick $($c.tick), line $($c.pos) of the tick's $($c.ofTick); [$($c.headA)] (b: [$($c.headB)]); differs in: $($c.diff -join ' ')"
            $sum += "pair $($pr -join '/'): the next two ticks' lines: $($c.after -join ' ;; ')"
            $parted = $pr; $tPart = $c.tick
            Mile "pair $($pr -join '/') parts at tick $($c.tick) (line $($c.pos) of $($c.ofTick)): $($c.diff -join ' ')"
            break
        } else { $sum += "pair $($pr -join '/'): all $($c.lines) HASH lines match"; Mile "pair $($pr -join '/') did not part: all $($c.lines) HASH lines match; leagues: $($script:leagues["run-$($pr[0])"]) || $($script:leagues["run-$($pr[1])"])" }
    }
} finally { foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue } }
foreach ($r in 'a', 'b', 'c', 'd') { $f = "$x\run-$r.stdout.log"; if (Test-Path $f) { & gzip -kf $f } }
$sum | Set-Content "$x\summary.txt" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\drift-5-3-hard\f4"; New-Item -ItemType Directory -Force $dst | Out-Null
    foreach ($fi in Get-ChildItem $x -File) {
        if ($fi.Name -like '*.stdout.log') { continue }
        if ($fi.Extension -eq '.exe') { continue }
        if ($fi.Name -like '*.stdout.log.gz' -and $fi.Length -gt 90MB) {
            $src = $fi.FullName -replace '\.gz$', ''; $ex = $src -replace '\.stdout\.log$', '.excerpt.log'
            if ($tPart) { Get-Content $src | Where-Object { $_ -match '^HASHMAP' -or ($_ -match '^HASH tick (\d+) ' -and [int64]$Matches[1] -ge $tPart - 5 -and [int64]$Matches[1] -le $tPart + 5) } | Set-Content $ex -Encoding utf8; & gzip -f $ex; Copy-Item "$ex.gz" $dst -Force }
            "$($fi.Name) is $([math]::Round($fi.Length / 1MB)) MB, over GitHub's limit: kept on the PC at $($fi.FullName); pushed the excerpt (HASHMAP and ticks $($tPart - 5)..$($tPart + 5))" | Add-Content "$dst\too-big.txt"
        } else { Copy-Item $fi.FullName $dst -Force }
    }
    Copy-Item 'D:\slime-drift\f4.ps1' $dst -Force
    git -C $gitDir add obs/drift-5-3-hard/f4 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Drift check f4: the born fix, main 5:3 Hard on $sha9 from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/drift-5-3-hard/f4).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: $($sum -join ' || '); pushed obs/drift-5-3-hard/f4/, commit $commit"

