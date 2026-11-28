# The prey trail's GPU cost on the owner's GTX 1070 (2026-11-28, the scent
# thread's stage 1; his card 14:59Z: "Build the visible trail", "GPU cost
# checked on your PC first"). Run from the root of a clone of this branch
# (C:\Users\Scott\Code\smell-exp), never his play folder:
#
#   powershell -ExecutionPolicy Bypass -File Reports\smell-experiment-2026-11-28\time-prey.ps1 -DryRun
#   powershell -ExecutionPolicy Bypass -File Reports\smell-experiment-2026-11-28\time-prey.ps1
#
# It builds larder-world, waits for an idle card (as scripts\pc-batch.ps1
# does: five samples a second apart, none over 5%, up to five tries), then
# times each case with the trail off and on (`prey_life=5`), interleaved,
# twice: planets 2 and 8 with each GPU pass timed alone (`passes=30`), and
# planet 2's draw with each view pass timed (`viewpasses=30`). Each run's
# output goes to timing\NAME.txt beside this script, the card's clocks
# first.

# With -News (2026-11-28, the prey news, `news_reach`): the arms are the
# trail alone (`off`) and the trail with its news (`on`), and the cases
# planet 2's passes and planet 8's for 25 game seconds (its squad was
# wiped by 28 s in the first run, which then printed no pass table); the
# files are named news-NAME.

param([switch]$DryRun, [switch]$News)
$ErrorActionPreference = "Continue"
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$out = Join-Path $here "timing"
New-Item -ItemType Directory -Force -Path $out | Out-Null
$exe = "target\release\larder-world.exe"
$hand = "hand=strat:rush,aim=6"

if (-not $DryRun) {
    cargo build --release --locked --bin larder-world
    if ($LASTEXITCODE -ne 0) { throw "build failed" }
    $busy = $true
    foreach ($attempt in 1..5) {
        $util = @()
        foreach ($k in 1..5) { $util += [int](nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits | Select-Object -First 1).Trim(); Start-Sleep -Seconds 1 }
        "GPU load % (try $attempt): $($util -join ', ')"
        if (($util | Measure-Object -Maximum).Maximum -le 5) { $busy = $false; break }
        if ($attempt -lt 5) { Start-Sleep -Seconds 30 }
    }
    $games = @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'")
    if ($games.Count -gt 0) { "other larder-world.exe running: $($games.Count) (pids $($games.ProcessId -join ', '))"; $busy = $true }
    if ($busy) { "GPU busy, no timing run" | Set-Content (Join-Path $out "refused.txt"); throw "GPU busy" }
}

$cases = @(
    @{ Name = "p2-passes"; Args = "run=1:2 mode=squads bench=120 $hand spread=0 passes=30" },
    @{ Name = "p8-passes"; Args = "run=1:8 mode=squads bench=120 $hand spread=0 passes=30" },
    @{ Name = "p2-view6"; Args = "run=1:2 mode=squads bench=60 $hand centre=larder,6 viewpasses=30" }
)
if ($News) {
    $cases = @(
        @{ Name = "news-p2-passes"; Args = "run=1:2 mode=squads bench=120 $hand spread=0 passes=30 prey_life=5" },
        @{ Name = "news-p8-passes"; Args = "run=1:8 mode=squads bench=25 $hand spread=0 passes=30 prey_life=5" }
    )
}
foreach ($i in 1, 2) {
    foreach ($c in $cases) {
        foreach ($arm in "off", "on") {
            $name = "$($c.Name)-$arm-$i"
            $a = $c.Args
            if ($arm -eq "on") { $a = if ($News) { "$a news_reach=150" } else { "$a prey_life=5" } }
            if ($DryRun) { "dry: $name :: $exe $a"; continue }
            $file = Join-Path $out "$name.txt"
            "== card before: " + (nvidia-smi --query-gpu=clocks.gr,clocks.mem,temperature.gpu,power.draw --format=csv,noheader) | Set-Content $file
            "== $exe $a" | Add-Content $file
            $t0 = Get-Date
            & $exe ($a -split ' ') 2>&1 | Add-Content $file
            "== exit $LASTEXITCODE, wall $([int]((Get-Date) - $t0).TotalSeconds) s" | Add-Content $file
            "$name done"
        }
    }
}
"timing in $out"
