# One-off (2026-12-05): two-stage pass probe, after raid1 (raid1.ps1, PID 20780) ends. No code changes, no build: the exe kept from
# the pass probe (8066e4bb2, main plus LARDER_HASH_PASSES; D:\slime-perf-out\pass-probe\larder-world.exe), run from its checkout
# D:\slime-t-8066e4bb2. Under our holds.
# Stage A: each game x3 at once with LARDER_HASH=1 only; diff the HASH lines; stop at the first that drifts:
#   6:2:240:hard, 5:1:240:fair, 6:3:240:fair, 5:3:240:safe.  (A game that ends before 150 s and repeats is noted and passed.)
# Stage B: the first drifting game x3 at once with LARDER_HASH=1 and LARDER_HASH_PASSES=(T-250):(T+250), T = stage A's earliest
# split tick; diff the PASS lines (first differing tick, q, pass, buffers; the line before; both lines; lumps at that tick).
# Pushes to curve-out reports/2026-12-05/pass-probe-2/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\pass-probe-2'; $dir = 'D:\slime-t-8066e4bb2'; $exe = 'D:\slime-perf-out\pass-probe\larder-world.exe'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) pass-probe-2: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\probe2.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
foreach ($e in 'LARDER_HASH', 'LARDER_HASH_PASSES') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }
Mile "waiting for raid1 (PID 20780) to end"
while (Get-Process -Id 20780 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
$head = (git -C $dir rev-parse --short=9 HEAD).Trim()
if ($head -ne '8066e4bb2' -or -not (Test-Path $exe)) { Mile "DONE: $dir is at $head or the kept exe is missing; nothing run"; exit 1 }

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
    $drift = $null
    foreach ($g in '6:2:240:hard', '5:1:240:fair', '6:3:240:fair', '5:3:240:safe') {
        Mile "stage A: league=$g x3 at once, LARDER_HASH=1"
        $r = Run-Three $g ''
        $c = Compare-Runs $r.Files $false
        $report += "## stage A league=$g (wall $($r.Wall) s; a lump ever live in r1: $($c.LumpEver)): $(if ($c.First) { "DRIFTS, earliest split tick $($c.First.Tick) ($($c.First.Pair))" } else { 'REPEATS' })$(if ($c.Secs -lt 150) { "; ended before 150 s (max secs $($c.Secs))" })"
        $report += $c.Lines
        foreach ($l in $c.Lines) { Mile "A $g $($l.Substring(0, [Math]::Min(700, $l.Length)))" }
        if ($c.First) { $drift = [pscustomobject]@{ Game = $g; T = [int]$c.First.Tick; First = $c.First }; break }
        if ($c.Secs -lt 150) { Mile "A $g ended before 150 s; moving on" }
    }
    if (-not $drift) { $verdict = 'stage A: none of the 4 games drifted; stage B not run' }
    else {
        $w = "$([Math]::Max(1, $drift.T - 250)):$($drift.T + 250)"
        Mile "stage B: league=$($drift.Game) x3 at once, LARDER_HASH=1 LARDER_HASH_PASSES=$w (T=$($drift.T))"
        $r = Run-Three $drift.Game $w
        $c = Compare-Runs $r.Files $true
        $report += "## stage B league=$($drift.Game) LARDER_HASH_PASSES=$w (wall $($r.Wall) s): $(if ($c.FirstPass) { "PASS lines part: tick $($c.FirstPass.Tick) q $($c.FirstPass.Q) pass $($c.FirstPass.Pass) ($($c.FirstPass.Pair)), buffers $($c.FirstPass.Bufs)" } else { 'PASS lines identical' }); HASH $(if ($c.First) { "first split tick $($c.First.Tick)" } else { 'identical' })"
        $report += $c.Lines
        foreach ($l in $c.Lines) { Mile "B $($l.Substring(0, [Math]::Min(700, $l.Length)))" }
        $verdict = "stage A: $($drift.Game) drifts at tick $($drift.T) ($($drift.First.Bufs)); stage B (window $w): " + $(if ($c.FirstPass) { "first differing PASS at tick $($c.FirstPass.Tick) q $($c.FirstPass.Q) pass $($c.FirstPass.Pass), buffers $($c.FirstPass.Bufs)" } elseif ($c.First) { "PASS lines identical in the window, but HASH lines split at tick $($c.First.Tick)" } else { 'REPEATS (PASS and HASH identical): running a pass at a time hides the race' })
    }
} finally {
    foreach ($e in 'LARDER_HASH', 'LARDER_HASH_PASSES') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
    Mile "holds released"
}
@("# pass probe 2 at $head (main plus LARDER_HASH_PASSES; exe kept from the pass probe), 3 runs at once, default plan, on the 1070; $verdict") + $report | Set-Content "$x\diff.txt" -Encoding utf8
$commit = 'FAILED'; $gz = @()
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $rp = "$gitDir\reports\2026-12-05\pass-probe-2"; New-Item -ItemType Directory -Force $rp | Out-Null; $gz = @()
    foreach ($f in Get-ChildItem $x -File | Where-Object { $_.Name -match '\.(txt|ps1)$' }) {
        if ($f.Length -gt 50MB) {
            $inS = [System.IO.File]::OpenRead($f.FullName); $outS = [System.IO.File]::Create("$rp\$($f.Name).gz")
            $gzs = New-Object System.IO.Compression.GZipStream($outS, [System.IO.Compression.CompressionMode]::Compress); $inS.CopyTo($gzs); $gzs.Close(); $outS.Close(); $inS.Close()
            $gz += "$($f.Name) ($([math]::Round($f.Length / 1MB, 1)) MB -> $([math]::Round((Get-Item "$rp\$($f.Name).gz").Length / 1MB, 1)) MB)"
        } else { Copy-Item $f.FullName $rp -Force }
    }
    git -C $gitDir add reports 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Pass probe 2 at $head (stage A HASH, stage B LARDER_HASH_PASSES) from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir rev-parse --short=8 HEAD).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: $verdict; pushed reports/2026-12-05/pass-probe-2/, commit $commit; gzipped: $(if ($gz.Count) { $gz -join '; ' } else { 'none' })"
