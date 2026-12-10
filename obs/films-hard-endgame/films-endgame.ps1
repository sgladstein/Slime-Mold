# One-off (2026-12-09): hard endgame films for the bot thread. The e94ba27a7 exe hard2 built (D:\slime-moves5\target\release\
# larder-world.exe, copied to D:\slime-films-endgame\lw-e94b.exe), run from D:\slime-moves5 (at e94ba27a7) with the main arm's exact
# game arguments from hard2's dry run (league=...:3600:hard, decided= and plan= as passed). One game at a time, STRAT_DBG=1,
# LARDER_FILM stills at 1500,2100,2700,3300: main 5:4 Hard and 6:3 Hard (both open at 3600 s in hard2). Compares each league line
# with hard2's curve row for the same main game. Pushes stdout, stderr, the command and the stills to obs/films-hard-endgame/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-films-endgame'; $dir = 'D:\slime-moves5'; $exe = "$x\lw-e94b.exe"
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$rows = Get-Content 'C:\Users\Scott\Code\slime-curve-out\curve-e94ba27a-hard2.txt'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) films-endgame: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\films-hard.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function Short($l) { (@('how', 'ended', 'won', 'secs', 'alive', 'killed', 'origin') | ForEach-Object { if ($l -match " $_=(\S+)") { "$_=$($Matches[1])" } }) -join ' ' }
foreach ($e in 'STRAT_DBG', 'LARDER_FILM', 'LARDER_FILM_AT', 'LARDER_OBS', 'LARDER_VIEW_WGSL') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }
$head = (git -C $dir rev-parse --short=9 HEAD).Trim()
"exe: lw-e94b.exe MD5 $((Get-FileHash $exe -Algorithm MD5).Hash.ToLower()) (hard2's build of e94ba27a7); run from $dir at $head" | Set-Content "$x\sha.txt" -Encoding utf8
$dry = Get-Content 'D:\slime-hard2-out\dry-hard2.txt'
$jobs = @(
    @{ s = 5; d = 4; secs = 3600; at = '1500,2100,2700,3300' },
    @{ s = 6; d = 3; secs = 3600; at = '1500,2100,2700,3300' }
)
$summary = @()
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    foreach ($j in $jobs) {
        $tag = "$($j.s)-$($j.d)-$($j.secs)-hard"
        $dl = @($dry | Where-Object { $_ -match "^dry: main $($j.s) $($j.d) hard :: " })
        if ($dl.Count -ne 1) { Mile "no single dry line for main $($j.s):$($j.d) hard; skipping $tag"; continue }
        $argline = ($dl[0] -split ' :: ', 2)[1]; $argline = $argline.Substring($argline.IndexOf(' league=') + 1)
        if ($argline -notmatch '^league=(\d+):(\d+):3600:hard decided=(\S+) plan=(.+)$') { Mile "dry line for $tag not as expected: $($argline.Substring(0, 120))"; continue }
        $args2 = @("league=$($j.s):$($j.d):$($j.secs):hard", "decided=$($Matches[3])", "`"plan=$($Matches[4])`"")
        "$exe $($args2 -join ' ')" | Set-Content "$x\$tag.cmd.txt" -Encoding utf8
        $film = "$x\stills-$tag"; New-Item -ItemType Directory -Force $film | Out-Null
        while (@(Games).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 10 }
        while (OwnerPlaying) { Start-Sleep -Seconds 30 }
        $env:STRAT_DBG = '1'; $env:LARDER_FILM = $film; $env:LARDER_FILM_AT = $j.at
        $t0 = Get-Date
        try { $proc = Start-Process $exe -ArgumentList $args2 -WorkingDirectory $dir -WindowStyle Hidden -RedirectStandardOutput "$x\$tag.stdout.log" -RedirectStandardError "$x\$tag.stderr.log" -PassThru }
        finally { foreach ($e in 'STRAT_DBG', 'LARDER_FILM', 'LARDER_FILM_AT') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue } }
        $null = $proc.Handle; $proc.WaitForExit()
        $wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
        $lg = @(Get-Content "$x\$tag.stdout.log", "$x\$tag.stderr.log" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^league ' } | Select-Object -First 1)
        $cr = @($rows | Where-Object { $_ -match "^CURVE arm=main step=$($j.s) seed=$($j.d) pip=hard " } | Select-Object -First 1)
        $a = if ($lg.Count) { Short $lg[0] } else { '(no league line)' }; $b = if ($cr.Count) { Short $cr[0] } else { '(no curve row)' }
        $same = $true; foreach ($k2 in 'how', 'secs', 'alive') { $va = if ($a -match "$k2=(\S+)") { $Matches[1] } else { '' }; $vb = if ($b -match "$k2=(\S+)") { $Matches[1] } else { '' }; if ($va -ne $vb) { $same = $false } }
        $stills = @(Get-ChildItem $film -File -ErrorAction SilentlyContinue)
        $line = "$tag : exit $($proc.ExitCode), wall $wall s, $($stills.Count) stills; film: $a | curve row: $b | $(if ($same) { 'REPEATS (how, secs, alive)' } else { 'DOES NOT REPEAT' })"
        $summary += $line; Mile $line
    }
} finally {
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
}
$summary | Set-Content "$x\summary.txt" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\films-hard-endgame"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $x -Directory -Filter 'stills-*' | ForEach-Object { New-Item -ItemType Directory -Force "$dst\$($_.Name)" | Out-Null; Copy-Item "$($_.FullName)\*" "$dst\$($_.Name)" -Force }
    Get-ChildItem $x -File | Where-Object { $_.Extension -ne '.exe' } | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    git -C $gitDir add obs/films-hard-endgame 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Hard-collapse films (STRAT_DBG=1, main arm of hard2) at e94ba27a from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/films-hard-endgame).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
$mb = [math]::Round(((Get-ChildItem "$gitDir\obs\films-hard-endgame" -File -Recurse | Measure-Object Length -Sum).Sum) / 1MB, 1)
Mile "DONE: pushed obs/films-hard-endgame/ ($mb MB), commit $commit"