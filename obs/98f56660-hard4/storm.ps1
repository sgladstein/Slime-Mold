param([string]$File)
$t = @(Get-Content $File | Where-Object { $_ -match '^CURVE ' -and $_ -match ' secs=' })
"arm pip step:seed | how@secs | origin= at end (members/most:formed:broken or formed:broken:fell@s) | peak_alive | first mark with alive >= 100 / 150 | min alive after that"
foreach ($a in 'main', 'big150', 'big100', 'low50big150') { foreach ($pp in 'hard', 'fair') { foreach ($st in 5, 6) { foreach ($sd in 1..6) {
    $l = $t | Where-Object { $_ -match "^CURVE arm=$a step=$st seed=$sd pip=$pp " } | Select-Object -First 1; if (-not $l) { continue }
    $how = if ($l -match ' how=(\S+)') { $Matches[1] }; $secs = if ($l -match ' secs=([\d.]+)') { [int][double]$Matches[1] }; $org = if ($l -match ' origin=(\S+)') { $Matches[1] }; $pk = if ($l -match ' peak_alive=(\d+)') { $Matches[1] }
    $marks = if ($l -match ' marks=(\S+)') { $Matches[1] -split ',' | ForEach-Object { $p = $_ -split '[:/]'; [pscustomobject]@{ t = [int]$p[0]; alive = [int]$p[3] } } }
    $f100 = ($marks | Where-Object { $_.alive -ge 100 } | Select-Object -First 1).t; $f150 = ($marks | Where-Object { $_.alive -ge 150 } | Select-Object -First 1).t
    $after = if ($f100) { ($marks | Where-Object { $_.t -gt $f100 } | Measure-Object alive -Minimum).Minimum }
    "$a $pp ${st}:$sd | $how@$secs | $org | $pk | $(if ($f100) { "$f100 s" } else { '-' }) / $(if ($f150) { "$f150 s" } else { '-' }) | $(if ($null -ne $after) { $after } else { '-' })"
} } } }
