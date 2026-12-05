param(
    [switch]$DryRun,
    [string]$Repo = "D:\slime-t-trees-repo",
    [string]$Tree = "D:\slime-t-trees",
    [string]$Out = "D:\slime-perf-out\eco-cost",
    [int]$Rounds = 2
)
$ErrorActionPreference = "Continue"
$ram = (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB
$disk = (Get-PSDrive D).Free / 1GB
"free RAM {0:N1} GB, free D: {1:N1} GB" -f $ram, $disk
if (-not $DryRun -and ($ram -lt 2 -or $disk -lt 4)) { throw "Not enough free RAM (2 GB) or disk (4 GB): stop and report these two numbers." }
$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$dir = Join-Path $Out $stamp
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$env:CARGO_TARGET_DIR = "$Tree-target"
$env:CARGO_BUILD_JOBS = "2"
$bins = "$Tree-bins"
New-Item -ItemType Directory -Force -Path $bins | Out-Null
function Step([string]$what, [scriptblock]$do) { if ($DryRun) { "dry: $what"; return }; "== $what"; & $do }

Step "fetch" { git -C $Repo fetch origin main }
if (-not (Test-Path $Tree)) { Step "worktree add $Tree" { git -C $Repo worktree add --detach $Tree origin/main } }
function Build([string]$name, [string]$rev) {
    Step "build $name at $rev" {
        git -C $Tree checkout --detach $rev
        Push-Location $Tree
        cargo build --release --locked --bin larder-world 2>&1 | Select-Object -Last 3
        Pop-Location
        Copy-Item "$env:CARGO_TARGET_DIR\release\larder-world.exe" "$bins\lw-$name.exe" -Force
        git -C $Tree rev-parse --short=8 HEAD | Add-Content (Join-Path $dir "shas.txt")
    }
}
Build "before" "bc9f9167"
Build "eco" "5ea9b116"
if (-not $DryRun) {
    $src = (Get-Content -Raw "$Tree\src\world\view.wgsl") -replace "`r`n", "`n"
    $old = "fn tree_site() -> u32 { if (P.plant_at < 64u) { return 0u; } return news[P.plant_at - 64u + 32u]; }"
    if (-not $src.Contains($old)) { throw "tree_site text not found: stop and report" }
    [IO.File]::WriteAllText((Join-Path $dir "v-notrees.wgsl"), $src.Replace($old, "fn tree_site() -> u32 { return 0u; }"))
}
$views = [ordered]@{
    "valley-z6"  = "map=planet:4:1 bench=3 hand=farm screen=3840x2160 centre=530,140,6 viewpasses=120 detail=50"
    "meadow-z6"  = "map=planet:1:1 bench=3 hand=farm screen=3840x2160 centre=760,300,6 viewpasses=120 detail=50"
    "fen-z6"     = "map=planet:3:1 bench=3 hand=farm screen=3840x2160 centre=60,240,6 viewpasses=120 detail=50"
    "high-z6"    = "map=planet:6:1 bench=3 hand=farm screen=3840x2160 centre=790,110,6 viewpasses=120 detail=50"
    "jungle-z6"  = "map=planet:5:1 bench=3 hand=farm screen=3840x2160 centre=630,220,6 viewpasses=120 detail=50"
    "valley-z12" = "map=planet:4:1 bench=3 hand=farm screen=3840x2160 centre=530,140,12 viewpasses=120 detail=50"
}
$runs = @(@("eco", "$bins\lw-eco.exe", ""), @("eco-notrees", "$bins\lw-eco.exe", (Join-Path $dir "v-notrees.wgsl")), @("before", "$bins\lw-before.exe", ""))
if (-not $DryRun) { "cool-down 60 s"; Start-Sleep -Seconds 60 }
$summary = Join-Path $dir "summary.txt"
for ($r = 1; $r -le $Rounds; $r++) {
    foreach ($v in $views.Keys) {
        foreach ($run in $runs) {
            $name = "r$r-$v-$($run[0])"
            $cmd = "`"$($run[1])`" $($views[$v])"
            if ($DryRun) { "dry: $name :: LARDER_VIEW_WGSL=$($run[2]) $cmd"; continue }
            if ($run[2] -eq "") { Remove-Item Env:LARDER_VIEW_WGSL -ErrorAction SilentlyContinue } else { $env:LARDER_VIEW_WGSL = $run[2] }
            $file = Join-Path $dir "$name.txt"
            "== $name" | Set-Content $file
            Push-Location $Tree
            cmd /c "$cmd 2>&1" | Add-Content $file
            Pop-Location
            $lines = Get-Content $file | Select-String -Pattern "machine at the start|view, every pass|^\s+(base|prep|marks|compose|specks|drain)\s"
            "== $name" | Add-Content $summary
            $lines | ForEach-Object { $_.Line } | Add-Content $summary
        }
    }
}
Remove-Item Env:LARDER_VIEW_WGSL -ErrorAction SilentlyContinue
if (-not $DryRun) { "done: $dir"; Get-Content $summary }
