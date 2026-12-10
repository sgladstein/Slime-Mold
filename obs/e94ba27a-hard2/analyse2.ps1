param([string]$File = 'C:\Users\Scott\Code\slime-curve-out\curve-e94ba27a-hard2.txt')
$t = @(Get-Content $File | Where-Object { $_ -match '^CURVE ' })
function Res($l) { if ($l -match ' how=won') { 'W' } elseif ($l -match ' how=lost') { 'L' } elseif ($l -match ' how=decided') { if ($l -match ' won=1') { 'W' } else { 'L' } } else { 'O' } }
function Num($l, $k) { if ($l -match " $k=([\d.]+)") { [double]$Matches[1] } else { $null } }
function Score($l) { $r = Res $l; $s = Num $l 'secs'; $a = Num $l 'alive'; switch ($r) { 'W' { 2e6 - $s } 'O' { 1e6 + $a } 'L' { $s } } }
$pl = @($t | Where-Object { $_ -match ' secs=' })
"== won/decided per arm by step (Hard; how=decided by won=)"
foreach ($a in 'main', 'ahead') {
    $r = @($pl | Where-Object { $_ -match "^CURVE arm=$a " })
    $cells = foreach ($st in 5, 6) { $res = @($r | Where-Object { $_ -match " step=$st " } | ForEach-Object { Res $_ }); "s$st $(@($res | ? { $_ -eq 'W' }).Count)/$(@($res | ? { $_ -ne 'O' }).Count) of $($res.Count)" }
    $res = @($r | ForEach-Object { Res $_ })
    "$a | $($cells -join ' | ') | total $(@($res | ? { $_ -eq 'W' }).Count)/$(@($res | ? { $_ -ne 'O' }).Count) of $($r.Count) (how=decided rows $(@($r | ? { $_ -match 'how=decided' }).Count), open $(@($res | ? { $_ -eq 'O' }).Count))"
}
"== per game: arm step:seed | how ended (won) | secs | alive | past 1800 s | wall s"
foreach ($l in ($t | Sort-Object { if ($_ -match 'arm=(\S+) step=(\d) seed=(\d+)') { "$($Matches[1]) $($Matches[2]) $([int]$Matches[3])" } })) {
    if ($l -match '^CURVE arm=(\S+) step=(\d) seed=(\d+) pip=\S+ wall=(\d+)') { $h = "$($Matches[1]) $($Matches[2]):$($Matches[3])"; $w = $Matches[4] } else { continue }
    if ($l -notmatch ' secs=') { "$h | skipped ($(if ($l -match 'Error: (.*)$') { $Matches[1] }))"; continue }
    $how = if ($l -match ' how=(\S+)') { $Matches[1] }; $end = if ($l -match ' ended=(\S+)') { $Matches[1] }; $s = Num $l 'secs'
    "$h | $how ($end, won=$(Num $l 'won')) | $s | $(Num $l 'alive') | $(if ($s -gt 1800) { 'yes' } else { 'no' }) | $w"
}
"== pairs ahead vs main (better/worse/tie for ahead)"
$cnt = @(0, 0, 0)
foreach ($st in 5, 6) { foreach ($sd in 1..6) {
    $m = $pl | ? { $_ -match "^CURVE arm=main step=$st seed=$sd " } | Select-Object -First 1; $x = $pl | ? { $_ -match "^CURVE arm=ahead step=$st seed=$sd " } | Select-Object -First 1
    if (-not $m -or -not $x) { continue }
    $sm = Score $m; $sx = Score $x; $i = if ($sx -gt $sm) { 0 } elseif ($sx -lt $sm) { 1 } else { 2 }; $cnt[$i]++
    "  ${st}:${sd} main $(Res $m)@$([int](Num $m 'secs'))s a$(Num $m 'alive') | ahead $(Res $x)@$([int](Num $x 'secs'))s a$(Num $x 'alive') -> $(@('ahead better','ahead worse','tie')[$i])"
} }
"ahead vs main: better $($cnt[0]), worse $($cnt[1]), tie $($cnt[2])"
