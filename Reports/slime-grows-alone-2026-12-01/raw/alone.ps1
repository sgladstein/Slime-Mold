# Left-alone check (12-01, thread "Make every slime grow when left alone"):
# each shrinking slime type on main, the idle squad (free fire, as the
# 12-01 census) against a still squad on hold fire with nothing biting it
# (`hand=still set=drain=0`), four run seeds, 10 game minutes.
# Run from a worktree of this branch with
# Reports\slime-behaviour-plan-2026-11-30\raw\behave-counter.patch applied
# and larder-world built.
param([string]$Bin = ".\target\release\larder-world.exe", [string]$Out = "alone-out", [int]$First = 1796057740, [int]$Count = 4, [string]$Tiers = "10,12", [string]$Arms = "idle,still", [string]$Extra = "")
New-Item -ItemType Directory -Force $Out | Out-Null
$env:LARDER_BEHAVE = "1"
$summary = Join-Path $Out "summary.txt"
foreach ($d in $Tiers.Split(",")) {
    for ($i = 0; $i -lt $Count; $i++) {
        $s = $First + $i
        foreach ($arm in $Arms.Split(",")) {
            $tag = "d$d-$s-$arm"
            $log = Join-Path $Out "$tag.txt"
            $keys = "hand=idle"
            if ($arm -eq "still") { $keys = "hand=still set=drain=0" }
            if ($arm -like "still+*") { $keys = "hand=still set=drain=0 " + $arm.Substring(6).Replace(";", " ") }
            $sw = [Diagnostics.Stopwatch]::StartNew()
            cmd /c "`"$Bin`" look=$Out\look-$tag run=${s}:$d mode=squads $keys set=wipe_ends=0 at=300,600 $Extra > `"$log`" 2>&1"
            $secs = [int]$sw.Elapsed.TotalSeconds
            "exit $LASTEXITCODE secs $secs" | Add-Content $log
            "== $tag exit $LASTEXITCODE secs $secs" | Add-Content $summary
            Select-String -Path $log -Pattern '^  (t (30|60|120|180|300|450|600) s:|ceiling t (60|120|300|600) s:|behave (t|risk) (60|120|300|600) s:)' | ForEach-Object { $_.Line.Trim() } | Add-Content $summary
            Write-Host "$tag done in $secs s"
        }
    }
}
Write-Host "ALONE DONE"
