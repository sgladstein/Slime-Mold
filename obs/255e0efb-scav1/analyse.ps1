param([string]$File = 'C:\Users\Scott\Code\slime-curve-out\curve-255e0efb-scav1.txt')
$t = @(Get-Content $File | Where-Object { $_ -match '^CURVE ' })
function Res($l) { if ($l -match ' how=won') { 'W' } elseif ($l -match ' how=lost') { 'L' } elseif ($l -match ' how=decided') { if ($l -match ' won=1') { 'W' } else { 'L' } } else { 'O' } }
function Num($l, $k) { if ($l -match " $k=([\d.]+)") { [double]$Matches[1] } else { $null } }
function Score($l) { $r = Res $l; $s = Num $l 'secs'; $a = Num $l 'alive'; switch ($r) { 'W' { 2e6 - $s } 'O' { 1e6 + $a } 'L' { $s } } }
$pl = @($t | Where-Object { $_ -match ' secs=' })
"== won/decided per arm by step (Hard; how=decided by won=)"
foreach ($a in 'off', 'on') {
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
"== pairs on vs off (better/worse/tie for on)"
$cnt = @(0, 0, 0)
foreach ($st in 5, 6) { foreach ($sd in 1..6) {
    $m = $pl | ? { $_ -match "^CURVE arm=off step=$st seed=$sd " } | Select-Object -First 1; $x = $pl | ? { $_ -match "^CURVE arm=on step=$st seed=$sd " } | Select-Object -First 1
    if (-not $m -or -not $x) { continue }
    $sm = Score $m; $sx = Score $x; $i = if ($sx -gt $sm) { 0 } elseif ($sx -lt $sm) { 1 } else { 2 }; $cnt[$i]++
    "  ${st}:${sd} off $(Res $m)@$([int](Num $m 'secs'))s a$(Num $m 'alive') | on $(Res $x)@$([int](Num $x 'secs'))s a$(Num $x 'alive') -> $(@('on better','on worse','tie')[$i])"
} }
"on vs off: better $($cnt[0]), worse $($cnt[1]), tie $($cnt[2])"
$n = $cnt[0] + $cnt[1]; $k = [Math]::Min($cnt[0], $cnt[1]); $p = 0.0
for ($i = 0; $i -le $k; $i++) { $c = 1.0; for ($j = 0; $j -lt $i; $j++) { $c = $c * ($n - $j) / ($j + 1) }; $p += $c }
$p = if ($n) { [Math]::Min(1, 2 * $p / [Math]::Pow(2, $n)) } else { 1 }
"sign test (two-sided, ties dropped): $($cnt[0]) vs $($cnt[1]) of $n, p = $([math]::Round($p, 3))"
"== scavenged= and bought= per game and per arm"
foreach ($a in 'off', 'on') {
    $r = @($pl | Where-Object { $_ -match "^CURVE arm=$a " }); $sc = 0; $bo = 0
    foreach ($l in $r) { $s = Num $l 'scavenged'; $b = Num $l 'bought'; $sc += $s; $bo += $b; if ($l -match 'step=(\d) seed=(\d+)') { "  $a $($Matches[1]):$($Matches[2]) scavenged=$s bought=$b" } }
    "$a total: scavenged=$sc bought=$bo over $($r.Count) games"
}
