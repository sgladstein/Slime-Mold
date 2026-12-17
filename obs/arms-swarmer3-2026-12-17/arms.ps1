# One-off (2026-12-16): arms-swarmer3 for the Squad lane (coordinator relay, 12-17 16:45Z). Every line of scripts/arms-queue.txt on
# claude/swarmer-counter2-1797464064, played as .github/workflows/arms.yml plays it: league=DEPTH:SEED:SECS "plan=<run bot's plan, the
# dials= added to every planet's part>". Own worktree D:\slime-arms2. Two at a time. Before each game: Scott not playing, no input for
# 10 min, 2 GB of RAM free. Not kept from the workflow: WGPU_BACKEND=vulkan (its runner's software driver); the card's default is used.
$ErrorActionPreference = 'Continue'
$x = 'D:\slime-arms3-out'; $Repo = 'D:\slime-t-trees-repo'; $Tree = 'D:\slime-arms2'; $branch = 'claude/swarmer-counter2-1797464064'
$ms = 'C:\Users\Scott\Code\milestones.log'; $rows = "$x\rows.txt"
function Mile($m) { for ($k = 0; $k -lt 5; $k++) { try { "$(Get-Date -Format o) arms-swarmer3: $m" | Add-Content $ms -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } } }
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class LastInA3 { [StructLayout(LayoutKind.Sequential)] struct LII { public uint cbSize; public uint dwTime; } [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p); public static double IdleMinutes() { LII l = new LII(); l.cbSize = (uint)Marshal.SizeOf(l); if (!GetLastInputInfo(ref l)) return 0; return (unchecked((uint)Environment.TickCount - l.dwTime)) / 60000.0; } }'
function WhyWait { if (@(Get-CimInstance Win32_Process -Filter "Name='larder-world.exe'" | Where-Object { $_.ExecutablePath -notlike 'D:\*' }).Count) { return 'Scott is playing' }; if ([LastInA3]::IdleMinutes() -lt 10) { return 'Scott is active' }; if (Test-Path 'C:\Users\Scott\Code\gpu-timing.lock') { return 'a timing job holds the card' }; $f = (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB; if ($f -lt 2) { return 'under 2 GB of RAM free' }; $null }

# Starts after the queue (chain2.ps1, PID 10056) ends with wave2: waits on that process's handle, taken now.
$q = Get-Process -Id 10056 -ErrorAction SilentlyContinue; if ($q -and (Get-CimInstance Win32_Process -Filter 'ProcessId=10056').CommandLine -like '*chain2.ps1*') { Mile 'waits for the queue (wave2) to end'; $q.WaitForExit() }
git -C $Repo fetch --quiet origin "+refs/heads/${branch}:refs/remotes/origin/$branch" 2>&1 | Out-Null
$want = (git -C $Repo rev-parse --short=9 "origin/$branch").Trim()
if (-not (Test-Path $Tree)) { git -C $Repo worktree add --quiet --detach $Tree $want 2>&1 | Out-Null } else { git -C $Tree checkout --quiet --detach $want 2>&1 | Out-Null }
$sha9 = (git -C $Tree rev-parse --short=9 HEAD).Trim()
$env:CARGO_TARGET_DIR = 'D:\slime-arms2-target'
$bp = Start-Process cargo -ArgumentList 'build', '--release', '--locked', '--bin', 'larder-world' -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardOutput "$x\build.out" -RedirectStandardError "$x\build.err" -PassThru
try { $bp.PriorityClass = 'BelowNormal' } catch {}
$null = $bp.Handle; $bp.WaitForExit(); Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
Mile "SHA=$sha9 ($(git -C $Tree log -1 --format='%s')): build rc $($bp.ExitCode); $(Get-Content "$x\build.err" -Tail 1)"
if ($bp.ExitCode -ne 0 -or $sha9 -ne $want) { Mile 'DONE: ENDED: build failed or wrong SHA; nothing played'; exit 1 }
$exe = "$x\larder-world-$sha9.exe"; Copy-Item 'D:\slime-arms2-target\release\larder-world.exe' $exe -Force
$plan0 = (Get-Content "$Tree\scripts\run-bot-plan.txt" | Where-Object { $_ -notmatch '^#' -and $_.Trim() } | Select-Object -First 1).Trim()
$queue = @(Get-Content "$Tree\scripts\arms-queue.txt" | Where-Object { $_ -notmatch '^#' -and $_.Trim() } | ForEach-Object { $_.Trim() })
$nul = "$x\empty.txt"; [IO.File]::WriteAllText($nul, ''); $hdr = "# $sha9"
if (-not (Test-Path $rows) -or (Get-Content $rows -TotalCount 1) -ne $hdr) { $hdr | Set-Content $rows -Encoding utf8 }
$live = @(); $i = 0; $bad = 0; $said = ''; $t0 = Get-Date
Mile "STARTED: $($queue.Count) games, two at a time"
while ($i -lt $queue.Count -or $live.Count) {
    $still = @()
    foreach ($g in $live) {
        $mins = ((Get-Date) - $g.t).TotalMinutes; $killed = $false
        if (-not $g.p.HasExited -and $mins -gt 90) { Stop-Process -Id $g.p.Id -Force; $g.p.WaitForExit(); $killed = $true }
        if (-not $g.p.HasExited) { $still += $g; continue }
        $wall = [int]((Get-Date) - $g.t).TotalSeconds; $g.p.WaitForExit()
        $lines = @(Get-Content $g.o | Where-Object { $_ -match '^league ' })
        foreach ($l in $lines) { "ARMS arm=$($g.arm) depth=$($g.depth) seed=$($g.seed) wall=$wall $l" | Add-Content $rows -Encoding utf8 }
        if ($killed -or $g.p.ExitCode -ne 0 -or -not $lines.Count) { $bad++; $w = "ARMS failed $($g.arm) $($g.depth) $($g.seed): exit $($g.p.ExitCode)$(if ($killed) { ', stopped after 90 min' }), $($lines.Count) league lines; stderr: $((Get-Content $g.e -Tail 3) -join ' / ')"; $w | Add-Content $rows -Encoding utf8; Mile $w }
        else { Mile "$($g.arm) $($g.depth) $($g.seed) done, wall $wall s" }
    }
    $live = $still
    if ($i -lt $queue.Count -and $live.Count -lt 2) {
        $w = WhyWait
        if (-not $w) {
            $said = ''; $f = @($queue[$i] -split '\s+'); $i++; $arm, $depth, $seed, $secs = $f[0..3]
            if (Select-String -Path $rows -Pattern "arm=$arm depth=$depth seed=$seed " -Quiet) { continue }
            $plan = $plan0; $more = @()
            foreach ($t in @($f | Select-Object -Skip 4)) { if ($t.StartsWith('dials=')) { $d = $t.Substring(6); $plan = $plan.Replace('|', ",$d|") + ",$d" } else { $more += $t } }
            $n = "$x\games\$arm-$depth-$seed"; $argv = @("league=${depth}:${seed}:$secs", "`"plan=$plan`"") + $more
            "$exe $($argv -join ' ')" | Set-Content "$n.cmd.txt" -Encoding utf8
            $p = Start-Process $exe -ArgumentList $argv -WorkingDirectory $Tree -WindowStyle Hidden -RedirectStandardInput $nul -RedirectStandardOutput "$n.out" -RedirectStandardError "$n.err" -PassThru
            $null = $p.Handle; try { $p.PriorityClass = 'BelowNormal' } catch {}
            $live += @{ p = $p; t = Get-Date; arm = $arm; depth = $depth; seed = $seed; o = "$n.out"; e = "$n.err" }
            Start-Sleep -Seconds 45; continue   # let its memory settle before the next check
        }
        if ($w -ne $said -and -not $live.Count) { $said = $w; Mile "WAITS: $w ($i of $($queue.Count) started)" }
    }
    Start-Sleep -Seconds 15
}
Mile "PLAYED: $(@(Get-Content $rows | Where-Object { $_ -match '^ARMS arm=' }).Count) rows, $bad failed, wall $([int]((Get-Date) - $t0).TotalMinutes) min; rows in $rows"
# the raw rows to curve-out
$g = 'C:\Users\Scott\Code\slime-curve-out\git'; $commit = 'FAILED'
for ($i = 1; $i -le 5; $i++) {
    while (Test-Path "$g\.git\index.lock") { Start-Sleep -Seconds 10 }
    git -C $g pull --quiet origin curve-out 2>&1 | Out-Null
    $dst = "$g\obs\arms-swarmer3-2026-12-17"; New-Item -ItemType Directory -Force $dst | Out-Null
    Copy-Item $rows, 'D:\slime-arms3-out\arms.ps1' $dst -Force
    git -C $g add obs/arms-swarmer3-2026-12-17 2>&1 | Out-Null
    git -C $g commit --quiet -m "arms-swarmer3: $($queue.Count) games of $branch at $sha9 on the 1070" 2>&1 | Out-Null
    git -C $g push --quiet origin curve-out 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { $commit = (git -C $g log -1 --format=%h -- obs/arms-swarmer3-2026-12-17).Trim(); break }
    git -C $g pull --rebase --quiet origin curve-out 2>&1 | Out-Null; Start-Sleep -Seconds 20
}
Mile "DONE: pushed obs/arms-swarmer3-2026-12-17, commit $commit"