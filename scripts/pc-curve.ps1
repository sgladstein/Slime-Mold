# The run bot's curve on the owner's PC (Engine and tools, 2026-11-28;
# Milestone 2 test 3: "The run bot plays the twelve steps, and one page
# shows time to win, soldiers, income and losses by step and pip"). The
# owner's rule for long runs (11-28 03:34Z): "If my PC is on and running and
# connected, then use my PC if not then github" (.github/workflows/curve.yml
# plays the same rows there).
#
#   powershell -ExecutionPolicy Bypass -File scripts\pc-curve.ps1 -DryRun   # first: print every game, run nothing
#   powershell -ExecutionPolicy Bypass -File scripts\pc-curve.ps1           # the whole curve
#   ... pc-curve.ps1 -Seeds 1 -Steps 1,2,3                                 # a part
#
# Each game is one planet: `larder-world league=STEP:SEED:SECS:PIP`, the
# steps before it taken as won with two stars on the Fair route and shopped
# by the plan, then STEP's planet of that pip (a step with no such planet is
# skipped: step 1 and the home world have only a Fair one). Each arm is the
# run bot's plan (scripts/run-bot-plan.txt) with its dials added to every
# stage ($ArmDials below): main (the plan alone), builder (a pump guarded by
# a turret; since #887 the turret is the best rolled design the shop sells),
# kite (falls back while firing), kitecards (kite and two card buys a shop)
# and kitebuild (kitecards and the builder's pump and turret). Direction
# 11-28 06:51Z: the curve reads as test 3 only from an arm with a real
# build, so the default arms are main, kitecards and kitebuild. Step 3 Fair
# seed 1, 300 s, c596e7c6: main all 9 dead at 62 s (the hunt, #895);
# kite=0.6 12 alive (peak 23, 11 fell); kite=0.6,cards=2 12 alive (2 fell);
# kite=0.9,cards=2 5 alive; kitebuild 12 alive but built no pump.
# Seeds 1-2, all steps (3e110847): wins main 11, kitecards 6, kitebuild 5,
# none past step 6. scott is the owner's own build from his 11-28 run's
# play logs (planets 3 to 5): a carbine with Split, Rate, Range and a torch
# needle, shop Armour, Heavier shots, Faster trigger, Longer barrels and
# Fireproof. Step 5 Fair, full clock: scott won seeds 1, 2, 3 (9:42, 9:27,
# 6:27), main lost all three (wiped at 3:03, 3:53, 3:31), the first wins
# any arm had there. Default arms since: main, scott, kitecards.
# The whole curve on a4b06d73: scott won 32 planets, main 18, kitecards 12
# (scott over main 15 pairs to 1, sign p 0.0003), so scott became the run
# bot's plan (Direction, 11-28) and `old` keeps the plan before it, whole,
# so the old line stays comparable. Default arms now: main, old, kitecards.
#
# Its own clone (never the owner's play folder) at -Tree, on -Commit. One
# game at a time; before each game it waits while the owner plays (a
# larder-world.exe from his play folder) or while gpu-timing.lock exists
# (the GPU timing rule, project memory gtx1070-batch). The strategy league
# keeps its PAUSE file while this runs.
#
# Rows go to -Out\curve-<sha>.txt, one `CURVE arm=... league ...` line a
# game, and with -Push are committed to branch `curve-out` every -Every
# games and at the end (scripts/curve_table.py turns them into the table).
# A row already in the file is not played again, so a run stopped by sleep
# picks up where it was.

