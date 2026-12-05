# One-off (2026-12-05): repeat check for the race fix, PR #1209 (claude/project-thread-8iu6no at 2c3886a02, main plus the fix), after
# the tree-parts timing (tree-parts.ps1, PID 9636) ends. No code changes. Fresh clone of D:\slime-moves5 at D:\slime-t-2c3886a02; builds
# larder-world. Under our holds: league=6:2:240:hard x3 at once, LARDER_HASH=1, default plan (as probe 2's stage A); diff the HASH
# lines. If they repeat, also 5:1:240:fair x3 the same way. Pushes to curve-out reports/2026-12-05/repeat-fix-1209/, then deletes
# the clone's target folder. The run and compare functions are probe 2's (probe2.ps1), unchanged.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\repeat-fix-1209'; $src = 'D:\slime-moves5'; $dir = 'D:\slime-t-2c3886a02'; $want = '2c3886a02'
$exe = "$dir\target\release\larder-world.exe"
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) repeat-fix-1209: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\fix1209.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
foreach ($e in 'LARDER_HASH', 'LARDER_HASH_PASSES') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }
Mile "waiting for the tree-parts timing (PID 9636) to end"
while (Get-Process -Id 9636 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 15 }
if (-not (Test-Path "$dir\.git")) { git clone --quiet --no-checkout $src $dir 2>&1 | Out-Null; git -C $dir remote set-url origin https://github.com/sgladstein/Slime-Mold }
git -C $dir fetch --quiet origin '+refs/heads/claude/project-thread-8iu6no:refs/remotes/origin/claude/project-thread-8iu6no' main 2>&1 | ForEach-Object { Mile "fetch: $_" }
git -C $dir checkout --quiet --force --detach $want 2>&1 | ForEach-Object { Mile "checkout: $_" }
$head = (git -C $dir rev-parse --short=9 HEAD).Trim(); $branchHead = (git -C $dir rev-parse --short=9 origin/claude/project-thread-8iu6no).Trim()
$bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $dir -WindowStyle Hidden -RedirectStandardOutput "$x\build.out" -RedirectStandardError "$x\build.err" -PassThru
try { $bp.PriorityClass = 'BelowNormal' } catch {}
$null = $bp.Handle; $bp.WaitForExit()
Mile "SHA=$head ($(git -C $dir log -1 --format='%s')); branch head now $branchHead; build rc $($bp.ExitCode); $(Get-Content "$x\build.err" -Tail 1)"
if ($head -ne $want -or $bp.ExitCode -ne 0 -or -not (Test-Path $exe)) { Mile "DONE: wrong commit or build failed; nothing run"; exit 1 }

function Run-Three([string]$game, [string]$window) {
    $tag = ($game -replace ':', '-') + $(if ($window) { "-p$($window -replace ':', '-')" } else { '' })
    while (OwnerPlaying) { Start-Sleep -Seconds 30 }
    $env:LARDER_HASH = '1'; if ($window) { $env:LARDER_HASH_PASSES = $window }
    $procs = @(); $t0 = Get-Date
    try { foreach ($n in 1, 2, 3) { $procs += Start-Process $exe -ArgumentList "league=$game" -WorkingDirectory $dir -WindowStyle Hidden -RedirectStandardOutput "$x\$tag-r$n.stdout" -RedirectStandardError "$x\$tag-r$n.stderr" -PassThru } }
    finally { foreach ($e in 'LARDER_HASH', 'LARDER_HASH_PASSES') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue } }
    foreach ($p in $procs) { $null = $p.Handle }
    foreach ($p in $procs) { $p.WaitForExit() }
    $wall = [int]((Get-Date) - $t0).TotalSeconds
    $files = @()
    foreach ($n in 1, 2, 3) {
        $f = "$x\$tag-r$n.txt"; $files += $f
        $sw = New-Object System.IO.StreamWriter($f, $false, (New-Object System.Text.UTF8Encoding($false)))
        $sw.WriteLine("run r$n at $head : $exe league=$game ; env LARDER_HASH=1$(if ($window) { " LARDER_HASH_PASSES=$window" }) ; 3 runs at once ; exit $($procs[$n - 1].ExitCode) ; wall $wall s"); $sw.WriteLine('--- stdout ---')
        foreach ($ln in [System.IO.File]::ReadLines("$x\$tag-r$n.stdout")) { $sw.WriteLine($ln) }
        $sw.WriteLine('--- stderr ---'); foreach ($ln in [System.IO.File]::ReadLines("$x\$tag-r$n.stderr")) { $sw.WriteLine($ln) }; $sw.Close()
        Remove-Item "$x\$tag-r$n.stdout", "$x\$tag-r$n.stderr" -ErrorAction SilentlyContinue
    }
    return [pscustomobject]@{ Files = $files; Wall = $wall }
}
# "HASH tick N done D k v ... lumps [...]" and "PASS tick N q I name k v ..." -> key/value pairs.
function Hash-Fields([string]$line) { $f = [ordered]@{}; $t = $line -split ' '; for ($j = 1; $j -lt $t.Count - 1; $j += 2) { if ($t[$j] -eq 'lumps') { $f['lumps'] = ($t[($j + 1)..($t.Count - 1)] -join ' '); break }; $f[$t[$j]] = $t[$j + 1] }; $f }
function Pass-Fields([string]$line) { $f = [ordered]@{}; $t = $line -split ' '; for ($j = 6; $j -lt $t.Count - 1; $j += 2) { $f[$t[$j]] = $t[$j + 1] }; $f }
function Lumps-At($hashLines, [string]$tick) { $h = @($hashLines | Where-Object { $_ -match "^HASH tick $tick " } | Select-Object -First 1); if ($h.Count -and $h[0] -match 'lumps (.*)$') { $Matches[1] } else { '(no HASH line for that tick)' } }
function Compare-Runs([string[]]$files, [bool]$passes) {
    $pass = @(); $hash = @(); $ends = @()
    foreach ($f in $files) {
        $all = [System.IO.File]::ReadAllLines($f)
        $pass += , @($all | Where-Object { $_ -match '^PASS ' }); $hash += , @($all | Where-Object { $_ -match '^HASH ' })
        $lg = @($all | Where-Object { $_ -match '^league ' } | Select-Object -First 1)
        $ends += $(if ($lg.Count) { $fl = @{}; foreach ($tok in ($lg[0] -split ' ')) { if ($tok -match '^([^=]+)=(.*)$' -and -not $fl.ContainsKey($Matches[1])) { $fl[$Matches[1]] = $Matches[2] } }; "how=$($fl['how']) ended=$($fl['ended']) secs=$($fl['secs']) alive=$($fl['alive']) killed=$($fl['killed']) origin=$($fl['origin'])" } else { '(no league line)' })
    }
    $out = @("league end lines: r1 $($ends[0]) | r2 $($ends[1]) | r3 $($ends[2])", "HASH lines per run $(($hash | ForEach-Object { $_.Count }) -join '/')$(if ($passes) { "; PASS lines per run $(($pass | ForEach-Object { $_.Count }) -join '/')" })")
    $first = $null; $firstPass = $null; $lumpEver = @($hash[0] | Where-Object { $_ -match 'lumps \[.*Some' }).Count -gt 0
    foreach ($pr in @(@(0, 1), @(0, 2), @(1, 2))) {
        $name = "r$($pr[0] + 1) vs r$($pr[1] + 1)"
        $a = $hash[$pr[0]]; $b = $hash[$pr[1]]; $n = [Math]::Min($a.Count, $b.Count); $i = -1
        for ($k = 0; $k -lt $n; $k++) { if ($a[$k] -ne $b[$k]) { $i = $k; break } }
        if ($i -lt 0) { $out += "$name HASH: identical over $n lines$(if ($a.Count -ne $b.Count) { " (counts $($a.Count) vs $($b.Count))" })" }
        else {
            $fa = Hash-Fields $a[$i]; $fb = Hash-Fields $b[$i]
            $bufs = @($fa.Keys | Where-Object { $_ -notin 'tick', 'done' -and "$($fa[$_])" -ne "$($fb[$_])" })
            $lumpBefore = @($a[0..([Math]::Max(0, $i - 1))] | Where-Object { $_ -match 'lumps \[.*Some' }).Count -gt 0
            $out += "$name HASH: first differ at line $($i + 1), tick $($fa['tick']); buffers $($bufs -join ','); lumps r$($pr[0] + 1) $($fa['lumps']) vs r$($pr[1] + 1) $($fb['lumps']); a lump live before: $lumpBefore"
            if ($null -eq $first -or [int]$fa['tick'] -lt [int]$first.Tick) { $first = [pscustomobject]@{ Tick = $fa['tick']; Pair = $name; Bufs = ($bufs -join ','); LumpBefore = $lumpBefore } }
        }
        if ($passes) {
            $pa = $pass[$pr[0]]; $pb = $pass[$pr[1]]; $pn = [Math]::Min($pa.Count, $pb.Count); $pi = -1
            for ($k = 0; $k -lt $pn; $k++) { if ($pa[$k] -ne $pb[$k]) { $pi = $k; break } }
            if ($pi -lt 0) { $out += "$name PASS: identical over $pn lines$(if ($pa.Count -ne $pb.Count) { " (counts $($pa.Count) vs $($pb.Count))" })"; continue }
            $ta = $pa[$pi] -split ' '; $ga = Pass-Fields $pa[$pi]; $gb = Pass-Fields $pb[$pi]
            $pbufs = @(@($ga.Keys) + @($gb.Keys) | Select-Object -Unique | Where-Object { "$($ga[$_])" -ne "$($gb[$_])" })
            $out += "$name PASS: first differing line $($pi + 1): tick $($ta[2]) q $($ta[4]) pass $($ta[5]); buffers $($pbufs -join ',')"
            $out += "   before (r$($pr[0] + 1)): $(if ($pi -gt 0) { $pa[$pi - 1] } else { '(none)' })$(if ($pi -gt 0 -and $pa[$pi - 1] -ne $pb[$pi - 1]) { ' [NOT identical in the other run]' } elseif ($pi -gt 0) { ' [identical in both]' })"
            $out += "   r$($pr[0] + 1): $($pa[$pi])"; $out += "   r$($pr[1] + 1): $($pb[$pi])"
            $out += "   lumps at tick $($ta[2]) (HASH): r$($pr[0] + 1) $(Lumps-At $hash[$pr[0]] $ta[2]) ; r$($pr[1] + 1) $(Lumps-At $hash[$pr[1]] $ta[2])"
            if ($null -eq $firstPass -or $pi -lt $firstPass.Index) { $firstPass = [pscustomobject]@{ Index = $pi; Pair = $name; Tick = $ta[2]; Q = $ta[4]; Pass = $ta[5]; Bufs = ($pbufs -join ',') } }
        }
    }
    $secs = 0.0; foreach ($e in $ends) { if ($e -match 'secs=([\d.]+)') { $secs = [Math]::Max($secs, [double]$Matches[1]) } }
    return [pscustomobject]@{ Lines = $out; First = $first; FirstPass = $firstPass; Secs = $secs; LumpEver = $lumpEver }
}

