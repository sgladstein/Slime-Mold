# One-off (2026-12-04): bisect where the 1070 drift came back. After the films job (films.ps1, PID 3196) ends. No code changes.
# Test for one commit: build it in its own clone of D:\slime-moves5 (D:\slime-t-<sha9>; reused if already built at that commit),
# then run `larder-world league=5:1:180:hard` three times at once (default plan, LARDER_HASH=1), each run's whole output to its own
# file. REPEATS if the three HASH sequences are identical up to the shortest run's last tick; DRIFTS if any two differ (first
# differing tick, the buffers that differ there, whether a lump was live before it). If it repeats and no lump ever appeared, also
# run league=5:3:180:hard x3 and judge on both. Order: control fd9d0ffa0 (must repeat, else stop), a139263e7 (must drift, else
# stop), then binary search over the first-parent merges between them for the first that drifts. Under our holds throughout.
# Pushes everything to curve-out reports/2026-12-04/drift-bisect/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\drift-bisect'; $src = 'D:\slime-moves5'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) drift-bisect: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\bisect.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
Remove-Item Env:\LARDER_HASH -ErrorAction SilentlyContinue
Mile "waiting for the films job (PID 3196) to end"
while (Get-Process -Id 3196 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
git -C $src fetch --quiet origin main 2>&1 | Out-Null

function Build-At([string]$c) {
    $full = (git -C $src rev-parse "$c^{commit}" 2>$null); if (-not $full) { return $null }
    $s9 = $full.Trim().Substring(0, 9); $dir = "D:\slime-t-$s9"
    if (-not (Test-Path "$dir\.git")) { git clone --quiet --no-checkout $src $dir 2>&1 | Out-Null; git -C $dir remote set-url origin https://github.com/sgladstein/Slime-Mold }
    git -C $dir checkout --quiet --detach $s9 2>&1 | Out-Null
    $bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $dir -WindowStyle Hidden -RedirectStandardOutput "$x\build-$s9.out" -RedirectStandardError "$x\build-$s9.err" -PassThru
    try { $bp.PriorityClass = 'BelowNormal' } catch {}
    $null = $bp.Handle; $bp.WaitForExit()
    $head = (git -C $dir rev-parse --short=9 HEAD).Trim()
    if ($bp.ExitCode -ne 0 -or $head -ne $s9 -or -not (Test-Path "$dir\target\release\larder-world.exe")) { Mile "build of $c in $dir failed (rc $($bp.ExitCode), head $head)"; return $null }
    return $dir
}
function Hash-Of([string]$file) { @(Get-Content $file | Where-Object { $_ -match '^HASH ' }) }
function Fields([string]$line) { $f = [ordered]@{}; $t = $line -split ' '; for ($j = 1; $j -lt $t.Count - 1; $j += 2) { if ($t[$j] -eq 'lumps') { $f['lumps'] = ($t[($j + 1)..($t.Count - 1)] -join ' '); break }; $f[$t[$j]] = $t[$j + 1] }; $f }
function Run-Three([string]$dir, [string]$s9, [string]$game) {
    $tag = $game -replace ':', '-'; $out = "$x\$s9"; New-Item -ItemType Directory -Force $out | Out-Null
    while (OwnerPlaying) { Start-Sleep -Seconds 30 }
    $env:LARDER_HASH = '1'
    $procs = @()
    try { foreach ($n in 1, 2, 3) { $procs += Start-Process "$dir\target\release\larder-world.exe" -ArgumentList "league=$game" -WorkingDirectory $dir -WindowStyle Hidden -RedirectStandardOutput "$out\$tag-r$n.stdout" -RedirectStandardError "$out\$tag-r$n.stderr" -PassThru } }
    finally { Remove-Item Env:\LARDER_HASH -ErrorAction SilentlyContinue }
    foreach ($p in $procs) { $null = $p.Handle }
    foreach ($p in $procs) { $p.WaitForExit() }
    $seqs = @()
    foreach ($n in 1, 2, 3) {
        $f = "$out\$tag-r$n.txt"
        $sw = New-Object System.IO.StreamWriter($f, $false, (New-Object System.Text.UTF8Encoding($false)))
        $sw.WriteLine("run $s9 $game r$n : $dir\target\release\larder-world.exe league=$game ; env LARDER_HASH=1 ; 3 runs at once ; exit $($procs[$n - 1].ExitCode)"); $sw.WriteLine('--- stdout ---')
        foreach ($ln in [System.IO.File]::ReadLines("$out\$tag-r$n.stdout")) { $sw.WriteLine($ln) }
        $sw.WriteLine('--- stderr ---'); foreach ($ln in [System.IO.File]::ReadLines("$out\$tag-r$n.stderr")) { $sw.WriteLine($ln) }; $sw.Close()
        Remove-Item "$out\$tag-r$n.stdout", "$out\$tag-r$n.stderr" -ErrorAction SilentlyContinue
        $seqs += , (Hash-Of $f)
    }
    $minLen = ($seqs | ForEach-Object { $_.Count } | Measure-Object -Minimum).Minimum
    $first = -1
    for ($i = 0; $i -lt $minLen; $i++) { if ($seqs[0][$i] -ne $seqs[1][$i] -or $seqs[0][$i] -ne $seqs[2][$i]) { $first = $i; break } }
    $lumpEver = @($seqs[0] | Where-Object { $_ -match 'lumps \[.*Some' }).Count -gt 0
    $ends = ($seqs | ForEach-Object { $_.Count }) -join '/'
    if ($first -lt 0) { return [pscustomobject]@{ Drifts = $false; Text = "$game REPEATS: 3 runs identical over $minLen HASH lines (runs $ends lines); lump ever live: $lumpEver"; LumpEver = $lumpEver } }
    $pairs = @(@(0, 1), @(0, 2), @(1, 2)) | Where-Object { $seqs[$_[0]][$first] -ne $seqs[$_[1]][$first] } | Select-Object -First 1
    $fa = Fields $seqs[$pairs[0]][$first]; $fb = Fields $seqs[$pairs[1]][$first]
    $bufs = @($fa.Keys | Where-Object { $_ -notin 'tick', 'done' -and $fa[$_] -ne $fb[$_] })
    $lumpBefore = @($seqs[0][0..([Math]::Max(0, $first - 1))] | Where-Object { $_ -match 'lumps \[.*Some' }).Count -gt 0
    $tick = $fa['tick']
    $groups = (@(0, 1, 2) | Group-Object { $seqs[$_][$first] } | ForEach-Object { '{' + (($_.Group | ForEach-Object { "r$($_ + 1)" }) -join ',') + '}' }) -join ' '
    return [pscustomobject]@{ Drifts = $true; Text = "$game DRIFTS: first differing HASH line $($first + 1) (tick $tick); runs split $groups; differing there: $($bufs -join ','); lumps at that tick r$($pairs[0] + 1) '$($fa['lumps'])' vs r$($pairs[1] + 1) '$($fb['lumps'])'; a lump live before it: $lumpBefore (runs $ends lines)"; LumpEver = $lumpEver }
}
$results = [ordered]@{}
function Test-Commit([string]$c) {
    if ($results.Contains($c)) { return $results[$c].Drifts }
    $dir = Build-At $c; if (-not $dir) { $results[$c] = [pscustomobject]@{ Drifts = $null; Text = 'build failed' }; return $null }
    $s9 = (Split-Path $dir -Leaf).Substring(8)
    $subj = (git -C $dir log -1 --format='%s').Trim()
    $r1 = Run-Three $dir $s9 '5:1:180:hard'
    $text = $r1.Text; $drifts = $r1.Drifts
    if (-not $drifts -and -not $r1.LumpEver) { $r2 = Run-Three $dir $s9 '5:3:180:hard'; $text += " || " + $r2.Text; $drifts = $r2.Drifts }
    $results[$c] = [pscustomobject]@{ Drifts = $drifts; Text = $text }
    Mile "$s9 ($subj): $(if ($drifts) { 'DRIFTS' } else { 'REPEATS' }) -- $text"
    # Disk care (coordinator, 12-04): keep the exe beside the outputs, delete the clone's target folder, stop under 10 GB free on D:.
    New-Item -ItemType Directory -Force "$x\$s9" | Out-Null
    Copy-Item "$dir\target\release\larder-world.exe" "$x\$s9\larder-world.exe" -Force -ErrorAction SilentlyContinue
    Remove-Item "$dir\target" -Recurse -Force -ErrorAction SilentlyContinue
    $freeGB = [math]::Round((Get-PSDrive D).Free / 1GB, 1)
    Mile "$s9 cleanup: deleted $dir\target (exe kept in $x\$s9); D: free $freeGB GB"
    if ($freeGB -lt 10) { $script:diskStop = "D: has only $freeGB GB free after testing $s9"; Mile "STOP: $($script:diskStop)"; return $null }
    return $drifts
}
$list = @('e72d48e18', 'cddaf9a9c', 'e74177c2a', 'c59399e0c', '4e6e137b9', '318150048', '69174a1b9', 'f521d9825', 'aee0add68', 'c70e8c575', 'fa39d0a6f', '2cafcafc0', '96ac2d650', '7863b8f1c', '59de914fc', '52f63addb', '87f7402b1', '61354a6cc', 'e9740b887', '37fca5014', 'a139263e7')
$verdict = ''
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Mile "holds set; waiting for an idle PC"
    while (@(Games | Where-Object { $_.ExecutablePath -notlike 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 10 }
    $c0 = Test-Commit 'fd9d0ffa0'
    if ($c0 -ne $false) { $verdict = "STOPPED: the control fd9d0ffa0 $(if ($c0) { 'drifts' } else { 'could not be tested' })" }
    else {
        $cN = Test-Commit 'a139263e7'
        if ($cN -ne $true) { $verdict = "STOPPED: a139263e7 $(if ($cN -eq $false) { 'repeats with this test' } else { 'could not be tested' })" }
        else {
            $lo = -1; $hi = $list.Count - 1   # list[lo] repeats (lo=-1 is fd9d0ffa0), list[hi] drifts
            while ($hi - $lo -gt 1) {
                $mid = [int][math]::Floor(($lo + $hi) / 2)
                $d = Test-Commit $list[$mid]
                if ($null -eq $d) { $verdict = "STOPPED: $($list[$mid]) could not be tested"; break }
                if ($d) { $hi = $mid } else { $lo = $mid }
            }
            if (-not $verdict) { $parent = if ($lo -ge 0) { $list[$lo] } else { 'fd9d0ffa0' }; $verdict = "first drifting merge: $($list[$hi]) ($(git -C $src log -1 --format='%s' $list[$hi])); its first-parent predecessor $parent repeats" }
        }
    }
} finally {
    Remove-Item Env:\LARDER_HASH -ErrorAction SilentlyContinue
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
    Mile "holds released"
}
if ($script:diskStop) { $verdict = "STOPPED: $($script:diskStop) (results so far kept); was: $verdict" }
$sum = @("# drift bisect on the 1070 (league=5:1:180:hard x3 at once, LARDER_HASH=1, default plan; 5:3:180:hard x3 too where 5:1 repeats with no lump); $verdict") + @($results.Keys | ForEach-Object { "$_ : $(if ($results[$_].Drifts) { 'DRIFTS' } elseif ($results[$_].Drifts -eq $false) { 'REPEATS' } else { 'untested' }) -- $($results[$_].Text)" })
$sum | Set-Content "$x\summary.txt" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $rp = "$gitDir\reports\2026-12-04\drift-bisect"; New-Item -ItemType Directory -Force $rp | Out-Null
    Copy-Item "$x\summary.txt", "$x\bisect.ps1" $rp -Force
    foreach ($d in Get-ChildItem $x -Directory) { New-Item -ItemType Directory -Force "$rp\$($d.Name)" | Out-Null; Copy-Item "$($d.FullName)\*.txt" "$rp\$($d.Name)" -Force }
    git -C $gitDir add reports 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Drift bisect on the 1070 (5:1:180:hard x3, LARDER_HASH=1) from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir rev-parse --short=8 HEAD).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: $verdict; pushed reports/2026-12-04/drift-bisect/, commit $commit"
