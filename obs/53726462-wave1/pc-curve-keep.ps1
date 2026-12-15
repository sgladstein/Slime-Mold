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
# game at a time unless -Parallel; before each game it waits while the owner plays (a
# larder-world.exe from his play folder) or while gpu-timing.lock exists
# (the GPU timing rule, project memory gtx1070-batch). The strategy league
# keeps its PAUSE file while this runs.
#
# Rows go to -Out\curve-<sha>.txt, one `CURVE arm=... league ...` line a
# game, and with -Push are committed to branch `curve-out` every -Every
# games and at the end (scripts/curve_table.py turns them into the table).
# A row already in the file is not played again, so a run stopped by sleep
# picks up where it was.
#
# Capped games (the bot thread, 12-01, after the owner's "This is like 36
# hours of work"): -Secs 600 -Decided 0.01:30 plays each game for 10 game
# minutes at most and ends it early once the slime is held under 1% of its
# peak for 30 s (`decided=`, league.rs); the arm is judged on the slime left
# and soldiers alive, not on wins, so steps 9-12 take 1-2 real minutes, not
# 4-13. -Name puts the rows in curve-<sha>-<name>.txt, apart from the full
# games' rows, and -Skip names other rows files in -Out whose cells are not
# played again (-Skip curve-e871c8d3.txt: only the cells the full run left).
#
# -Parallel N (the bot thread, 11-30): up to N games at once. A league game
# waits on the GPU once a game tick (`league.rs` play: `app.step` then
# `app.settle`), so one game leaves the GPU idle while its CPU half runs
# and the CPU idle while the GPU runs; each game is one process on one
# core. Each game's output goes to its own pair of files under
# -Out\running, and only this script writes the rows file, so its appends
# never interleave; a game cut off (sleep, Ctrl+C) leaves no row and is
# played again. A further game starts only with -MinFreeGB of memory free
# (one game holds about 0.9 GB). Rows carry `par=N`, since `wall=` is
# longer when games share the PC. The games play exactly as one at a time.