param(
    [switch]$DryRun,
    [switch]$Push,
    [int[]]$Seeds = @(1, 2, 3),
    [int[]]$Steps = @(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12),
    [string[]]$Pips = @("safe", "fair", "hard"),
    [string[]]$Arms = @("main", "old", "kitecards"),
    [int]$Secs = 0,
    [int]$Every = 6,
    [string]$Commit = "origin/main",
    [string]$Play = "C:\Users\Scott\Code\Slime Mold",
    [string]$Tree = "C:\Users\Scott\Code\slime-curve",
    [string]$Out = "C:\Users\Scott\Code\slime-curve-out"
)
# Continue, not Stop: Windows PowerShell 5 turns cargo's stderr into errors
# under Stop (pc-batch.ps1's note).
$ErrorActionPreference = "Continue"
$lock = "C:\Users\Scott\Code\gpu-timing.lock"
$builder = "pumps=1,guard=1,turrets=1,hold=20"
$ArmDials = @{
    "main"      = ""
    "builder"   = $builder
    "kite"      = "kite=0.6"
    "kitecards" = "kite=0.6,cards=2"
    "kitebuild" = "kite=0.6,cards=2,$builder"
    "scott"     = "want=split/rate/range/torch.needle,gun=carbine,shop=hp/strike/rate/range/fireproof"
    # The bot thread (11-28): the scott arm built no pump in any curve game,
    # where the owner's step 6 win had 13 pumps by 4:00; a step 6 Hard smoke
    # with these held 49 alive and 24.6k income at 5:00 against 29 and 15k.
    "pumps"     = "pumps=4,more=6,hold=4"
    # The bot thread (11-28, curve-44e64e8c): pumps beat main 6 pairs to 1
    # but was often wiped by 2:00 on steps 7, 8 and 11 holding only 4 while
    # it built; the owner held 9. The same with a bigger guard at home.
    "hold10"    = "pumps=4,more=6,hold=10"
    # The bot thread (11-28): a third of the win time on 44e64e8c was the
    # mop-up, the squad idle while the last walkers (under Sense's floor of
    # 8 a square) starved; mop=1000 hunts every square once that few are left.
    "mop"       = "mop=1000"
    # The bot thread (11-29, PR #952): the plan buys the counter shell for
    # each planet's slime (counter=1); this arm turns that off to measure it.
    # Needs a build with #952.
    "nocounter" = "counter=0"
    # The bot thread (11-29, PR #956): the commander, which re-decides its
    # posture every 5 s from the map. Needs a build with #956.
    "think"     = "think=1"
    # The bot thread (11-29, PR #977): the commander with the trained
    # danger net. Needs a build with #977.
    "think2"    = "think=2"
    # The bot thread (11-30 review): the bot's wanted cards no longer sit
    # on the shop's shelf as if offered (shelf=0), so results stand on kit
    # a player can get; "explore" also takes a random posture on 1 in 5
    # settled thoughts, logged with its odds (run with LARDER_OBS set).
    "honest"    = "think=1,shelf=0"
    "explore"   = "think=1,shelf=0,explore=0.2"
    # The bot thread (11-30): the run plan without its learned postures,
    # and the learned ones on honest kit.
    "nolearn"   = "learn=0"
    "learned"   = "think=1,shelf=0,learn=0.05"
    # The bot thread (11-30, round two): more random postures to learn
    # from, the rules (not the learned picks) choosing the rest. Run on
    # fresh seeds (4 and up) with LARDER_OBS set.
    "explore2"  = "shelf=0,learn=0,explore=0.3"
    # The bot thread (11-30): the run plan without keep distance (edge).
    "noedge"    = "edge=0"
    # The bot thread (12-01): without the front, and with the old wall-in
    # arc back; "choke3" walls a map choke that costs at most 0.3 of the
    # landing bank.
    "nofront"   = "front=0"
    "wallin"    = "wallin=8"
    "choke3"    = "choke=0.3"
    "nobunker"  = "bunker=0"
}
# Arms that play a whole plan of their own in place of the plan file's.
$ArmPlans = @{
    "old"     = "bot,want=torch.standard|rush,aim=6,cards=0"
    # The bot thread (11-30): the run plan before think, jobs and stance
    # went into it, to measure them on the whole curve.
    "pre1130" = "bot,want=torch.standard,want=split/rate/range/torch.needle,gun=carbine,shop=hp/strike/rate/range/fireproof,wallin=8,fire=0.5|rush,aim=6,cards=0,want=split/rate/range/torch.needle,gun=carbine,shop=hp/strike/rate/range/fireproof,wallin=8,fire=0.5"
}
# 11-29: a clone left on an older commit ran its own older arm list and
# refused a new arm, though -Commit named a build that had it.
foreach ($a in $Arms) { if (-not $ArmDials.ContainsKey($a) -and -not $ArmPlans.ContainsKey($a)) { throw "no arm '$a': one of $((@($ArmDials.Keys) + @($ArmPlans.Keys)) -join ', '). The arms are this copy of the script's, read before -Commit is checked out: run the script from a checkout that has the arm (git -C $Tree fetch origin; git -C $Tree checkout --detach $Commit)" } }

