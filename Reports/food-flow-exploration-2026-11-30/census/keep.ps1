# Keep census (Scott's yes, 12-01 04:11Z, to fixing the slime's size limit
# collapsing when it loses its home crystal): `Rules::ceiling_keep` 8 (a
# crystal nobody guards is kept while 8 of its cells are covered) against 0
# (the rule before it), the slime alone for 10 game minutes, on each slime
# type's planet with three paired run seeds, then planet 2's six hard maps.
# Run from a worktree of the fix's branch with the LARDER_BEHAVE counter
# applied (Reports/slime-behaviour-plan-2026-11-30/raw/behave-counter.patch)
# and larder-world built. One binary plays both arms.
param([string]$Bin = ".\target\release\larder-world.exe", [string]$Out = "keep-out", [int]$First = 1796057740, [int]$Count = 3)
New-Item -ItemType Directory -Force $Out | Out-Null
$env:LARDER_BEHAVE = "1"
# Run depth for each slime type on the twelve-step curve (run.rs `curve_depth`, `LADDER`).
$tiers = @(@(1, "Drifter"), @(2, "Sprawler"), @(3, "Trunk"), @(5, "Swarmer"), @(7, "Sporer"), @(9, "Sleeper"), @(10, "Grudge"), @(12, "Dozer"))
# Then batch 7's six planet 2 maps on the hard pip (run seeds 1796057728 to
# 33; map 6, ...33, is where the ceiling collapsed), as "2h".
$games = @()
foreach ($t in $tiers) { for ($i = 0; $i -lt $Count; $i++) { $games += ,@($t[0], $t[1], ($First + $i)) } }
for ($i = 0; $i -lt 6; $i++) { $games += ,@("2h", "Sprawler2h", (1796057728 + $i)) }
$summary = Join-Path $Out "summary.txt"
foreach ($gm in $games) {
    $d = $gm[0]; $name = $gm[1]; $s = $gm[2]
    foreach ($arm in @("keep0", "keep8")) {
        $tag = "$name-$s-$arm"
        $log = Join-Path $Out "$tag.txt"
        $keys = ""
        if ($arm -eq "keep0") { $keys = "set=ceiling_keep=0" }
        $sw = [Diagnostics.Stopwatch]::StartNew()
        cmd /c "`"$Bin`" look=$Out\look-$tag run=${s}:$d mode=squads hand=idle set=wipe_ends=0 at=300,600 $keys > `"$log`" 2>&1"
        $secs = [int]$sw.Elapsed.TotalSeconds
        "exit $LASTEXITCODE secs $secs" | Add-Content $log
        "== $tag (depth $d) exit $LASTEXITCODE secs $secs" | Add-Content $summary
        Select-String -Path $log -Pattern '^  (ceiling|behave births|behave risk) t (60|120|180|300|450|600) s:' | ForEach-Object { $_.Line.Trim() } | Add-Content $summary
        Write-Host "$tag done in $secs s"
    }
}
Write-Host "KEEP DONE"
