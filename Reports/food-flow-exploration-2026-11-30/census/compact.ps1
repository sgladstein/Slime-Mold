# One line a game from a census summary.txt (keep.ps1, part2.ps1): walkers
# and crystals held at 1, 5 and 10 minutes, the ceiling, landing size and
# upkeep at 10. Short enough to paste back into a thread.
param([string]$Summary = "keep-out\summary.txt")
"tag`tw60`tw300`th300`tw600`th600`tceil600`tlanded`tupk600`texit"
$tag = $null; $row = @{}
function Flush { if ($tag) { "$tag`t$($row.w60)`t$($row.w300)`t$($row.h300)`t$($row.w600)`t$($row.h600)`t$($row.c600)`t$($row.landed)`t$($row.u600)`t$($row.exit)" } }
foreach ($line in Get-Content $Summary) {
    if ($line -match '^== (\S+) \(depth \S+\) exit (\S+)') { Flush; $tag = $Matches[1]; $row = @{ exit = $Matches[2] }; continue }
    if ($line -match '^ceiling t (60|300|600) s: slime (\d+), holds (\d+) crystals.*ceiling (\d+) \(landed (\d+)\), upkeep x([\d.]+)') {
        $t = $Matches[1]
        $row["w$t"] = $Matches[2]; $row["h$t"] = $Matches[3]
        if ($t -eq "600") { $row.c600 = $Matches[4]; $row.landed = $Matches[5]; $row.u600 = $Matches[6] }
    }
}
Flush
