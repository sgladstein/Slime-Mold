# One-off (2026-12-04): pass-level repeat probe for the 1070 drift. No code changes. In a fresh clone of D:\slime-moves5
# (D:\slime-t-8066e4bb2): fetch claude/project-thread-8iu6no, check out 8066e4bb2 (main plus the LARDER_HASH_PASSES probe), build
# larder-world. Under our holds: run `league=5:1:180:hard` three times at once (default plan) with LARDER_HASH=1 and
# LARDER_HASH_PASSES=1450:1900, each run's whole output in its own file. Diff the PASS lines between each pair of runs: first
# differing line (tick, q, pass name, differing buffers), the PASS line before it, both runs' lines, the HASH lumps at that tick.
# If all PASS lines match through 1900 but the HASH lines part later, rerun with LARDER_HASH_PASSES=1000:2700. Pushes to curve-out
# reports/2026-12-04/pass-probe/ (any file over 50 MB gzipped), then deletes the clone's target folder.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\pass-probe'; $src = 'D:\slime-moves5'; $dir = 'D:\slime-t-8066e4bb2'; $want = '8066e4bb2'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) pass-probe: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\pass.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
foreach ($e in 'LARDER_HASH', 'LARDER_HASH_PASSES') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }

# Build.
if (-not (Test-Path "$dir\.git")) { git clone --quiet --no-checkout $src $dir 2>&1 | Out-Null; git -C $dir remote set-url origin https://github.com/sgladstein/Slime-Mold }
git -C $dir fetch --quiet origin '+refs/heads/claude/project-thread-8iu6no:refs/remotes/origin/claude/project-thread-8iu6no' 2>&1 | ForEach-Object { Mile "fetch: $_" }
git -C $dir checkout --quiet --detach $want 2>&1 | ForEach-Object { Mile "checkout: $_" }
$head = (git -C $dir rev-parse --short=9 HEAD).Trim()
git -C $dir merge-base --is-ancestor $want origin/claude/project-thread-8iu6no 2>$null; $onBranch = ($LASTEXITCODE -eq 0)
$bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $dir -WindowStyle Hidden -RedirectStandardOutput "$x\build.out" -RedirectStandardError "$x\build.err" -PassThru
try { $bp.PriorityClass = 'BelowNormal' } catch {}
$null = $bp.Handle; $bp.WaitForExit()
$exe = "$dir\target\release\larder-world.exe"
Mile "SHA=$head ($(git -C $dir log -1 --format='%s')), on the branch: $onBranch; build rc $($bp.ExitCode); $(Get-Content "$x\build.err" -Tail 1)"
if ($head -ne $want -or $bp.ExitCode -ne 0 -or -not (Test-Path $exe)) { Mile "DONE: wrong commit or build failed; nothing run"; exit 1 }

function Run-Three([string]$window) {
    $tag = "5-1-180-hard-p$($window -replace ':', '-')"
    while (OwnerPlaying) { Start-Sleep -Seconds 30 }
    $env:LARDER_HASH = '1'; $env:LARDER_HASH_PASSES = $window
    $procs = @()
    try { foreach ($n in 1, 2, 3) { $procs += Start-Process $exe -ArgumentList 'league=5:1:180:hard' -WorkingDirectory $dir -WindowStyle Hidden -RedirectStandardOutput "$x\$tag-r$n.stdout" -RedirectStandardError "$x\$tag-r$n.stderr" -PassThru } }
    finally { foreach ($e in 'LARDER_HASH', 'LARDER_HASH_PASSES') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue } }
    foreach ($p in $procs) { $null = $p.Handle }
    foreach ($p in $procs) { $p.WaitForExit() }
    $files = @()
    foreach ($n in 1, 2, 3) {
        $f = "$x\$tag-r$n.txt"; $files += $f
        $sw = New-Object System.IO.StreamWriter($f, $false, (New-Object System.Text.UTF8Encoding($false)))
        $sw.WriteLine("run r$n at $head : $exe league=5:1:180:hard ; env LARDER_HASH=1 LARDER_HASH_PASSES=$window ; 3 runs at once ; exit $($procs[$n - 1].ExitCode)"); $sw.WriteLine('--- stdout ---')
        foreach ($ln in [System.IO.File]::ReadLines("$x\$tag-r$n.stdout")) { $sw.WriteLine($ln) }
        $sw.WriteLine('--- stderr ---'); foreach ($ln in [System.IO.File]::ReadLines("$x\$tag-r$n.stderr")) { $sw.WriteLine($ln) }; $sw.Close()
        Remove-Item "$x\$tag-r$n.stdout", "$x\$tag-r$n.stderr" -ErrorAction SilentlyContinue
    }
    return , $files
}
# "PASS tick N q I name k v k v ..." -> ordered key/value pairs after the name.
function Pass-Fields([string]$line) { $f = [ordered]@{}; $t = $line -split ' '; for ($j = 6; $j -lt $t.Count - 1; $j += 2) { $f[$t[$j]] = $t[$j + 1] }; $f }
function Compare-Runs([string[]]$files, [string]$window) {
    $pass = @(); $hash = @()
    foreach ($f in $files) { $all = [System.IO.File]::ReadAllLines($f); $pass += , @($all | Where-Object { $_ -match '^PASS ' }); $hash += , @($all | Where-Object { $_ -match '^HASH ' }) }
    $out = @("## window $window : PASS lines per run $(($pass | ForEach-Object { $_.Count }) -join '/'), HASH lines per run $(($hash | ForEach-Object { $_.Count }) -join '/')")
    $firstAny = $null; $hashFirst = $null
    foreach ($pr in @(@(0, 1), @(0, 2), @(1, 2))) {
        $a = $pass[$pr[0]]; $b = $pass[$pr[1]]; $n = [Math]::Min($a.Count, $b.Count); $i = -1
        for ($k = 0; $k -lt $n; $k++) { if ($a[$k] -ne $b[$k]) { $i = $k; break } }
        $name = "r$($pr[0] + 1) vs r$($pr[1] + 1)"
        # HASH lines too, for the "part later" check.
        $ha = $hash[$pr[0]]; $hb = $hash[$pr[1]]; $hn = [Math]::Min($ha.Count, $hb.Count); $hi = -1
        for ($k = 0; $k -lt $hn; $k++) { if ($ha[$k] -ne $hb[$k]) { $hi = $k; break } }
        $hTick = if ($hi -ge 0) { ($ha[$hi] -split ' ')[2] } else { $null }
        if ($null -ne $hTick -and ($null -eq $hashFirst -or [int]$hTick -lt [int]$hashFirst)) { $hashFirst = $hTick }
        if ($i -lt 0) { $out += "$name : PASS lines identical over $n lines$(if ($a.Count -ne $b.Count) { " (counts differ: $($a.Count) vs $($b.Count))" }); HASH lines $(if ($hi -lt 0) { "identical over $hn lines" } else { "first differ at tick $hTick" })"; continue }
        $ta = $a[$i] -split ' '; $fa = Pass-Fields $a[$i]; $fb = Pass-Fields $b[$i]
        $bufs = @(@($fa.Keys) + @($fb.Keys) | Select-Object -Unique | Where-Object { "$($fa[$_])" -ne "$($fb[$_])" })
        $hl = @($hash[$pr[0]] | Where-Object { $_ -match "^HASH tick $($ta[2]) " } | Select-Object -First 1)
        $lumps = if ($hl.Count -and $hl[0] -match 'lumps (.*)$') { $Matches[1] } else { '(no HASH line for that tick)' }
        $hlb = @($hash[$pr[1]] | Where-Object { $_ -match "^HASH tick $($ta[2]) " } | Select-Object -First 1)
        $lumpsB = if ($hlb.Count -and $hlb[0] -match 'lumps (.*)$') { $Matches[1] } else { '(no HASH line for that tick)' }
        $out += "$name : first differing PASS line $($i + 1): tick $($ta[2]) q $($ta[4]) pass $($ta[5]); buffers differing: $($bufs -join ','); HASH lines first differ at tick $hTick"
        $out += "   before (both): $(if ($i -gt 0) { $a[$i - 1] } else { '(none)' })$(if ($i -gt 0 -and $a[$i - 1] -ne $b[$i - 1]) { ' [NOT identical]' })"
        $out += "   r$($pr[0] + 1): $($a[$i])"; $out += "   r$($pr[1] + 1): $($b[$i])"
        $out += "   lumps at tick $($ta[2]) (HASH): r$($pr[0] + 1) $lumps ; r$($pr[1] + 1) $lumpsB"
        if ($null -eq $firstAny -or $i -lt $firstAny.Index) { $firstAny = [pscustomobject]@{ Index = $i; Pair = $name; Tick = $ta[2]; Q = $ta[4]; Pass = $ta[5]; Bufs = ($bufs -join ',') } }
    }
    return [pscustomobject]@{ Lines = $out; First = $firstAny; HashFirst = $hashFirst }
}

