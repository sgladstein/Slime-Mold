param([string]$File = 'C:\Users\Scott\Code\slime-curve-out\curve-e7d9b797-hard1.txt', [string]$Ref = 'C:\Users\Scott\Code\slime-curve-out\curve-b911f30c-distil1.txt')
$t = @(Get-Content $File | Where-Object { $_ -match '^CURVE ' -and $_ -match ' secs=' })
function Res($l) { if ($l -match ' how=won') { 'W' } elseif ($l -match ' how=lost') { 'L' } elseif ($l -match ' how=decided') { if ($l -match ' won=1') { 'W' } else { 'L' } } else { 'O' } }
function Num($l, $k) { if ($l -match " $k=([\d.]+)") { [double]$Matches[1] } else { $null } }
function Key($l) { if ($l -match '^CURVE arm=(\S+) step=(\d) seed=(\d+) pip=(\S+)') { @{ arm = $Matches[1]; k = "$($Matches[2]):$($Matches[3]):$($Matches[4])"; st = $Matches[2]; pip = $Matches[4] } } }
# Score: W > O > L; won sooner, open with more alive, lost later.
function Score($l) { $r = Res $l; $s = Num $l 'secs'; $a = Num $l 'alive'; switch ($r) { 'W' { 2e6 - $s } 'O' { 1e6 + $a } 'L' { $s } } }
$arms = @('main', 'jobs2', 'sidestep', 'both')
$by = @{}; foreach ($l in $t) { $k = Key $l; $by["$($k.arm)|$($k.k)"] = $l }
"== won/decided (how=decided by won=), of played"
foreach ($a in $arms) {
    $r = @($t | Where-Object { $_ -match "^CURVE arm=$a " })
    $cells = foreach ($st in 5, 6) { foreach ($pp in 'fair', 'hard') { $res = @($r | Where-Object { $_ -match " step=$st " -and $_ -match " pip=$pp " } | ForEach-Object { Res $_ }); "s$st $pp $(@($res | ? { $_ -eq 'W' }).Count)/$(@($res | ? { $_ -ne 'O' }).Count) of $($res.Count)" } }
    $res = @($r | ForEach-Object { Res $_ })
    "$a | $($cells -join ' | ') | total $(@($res | ? { $_ -eq 'W' }).Count)/$(@($res | ? { $_ -ne 'O' }).Count) of $($r.Count) (decided rows $(@($r | ? { $_ -match 'how=decided' }).Count), open $(@($res | ? { $_ -eq 'O' }).Count))"
}
"== pairs against main (better / worse / tie), all, fair, hard"
foreach ($a in 'jobs2', 'sidestep', 'both') {
    $cnt = @{}; foreach ($grp in 'all', 'fair', 'hard') { $cnt[$grp] = @(0, 0, 0) }
    $detail = @()
    foreach ($kk in ($by.Keys | Where-Object { $_ -like 'main|*' })) {
        $k = $kk.Substring(5); $m = $by["main|$k"]; $x = $by["$a|$k"]; if (-not $x) { continue }
        $sm = Score $m; $sx = Score $x; $i = if ($sx -gt $sm) { 0 } elseif ($sx -lt $sm) { 1 } else { 2 }
        $pip = $k.Split(':')[2]; $cnt['all'][$i]++; $cnt[$pip][$i]++
        if ($pip -eq 'hard') { $detail += "$k main $(Res $m)@$([int](Num $m 'secs'))s a$(Num $m 'alive') | $a $(Res $x)@$([int](Num $x 'secs'))s a$(Num $x 'alive') -> $(@('better','worse','tie')[$i])" }
    }
    "$a vs main: all $($cnt['all'] -join '/'), fair $($cnt['fair'] -join '/'), hard $($cnt['hard'] -join '/')"
    $detail | Sort-Object | ForEach-Object { "   $_" }
}
"== guards= (a/b/c summed) and sidestepped= totals per arm (games with the field)"
foreach ($a in $arms) {
    $r = @($t | Where-Object { $_ -match "^CURVE arm=$a " })
    $g = @(0, 0, 0); $gn = 0; $sd = 0; $sn = 0
    foreach ($l in $r) {
        if ($l -match ' guards=(\d+)/(\d+)/(\d+)') { $g[0] += [int]$Matches[1]; $g[1] += [int]$Matches[2]; $g[2] += [int]$Matches[3]; $gn++ }
        if ($l -match ' sidestepped=(\d+)') { $sd += [int]$Matches[1]; $sn++ }
    }
    "$a | guards $($g -join '/') over $gn games | sidestepped $sd over $sn games"
}
"== main repeat check against $(Split-Path $Ref -Leaf) (same main game: how, secs, alive)"
$refRows = @(Get-Content $Ref | Where-Object { $_ -match '^CURVE arm=main ' -and $_ -match ' secs=' })
$same = 0; $diff = @()
foreach ($l in $refRows) { $k = (Key $l).k; $m = $by["main|$k"]; if (-not $m) { continue }; if ((Res $l) -eq (Res $m) -and (Num $l 'secs') -eq (Num $m 'secs') -and (Num $l 'alive') -eq (Num $m 'alive')) { $same++ } else { $diff += "$k distil1 $(Res $l)@$(Num $l 'secs') a$(Num $l 'alive') vs hard1 $(Res $m)@$(Num $m 'secs') a$(Num $m 'alive')" } }
"same $same, different $($diff.Count)"; $diff | ForEach-Object { "   $_" }
