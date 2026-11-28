<title>Twelve-Step Curve</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=IBM+Plex+Sans:wght@400;500;600&family=IBM+Plex+Mono:wght@400;500&family=Space+Grotesk:wght@500;600&display=swap">
<style>
/* Layout: one reading column; a 12x3 step-by-pip grid up top, the full table below. */
:root{
  --bg:#f6f5f8; --panel:#ffffff; --fg:#1d1b26; --muted:#6a6578; --line:#dedbe6;
  --accent:#4b3fa0;
  --won:#2f7d4f; --won-bg:#dcefe3; --some:#9a6a12; --some-bg:#f6ead0; --zero:#a13a3a; --zero-bg:#f5dede; --none-bg:#eceaf1;
  --display:"Space Grotesk",system-ui,sans-serif; --body:"IBM Plex Sans",system-ui,sans-serif; --mono:"IBM Plex Mono",ui-monospace,monospace;
}
@media (prefers-color-scheme: dark){:root:not([data-theme="light"]){
  --bg:#15131c; --panel:#1e1b28; --fg:#ebe8f3; --muted:#a29cb4; --line:#34303f; --accent:#a99cff;
  --won:#7fd3a0; --won-bg:#1f3a2b; --some:#e7bf6a; --some-bg:#3d3119; --zero:#f08c8c; --zero-bg:#3e2124; --none-bg:#262230; color-scheme:dark}}
:root[data-theme="dark"]{
  --bg:#15131c; --panel:#1e1b28; --fg:#ebe8f3; --muted:#a29cb4; --line:#34303f; --accent:#a99cff;
  --won:#7fd3a0; --won-bg:#1f3a2b; --some:#e7bf6a; --some-bg:#3d3119; --zero:#f08c8c; --zero-bg:#3e2124; --none-bg:#262230; color-scheme:dark}
body{background:var(--bg);color:var(--fg);font-family:var(--body);font-size:15px;line-height:1.55}
.wrap{max-width:980px;margin:0 auto;padding-block:32px 56px;padding-left:max(16px,env(safe-area-inset-left,0px));padding-right:max(16px,env(safe-area-inset-right,0px));display:flex;flex-direction:column;gap:28px}
h1,h2{font-family:var(--display);text-wrap:balance;margin:0}
h1{font-size:2rem;font-weight:600}
h2{font-size:1.2rem;font-weight:600}
.eyebrow{font-family:var(--mono);font-size:.75rem;letter-spacing:.08em;text-transform:uppercase;color:var(--accent)}
p{margin:0;max-width:68ch}
.muted{color:var(--muted)}
section{display:flex;flex-direction:column;gap:12px}
.verdict{background:var(--panel);border:1px solid var(--line);border-radius:10px;padding:18px 20px;display:flex;flex-direction:column;gap:10px}
.checks{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:8px}
.checks li{display:flex;gap:10px;align-items:baseline}
.pill{font-family:var(--mono);font-size:.75rem;padding:1px 8px;border-radius:99px;white-space:nowrap}
.pill.all,.pill.yes{background:var(--won-bg);color:var(--won)}
.pill.some,.pill.part{background:var(--some-bg);color:var(--some)}
.pill.zero,.pill.no{background:var(--zero-bg);color:var(--zero)}
.scroll{overflow-x:auto}
.grid{display:grid;grid-template-columns:64px repeat(12,minmax(52px,1fr));gap:4px;min-width:720px;font-variant-numeric:tabular-nums}
.gh{display:flex;flex-direction:column;align-items:center;font-size:.72rem;color:var(--muted)}
.gh b{font-family:var(--mono);color:var(--fg);font-size:.85rem}
.rh{display:flex;align-items:center;font-weight:600;font-size:.85rem}
.c{height:44px;border-radius:6px;display:flex;align-items:center;justify-content:center;font-family:var(--mono);font-size:.85rem}
.c.all{background:var(--won-bg);color:var(--won)}
.c.some{background:var(--some-bg);color:var(--some)}
.c.zero{background:var(--zero-bg);color:var(--zero)}
.c.none{background:var(--none-bg);color:var(--muted)}
.legend{display:flex;flex-wrap:wrap;gap:14px;font-size:.8rem;color:var(--muted)}
.legend span{display:inline-flex;gap:6px;align-items:center}
.sw{width:12px;height:12px;border-radius:3px;display:inline-block}
table{border-collapse:collapse;width:100%;min-width:720px;font-size:.88rem;font-variant-numeric:tabular-nums}
th,td{padding:7px 10px;border-bottom:1px solid var(--line);text-align:left}
th{font-size:.75rem;text-transform:uppercase;letter-spacing:.05em;color:var(--muted);font-weight:500}
td.n,th.n{text-align:right;font-family:var(--mono)}
ul.notes{margin:0;padding-left:20px;display:flex;flex-direction:column;gap:6px;max-width:72ch}
code{font-family:var(--mono);font-size:.85em}
</style>
<div class="wrap">
<header style="display:flex;flex-direction:column;gap:8px">
  <div class="eyebrow">Milestone 2 · test 3 · run bot, 28 Nov 2026</div>
  <h1>Twelve-Step Curve</h1>
  <p class="muted">The run bot plays each of the twelve star-map steps on Safe, Fair and Hard, seeds 1 to 3, on build <code>a4b06d73</code>. The arm shown is <b>scott</b>, the bot playing your 11-28 build (carbine with Split, Rate, Range and a torch needle; Armour, Heavier shots, Faster trigger, Longer barrels, Fireproof). It is now the run bot's own plan.</p>
</header>

<section class="verdict" aria-label="Test 3 verdict">
  <h2>Test 3 is not met yet</h2>
  <ul class="checks">
    <li><span class="pill no">no</span><span><b>No step is a wall for every plan.</b> Every arm lost every game on steps 7 and 8 (Sporer), 11 (the second Grudge) and 12 (Dozer).</span></li>
    <li><span class="pill part">mostly</span><span><b>Later steps cost more.</b> Soldiers lost per planet on Safe and Fair rise from 0 to 6 on steps 1 and 2, to 3 to 42 on steps 3 to 6, and 23 to 87 from step 7. Steps 5 and 6 are easier than 4 for this build.</span></li>
    <li><span class="pill part">mostly</span><span><b>Hard costs more than Fair, Fair more than Safe.</b> Hard was never won (step 1 offers no Hard). Fair is won as often as Safe only on steps 2, 5 and 6. In soldiers lost, Fair cost more than Safe in 19 of 26 paired games (sign test p 0.03). Hard and Fair split 11 to 11, because a Hard planet ends early before the bot has bought much.</span></li>
  </ul>
  <p class="muted">These walls describe the bot, not the game. You won step 4 in 1:15 with this build, so a wall here means the bot can't play a planet yet, not that the planet is too hard.</p>
</section>

<section>
  <h2>Planets won, by step and pip</h2>
  <div class="scroll">{{GRID}}</div>
  <div class="legend">
    <span><i class="sw" style="background:var(--won-bg)"></i>won every seed</span>
    <span><i class="sw" style="background:var(--some-bg)"></i>won some</span>
    <span><i class="sw" style="background:var(--zero-bg)"></i>won none</span>
    <span><i class="sw" style="background:var(--none-bg)"></i>not offered on these seeds</span>
  </div>
</section>

<section>
  <h2>Every step and pip</h2>
  <p class="muted">Each row is a single planet played from its own start, not carried on from the step before. Time is the median time to win, counting won games only. Lost, bought and income are means over every game. The last column is the old plan (main) on the same seeds.</p>
  <div class="scroll"><table>
    <thead><tr><th>Step</th><th>Slime</th><th>Pip</th><th class="n">Won</th><th class="n">Time to win</th><th class="n">Soldiers lost</th><th class="n">Soldiers bought</th><th class="n">Income</th><th class="n">Old plan won</th></tr></thead>
    <tbody>
{{ROWS}}
    </tbody>
  </table></div>
</section>

<section>
  <h2>What it rests on</h2>
  <ul class="notes">
    <li>Three arms with 88 games each (20 more rows per arm were pips not offered). scott won 32, main 18, kitecards 12. Paired against main, scott won 15 pairs and lost 1 (sign test p 0.0003).</li>
    <li>scott's gains over main came on steps 5 and 6 (13 of 16 against 1) and on step 9 Safe (3 of 3 against 0). Step 9 Safe takes it about 46 minutes to win.</li>
    <li>The build includes the hunting slime (#895) and the 70-health soldiers with the climbing bite (#901). The weaker walls of the next PR are not in it.</li>
    <li>Played on the GTX 1070 PC. The rows are on branch <code>curve-out</code>, in <code>curve-a4b06d73.txt</code>, and <code>scripts/curve_table.py</code> rebuilds the tables.</li>
    <li>Next: Engine films the bot on the Sporer (steps 7 and 8). Then the page is run again once a stronger bot gets past it.</li>
  </ul>
</section>
</div>
