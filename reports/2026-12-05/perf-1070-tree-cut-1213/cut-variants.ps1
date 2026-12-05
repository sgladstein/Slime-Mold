# Writes the tree-cut variants into -Out and prints their MD5s; exits 1 on a wrong find count. UTF-8 handling as noarr-variants.ps1:
# sources from `git show <rev>:src/world/view.wgsl` (raw bytes via cmd redirect), read with ReadAllText(UTF8), written UTF-8 no BOM.
param([string]$Out)
$Repo = 'D:\slime-t-trees-repo'
$utf8 = New-Object System.Text.UTF8Encoding($false)
function Blob([string]$rev, [string]$file) { cmd /c "git -C $Repo show ${rev}:src/world/view.wgsl > `"$file`""; [IO.File]::ReadAllText($file, [Text.Encoding]::UTF8) }
New-Item -ItemType Directory -Force $Out | Out-Null
$cut = Blob 'f7a8f8a8a' "$Out\src-f7a8f8a8a.wgsl"
$pre = Blob '3e69eb1e8' "$Out\src-3e69eb1e8.wgsl"
$f = 'fn tree_site() -> u32 { if (P.plant_at < 64u) { return 0u; } return news[P.plant_at - 64u + 32u]; }'
$n = ([regex]::Matches($cut, [regex]::Escape($f))).Count
$v = [ordered]@{ 'cut' = $cut; 'pre' = $pre; 'notrees' = $cut.Replace($f, 'fn tree_site() -> u32 { return 0u; }') }
foreach ($k in $v.Keys) { [IO.File]::WriteAllText("$Out\v-$k.wgsl", $v[$k], $utf8); "v-$k $((Get-FileHash "$Out\v-$k.wgsl" -Algorithm MD5).Hash.ToLower())" }
if ($n -ne 1) { "FIND: tree_site found $n times"; exit 1 }