param(
    [switch]$DryRun,
    [switch]$Push,
    [int[]]$Seeds = @(1, 2, 3),
    [int[]]$Steps = @(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12),
    [string[]]$Pips = @("safe", "fair", "hard"),
    [string[]]$Arms = @("main", "old", "kitecards"),
    [int]$Secs = 0,
    [int]$Every = 6,
    [int]$Parallel = 1,
    [double]$MinFreeGB = 1.2,
    [string]$Decided = "",
    [string]$Name = "",
    [string[]]$Skip = @(),
    [string]$ArmFile = "",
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
    # The bot thread (12-02): the learned postures back on, since the
    # run plan dropped them (on the food slime the squad lasted longer
    # without them, 17 games to 6).
    "learn"     = "learn=0.05"
    "learned"   = "think=1,shelf=0,learn=0.05"
    # The bot thread (11-30, round two): more random postures to learn
    # from, the rules (not the learned picks) choosing the rest. Run on
    # fresh seeds (4 and up) with LARDER_OBS set.
    "explore2"  = "shelf=0,learn=0,explore=0.3"
    # The bot thread (12-02): the run plan as it is (its kit, its learned
    # postures) with 3 in 10 settled thoughts drawn at random, to relearn
    # the postures on the food-sized slime (#1052), where the slime regrows
    # what the squad kills. Scott 12-02 14:00Z: the harder slime stays,
    # the bot has to get better at it. Run with LARDER_OBS set.
    "explore3"  = "explore=0.3"
    # The bot thread (11-30): the run plan without keep distance (edge).
    "noedge"    = "edge=0"
    # The bot thread (12-01): without the front, and with the old wall-in
    # arc back; "choke3" walls a map choke that costs at most 0.3 of the
    # landing bank.
    "nofront"   = "front=0"
    "wallin"    = "wallin=8"
    "choke3"    = "choke=0.3"
    "nobunker"  = "bunker=0"
    # The bot thread (12-02): the learned mover on (strat/mover.rs); off in
    # the plan since it lost the squad in 53 of 61 capped games (27 without).
    "mover"     = "mover=0.01"
    # The bot thread (12-02): the refit mover (with moves4's states) at a
    # higher margin, firing on about a third to half of its moments
    # instead of 85%.
    "mover3"    = "mover=0.03"
    # The bot thread (12-02): kiting on the run plan. The kite1 drill
    # (27 moments, steps 5-8 Hard): the fall back stands at home and the
    # slime follows it in (health lost by +30 s, 3.88 soldiers against
    # the plan's 2.76); with kite=0.7 it lost 2.65 (19 moments better
    # than plain fallback, 2 worse), and the plan with it 2.34 (12 to 6).
    "kite7"     = "kite=0.7"
    # The bot thread (12-02): the run plan's kiting while falling back off.
    "nofallkite" = "fallkite=0"
    # The bot thread (12-02): attack less on the food slime (postures1:
    # forced harvest beat the plan by 336 food a moment, attack matched it),
    # and kiting at half a range all the time (kite2, 189 moments: 2.19
    # soldiers lost in 20 s against the plan's 2.54, kills 1,857 against
    # 1,900).
    "press3"    = "press=3"
    "press10"   = "press=10"
    "kite5"     = "kite=0.5"
    # The bot thread (12-03): spread by need (`spread=1`). tune1 (52
    # moments of steps 5-8, 26 dial sets, 30 s; research/drills/tune_read.py)
    # gave it +0.12 soldiers kept a moment (se 0.06) at no cost in kills.
    "spread1"   = "spread=1"
    # The bot thread (12-03): the look-ahead bot (`ahead=`, game keys in
    # $ArmKeys): every 30 s it plays each commander posture and the plan's
    # own choice 30 s from a save, then goes on with the best. Not a bot to
    # ship (about 7 times a game's wall time): if it wins steps 7-8 where
    # the plan does not, better choices can win them; if it loses too, the
    # limit is the planet's balance or the bot's micro, not its choices.
    "ahead"     = ""
    # The look-ahead for the first 600 s only (#1308, `ahead=...:UNTIL`);
    # its key is in $ArmKeys. Every game-key arm needs a row here too, as
    # the arm check reads this table (12-11: ahead4 stopped on "no arm").
    "ahead600"  = ""
    # The springs lab (12-02): is the food-sized slime (#1052, K 1.5 in
    # #1055) why the bot got weaker between e871c8d3 and 8b88a6d6? The run
    # plan without the mover (as `main` from #1079 on), on the counted size
    # limit (the counted_ceiling switch's "counted") or on food at K 1; the
    # game keys are in $ArmKeys below.
    "counted"   = "mover=0"
    "food1"     = "mover=0"
    # The springs lab (12-02): its fix candidate, hunger on food springs
    # (births capped at what the held crystals feed, upkeep raised over it).
    # Needs a build with spring_hunger (lab branch at 738ad6b4c).
    "hunger"    = "mover=0"
    # The same at K 1, where its food line meets the counted ceiling before
    # that one's roof (at K 1.5 the line sat over a cut slime, so hunger
    # never bit: steps 5-8 on 738ad6b4c played as main).
    "hunger1"   = "mover=0"
}
# -ArmFile (the bot thread, 12-03): more dial arms from a file, one
# `NAME DIALS` a line (`#` starts a comment), for a tuning round of many
# dial sets (`research/drills/tune_alts.py --arms` writes one); without
# -Arms the arms are main and every arm in the file.
if ($ArmFile) {
    $fileArms = @()
    foreach ($l in Get-Content $ArmFile) {
        $l = $l.Trim()
        if (-not $l -or $l.StartsWith('#')) { continue }
        $n, $d = $l -split '\s+', 2
        $ArmDials[$n] = $d
        $fileArms += $n
    }
    if (-not $PSBoundParameters.ContainsKey('Arms')) { $Arms = @("main") + $fileArms }
}
# Arms that also set game keys (`gpu::set`, as on the game's command line),
# after league= and decided=.
$ArmKeys = @{
    "counted" = "spring_auto=0"
    "food1"   = "spring_auto=1"
    "hunger"  = "spring_hunger=1"
    "hunger1" = "spring_hunger=1 spring_auto=1"
    "ahead"   = "ahead=30"
    # The bot thread (12-11): the look-ahead over the first 10 minutes
    # only, the plan alone after (`league/saves.rs`, `ahead=`'s UNTIL).
    "ahead600" = "ahead=30:30::600"
}
# Arms that add dials only from one step on: STEP, then the dials. The
# plan's stages are one a planet (`league::stage`, the last for every
# planet after), so the arm's plan repeats the stage each earlier step
# plays and adds the dials to a stage of its own for STEP and later.
$ArmFrom = @{
    # The bot thread (12-03): kiting on steps 7 and later only. tune1 (52
    # moments, 30 s): on steps 7-8 the plan lost 5.85 soldiers in 30 s, and
    # kiting at 0.9 / 0.7 of range kept 2.14 / 1.49 of them (se 0.62 /
    # 0.64) for 22% / 19% of the kills; on steps 5-6 it kept little (0.03
    # / 0.11). The 12-02 curve's kite7 (kiting everywhere) kept the squad
    # on steps 7-8 twice as long (median 347 s against 163) with the slime
    # left about the same (7 cells lower, 9 higher), while on steps 5-6 it
    # left more slime.
    "late9"     = @(7, "kite=0.9")
    "late7"     = @(7, "kite=0.7")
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
foreach ($a in $Arms) { if (-not $ArmDials.ContainsKey($a) -and -not $ArmPlans.ContainsKey($a) -and -not $ArmFrom.ContainsKey($a)) { throw "no arm '$a': one of $((@($ArmDials.Keys) + @($ArmPlans.Keys) + @($ArmFrom.Keys)) -join ', '). The arms are this copy of the script's, read before -Commit is checked out: run the script from a checkout that has the arm (git -C $Tree fetch origin; git -C $Tree checkout --detach $Commit)" } }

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
$rows = Join-Path $Out $(if ($Name) { "curve-$sha-$Name.txt" } else { "curve-$sha.txt" })
if (-not (Test-Path $rows)) { New-Item -ItemType File -Path $rows | Out-Null }
$plan = (Get-Content (Join-Path $(if ($DryRun) { $Play } else { $Tree }) "scripts\run-bot-plan.txt") | Where-Object { $_ -notmatch '^#' -and $_.Trim() } | Select-Object -First 1).Trim()

function PlanOf([string]$arm) {
    if ($ArmPlans.ContainsKey($arm)) { return $ArmPlans[$arm] }
    if ($ArmFrom.ContainsKey($arm)) {
        $from, $d = $ArmFrom[$arm]
        $parts = @($plan -split '\|')
        $stages = @(for ($i = 1; $i -lt $from; $i++) { $parts[[Math]::Min($i, $parts.Count) - 1] })
        return (@($stages) + @("$($parts[-1]),$d")) -join '|'
    }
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
    $leaf = Split-Path $rows -Leaf
    Copy-Item $rows (Join-Path $git $leaf) -Force
    git -C $git add $leaf
    git -C $git commit --quiet -m "Curve rows from $env:COMPUTERNAME on $sha"
    git -C $git push --quiet origin curve-out
    if ($LASTEXITCODE -ne 0) { "push failed: the rows stay in $rows" }
}

$done = @{}
foreach ($l in @(Get-Content $rows) + @($Skip | ForEach-Object { Get-Content (Join-Path $Out $_) })) { if ($l -match '^CURVE arm=(\S+) step=(\d+) seed=(\d+) pip=(\S+)') { $done["$($Matches[1]) $($Matches[2]) $($Matches[3]) $($Matches[4])"] = 1 } }
# The games still to play, in the order one at a time plays them.
$todo = New-Object System.Collections.Generic.Queue[object]
foreach ($seed in $Seeds) {
    foreach ($step in $Steps) {
        foreach ($pip in $Pips) {
            foreach ($arm in $Arms) {
                $key = "$arm $step $seed $pip"
                if ($done.ContainsKey($key)) { continue }
                $p = PlanOf $arm
                $cmd = "league=${step}:${seed}:${Secs}:${pip}"
                if ($Decided) { $cmd += " decided=$Decided" }
                if ($ArmKeys.ContainsKey($arm)) { $cmd += " $($ArmKeys[$arm])" }
                if ($DryRun) { "dry: $key :: $exe $cmd plan=$p"; continue }
                $todo.Enqueue(@{ arm = $arm; step = $step; seed = $seed; pip = $pip; cmd = $cmd; plan = $p })
            }
        }
    }
}

# Why no game may start now, or $null: the owner playing, the GPU timing
# lock, or (for a game beside others) too little free memory.
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInW { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return 0; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function Busy([int]$running) {
    $playing = Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'" | Where-Object { $_.ExecutablePath -and $_.ExecutablePath.StartsWith($Play) }
    if ($playing) { return 'the owner is playing' }
    if (Test-Path $lock) { return 'gpu-timing.lock' }
    if (($running -gt 0 -or $script:played -gt 0) -and [LastInW]::IdleMinutes() -lt 10) { return 'Scott is active' }
    if ($true) {
        $free = (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB
        if ($free -lt $MinFreeGB) { return "$([math]::Round($free, 2)) GB free" }
    }
    return $null
}

# A finished game's row, from its two output files (the one-at-a-time
# run's `2>&1` read both streams; `^league ` is on stdout, the "no fair
# planet" error on stderr).
function RowOf($j) {
    $wall = [int]((Get-Date) - $j.t0).TotalSeconds
    $res = @()
    foreach ($f in @($j.o, $j.e)) { if (Test-Path $f) { $res += @(Get-Content $f | ForEach-Object { "$_" }) } }
    $line = $res | Where-Object { $_ -match '^league ' } | Select-Object -First 1
    if (-not $line) {
        $why = ($res | Where-Object { $_ -match 'no (safe|fair|hard) planet' } | Select-Object -First 1)
        $line = if ($why) { "skipped $why" } else { "failed $($res | Select-Object -Last 1)" }
    }
    Move-Item $j.o, $j.e -Destination 'D:\slime-wave1-out\games' -Force -ErrorAction SilentlyContinue
    return "CURVE arm=$($j.arm) step=$($j.step) seed=$($j.seed) pip=$($j.pip) wall=$wall par=$Parallel $line"
}

$runDir = Join-Path $Out "running"
New-Item -ItemType Directory -Force -Path $runDir | Out-Null
$running = New-Object System.Collections.ArrayList
$played = 0
$said = $null
try {
    while ($todo.Count -gt 0 -or $running.Count -gt 0) {
        # Rows of the games that ended, written here only.
        foreach ($j in @($running)) {
            if (-not $j.proc.HasExited) { continue }
            $running.Remove($j)
            RowOf $j | Tee-Object -FilePath $rows -Append
            $played++
            if ($played % $Every -eq 0) { PushRows }
        }
        # More games, up to -Parallel, when nothing holds them back.
        while ($todo.Count -gt 0 -and $running.Count -lt [math]::Max(1, $Parallel)) {
            $why = Busy $running.Count
            if ($why) {
                if ($why -ne $said) { "waiting: $why $(Get-Date -Format o)"; $said = $why }
                break
            }
            $said = $null
            $g = $todo.Dequeue()
            $tag = "$($g.arm)-$($g.step)-$($g.seed)-$($g.pip)"
            $g.o = Join-Path $runDir "$tag.out"
            $g.e = Join-Path $runDir "$tag.err"
            $g.t0 = Get-Date
            # Quoted: the plan holds `|`, which is only text to the game.
            $g.proc = Start-Process -FilePath $exe -ArgumentList @($g.cmd, "`"plan=$($g.plan)`"") -WorkingDirectory $Tree -NoNewWindow -PassThru -RedirectStandardOutput $g.o -RedirectStandardError $g.e
            # Below normal, so the owner's own use of the PC comes first;
            # the game plays the same.
            try { $g.proc.PriorityClass = 'BelowNormal' } catch { }
            [void]$running.Add($g)
            "started: $tag ($($running.Count) running, $($todo.Count) to go)"
        }
        Start-Sleep -Seconds $(if ($running.Count -gt 0) { 2 } else { 60 })
    }
} finally {
    # Ctrl+C: no game outlives the script (each would write no row).
    foreach ($j in @($running)) { if (-not $j.proc.HasExited) { Stop-Process -Id $j.proc.Id -Force -ErrorAction SilentlyContinue } }
}
PushRows
"done: $played games, rows in $rows"
