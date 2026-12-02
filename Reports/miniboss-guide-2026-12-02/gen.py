# gen.py OUTDIR : writes index.html for the mini-boss guide from BOSSES below
import sys, json, html
out = sys.argv[1]
clips = json.load(open(sys.argv[2])) if len(sys.argv) > 2 else {}

BOSSES = [
 dict(key="pouncer", name="Pouncer", was="the hunter", hue="#7838be", colour="violet", first=3,
  role="Hunts your soldiers and leaps on them.",
  desc="The Pouncer is the plain killer. It forms at the slime's front, picks the soldier who is easiest to catch (a builder, a pump guard, a straggler rather than the middle of the blob) and walks at it. A little past your guns' reach, with a clear line, it stops, crouches flat and then throws its whole body at the spot that soldier stood on. It lands biting, eats into the squad, and does it again eight seconds later.",
  moves=[("Stalks the lone soldier", "Its target is the soldier with the fewest guns covering them, and it keeps that target unless another becomes clearly easier."),
         ("Crouch (the warning)", "1.5 s pressed flat where it stands: its skin goes dark, its inner light dims and its edge glows hot violet."),
         ("Leap", "The whole body flies at where the target stood when the crouch began, then bites on landing. Again every 8 s."),
         ("Lunge", "While it hunts, every 5 s it surges for 1 s at twice its pull and pace."),
         ("Falls back to feed", "Shot under half its size, it runs from the squad for up to 10 s and regrows from the slime round it (once on planets 3 to 7, twice from planet 8)."),
         ("Goes round a big army", "Late in a planet against a full army, it skips the squad's front and goes for a building or pump out of the guns' reach, or the squad's far side.")],
  counter="Move the squad while it crouches: it lands where you were, not where you are. Spread soldiers out so one leap can't land on many.",
  skin="Chitin plates"),
 dict(key="roller", name="Roller", was="the pinwheel", hue="#1a2c78", colour="cobalt", first=4,
  role="Winds up, then rolls straight through your squad.",
  desc="The Roller is a hunter whose body gathers into three arms that turn about its centre. Near its prey, with a clear line, it stops and winds up for two seconds, arms turning, then rolls in a straight line through where the soldier stood and 20 cells past, at three times its pace, sweeping whatever its arms cross. Its front edge glows while it rolls, so you can see which way it is coming.",
  moves=[("Arms", "Three arms turning a fifth of a turn a second, only within 45 cells of its prey (further out it walks as one body)."),
         ("Wind-up (the warning)", "2 s turning on the spot, clenched, dark skin and a hot rim."),
         ("Roll", "Straight through the target's spot and 20 cells on, at 3x pace, for up to 2.5 s. Again every 8 s."),
         ("Stalks, falls back, goes round", "Like the Pouncer, it picks the least-guarded soldier, runs to regrow when shot under half, and late against a full army goes round the squad's front.")],
  counter="Step sideways during the wind-up. The roll is a straight line and can't turn once it starts.",
  skin="A lit hub at its centre"),
 dict(key="burrower", name="Burrower", was="the sapper", hue="#7a1a24", colour="ember", first=3,
  role="Sneaks under the slime to your walls, buildings or squad.",
  desc="The Burrower goes for what you have built: a wall, a turret, a pump. With nothing built it goes for the squad. Far from its goal it dives: it shrinks into a small seed of its own colour at its leading edge, lets the rest of its body go as ordinary slime, and races through the slime at three times its pace. Close to its goal it rises, takes in the slime round it back up to the size it dived at, and presses in.",
  moves=[("Dive", "Keeps 15% of itself as a seed and drops the rest. The seed shows under the slime as a dark rust stain under a glossy gold film."),
         ("Race", "The seed moves at 3x pace and is small enough to slip past rock and walls that would stop a big body."),
         ("Rise", "Within 8 cells of its goal (or after 10 s under), it regrows to its dive size from the slime around it, colour flooding back up."),
         ("Press", "Full-size again, it bites into the wall, building or soldiers.")],
  counter="Catch the seed: it is a tenth of the boss and dies to any hit. Or burn the slime where it will rise, so it comes up small.",
  skin="Dark segment bands"),
 dict(key="siphon", name="Siphon", was="the leech", hue="#2a2236", colour="ink", first=3,
  role="Steals your pump's income from a distance.",
  desc="The Siphon goes for a pump. It stops short of it, within 30 cells on a clear line, and throws a tendril of a quarter of its body down the line in four bands that land round the pump. While enough of the tendril holds on, the pump's pay goes into the Siphon instead of your bank.",
  moves=[("Tendril", "A quarter of its body, thrown in four bands that ring the pump."),
         ("Theft", "While at least 6 of the tendril's walkers hold round the pump, the pump's pay goes to the Siphon."),
         ("Re-throw", "Shoot the tendril below that and the theft stops; it throws again 6 s later. It lets go when the pump is gone."),
         ("No room to throw", "If the slime already has its most bosses and shells out, it walks up and sits on the pump as a ring.")],
  counter="Shoot the tendril to cut it, then kill the Siphon itself during the 6 s it needs to throw again.",
  skin="Veins"),
 dict(key="herald", name="Herald", was="the wanderer", hue="#8c8698", colour="bone", first=3,
  role="Crosses the map and sends waves of slime at your soldiers.",
  desc="The Herald is a walker, not a fighter. It heads for a fresh crystal at least 40 cells away, roots there for 15 s to eat and grow, then sets off again. As it passes your squad, every six seconds the ordinary slime between it and your nearest soldier swells for a second and then surges at that soldier in the Herald's pale colour, biting like the Herald, for four seconds before it settles back. Kill the Herald and the waves stop.",
  moves=[("Wander", "To a crystal with at least half its charge left, 40 or more cells off; it roots there 15 s and takes in the slime around it (up to twice its reach)."),
         ("Swell (the warning)", "1 s before each wave the slime that will surge swells and darkens."),
         ("Surge", "Every 6 s with a soldier within 60 cells: up to 35% of its own size in ordinary slime, from within 25 cells of the halfway point, rushes that soldier at 2x pace for 4 s with the Herald's bite."),
         ("Waves stop with it", "The surge is borrowed slime; once the Herald dies nothing sends it.")],
  counter="Kill the Herald itself, not the waves. It is not a hunter and keeps walking to its crystal, so cut it off on the way.",
  skin="Rings round its heart, running to both ends of a long body"),
 dict(key="mortar", name="Mortar", was="", hue="#2a4a16", colour="moss", first=4,
  role="Sits outside your guns and shells your squad.",
  desc="The Mortar is artillery. It forms just outside your guns' reach, settles, and every five seconds throws a ring of its own slime at the nearest soldier or building it can reach (within your guns' reach plus 30 cells). It aims where a walking soldier will be when the shell lands, and throws only along a clear band of ground: behind rock it walks until it has one. The ring comes down round the target and stays the Mortar's own for eight seconds, with its bite and armour, before it melts back into the slime. It does not walk once it has settled, and it takes half the hits a member that other bosses do: strong from afar, weak up close.",
  moves=[("Settle", "Walks to a spot just outside the guns, then sits."),
         ("Swell (the warning)", "1 s before each throw its vent brightens and its skin darkens."),
         ("Shell", "A ring 1.5 cells thick from just outside its body, thrown at the target's spot a second ahead. Every 5 s."),
         ("Shell lives on", "8 s as the Mortar's own slime round the target, then it is let go."),
         ("Late threat", "Late in a planet against a big army, Mortars become more likely, so the threat lands as shells.")],
  counter="Charge it. It has half the toughness of other bosses and can't move away. Don't stand still in a crowd while it is throwing.",
  skin="A glowing vent in a dark crater"),
]

