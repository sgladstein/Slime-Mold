# Part two census (Scott 12-01 05:06Z: "I want all of that worked on"; this
# thread kept part two). Part two (Reports/slime-behaviour-plan-2026-11-30/,
# parked 11-30) re-applied on top of the keep fix (#1031): a crystal the
# slime does not hold smells full and draws specks, and an unguarded one is
# taken at 40 covered cells at most. One arm, "part2", on the keep census's
# games (keep.ps1), so its "keep8" arm (main with the fix) is the pair.
# Run from a worktree of main with both patches applied and larder-world built:
#   git apply Reports/slime-behaviour-plan-2026-11-30/raw/behave-counter.patch
#   git apply Reports/food-flow-exploration-2026-11-30/census/part-two-keep.patch
param([string]$Bin = ".\target\release\larder-world.exe", [string]$Out = "part2-out", [int]$First = 1796057740, [int]$Count = 3)
New-Item -ItemType Directory -Force $Out | Out-Null
$env:LARDER_BEHAVE = "1"
$tiers = @(@(1, "Drifter"), @(2, "Sprawler"), @(3, "Trunk"), @(5, "Swarmer"), @(7, "Sporer"), @(9, "Sleeper"), @(10, "Grudge"), @(12, "Dozer"))
$games = @()
foreach ($t in $tiers) { for ($i = 0; $i -lt $Count; $i++) { $games += ,@($t[0], $t[1], ($First + $i)) } }
for ($i = 0; $i -lt 6; $i++) { $games += ,@("2h", "Sprawler2h", (1796057728 + $i)) }
$summary = Join-Path $Out "summary.txt"
foreach ($gm in $games) {
    $d = $gm[0]; $name = $gm[1]; $s = $gm[2]
    $tag = "$name-$s-part2"
    $log = Join-Path $Out "$tag.txt"
    $sw = [Diagnostics.Stopwatch]::StartNew()
    cmd /c "`"$Bin`" look=$Out\look-$tag run=${s}:$d mode=squads hand=idle set=wipe_ends=0 at=300,600 > `"$log`" 2>&1"
    $secs = [int]$sw.Elapsed.TotalSeconds
    "exit $LASTEXITCODE secs $secs" | Add-Content $log
    "== $tag (depth $d) exit $LASTEXITCODE secs $secs" | Add-Content $summary
    Select-String -Path $log -Pattern '^  (ceiling|behave births|behave risk) t (60|120|180|300|450|600) s:' | ForEach-Object { $_.Line.Trim() } | Add-Content $summary
    Write-Host "$tag done in $secs s"
}
Write-Host "PART2 DONE"
