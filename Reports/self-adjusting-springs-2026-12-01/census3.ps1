# Self-adjusting springs, round three (Lab, 2026-12-01; Scott 19:51Z: "Are
# there tweaks so that it can grow larger?"): the food multiplier K, carry
# at spring_auto=1.5 and 2, slime alone 10 minutes, the six types of round
# one and the same four run seeds, so today and K=1 come from round one's
# summary (same engine code). 48 games, one at a time (the PC's 8 GB).
param([string]$Bin = ".\target\release\larder-world.exe", [string]$Out = "springs-round3-out", [int]$First = 1796057740, [int]$Count = 4)
New-Item -ItemType Directory -Force $Out | Out-Null
$env:LARDER_BEHAVE = "1"
$tiers = @(@(1, "Drifter"), @(2, "Sprawler"), @(3, "Trunk"), @(5, "Swarmer"), @(7, "Sporer"), @(10, "Grudge"))
$summary = Join-Path $Out "summary.txt"
foreach ($t in $tiers) {
    $d = $t[0]; $name = $t[1]
    for ($i = 0; $i -lt $Count; $i++) {
        $s = $First + $i
        foreach ($k in @("1.5", "2")) {
            $tag = "$name-$s-k$k"
            $log = Join-Path $Out "$tag.txt"
            $keys = "spring_auto=$k spring_bank=2 energy_flow=0.12"
            if ($name -eq "Sprawler") { $keys += " thread_fed=0.3" }
            $sw = [Diagnostics.Stopwatch]::StartNew()
            cmd /c "`"$Bin`" look=$Out\look-$tag run=${s}:$d mode=squads hand=idle set=wipe_ends=0 at=600 $keys > `"$log`" 2>&1"
            $secs = [int]$sw.Elapsed.TotalSeconds
            "exit $LASTEXITCODE secs $secs" | Add-Content $log
            "== $tag (depth $d) exit $LASTEXITCODE secs $secs" | Add-Content $summary
            Select-String -Path $log -Pattern '^spring_auto:|^  (ceiling|behave risk) t (60|120|300|600) s:' | ForEach-Object { $_.Line.Trim() } | Add-Content $summary
            Write-Host "$tag done in $secs s"
        }
    }
}
Write-Host "SPRINGS ROUND THREE DONE"