def stats_table():
    rows = [("Hits a member takes", ["7 to 12", "8 to 13", "11 to 14", "13 to 15"], "Ordinary slime takes 1. The Mortar takes half."),
            ("Hits that glance off", ["9 to 22%", "13 to 26%", "31 to 44%", "51 to 65%"], "The boss's ward: these shots do nothing."),
            ("Bite", ["3 to 4", "3 to 5", "4 to 6", "5 to 7"], "Each member touches a soldier as this many ordinary walkers."),
            ("Pace", ["1.3 to 1.6x", "1.4 to 1.6x", "1.6 to 1.9x", "1.9 to 2.1x"], "Against ordinary slime's pace."),
            ("Size (reach)", ["5.1 to 6.8", "5.2 to 6.9", "5.7 to 7.3", "6.4 to 7.8"], "Dish cells it gathers from; hundreds of walkers."),
            ("Breaks up under", ["19%", "19%", "15%", "12%"], "Of the members it formed with."),
            ("At once, at most", ["1", "1", "2", "3"], ""),
            ("A new chance about every", ["103 s", "97 s", "67 s", "35 s"], "First one about 57 s, 55 s, 43 s, 30 s in."),
           ]
    h = ['<div class="tablewrap"><table class="stats"><thead><tr><th></th><th>Planet 3</th><th>Planet 4</th><th>Planet 8</th><th>Planet 12</th><th>Note</th></tr></thead><tbody>']
    for name, vals, note in rows:
        h.append(f'<tr><th scope="row">{name}</th>' + ''.join(f'<td>{v}</td>' for v in vals) + f'<td class="note">{note}</td></tr>')
    h.append('</tbody></table></div>')
    return '\n'.join(h)

