# Springs census (Scott's card 12-01 02:54Z, "Test springs on every slime
# type"): today against springs, the slime alone for 10 game minutes, on each
# slime type's planet, four paired run seeds. Run from a worktree with
# springs-census.patch applied and larder-world built (README.md here).
# Both arms use the same binary: with `spring` 0 the patch changes nothing.
param([string]$Bin = ".\target\release\larder-world.exe", [string]$Out = "census-out", [int]$First = 1796057740, [int]$Count = 4)
New-Item -ItemType Directory -Force $Out | Out-Null
$env:LARDER_BEHAVE = "1"
# Run depth for each slime type on the twelve-step curve (run.rs `curve_depth`, `LADDER`).
$tiers = @(@(1, "Drifter"), @(2, "Sprawler"), @(3, "Trunk"), @(5, "Swarmer"), @(7, "Sporer"), @(9, "Sleeper"), @(10, "Grudge"), @(12, "Dozer"))
$summary = Join-Path $Out "summary.txt"
foreach ($t in $tiers) {
    $d = $t[0]; $name = $t[1]
    for ($i = 0; $i -lt $Count; $i++) {
        $s = $First + $i
        foreach ($arm in @("today", "springs")) {
            $tag = "$name-$s-$arm"
            $log = Join-Path $Out "$tag.txt"
            $keys = ""
            if ($arm -eq "springs") {
                $keys = "spring=8.4e-6 crystal_eat=0.02 set=ceiling_roof=100"
                if ($name -eq "Sprawler") { $keys += " thread_fed=0.3" }
            }
            $sw = [Diagnostics.Stopwatch]::StartNew()
            cmd /c "`"$Bin`" look=$Out\look-$tag run=${s}:$d mode=squads hand=idle set=wipe_ends=0 at=300,600 $keys > `"$log`" 2>&1"
            $secs = [int]$sw.Elapsed.TotalSeconds
            "exit $LASTEXITCODE secs $secs" | Add-Content $log
            "== $tag (depth $d) exit $LASTEXITCODE secs $secs" | Add-Content $summary
            Select-String -Path $log -Pattern '^  (ceiling|behave trips|behave risk) t (60|120|300|600) s:' | ForEach-Object { $_.Line.Trim() } | Add-Content $summary
            Write-Host "$tag done in $secs s"
        }
    }
}
Write-Host "CENSUS DONE"
