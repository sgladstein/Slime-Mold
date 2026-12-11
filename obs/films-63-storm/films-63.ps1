# One-off (2026-12-11): a STRAT_DBG film of hard4's big100 Hard 6:3 (open at 3600 s with the origin untouched though the army
# held 100+ from 1410 s), after ahead4 (runner PID 9716) ends, before the frame night's benches. The 98f56660c exe hard4 built
# (D:\slime-moves5\target\release\larder-world.exe of 12-10 23:37, copied to lw-98f5.exe), run from its own worktree D:\slime-films-63-storm\tree at 98f56660c,
# with big100's exact game arguments from hard4's dry run, STRAT_DBG=1, LARDER_FILM stills at 1410,1500,1600,1700. Checks the
# league line against hard4's curve row; pulls the DBG/JOBS/STRAT/FIGHT (and other STRAT_DBG) lines from 1400 to 1800 s into
# dbg-1400-1800.txt. Pushes everything to curve-out obs/films-63-storm/.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-films-63-storm'; $dir = 'D:\slime-films-63-storm\tree'; $exe = "$x\lw-98f5.exe"
$gitDir = 'C:\Users\Scott\Code\slime-curve-out\git'; $ms = 'C:\Users\Scott\Code\milestones.log'
$rows = Get-Content 'C:\Users\Scott\Code\slime-curve-out\curve-98f56660-hard4.txt'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) films-63-storm: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\films.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
function Short($l) { (@('how', 'ended', 'won', 'secs', 'alive', 'killed', 'mould', 'origin') | ForEach-Object { if ($l -match " $_=(\S+)") { "$_=$($Matches[1])" } }) -join ' ' }
foreach ($e in 'STRAT_DBG', 'LARDER_FILM', 'LARDER_FILM_AT', 'LARDER_OBS', 'LARDER_VIEW_WGSL') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue }
Mile "waiting for ahead4 (runner PID 9716) to end"
while (Get-Process -Id 9716 -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 30 }
while (@(Games).Count -gt 0) { Start-Sleep -Seconds 10 }
$head = (git -C $dir rev-parse --short=9 HEAD).Trim()
"exe: lw-98f5.exe MD5 $((Get-FileHash $exe -Algorithm MD5).Hash.ToLower()) (hard4's build of 98f56660c, 12-10 23:37); run from $dir at $head" | Set-Content "$x\sha.txt" -Encoding utf8
if ($head -ne '98f56660c') { Mile "DONE: STOPPED: the film worktree is at $head, not 98f56660c"; exit 1 }
$dl = @(Get-Content 'D:\slime-hard4-out\dry-hard4.txt' | Where-Object { $_ -match '^dry: big100 6 3 hard :: ' })
$argline = ($dl[0] -split ' :: ', 2)[1]; $argline = $argline.Substring($argline.IndexOf(' league=') + 1)
if ($dl.Count -ne 1 -or $argline -notmatch '^league=6:3:3600:hard decided=(\S+) plan=(.+)$') { Mile "DONE: STOPPED: big100 6:3 Hard dry line not as expected"; exit 1 }
$args2 = @('league=6:3:3600:hard', "decided=$($Matches[1])", "`"plan=$($Matches[2])`"")
$tag = 'big100-6-3-hard'
"$exe $($args2 -join ' ')" | Set-Content "$x\$tag.cmd.txt" -Encoding utf8
$film = "$x\stills-$tag"; New-Item -ItemType Directory -Force $film | Out-Null
$line = ''
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    while (OwnerPlaying) { Start-Sleep -Seconds 30 }
    while ((FreeGB) -lt 2) { Start-Sleep -Seconds 10 }
    $env:STRAT_DBG = '1'; $env:LARDER_FILM = $film; $env:LARDER_FILM_AT = '1410,1500,1600,1700'
    $t0 = Get-Date
    try { $proc = Start-Process $exe -ArgumentList $args2 -WorkingDirectory $dir -WindowStyle Hidden -RedirectStandardOutput "$x\$tag.stdout.log" -RedirectStandardError "$x\$tag.stderr.log" -PassThru }
    finally { foreach ($e in 'STRAT_DBG', 'LARDER_FILM', 'LARDER_FILM_AT') { Remove-Item "Env:\$e" -ErrorAction SilentlyContinue } }
    $null = $proc.Handle; $proc.WaitForExit()
    $wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
    $lg = @(Get-Content "$x\$tag.stdout.log", "$x\$tag.stderr.log" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^league ' } | Select-Object -First 1)
    $cr = @($rows | Where-Object { $_ -match '^CURVE arm=big100 step=6 seed=3 pip=hard ' } | Select-Object -First 1)
    $a = if ($lg.Count) { Short $lg[0] } else { '(no league line)' }; $b = if ($cr.Count) { Short $cr[0] } else { '(no curve row)' }
    $same = $true; foreach ($k2 in 'how', 'secs', 'alive', 'killed', 'mould', 'origin') { $va = if ($a -match "$k2=(\S+)") { $Matches[1] } else { '' }; $vb = if ($b -match "$k2=(\S+)") { $Matches[1] } else { '' }; if ($va -ne $vb) { $same = $false } }
    $stills = @(Get-ChildItem $film -File -ErrorAction SilentlyContinue)
    $line = "$tag : exit $($proc.ExitCode), wall $wall s, $($stills.Count) stills; film: $a | curve row: $b | $(if ($same) { 'REPEATS (how, secs, alive, killed, mould, origin)' } else { 'DOES NOT REPEAT' })"
    Mile $line
} finally {
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
}
$dbg = @(Get-Content "$x\$tag.stderr.log", "$x\$tag.stdout.log" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^[A-Z][A-Z_]+ t ([\d.]+)' -and [double]$Matches[1] -ge 1400 -and [double]$Matches[1] -le 1800 })
$dbg | Set-Content "$x\dbg-1400-1800.txt" -Encoding utf8
$line, "dbg lines 1400-1800: $($dbg.Count)" | Set-Content "$x\summary.txt" -Encoding utf8
$commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$gitDir\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $gitDir pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$gitDir\obs\films-63-storm"; New-Item -ItemType Directory -Force "$dst\stills-$tag" | Out-Null
    Copy-Item "$film\*" "$dst\stills-$tag" -Force
    Get-ChildItem $x -File | Where-Object { $_.Extension -ne '.exe' } | ForEach-Object { Copy-Item $_.FullName $dst -Force }
    git -C $gitDir add obs/films-63-storm 2>&1 | Out-Null
    git -C $gitDir commit --quiet -m "Film of hard4 big100 Hard 6:3 (STRAT_DBG, stills 1410-1700) on 98f56660c from $env:COMPUTERNAME" 2>&1 | Out-Null
    git -C $gitDir push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $gitDir log -1 --format=%h -- obs/films-63-storm).Trim(); break }
    git -C $gitDir pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
New-Item -ItemType File -Force 'D:\slime-perf-out\frame-night\go.flag' | Out-Null
Mile "DONE (frame night go.flag set): pushed obs/films-63-storm/ ($((@(Get-ChildItem $x -File) + @(Get-ChildItem $film -File) | Where-Object { $_.Extension -ne ".exe" } | Measure-Object Length -Sum).Sum / 1MB -as [int]) MB), commit $commit; $($dbg.Count) DBG lines 1400-1800"