def section(b):
    cl = clips.get(b["key"], [])
    moves = '\n'.join(f'<li><b>{m}.</b> {d}</li>' for m, d in b["moves"])
    vids = '\n'.join(
        f'<figure><video src="{c["file"]}" autoplay muted loop playsinline preload="auto" width="800" height="500"></video>'
        f'<figcaption><span class="tag">{html.escape(c["tag"])}</span> {html.escape(c["cap"])}</figcaption></figure>' for c in cl)
    was = f' <span class="was">({b["was"]} before 12-02)</span>' if b["was"] else ''
    return f'''<section class="boss" id="{b["key"]}" style="--hue:{b["hue"]}">
<header class="bosshead"><span class="swatch" aria-hidden="true"></span><div><h2>{b["name"]}{was}</h2>
<p class="role">{b["role"]}</p></div>
<dl class="facts"><div><dt>Colour</dt><dd>{b["colour"]}</dd></div><div><dt>From</dt><dd>planet {b["first"]}</dd></div><div><dt>Close-up mark</dt><dd>{b["skin"]}</dd></div></dl></header>
<div class="cols"><div class="text"><p>{b["desc"]}</p>
<h3>What it does</h3><ul class="moves">{moves}</ul>
<p class="counter"><b>How to beat it:</b> {b["counter"]}</p></div></div>
<div class="clips">{vids}</div>
</section>'''

