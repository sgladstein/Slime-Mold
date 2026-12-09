# One-off (2026-12-08): hard-collapse films for the bot thread, after wildlife A/B 2 (wild2.ps1, PID 17036) ends. The b911f30c9
# exe distil1 built (D:\slime-moves5\target\release\larder-world.exe, copied to D:\slime-films-hard\lw-b911.exe), run from
# D:\slime-moves5 (at b911f30c9) with the main arm's exact game arguments from distil1's dry run (decided= and plan= as passed),
# only league='s seconds shortened. One game at a time, STRAT_DBG=1, LARDER_FILM stills at the asked game seconds:
#   5:3:240:hard at 150,165,170,175,180,190,210; 6:4:360:hard at 190,200,205,210,320,330,335,340; 5:1:140:hard at 80,90,95,100,110.
# Compares each league line with distil1's curve row for the same main game. Pushes stdout, stderr and the stills to obs/films-hard-collapse/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-films-hard'; $dir = 'D:\slime-moves5'; $exe = "$x\lw-b911.exe"
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$rows = Get-Content 'C:\Users\Scott\Code\slime-curve-out\curve-b911f30c-distil1.txt'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) films-hard: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\films-hard.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function Short($l) { (@('how', 'ended', 'won', 'secs', 'alive', 'killed', 'origin') | ForEach-Object { if ($l -match " $_=(\S+)") { "$_=$($Matches[1])" } }) -join ' ' }
foreach ($e in 'STRAT_DBG', 'LARDER_FILM', 'LARDER_FILM_AT', 'LARDER_OBS', 'LARDER_VIEW_WGSL') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }
Mile "waiting for wildlife A/B 2 (PID 17036) to end"
while (Get-Process -Id 17036 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 20 }
$head = (git -C $dir rev-parse --short=9 HEAD).Trim()
"exe: lw-b911.exe MD5 $((Get-FileHash $exe -Algorithm MD5).Hash.ToLower()) (distil1's build of b911f30c9); run from $dir at $head" | Set-Content "$x\sha.txt" -Encoding utf8
$dry = Get-Content 'D:\slime-distil1-out\dry.txt'
$jobs = @(
    @{ s = 5; d = 3; secs = 240; at = '150,165,170,175,180,190,210' },
    @{ s = 6; d = 4; secs = 360; at = '190,200,205,210,320,330,335,340' },
    @{ s = 5; d = 1; secs = 140; at = '80,90,95,100,110' }
)
$summary = @()
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    foreach ($j in $jobs) {
        $tag = "$($j.s)-$($j.d)-$($j.secs)-hard"
        $dl = @($dry | Where-Object { $_ -match "^dry: main $($j.s) $($j.d) hard :: " })
        if ($dl.Count -ne 1) { Mile "no single dry line for main $($j.s):$($j.d) hard; skipping $tag"; continue }
        $argline = ($dl[0] -split ' :: ', 2)[1]; $argline = $argline.Substring($argline.IndexOf(' league=') + 1)
        if ($argline -notmatch '^league=(\d+):(\d+):1800:hard decided=(\S+) plan=(.+)$') { Mile "dry line for $tag not as expected: $($argline.Substring(0, 120))"; continue }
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
    $dst = "$gitDir\obs\films-hard-collapse"; New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem $x -Directory -Filter 'stills-*' | ForEach-Object { New-Item -ItemType Directory -Force "$dst\$($_.Name)" | Out-Null; Copy-Item "$($_.FullName)\*" "$dst\$($_.Name)" -Force }
    Get-ChildItem $x -File | Where-Object { $_.Extension -ne '.exe' } | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    git -C $gitDir add obs/films-hard-collapse 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Hard-collapse films (STRAT_DBG=1, main arm of distil1) at b911f30c from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/films-hard-collapse).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
$mb = [math]::Round(((Get-ChildItem "$gitDir\obs\films-hard-collapse" -File -Recurse | Measure-Object Length -Sum).Sum) / 1MB, 1)
Mile "DONE: pushed obs/films-hard-collapse/ ($mb MB), commit $commit"
