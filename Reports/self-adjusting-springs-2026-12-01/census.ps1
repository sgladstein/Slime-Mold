# Self-adjusting springs census (Lab, 2026-12-01; the springs census
# review's test): today against springs whose rate the game sets at landing
# (spring_auto=1: spring = upkeep x today's ceiling density, crystal_eat so
# a fifth of the richest crystal's cells drink its flow; the ceiling only
# logs, today's pace stays). The slime alone for 10 game minutes on the six
# slime types that do not sleep, four paired run seeds, one binary for all three
# arms (today, auto, carry). Run from a worktree of branch claude/project-thread-rxdw12 with
# larder-world built (README.md here).
param([string]$Bin = ".\target\release\larder-world.exe", [string]$Out = "springs-auto-out", [int]$First = 1796057740, [int]$Count = 4)
New-Item -ItemType Directory -Force $Out | Out-Null
$env:LARDER_BEHAVE = "1"
# Run depth for each slime type on the twelve-step curve (run.rs `curve_depth`, `LADDER`).
$tiers = @(@(1, "Drifter"), @(2, "Sprawler"), @(3, "Trunk"), @(5, "Swarmer"), @(7, "Sporer"), @(10, "Grudge"))
$summary = Join-Path $Out "summary.txt"
foreach ($t in $tiers) {
    $d = $t[0]; $name = $t[1]
    for ($i = 0; $i -lt $Count; $i++) {
        $s = $First + $i
        foreach ($arm in @("today", "auto", "carry")) {
            $tag = "$name-$s-$arm"
            $log = Join-Path $Out "$tag.txt"
            $keys = ""
            if ($arm -ne "today") {
                $keys = "spring_auto=1"
                # carry: a walker holds up to two birth energies and the
                # body shares food faster (0.12, under the 8-neighbour
                # limit of 0.125); planet 1 seed 40 in the cloud: 0.89 of today.
                if ($arm -eq "carry") { $keys += " spring_bank=2 energy_flow=0.12" }
                if ($name -eq "Sprawler") { $keys += " thread_fed=0.3" }
            }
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
Write-Host "SPRINGS AUTO DONE"
