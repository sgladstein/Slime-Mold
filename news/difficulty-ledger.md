# Difficulty ledger

One line for every merged change that moves difficulty, newest at the
bottom (Scott's card, 2026-12-10 21:32Z, "Land as they pass, with numbers").
Kept by Direction and run; each lane adds its own line in the PR that makes
the change. A jump shows here before he plays it. Engine's lint check (from about
12-11) fails a PR that touches the difficulty files without a row here or
a `No-difficulty: <why>` commit trailer.

What moves difficulty: a slime rule or tier key, a step's or pip's tuning
number, an economy price or payout, a gun, card or turret's damage, and a
change to what the bot or the player can do in a fight. A look, a sound or a
fix that changes no outcome does not.

Columns:

- `date`: the merge date (UTC).
- `pr`: `#N`.
- `lane`: `direction`, `slime`, `squad`, `look`, `engine`.
- `change`: what he will feel, in one plain clause.
- `steps`: the steps and pips it touches (`1-12`, `2 Hard`, ...).
- `bot 1-3 before -> after`: the run bot on steps 1-3 at Fair, seeds 1-3
  (nine planets, each on its own, about 20 minutes on GitHub), once on main
  and once on the PR's branch:

      gh api -X POST repos/sgladstein/Slime-Mold/actions/workflows/softlock-sweep.yml/dispatches -f ref=BRANCH -f 'inputs[steps]=[1,2,3]' -f 'inputs[pips]=["fair"]' -f 'inputs[seeds]=[1,2,3]'

  Its summary ends "Won W, lost L, of 9; soldiers alive at the end A". Write
  `W/9 aA -> W/9 aA`, for example `6/9 a212 -> 4/9 a150`. Each step is
  played alone (earlier planets taken as won), so a change to step 3 shows
  even if step 1 moved too. Until the workflow is on main (Engine, from
  12-10), say so in `note` and give what you measured instead.
- `note`: optional; a link to the census or the play log behind it.

