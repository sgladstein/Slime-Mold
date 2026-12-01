# Self-adjusting springs, round two (Lab, 2026-12-01): the cases round one
# left out, today against carry (spring_auto=1 spring_bank=2
# energy_flow=0.12; the Sprawler also thread_fed=0.3), run seeds
# 1796057740-43, 10 game minutes:
#   sleep  - the Sleeper and the Dozer, slime alone (16 games)
#   cut    - six types, slime alone, half the slime killed at 5:00 (48)
#   drain  - six types, slime alone, the crystal it covers most emptied at 5:00 (48)
#   greedy - six types, the greedy squad playing (48)
# 160 games. Two at once: run it twice side by side, -Part 0 and -Part 1.
param([string]$Bin = ".\target\release\larder-world.exe", [string]$Out = "springs-round2-out", [int]$First = 1796057740, [int]$Count = 4, [int]$Part = 0, [int]$Parts = 2)
New-Item -ItemType Directory -Force $Out | Out-Null
$env:LARDER_BEHAVE = "1"
$six = @(@(1, "Drifter"), @(2, "Sprawler"), @(3, "Trunk"), @(5, "Swarmer"), @(7, "Sporer"), @(10, "Grudge"))
$sleep = @(@(9, "Sleeper"), @(12, "Dozer"))
$jobs = @()
foreach ($t in $sleep) { for ($i = 0; $i -lt $Count; $i++) { foreach ($arm in @("today", "carry")) { $jobs += ,@("sleep", $t[0], $t[1], ($First + $i), $arm) } } }
foreach ($kind in @("cut", "drain", "greedy")) {
    foreach ($t in $six) { for ($i = 0; $i -lt $Count; $i++) { foreach ($arm in @("today", "carry")) { $jobs += ,@($kind, $t[0], $t[1], ($First + $i), $arm) } } }
}
$summary = Join-Path $Out "summary-$Part.txt"
for ($j = 0; $j -lt $jobs.Count; $j++) {
    if (($j % $Parts) -ne $Part) { continue }
    $kind, $d, $name, $s, $arm = $jobs[$j]
    $tag = "$kind-$name-$s-$arm"
    $log = Join-Path $Out "$tag.txt"
    $keys = ""
    if ($arm -eq "carry") {
        $keys = "spring_auto=1 spring_bank=2 energy_flow=0.12"
        if ($name -eq "Sprawler") { $keys += " thread_fed=0.3" }
    }
    $hand = "idle"
    if ($kind -eq "greedy") { $hand = "greedy" }
    Remove-Item Env:LARDER_CULL -ErrorAction SilentlyContinue
    Remove-Item Env:LARDER_DRAIN -ErrorAction SilentlyContinue
    if ($kind -eq "cut") { $env:LARDER_CULL = "300:0.5" }
    if ($kind -eq "drain") { $env:LARDER_DRAIN = "300" }
    $sw = [Diagnostics.Stopwatch]::StartNew()
    cmd /c "`"$Bin`" look=$Out\look-$tag run=${s}:$d mode=squads hand=$hand set=wipe_ends=0 at=600 $keys > `"$log`" 2>&1"
    $secs = [int]$sw.Elapsed.TotalSeconds
    "exit $LASTEXITCODE secs $secs" | Add-Content $log
    "== $tag (depth $d) exit $LASTEXITCODE secs $secs" | Add-Content $summary
    Select-String -Path $log -Pattern '^spring_auto:|^  (ceiling|behave risk) t (60|120|240|290|310|360|420|600) s:|^  t (60|120|240|290|310|360|420|600) s: mould' | ForEach-Object { $_.Line.Trim() } | Add-Content $summary
    Write-Host "$tag done in $secs s"
}
Remove-Item Env:LARDER_CULL -ErrorAction SilentlyContinue
Remove-Item Env:LARDER_DRAIN -ErrorAction SilentlyContinue
Write-Host "SPRINGS ROUND TWO DONE PART $Part"