$report = @(); $verdict = ''
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Mile "holds set; waiting for an idle PC"
    while (@(Games | Where-Object { $_.ExecutablePath -notlike 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 10 }
    foreach ($g in '6:2:240:hard', '5:1:240:fair') {
        Mile "league=$g x3 at once, LARDER_HASH=1"
        $r = Run-Three $g ''
        $c = Compare-Runs $r.Files $false
        $res = if ($c.First) { "DRIFTS, earliest split tick $($c.First.Tick) ($($c.First.Pair)), buffers $($c.First.Bufs)" } else { 'REPEATS (HASH lines identical over the whole game)' }
        $report += "## league=$g (wall $($r.Wall) s; a lump ever live in r1: $($c.LumpEver)): $res"
        $report += $c.Lines
        foreach ($l in $c.Lines) { Mile "$g $($l.Substring(0, [Math]::Min(700, $l.Length)))" }
        $verdict += "$g $res; "
        if ($c.First) { break }
    }
} finally {
    foreach ($e in 'LARDER_HASH', 'LARDER_HASH_PASSES') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
    Mile "holds released"
}
@("# repeat check for the race fix (#1209) at $head, 3 runs at once, default plan, LARDER_HASH=1, on the 1070; $verdict") + $report | Set-Content "$x\diff.txt" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $rp = "$gitDir\reports\2026-12-05\repeat-fix-1209"; New-Item -ItemType Directory -Force $rp | Out-Null
    Get-ChildItem $x -File | Where-Object { $_.Name -match '\.(txt|ps1)$' } | ForEach-Object { Copy-Item $_.FullName $rp -Force }
    git -C $gitDir add reports 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Repeat check for the race fix (#1209) at $head from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- reports/2026-12-05/repeat-fix-1209).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Copy-Item $exe "$x\larder-world.exe" -Force -ErrorAction SilentlyContinue
Remove-Item "$dir\target" -Recurse -Force -ErrorAction SilentlyContinue
Mile "DONE: $verdict pushed reports/2026-12-05/repeat-fix-1209/, commit $commit; deleted $dir\target (exe kept in $x); D: free $([math]::Round((Get-PSDrive D).Free / 1GB, 1)) GB"