| date | pr | lane | change | steps | bot 1-3 before -> after | note |
|---|---|---|---|---|---|---|
| 2026-12-11 | #1274 | squad | When broke (bank under a soldier's price, no other income), kills pay 0.1 food a walker up to the next soldier; a soldier's own auto Torch lights no fire within 3 cells of the squad | 1-12 | 13 -> 14 planets won (see note) | Whole runs to planet 3, Fair, run seeds 1-8, both changes off vs on, before Engine's sweep was on main; Hard 5-6 pairs queued on the PC (scav1). Reports/sprawler-fire-counter-2026-12-10/ |
| 2026-12-10 | #1271 | slime | Planet 3's slime springs out of its amber in charged bursts (two to five a game) instead of one walker 8 s after each set, and no longer raids on a timer | 3 | step 3 fell 107 -> 69, maps lost 5 -> 3 of 8 (see note) | Arms, the run bot, step 3 x 8 seeds x 300 s, before Engine's sweep was on main; steps 1-2 replayed main line for line. research/slime-model/predictions.md (12-10) |
| 2026-12-11 | #1290 | slime | From step 2, where two levels of slime meet, a walker now and then takes the level beside it, so the borders fringe instead of running straight | 2-12 | 5/9 a84 -> 6/9 a125 | Sweep runs 48692854285 (main 11ea7881d) and 48704924237 (branch): step 1 the same games; steps 2-3 single maps are chaos (step 3 won 1 -> 2). Arms 8 maps x 300 s: step 2 fell 59 -> 50, step 3 69 -> 65, maps lost within one. research/slime-model/predictions.md (12-11 00:08Z) |
| 2026-12-11 | #1310 | slime | Planet 3's amber warms up as a whole for several seconds before it springs, instead of springing within a second of your first hits; its call reaches less of the amber | 3 | 6/9 a198 -> 6/9 a170 | Sweep runs 48736518158 (main 91a7a975e) and 48736521056 (branch, on 1d246ef78; only bot and look commits between): steps 1-2 the same games; step 3 single maps are chaos (main lost seed 1, branch seed 2; fell 45 -> 32). Arms 16 maps x 300 s: step 3 fell 100 -> 115, maps lost 2 -> 2. research/slime-model/predictions.md (12-11, the Trunk's tell) |
| 2026-12-11 | #1319 | slime | Planet 1's slime creeps out to its crystals instead of reaching almost all of them within 10 s; near your squad it moves and bites as before, with a little more food a crystal and a slightly harder bite | 1 | 6/9 a166 -> 7/9 a249 | Sweep runs 48787774760 (main 5b5ccd84c) and 48787778869 (branch on 5b5ccd84c): step 1 won 1 -> 2 (seed 1 won with 73 alive where main lost; seed 2 lost both); step 2 the same games; step 3 seed 1 won both (alive 19 -> 40: planet 3's slime is unchanged, so a single map's chaos from the shader's new code). Arms planet 1 x 8 maps x 300 s: fell 33 -> 36, maps lost 0 -> 1; crystals with slime at 0:10 46 -> 25 of 78. research/slime-model/predictions.md (12-11, the slime reaching every crystal at once) |
| 2026-12-11 | #1320 | slime | Planet 2's slime creeps out to its crystals instead of reaching most of them within 10 s; its threads run at planet 1's pace rather than half again faster, and it gets more food a crystal | 2 | 7/9 a228 -> 6/9 a203 | Sweep runs 48815156725 (main 3dd601251) and 48815160013 (branch on 3dd601251): steps 1 and 3 the same games; step 2 won 3 -> 2 (seed 1 lost at 2:44 with 10 fell where main won with 19 alive; seed 3 alive 12 -> 6). Arms planet 2 x 8 maps x 300 s: fell 48 -> 54, maps lost 1 -> 2, won by 5:00 6 -> 4; crystals with slime at 0:10 29 -> 12 of 92. research/slime-model/predictions.md (12-11 14:1xZ) |
| 2026-12-11 | #1322 | slime | The Swarmer (steps 5 and 6) attacks in waves from its own body, about one every two minutes from about 2:30, instead of raids on a timer; its last stand stays | 5-6 | 6/9 a209 -> 6/9 a221 | Sweep runs 48856750939 (main a94400ba4) and 48856754548 (branch on a94400ba4): steps 1-2 the same games; step 3 seed 1 won both (alive 21 -> 33: the Trunk is unchanged, a single map's chaos). The change is on steps 5-6: Arms (lab #1321), the run bot without its opening look-ahead, 8 maps a step x 300 s: step 5 fell 25 -> 20, step 6 15 -> 21, maps lost 0 -> 0 on both. Reports/phase3-swarmer-2026-12-11/ |
| 2026-12-11 | #1327 | slime | The slime's late threats (strikers, fruit, the late wave, the last stand) wait for what your squad has cut from it, not for slime that starved away on its own after a landing too big for its crystals | 1-12 (most where the landing starves: his planet 5) | 7/9 a242 -> 7/9 a243 | Sweep runs 48884260196 (main cd77a44d5) and 48887669946 (branch on cd77a44d5): steps 1-2 the same games; step 3 seeds 1 and 3 won both (alive 33 -> 38, 36 -> 32: the Trunk's single-map chaos). Replayed on his 12 Dec 11 play logs: Adis (planet 5) peak 139k -> 68-70k, its strikers 0:53 -> 3:02 or never and its last stand 3:10 -> never; his pump and drain planets the same on every line. PR #1327 body |
| 2026-12-11 | #1326 | squad | Pumps cost 400 food (were 500) with 400 health (were 200), and walls are a quarter stronger on every planet, so a walled base pays back before the slime breaks it | 1-12 | 7/9 a228 -> 8/9 a250 | Sweep runs 48882381148 (main cd77a44d5; its summary job stuck queued, read from the nine game jobs) and 48882385903 (branch). Step 1 seed 2 and step 2 seed 1 lost -> won; step 3 seed 1 won -> lost at 74 s (a squad loss before any pump). Pumps standing at the end of step 1: 6 -> 11. From Scott's Dec 10-11 logs: drain netted about 5x pumps by 2:00 |
| 2026-12-11 | #1333 | squad | The energy shield is a battery turned on and off with Space, drained by time only (8 s full, refilled in 30 s at level 1) instead of worn down by slime; Repulse and Pulse pay charge | 1-12 (once bought) | 6/9 a222 -> 7/9 a228 | Sweep runs 48893733131 (main cd77a44, this branch's base) and 48896086956 (branch): steps 1-2 the same games (the bot owns no shield yet); step 3 changed on all three seeds (seed 2 lost -> won; alive on seeds 1 and 3 70 -> 55); single maps are chaos. Reports/shield-battery-2026-12-11/ |
| 2026-12-12 | #1334 | look | Planets' woods carry old fires (birch stands, grass glades) and floods (a reed plain by Fen and Valley rivers), and the dry and green grass follows the land, so fires run where the land is dry; each planet keeps the same amount of dry ground | 1-12 | 7/9 a235 -> 8/9 a238 | Sweep runs 48908007451 (main 128a10d13) and 48908059073 (branch 58523ee on 128a10d13). The meadow, barrens and fen maps themselves changed (trees moved), so each game is a different map: step 1 seed 2 won -> lost (squad at 5:18), step 2 seed 1 and step 3 seed 1 lost -> won. Tree counts the same or fewer. Reports/planet-history-2026-12-12/ |
| 2026-12-11 | #1331 | direction | The Sporer (steps 7-8) lands a quarter smaller and the Grudge (steps 10-11) half the size, so neither starves a large share of itself in its first minute and a half | 7-11 | 6/9 a222 -> 6/9 a203 | Sweep runs 48893733131 (main cd77a44d5) and 48893736629 (branch 5a0aeae07): steps 1-3 untouched by the change, the alive gap is single maps' chaos. The change is on steps 7-11: Slime fights' census (lab #1328, idle squad, Fair, run seeds 1-3, 90 s) had the Sporer starve 13-34k of 87-107k landed and the Grudge 57-97k of 131-151k by 1:30; tier_size 0.75 and 0.5 |
| 2026-12-11 | #1331 | direction | A Hard pick lands half the slime it did (still about 1.3-1.5 times Fair's count on a bigger map) | 2-11 Hard | 6/9 a222 -> 6/9 a203 | Steps 1-3 at Fair are untouched (the same sweep pair as the row above). On Hard, Slime fights' census (lab #1328, idle squad, run seeds 1-3, 90 s): step 5 landed 137-156k and starved 69-84k, step 8 landed 122-179k and starved 68-77%, step 2 grew; `pip_size` Hard 0.5 |
| 2026-12-12 | #1339 | look | The Barrens' thorn scrub grows in bands along the land with bare crust between (a maze of strips on the flats), so a fire runs along a band and stops at the crust | 2 (Barrens) | 8/9 a223 -> 8/9 a223 | Sweep runs 48915715339 (main 4e77eb021) and 48915713190 (branch c34fd78 on 4e77eb021). The same nine games to the second: step 2 (seed 1 Yanith, a Barrens) lit no plant fire (the bot bought Split and Rate, no Torch), and the new scrub moved nothing else in that game. Reports/planet-history-2026-12-12/ |
