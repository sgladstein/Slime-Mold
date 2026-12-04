# One-off (2026-12-04): repeat probe for storm4's `same` arm parting from main, at e881216ec in D:\slime-moves5 (built, unchanged).
# Game 5:1:hard, main's and same's exact commands from storm4's dry run (D:\slime-storm4-out\dry.txt), with only the seconds cap
# changed from 900 to 180. Under our holds, solo, one game at a time, each with LARDER_HASH=1 (set only for that run):
# main-a, main-b, main-c, same-a. Each run's stdout and stderr go whole to its own file in this folder.
$ErrorActionPreference = "Continue"
$x = 'D:\slime-perf-out\repeat-storm4'; $tree = 'D:\slime-moves5'; $exe = "$tree\target\release\larder-world.exe"
$ms = 'C:\Users\Scott\Code\milestones.log'
$holdFiles = @('C:\Users\Scott\Code\gpu-timing.lock', 'D:\slime-recheck-out\recheck-running.flag', 'C:\Users\Scott\Code\perf-hold.flag')
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) repeat-storm4: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }; "$(Get-Date -Format o) $m" | Add-Content "$x\repeat.log" }
function Games { @(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'") }
function OwnerPlaying { @(Games | Where-Object { $_.ExecutablePath -like 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 }
Remove-Item Env:\LARDER_HASH -ErrorAction SilentlyContinue
$head = (git -C $tree rev-parse --short=9 HEAD).Trim()
if ($head -ne 'e881216ec' -or -not (Test-Path $exe)) { Mile "D:\slime-moves5 is at $head, not e881216ec, or has no exe; not running"; exit 1 }
$dry = Get-Content 'D:\slime-storm4-out\dry.txt'
$cmdOf = @{}
foreach ($arm in 'main', 'same') {
    $l = @($dry | Where-Object { $_ -match "^dry: $arm 5 1 hard :: " } | Select-Object -First 1)
    if (-not $l.Count -or $l[0] -notmatch ' :: \S+ (league=\S+) (decided=\S+) plan=(\S+)$') { Mile "no dry line for $arm 5:1:hard; not running"; exit 1 }
    $league = $Matches[1] -replace ':900:', ':180:'
    $cmdOf[$arm] = [string[]]@($league, $Matches[2], "`"plan=$($Matches[3])`"")
    "$arm : $exe $($cmdOf[$arm] -join ' ')" | Add-Content "$x\commands.txt"
}
$runs = @(@('main-a', 'main'), @('main-b', 'main'), @('main-c', 'main'), @('same-a', 'same'))
try {
    foreach ($h in $holdFiles) { New-Item -ItemType File -Force $h | Out-Null }
    Mile "holds set; waiting for an idle PC"
    while (@(Games | Where-Object { $_.ExecutablePath -notlike 'C:\Users\Scott\Code\Slime Mold\*' }).Count -gt 0 -or @(Get-Process cargo, rustc -ErrorAction SilentlyContinue).Count -gt 0) { Start-Sleep -Seconds 10 }
    Mile "PC idle; running main-a, main-b, main-c, same-a (5:1:hard, cap 180 s, LARDER_HASH=1)"
    foreach ($run in $runs) {
        $name = $run[0]; $arm = $run[1]
        while (OwnerPlaying) { Start-Sleep -Seconds 30 }
        $env:LARDER_HASH = '1'
        $t0 = Get-Date
        try { $proc = Start-Process $exe -ArgumentList $cmdOf[$arm] -WorkingDirectory $tree -WindowStyle Hidden -RedirectStandardOutput "$x\$name.stdout" -RedirectStandardError "$x\$name.stderr" -PassThru }
        finally { Remove-Item Env:\LARDER_HASH -ErrorAction SilentlyContinue }
        $null = $proc.Handle; $proc.WaitForExit()
        $wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
        $sw = New-Object System.IO.StreamWriter("$x\$name.txt", $false, (New-Object System.Text.UTF8Encoding($false)))
        $sw.WriteLine("run $name ($arm) : $exe $($cmdOf[$arm] -join ' ') ; env LARDER_HASH=1 ; exit $($proc.ExitCode) ; wall $wall s"); $sw.WriteLine('--- stdout ---')
        foreach ($ln in [System.IO.File]::ReadLines("$x\$name.stdout")) { $sw.WriteLine($ln) }
        $sw.WriteLine('--- stderr ---')
        foreach ($ln in [System.IO.File]::ReadLines("$x\$name.stderr")) { $sw.WriteLine($ln) }
        $sw.WriteLine("--- rc=$($proc.ExitCode) wall=$wall s"); $sw.Close()
        Remove-Item "$x\$name.stdout", "$x\$name.stderr" -ErrorAction SilentlyContinue
        Mile "$name done: exit $($proc.ExitCode), wall $wall s"
    }
} finally {
    Remove-Item Env:\LARDER_HASH -ErrorAction SilentlyContinue
    foreach ($h in $holdFiles) { Remove-Item $h -Force -ErrorAction SilentlyContinue }
    Mile "holds released; runs done"
}