$report = @("# pass probe at $head (claude/project-thread-8iu6no, main plus LARDER_HASH_PASSES), league=5:1:180:hard x3 at once, default plan, LARDER_HASH=1, on the 1070")
$verdict = ''
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Mile "holds set; waiting for an idle PC"
    while (@(Games | Where-Object { $_.ExecutablePath -notlike 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 10 }
    foreach ($w in '1450:1900', '1000:2700') {
        Mile "running 3 at once with LARDER_HASH_PASSES=$w"
        $files = Run-Three $w
        $c = Compare-Runs $files $w
        $report += $c.Lines
        foreach ($l in $c.Lines) { Mile $l.Substring(0, [Math]::Min(900, $l.Length)) }
        if ($c.First) { $verdict = "window ${w}: first differing PASS line at tick $($c.First.Tick) q $($c.First.Q) pass $($c.First.Pass) ($($c.First.Pair)); buffers $($c.First.Bufs)"; break }
        if ($w -eq '1450:1900' -and $c.HashFirst -and [int]$c.HashFirst -gt 1900) { Mile "PASS lines match through 1900 but HASH lines part at tick $($c.HashFirst); rerunning with 1000:2700"; continue }
        $verdict = "window ${w}: all PASS lines match; HASH lines $(if ($c.HashFirst) { "first part at tick $($c.HashFirst)" } else { 'identical' })"; break
    }
} finally {
    foreach ($e in 'LARDER_HASH', 'LARDER_HASH_PASSES') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
    Mile "holds released"
}
$report[0] += "; $verdict"
$report | Set-Content "$x\diff.txt" -Encoding utf8
# Push.
$commit = 'FAILED'; $gz = @()
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $rp = "$gitDir\reports\2026-12-04\pass-probe"; New-Item -ItemType Directory -Force $rp | Out-Null; $gz = @()
    foreach ($f in Get-ChildItem $x -File | Where-Object { $_.Name -match '\.(txt|ps1)$' }) {
        if ($f.Length -gt 50MB) {
            $inS = [System.IO.File]::OpenRead($f.FullName); $outS = [System.IO.File]::Create("$rp\$($f.Name).gz")
            $g = New-Object System.IO.Compression.GZipStream($outS, [System.IO.Compression.CompressionMode]::Compress); $inS.CopyTo($g); $g.Close(); $outS.Close(); $inS.Close()
            $gz += "$($f.Name) ($([math]::Round($f.Length / 1MB, 1)) MB -> $([math]::Round((Get-Item "$rp\$($f.Name).gz").Length / 1MB, 1)) MB)"
        } else { Copy-Item $f.FullName $rp -Force }
    }
    git -C $gitDir add reports 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Pass probe at $head (5:1:180:hard x3, LARDER_HASH_PASSES) from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir rev-parse --short=8 HEAD).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Copy-Item $exe "$x\larder-world.exe" -Force -ErrorAction SilentlyContinue
Remove-Item "$dir\target" -Recurse -Force -ErrorAction SilentlyContinue
Mile "DONE: $verdict; pushed reports/2026-12-04/pass-probe/, commit $commit; gzipped: $(if ($gz.Count) { $gz -join '; ' } else { 'none' }); deleted $dir\target (exe kept in $x); D: free $([math]::Round((Get-PSDrive D).Free / 1GB, 1)) GB"
