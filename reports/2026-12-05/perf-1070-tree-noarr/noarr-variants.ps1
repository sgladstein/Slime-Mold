# Shared by the pre-check and noarr.ps1: writes variants A-D into $args[0] and prints their MD5s; exits 1 on a wrong find count.
param([string]$Out)
$Repo = 'D:\slime-t-trees-repo'
$utf8 = New-Object System.Text.UTF8Encoding($false)
function Blob([string]$rev, [string]$file) { cmd /c "git -C $Repo show ${rev}:src/world/view.wgsl > `"$file`""; [IO.File]::ReadAllText($file, [Text.Encoding]::UTF8) }
New-Item -ItemType Directory -Force $Out | Out-Null
$a = Blob '5a64a1945' "$Out\src-5a64a1945.wgsl"
$b = Blob 'bc1f04b62' "$Out\src-bc1f04b62.wgsl"
$bad = @()
$f1 = 'tree_one(&o, p, tr, r, burn, form, (t >> 28u) & 7u, aa);'; $n1 = ([regex]::Matches($a, [regex]::Escape($f1))).Count
if ($n1 -ne 1) { $bad += "C: find-text found $n1 times" }
$f2 = 'let n = u32(lay.x);'; $n2 = ([regex]::Matches($a, [regex]::Escape($f2))).Count
if ($n2 -ne 2) { $bad += "D: find-text found $n2 times" }
$v = [ordered]@{ 'A' = $a; 'B' = $b; 'C' = $a.Replace($f1, 'o.key = max(o.key, r + burn);'); 'D' = $a.Replace($f2, 'let n = u32(lay.x) / 2u;') }
$want = @{ 'A' = '18974487664e226bd2c8ac5748c67125'; 'B' = 'b66f49f2db82ae1a3ee260fa314d25a5'; 'C' = '3c5cc7f2d4cb737561df09d08612d6c8'; 'D' = 'ae6b813b1d821f9486a5707e4ffe3832' }
foreach ($k in $v.Keys) {
    [IO.File]::WriteAllText("$Out\v-$k.wgsl", $v[$k], $utf8)
    $h = (Get-FileHash "$Out\v-$k.wgsl" -Algorithm MD5).Hash.ToLower()
    "v-$k $h $(if ($h -eq $want[$k]) { 'matches' } else { "EXPECTED $($want[$k])" })"
}
if ($bad.Count) { "FIND: $($bad -join '; ')"; exit 1 }
