param([string]$File, [string[]]$Arms)
$t = @(Get-Content $File | Where-Object { $_ -match '^CURVE ' })
function Res($l) { if ($l -match ' how=won') { 'W' } elseif ($l -match ' how=lost') { 'L' } elseif ($l -match ' how=decided') { if ($l -match ' won=1') { 'W' } else { 'L' } } else { 'O' } }
function Num($l, $k) { if ($l -match " $k=([\d.]+)") { [double]$Matches[1] } else { $null } }
function Score($l) { $r = Res $l; $s = Num $l 'secs'; $a = Num $l 'alive'; switch ($r) { 'W' { 2e6 - $s } 'O' { 1e6 + $a } 'L' { $s } } }
function Sign($b, $w) { $n = $b + $w; $k = [Math]::Min($b, $w); $p = 0.0; for ($i = 0; $i -le $k; $i++) { $c = 1.0; for ($j = 0; $j -lt $i; $j++) { $c = $c * ($n - $j) / ($j + 1) }; $p += $c }; if ($n) { [Math]::Min(1, 2 * $p / [Math]::Pow(2, $n)) } else { 1 } }
$pl = @($t | Where-Object { $_ -match ' secs=' })
"== won/decided per arm by step and pip (how=decided by won=)"
foreach ($a in $Arms) {
    $r = @($pl | Where-Object { $_ -match "^CURVE arm=$a " })
    $cells = foreach ($st in 5, 6) { foreach ($pp in 'fair', 'hard') { $res = @($r | Where-Object { $_ -match " step=$st " -and $_ -match " pip=$pp " } | ForEach-Object { Res $_ }); if ($res.Count) { "s$st $pp $(@($res | ? { $_ -eq 'W' }).Count)/$(@($res | ? { $_ -ne 'O' }).Count) of $($res.Count)" } } }
    $res = @($r | ForEach-Object { Res $_ })
    "$a | total $(@($res | ? { $_ -eq 'W' }).Count)/$(@($res | ? { $_ -ne 'O' }).Count) of $($r.Count) (decided rows $(@($r | ? { $_ -match 'how=decided' }).Count)) | $($cells -join ' | ')"
}
foreach ($a in $Arms | Where-Object { $_ -ne 'main' }) {
    "== pairs $a vs main (better/worse/tie for $a); identical = same how, secs, alive, killed, mould"
    $cnt = @(0, 0, 0); $same = 0; $n = 0
    foreach ($pp in 'fair', 'hard') { foreach ($st in 5, 6) { foreach ($sd in 1..6) {
        $m = $pl | ? { $_ -match "^CURVE arm=main step=$st seed=$sd pip=$pp " } | Select-Object -First 1; $x = $pl | ? { $_ -match "^CURVE arm=$a step=$st seed=$sd pip=$pp " } | Select-Object -First 1
        if (-not $m -or -not $x) { continue }; $n++
        $id = @('how', 'secs', 'alive', 'killed', 'mould' | Where-Object { ($m -match " $_=(\S+)") -and ($Matches[1] -ne $(if ($x -match " $_=(\S+)") { $Matches[1] })) }).Count -eq 0
        if ($id) { $same++ }
        $sm = Score $m; $sx = Score $x; $i = if ($sx -gt $sm) { 0 } elseif ($sx -lt $sm) { 1 } else { 2 }; $cnt[$i]++
        if ($i -ne 2 -or -not $id) { "  $pp ${st}:$sd main $(Res $m)@$([int](Num $m 'secs'))s a$(Num $m 'alive') | $a $(Res $x)@$([int](Num $x 'secs'))s a$(Num $x 'alive') -> $(@('better','worse','tie')[$i])$(if (-not $id) { '' } else { ' (identical)' })" }
    } } }
    "$a vs main: better $($cnt[0]), worse $($cnt[1]), tie $($cnt[2]) of $n pairs; identical games $same of $n; sign test p = $([math]::Round((Sign $cnt[0] $cnt[1]), 3))"
}
