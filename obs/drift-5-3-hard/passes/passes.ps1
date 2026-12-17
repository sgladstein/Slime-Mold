# One-off (2026-12-16): f3, the pass-level drift probe for Slime fights (coordinator relay, 12-16 21:07Z). f2's exe (d275fa9ed) and game,
# main 5:3 Hard, two runs one at a time, with LARDER_HASH=1 LARDER_HASH_PASSES=780:900 LARDER_HASH_BUFS=news,walkers,energy,spec
# LARDER_HASH_CHUNK=65536. Compares the HASH and PASS lines in order. A pair that parts outside the window: the window moves to
# 60 ticks either side of that tick for the next pair, 2 pairs at most. Pushes HASHMAP and the lines within 5 ticks of the split.
$ErrorActionPreference = "Continue"
# arms-swarmer2 (12-16 23:34Z), then g4 (23:28Z), run first, between h2 and f3.
powershell -ExecutionPolicy Bypass -File 'D:\slime-arms2-out\arms.ps1' | Out-Null
powershell -ExecutionPolicy Bypass -File 'D:\slime-perf-out\frame-night\part-g4.ps1' | Out-Null
powershell -ExecutionPolicy Bypass -File 'D:\slime-perf-out\frame-night\part-g5.ps1' | Out-Null   # g5 (12-16 23:39Z)
$x = 'D:\slime-drift\passes'; $Tree = 'D:\slime-f2-tree'; $exe = 'D:\slime-drift\chunks\lw-f2.exe'; $sha9 = 'd275fa9ed'
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) drift-passes: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\passes.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
function Short($l) { (@('how', 'won', 'secs', 'alive', 'killed', 'mould') | ForEach-Object { if ($l -match " $_=(\S+)") { "$_=$($Matches[1])" } }) -join ' ' }
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInF3 { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return 0; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
foreach ($e in 'STRAT_DBG', 'LARDER_HASH', 'LARDER_HASH_PASSES', 'LARDER_HASH_BUFS', 'LARDER_HASH_CHUNK', 'LARDER_FILM', 'LARDER_FILM_AT', 'LARDER_OBS') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }
$dl = @(Get-Content 'D:\slime-storm5-out\dry-storm5.txt' | Where-Object { $_ -match '^dry: main 5 3 hard :: ' })
$argline = ($dl[0] -split ' :: ', 2)[1]; $argline = $argline.Substring($argline.IndexOf(' league=') + 1)
$null = $argline -match '^(league=5:3:3600:hard decided=\S+) (.*?)plan=(.+)$'
$args2 = @($Matches[1] -split ' ') + @(($Matches[2].Trim() -split ' ') | Where-Object { $_ }) + @("`"plan=$($Matches[3])`"")
$envs = [ordered]@{ STRAT_DBG = '1'; LARDER_HASH = '1'; LARDER_HASH_PASSES = ''; LARDER_HASH_BUFS = 'news,walkers,energy,spec'; LARDER_HASH_CHUNK = '65536' }
function Play($run, $win) {
    $said = $false; while ((OwnerPlaying) -or [LastInF3]::IdleMinutes() -lt 10) { if (-not $said) { $said = $true; Mile "$run waits for an idle PC" }; Start-Sleep -Seconds 600 }
    while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    $envs.LARDER_HASH_PASSES = $win; foreach ($k in $envs.Keys) { Set-Item "Env:\$k" $envs[$k] }
    $t0 = Get-Date
    try { $proc = Start-Process $exe -ArgumentList $args2 -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$x\$run.stdout.log" -RedirectStandardError "$x\$run.stderr.log" -PassThru }
    finally { foreach ($k in $envs.Keys) { Remove-Item "Env:\$k" -ErrorAction SilentlyContinue } }
    $null = $proc.Handle
    if (-not $proc.WaitForExit(5 * 3600 * 1000)) { Stop-Process -Id $proc.Id -Force; $proc.WaitForExit(); Mile "run $run stopped after 5 h" }
    $lg = @(Select-String "$x\$run.stdout.log" -Pattern '^league ' | Select-Object -First 1 | ForEach-Object { $_.Line })
    Mile "$run (passes $win): exit $($proc.ExitCode), wall $([int]((Get-Date) - $t0).TotalSeconds) s, stdout $([math]::Round((Get-Item "$x\$run.stdout.log").Length / 1MB)) MB; $(if ($lg.Count) { Short $lg[0] } else { '(no league line)' })"
}
function Toks($l) { $d = [ordered]@{}; $w = $l -split ' '; for ($i = 0; $i -lt $w.Count - 1; $i++) { if ($w[$i] -match '^(walkers|energy|spec|news@\d+)$' -and $w[$i + 1] -match '^[0-9a-f]{8}([0-9a-f]{8})?$') { $d[$w[$i]] = $w[$i + 1] } }; $d }
function DiffNames($la, $lb) { $da = Toks $la; $db = Toks $lb; @($da.Keys | Where-Object { $da[$_] -ne $db[$_] }) }
function HeadOf($l) { ($l -split ' (?:walkers|news@\d+|energy|spec) ', 2)[0] }
function Brief($l) { $d = Toks $l; "$(HeadOf $l) [walkers $($d['walkers']) spec $($d['spec']) energy $($d['energy']), $(@($d.Keys | Where-Object { $_ -like 'news@*' }).Count) news chunks]" }
function Compare-Pair($fa, $fb) {   # first differing HASH or PASS line, with the 3 PASS lines before it and the lines after it in its frame
    $ra = New-Object IO.StreamReader($fa); $rb = New-Object IO.StreamReader($fb); $res = @{ found = $false; n = 0; map = ''; last3 = @(); next = @() }
    try {
        while ($true) {
            $la = $ra.ReadLine(); while ($null -ne $la -and -not ($la.StartsWith('HASH') -or $la.StartsWith('PASS '))) { $la = $ra.ReadLine() }
            $lb = $rb.ReadLine(); while ($null -ne $lb -and -not ($lb.StartsWith('HASH') -or $lb.StartsWith('PASS '))) { $lb = $rb.ReadLine() }
            if ($null -eq $la -or $null -eq $lb) { break }
            if ($la.StartsWith('HASHMAP')) { $res.map = $la; if ($la -ne $lb) { $res.map += " (b: $lb)" }; continue }
            $res.n++
            if (-not $res.found) {
                if ($la -ceq $lb) { if ($la.StartsWith('PASS ')) { $res.last3 = @(@($res.last3) + $la | Select-Object -Last 3) } else { $res.hash = HeadOf $la }; continue }
                $res.found = $true; $res.kind = $la.Substring(0, 4); $res.tick = [int64](($la -split ' ', 4)[2]); $res.headA = HeadOf $la; $res.headB = HeadOf $lb; $res.diff = @(DiffNames $la $lb); $res.a = Brief $la; $res.b = Brief $lb
            } else { $res.next += "$(HeadOf $la)$(if ((HeadOf $la) -ne (HeadOf $lb)) { " (b: $(HeadOf $lb))" }): $(if ($la -ceq $lb) { 'same' } else { (DiffNames $la $lb) -join ' ' })"; if ($res.next.Count -ge 5) { break } }
        }
    } finally { $ra.Close(); $rb.Close() }
    $res
}
function Trim-Log($src, $dst, $tick) {
    $r = New-Object IO.StreamReader($src); $w = New-Object IO.StreamWriter($dst, $false, (New-Object System.Text.UTF8Encoding($false)))
    try { while ($null -ne ($l = $r.ReadLine())) { if ($l.StartsWith('HASHMAP')) { $w.WriteLine($l) } elseif ($l.StartsWith('HASH tick ') -or $l.StartsWith('PASS tick ')) { $t = [int64](($l -split ' ', 4)[2]); if ($t -ge $tick - 5 -and $t -le $tick + 5) { $w.WriteLine($l) } } } } finally { $r.Close(); $w.Close() }
}
"exe $exe = $sha9, run from $Tree`r`n$(($envs.Keys | ForEach-Object { "$_=$($envs[$_])" }) -join ' ') (LARDER_HASH_PASSES is each pair's window) $exe $($args2 -join ' ')" | Set-Content "$x\cmd.txt" -Encoding utf8
$sum = @(); $win = '780:900'; $push = @()
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    foreach ($n in 1, 2) {
        Play "p$n-a" $win; Play "p$n-b" $win
        $c = Compare-Pair "$x\p$n-a.stdout.log" "$x\p$n-b.stdout.log"
        if (-not $c.found) { $sum += "pair $n (passes $win): all $($c.n) lines match"; Mile $sum[-1]; continue }
        $f, $to = $win -split ':'; $in = $c.kind -eq 'PASS' -or ($c.tick -gt [int]$f -and $c.tick -le [int]$to)
        $sum += "pair $n (passes $win): $($c.map); first differing line: $($c.headA)$(if ($c.headB -ne $c.headA) { " (b: $($c.headB))" }); differs in: $($c.diff -join ' ')"
        $sum += "pair $n`: a: $($c.a) | b: $($c.b)"
        $sum += "pair $n`: last matching HASH: $($c.hash); the 3 matching PASS lines before: $(($c.last3 | ForEach-Object { Brief $_ }) -join ' ;; ')"
        $sum += "pair $n`: the next lines: $($c.next -join ' ;; ')"
        foreach ($s in 'a', 'b') { $e = "$x\p$n-$s.trim.log"; Trim-Log "$x\p$n-$s.stdout.log" $e $c.tick; & gzip -f $e; $push += "$e.gz" }
        Mile "pair $n $(if ($in) { 'parts inside the window' } else { 'parts outside the window' }): $($sum[-4..-1] -join ' || ')"
        if ($in) { break }
        $win = "$([Math]::Max(1, $c.tick - 60)):$($c.tick + 60)"
    }
} finally { foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }; Mile 'holds released' }
$sum | Set-Content "$x\summary.txt" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\drift-5-3-hard\passes"; New-Item -ItemType Directory -Force $dst | Out-Null
    foreach ($q in $push) { if ((Get-Item $q).Length -le 90MB) { Copy-Item $q $dst -Force } else { "$(Split-Path $q -Leaf) is over 90 MB; kept on the PC at $q" | Add-Content "$dst\too-big.txt" } }
    Copy-Item "$x\summary.txt", "$x\cmd.txt", "$x\passes.log", 'D:\slime-drift\passes.ps1' $dst -Force
    git -C $gitDir add obs/drift-5-3-hard/passes 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Drift probe f3: pass by pass, main 5:3 Hard on $sha9 from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/drift-5-3-hard/passes).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: pushed obs/drift-5-3-hard/passes, commit $commit"