nav = ' '.join(f'<a href="#{b["key"]}" style="--hue:{b["hue"]}"><span class="dot"></span>{b["name"]}</a>' for b in BOSSES)
page = f'''<title>Mini-boss Field Guide</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:wght@500;700&family=Inter:wght@400;600&family=JetBrains+Mono:wght@400&display=swap">
<style>
/* Layout: a field guide, one plate per boss: header with its colour, text beside its moves, then a row of real-time clips. */
:root{{
  --bg:#f3f1ec; --ink:#1f1b24; --mute:#5f5868; --line:#d9d3cc; --card:#fbfaf7; --gold:#b87a0e;
  --display:"Bricolage Grotesque",ui-sans-serif,system-ui,sans-serif;
  --body:Inter,ui-sans-serif,system-ui,sans-serif;
  --mono:"JetBrains Mono",ui-monospace,monospace;
}}
@media (prefers-color-scheme: dark){{:root:not([data-theme="light"]){{--bg:#17141b;--ink:#ece8f1;--mute:#a59eb0;--line:#342e3c;--card:#1f1b25;--gold:#e0a63a;color-scheme:dark}}}}
:root[data-theme="dark"]{{--bg:#17141b;--ink:#ece8f1;--mute:#a59eb0;--line:#342e3c;--card:#1f1b25;--gold:#e0a63a;color-scheme:dark}}
body{{background:var(--bg);color:var(--ink);font-family:var(--body);line-height:1.55}}
.wrap{{max-width:1180px;margin:0 auto;padding-block:32px 72px;padding-left:max(16px,env(safe-area-inset-left,0px));padding-right:max(16px,env(safe-area-inset-right,0px))}}
h1,h2,h3{{font-family:var(--display);text-wrap:balance;line-height:1.15;margin:0}}
h1{{font-size:2.4rem}} h2{{font-size:1.6rem}} h3{{font-size:1rem;margin-top:14px;text-transform:uppercase;letter-spacing:.06em;font-family:var(--mono);font-weight:400;color:var(--mute)}}
p,li{{max-width:70ch}}
.lede{{color:var(--mute);font-size:1.05rem;margin-top:10px}}
.eyebrow{{font-family:var(--mono);font-size:.75rem;letter-spacing:.08em;text-transform:uppercase;color:var(--mute)}}
nav.jump{{display:flex;flex-wrap:wrap;gap:8px;margin-top:18px}}
nav.jump a{{display:inline-flex;align-items:center;gap:7px;padding:5px 11px;border:1px solid var(--line);border-radius:999px;color:var(--ink);text-decoration:none;font-weight:600;font-size:.9rem;background:var(--card)}}
nav.jump a:focus-visible,nav.jump a:hover{{border-color:var(--hue)}}
.dot{{width:12px;height:12px;border-radius:50%;background:var(--hue);box-shadow:inset 0 0 0 1px rgba(255,255,255,.25)}}
.tablewrap{{overflow-x:auto;margin-top:12px}}
table.stats{{border-collapse:collapse;font-variant-numeric:tabular-nums;min-width:640px;width:100%;font-size:.92rem}}
table.stats th,table.stats td{{text-align:left;padding:7px 10px;border-bottom:1px solid var(--line);vertical-align:top}}
table.stats thead th{{font-family:var(--mono);font-weight:400;font-size:.75rem;letter-spacing:.06em;text-transform:uppercase;color:var(--mute)}}
table.stats td.note{{color:var(--mute);font-size:.85rem}}
.boss{{margin-top:44px;padding-top:22px;border-top:3px solid var(--hue)}}
.bosshead{{display:grid;grid-template-columns:auto minmax(0,1fr) auto;gap:14px;align-items:center}}
@media (max-width:760px){{.bosshead{{grid-template-columns:auto minmax(0,1fr)}} .facts{{grid-column:1/-1}}}}
.swatch{{width:46px;height:46px;border-radius:50%;background:radial-gradient(circle at 38% 34%,rgba(255,255,255,.35),transparent 45%),var(--hue);box-shadow:0 0 0 3px var(--card),0 0 0 4px var(--line)}}
.was{{font-family:var(--body);font-size:.95rem;font-weight:400;color:var(--mute)}}
.role{{margin:4px 0 0;color:var(--mute)}}
.facts{{display:flex;flex-wrap:wrap;gap:6px 18px;margin:0}}
.facts div{{min-width:0}} .facts dt{{font-family:var(--mono);font-size:.7rem;text-transform:uppercase;letter-spacing:.08em;color:var(--mute)}} .facts dd{{margin:0;font-weight:600}}
.text{{min-width:0}}
.moves{{padding-left:18px;margin:8px 0}} .moves li{{margin:4px 0}}
.counter{{background:var(--card);border:1px solid var(--line);border-radius:8px;padding:10px 14px}}
.clips{{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:14px;margin-top:16px}}
figure{{margin:0;min-width:0}}
figure video{{cursor:zoom-in;width:100%;height:auto;aspect-ratio:8/5;display:block;border-radius:6px;border:1px solid var(--line);background:#000;max-width:100%}}
figcaption{{font-size:.86rem;color:var(--mute);margin-top:6px}}
.tag{{font-family:var(--mono);font-size:.72rem;color:var(--gold);text-transform:uppercase;letter-spacing:.06em}}
figure.big{{grid-column:1/-1}} figure.big video{{cursor:zoom-out}}
.method{{margin-top:56px;font-size:.9rem;color:var(--mute)}}
.method code{{font-family:var(--mono);font-size:.8rem;overflow-wrap:anywhere}}
@media (prefers-reduced-motion: reduce){{figure video{{}} }}
</style>
<div class="wrap">
<p class="eyebrow">Plasmodia · enemy roster · 2 December 2026</p>
<h1>Mini-boss Field Guide</h1>
<p class="lede">Six mini-bosses can form out of the slime. Each one is a knot of the slime's own walkers, held together, tougher and harder-biting than the slime round it, with its own colour, its own close-up mark and its own move. Every move that can hurt you has a warning first: the boss's skin goes dark, its inner light dims and its edge glows hot. Break one and it drops a core.</p>
<nav class="jump" aria-label="Bosses">{nav}</nav>
<p class="lede" style="font-size:.95rem">Every clip runs at the game&#39;s own 15 steps a second, in real time, and loops. Click one to see it full width.</p>

<h2 style="margin-top:36px">What every mini-boss shares</h2>
<p>Each one forms where the slime crowds at its front, just past your guns' reach, and clenches for 6 s before it sets off. Its strength is rolled as it forms, so two on the same planet can differ a lot; the ranges below run from the weakest to the strongest roll. Late in a planet, once the slime is under 60% of its peak, every new one rolls near the top. The numbers are a standard 12-planet run.</p>
{stats_table()}

{''.join(section(b) for b in BOSSES)}

<div class="method"><h3>Notes from filming</h3>
<ul>
<li><b>The Mortar's shells missed; fixed.</b> On the first build these were filmed on, its shells landed a median 96 to 139 units from their target: it threw from the mouth of a rock ring, checking only the middle of its line. Since #1107 it throws only along a clear band and walks to find one; the Mortar clips are re-filmed on that build, and its shell now comes down round the squad.</li>
<li><b>The Burrower's seed can fizzle.</b> As it races, the seed sheds walkers: 405 to 78 to 12 to 6 in five seconds. In one run it rose and bit the squad, in another (same game, a different camera) it ran out and broke on its own. Also sent to the behaviour thread.</li>
<li><b>A bot squad on planet 2 or later is wiped in under half a minute</b> on today's build from a bare start, which is why these were filmed on planet 1's map.</li>
</ul></div>
<div class="method"><h3>How these were filmed</h3>
<p>Every clip is one frame per game step (15 a second), played back in real time and looping. On today's build a bot squad on a bare planet 2 or later start is wiped in under half a minute, so the clips are on planet 1's map with planet 4's mini-boss rules switched on, a bot squad of 6 to 10 playing. Each boss kind is forced (<code>set=boss_kind=N</code>). Software rendering, no GPU: what you see is the game's own picture, not its frame rate.</p>
<p>Source and clips: <code>Reports/miniboss-guide-2026-12-02/</code>.</p></div>
</div>
<script>document.querySelectorAll('figure video').forEach(v=>v.addEventListener('click',()=>v.parentElement.classList.toggle('big')));</script>
'''
open(out + '/index.html', 'w').write(page)
print('wrote', out + '/index.html', len(page))