if (-not (Test-Path $Tree)) {
    if ($DryRun) { "dry: git clone https://github.com/sgladstein/Slime-Mold $Tree" } else { git clone https://github.com/sgladstein/Slime-Mold $Tree }
}
if (-not $DryRun) {
    git -C $Tree fetch origin
    git -C $Tree checkout --detach $Commit
    Push-Location $Tree
    cargo build --release --locked --bin larder-world
    Pop-Location
}
$sha = if ($DryRun) { "dry" } else { (git -C $Tree rev-parse --short=8 HEAD).Trim() }
$exe = Join-Path $Tree "target\release\larder-world.exe"
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$rows = Join-Path $Out "curve-$sha.txt"
if (-not (Test-Path $rows)) { New-Item -ItemType File -Path $rows | Out-Null }
$plan = (Get-Content (Join-Path $(if ($DryRun) { $Play } else { $Tree }) "scripts\run-bot-plan.txt") | Where-Object { $_ -notmatch '^#' -and $_.Trim() } | Select-Object -First 1).Trim()

function PlanOf([string]$arm) {
    if ($ArmPlans.ContainsKey($arm)) { return $ArmPlans[$arm] }
    $d = $ArmDials[$arm]
    if (-not $d) { return $plan }
    return (($plan -split '\|') | ForEach-Object { "$_,$d" }) -join '|'
}

function WaitTurn {
    while ($true) {
        $playing = Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'" | Where-Object { $_.ExecutablePath -and $_.ExecutablePath.StartsWith($Play) }
        if (-not $playing -and -not (Test-Path $lock)) { return }
        "waiting: $(if ($playing) { 'the owner is playing' } else { 'gpu-timing.lock' }) $(Get-Date -Format o)"
        Start-Sleep -Seconds 60
    }
}

function PushRows {
    if (-not $Push -or $DryRun) { return }
    $git = Join-Path $Out "git"
    if (-not (Test-Path $git)) { git clone --branch curve-out https://github.com/sgladstein/Slime-Mold $git 2>$null; if (-not (Test-Path $git)) { git clone https://github.com/sgladstein/Slime-Mold $git; git -C $git checkout --orphan curve-out; git -C $git rm -rf --quiet . } }
    # Its own name and address in this clone only: the PC's git had none, so
    # every commit and push failed (11-28, 33 pushes, 203 rows kept local).
    git -C $git config user.name "Plasmodia curve bot"
    git -C $git config user.email "curve-bot@users.noreply.github.com"
    git -C $git pull --quiet origin curve-out 2>$null
    Copy-Item $rows (Join-Path $git "curve-$sha.txt") -Force
    git -C $git add "curve-$sha.txt"
    git -C $git commit --quiet -m "Curve rows from $env:COMPUTERNAME on $sha"
    git -C $git push --quiet origin curve-out
    if ($LASTEXITCODE -ne 0) { "push failed: the rows stay in $rows" }
}

$done = @{}
foreach ($l in Get-Content $rows) { if ($l -match '^CURVE arm=(\S+) step=(\d+) seed=(\d+) pip=(\S+)') { $done["$($Matches[1]) $($Matches[2]) $($Matches[3]) $($Matches[4])"] = 1 } }
$played = 0
foreach ($seed in $Seeds) {
    foreach ($step in $Steps) {
        foreach ($pip in $Pips) {
            foreach ($arm in $Arms) {
                $key = "$arm $step $seed $pip"
                if ($done.ContainsKey($key)) { continue }
                $p = PlanOf $arm
                $cmd = "league=${step}:${seed}:${Secs}:${pip}"
                if ($DryRun) { "dry: $key :: $exe $cmd plan=$p"; continue }
                WaitTurn
                $t0 = Get-Date
                # `$res`, not `$out`: PowerShell names ignore case, so `$out`
                # overwrote the -Out parameter and every push failed (first
                # PC run, 11-28). Its lines are split again because stderr
                # and stdout came back as one string, so `^league ` never
                # matched and played games were written "failed".
                $res = (& $exe $cmd "plan=$p" 2>&1 | ForEach-Object { "$_" }) -split "`r?`n"
                $wall = [int]((Get-Date) - $t0).TotalSeconds
                $line = $res | Where-Object { $_ -match '^league ' } | Select-Object -First 1
                if (-not $line) {
                    $why = ($res | Where-Object { $_ -match 'no (safe|fair|hard) planet' } | Select-Object -First 1)
                    $line = if ($why) { "skipped $why" } else { "failed $($res | Select-Object -Last 1)" }
                }
                "CURVE arm=$arm step=$step seed=$seed pip=$pip wall=$wall $line" | Tee-Object -FilePath $rows -Append
                $played++
                if ($played % $Every -eq 0) { PushRows }
            }
        }
    }
}
PushRows
"done: $played games, rows in $rows"
