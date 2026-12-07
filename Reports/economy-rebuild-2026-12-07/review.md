# Review of three plans for the slime and its food (2026-12-07)

Read blind: Plan 1 = `plan-1-nurseries.md` (the designer who started from the player's side), Plan 2 = `plan-2-plumbing.md` (the thread's own plan), Plan 3 = `plan-3-one-body.md` (the designer who started from the organism). The reviewer did not know which plan was the thread's.

For Scott. I checked each plan's facts against the repo and re-ran its sums (scripts in `toys/review/`); nothing was run in the game.

## 1. Verdict

Build a hybrid led by **Plan 1's core**: the slime is born only on its crystals. Add **Plan 3's crystal stock**: a crystal dims as it is drunk, and a pump shares that stock with the slime rather than locking the slime out. Keep today's upkeep and today's withering for cut-off parts. Don't build Plan 3's 3.3× upkeep or Plan 2's sap field yet.

Why: Plan 1's rule is the only one that makes a kill in the open stick for a reason you can see and attack: births happen in one visible place, and taking a crystal cuts them by about 5 a second. Plan 3 gives the best read (crystals that glow with their stock) and the fairest pump rule, but its birth limit leaks. My check shows a rested slime regrows a 50% cut in about 25 s, not the 118 s Plan 3 predicts. Plan 2 has the most elegant idea and the most risk: its main new verb, cutting a supply line, runs into two recorded dead ends that it does not cite.

**What I am least sure of:** whether a slime born only on crystals still looks like a living network between them, and stays as big as he asked for on 12-01, rather than lumps on crystals joined by thin streams that are slowly dying. A replay test (section 6) settles the effect question; only film and his next logs settle the look.

## 2. The plans one by one

### Plan 1: Nurseries and flags

**Core.** Walkers sip a small fixed amount on crystal cells, and may bud only there. Everywhere else the slime is an army spending what it carries. A pumped crystal is a "flag": the slime gets nothing from it until a wave, drawn by the pump's smell, kills the pump.

**What it gets right.**
- It meets the re-test condition of the 12-07 dead end (a per-walker drink, so a crystal needs walkers on it). It also adds the piece that test showed was missing. Survivors away from crystals cannot breed, so the 12-07 failure, where survivors anywhere rebuild at a steady rate, cannot recur.
- Births do not rise when you kill. Today 66% of a heavy second's kills are born again that second.
- Where the slime breeds is a place you can attack. Each crystal gets three verbs: pump, drain or leave.
- It keeps most of today's engine (withering on news, his 11-13 pick, becomes a leash) for under 0.15 ms a frame, names the rulings it bends, and its gates match the kills-stick replay.

**Its numbers, re-derived:**

| Claim | Check |
|---|---|
| Births per drinker r = (d−u)/w = 0.015/s | Right |
| 3,900 drinkers give 58 births/s (0.375%/s of 15,600) | Right |
| Regrowth 36% for a 5-minute planet, 53% for 10 minutes | Right (35.8%, 52.7%) |
| Nursery back from 20, 60 or 5 drinkers in 181, 107 or 273 s | Right |
| Approach window 5.0 s at 3.6 cells/s | Right (18 cells / 3.6) |
| Remnant withers from 30% to 3% in about 110 s | Right (116 s at a 35 s half-life) |
| Steady size N* = 4A | **Wrong by a third.** See the first item below |

**Where it is wrong, vague or risky.**
- **Steady size.** N* = 4A ignores the 0.4 that every birth burns. Births run at r·A for ever (the army is a conveyor that starves after about 133 s), so N* = (A·d − r·A·0.4)/u = **3A**. Planet 1 then needs about 5,200 drinking places (470 a crystal), not 3,900. That can be tuned, but it is the plan's headline number.
- **Size follows crystal area, not charge**, wherever the sip binds before the flow does. That is #659 (counting covered cells starved planet 3) and the 11-11 finding that "the crystals' area sets the intake". The plan does not mention it. Slime types that pack differently (the Sprawler's threads, the Trunk's lumps) will land at very different sizes.
- **Retakes are faster than claimed.** "Full again 3 minutes after a seed of 20" ignores hungry army walking home on crystal scent (`hunger_scent`); dread quiets only the far smell. Expect today's 10-40 s cover-back. Births stay bounded, so the effect holds.
- **"Carry 1" is a relabel.** With `birth_at` 2 a walker still holds 2.0 energy, as today (333 s of fuel). The real gain is one birth per fill.
- **The flag is a yes/no on each crystal**, against his "an outcome is a spread", and likely dominant: every pump both pays and removes a nursery for good (the plan lists "flags may be too strong").
- **The muster quorum is its least sure rule**, as it says. If the field does pulse, the lull arithmetic is cautious: three nurseries at random phases give an average longest gap of 87 s (my check), not 48-70 s.
- **The leash needs code.** News spreads at least a whole cell each step (`nspread`). With the 5 s lag, the shortest leash is 150 cells unless the lag shrinks.
- **Dead ends.** A sniped nursery is the origin heart's failure (11-25); the collar in front meets that re-test condition in part. Nothing else is revived.

### Plan 2: The slime as plumbing

**Core.** Food becomes "sap" in the ground. It enters at crystals and flows cell to cell through the slime's own tubes, which thicken with use (Tero's rule). Walkers bud where sap is high and die where it has run out. There are no caps.

**What it gets right.**
- **The diagnosis.** Its table of fixes that caused the next problem is the clearest history of the three, and its root cause is right: income is set per crystal, and the body shares one pot.
- It meets the 12-07 re-test condition in its first form (food through tubes), and it is the most unified: every behaviour comes from hunger, flow, scent and dread.
- It is honest that the work takes weeks and that its toy failed.

**Where it is wrong, vague or risky.**
- **Its main new verb hits two dead ends it does not cite.** It promises "cut a trunk: the branch past the cut pales and dies in about 30 s". The cutprobe (11-12) found the body touched a cut piece again within 2 s in every ring cut. Walkers cross about 15 cells a second, and the network loops. The Cut card count (11-17) found that on planets 1-8 one cut isolated under 2% of the slime in 21 of 22 counts. Their re-test conditions are a held gap, a mould several times slower, or long veins between crystals. Plan 2 sets no front speed and shows no vein shapes.
- **It brings back starving as the signal that a part is cut off** (the 11-13 dead end: the fed body starved as fast as cut parts, and the slime fell from 50k to 15-29k). That entry is re-tested only when the body keeps no shared store, and a sap field is a shared store.
- **The reach maths is incomplete.** R = (I − u·n)/(u·ρ) is how far the food budget reaches. With food moving by diffusion, transport binds first. A tube fed at one end with sap s₀ can be at most √(2·G·s₀/u) cells long. Reach grows only with the square root of conductance G, so "too slow or one pot again" hangs on one number, as the plan half admits.
- **Its gate contradicts itself.** Stage 2 asks the 12-06 replay for regrowth of 35-60% *and* a slime at 3:00 within 20% of landing. On that replay, kills stick gave 53% with the slime at 0.49 of landing, and 0.96 of landing came with 99% regrowth. It also asks for a clean-up tail under 120 s, which a replay that stays faithful for only about 4 minutes cannot show.
- **Nothing makes the fight breathe.** Lulls come only from re-routing and dread, and the longest-lull gap (29 s against a band of 40 s or more) goes unanswered.
- **Bends it does not name.** It deletes withering (his 11-13 pick) and the specks timer (his 11-16 "keep the specks ... more often early game"). Its option of slime feeding on dead soldiers touches the 11-11 dead end (extra soldiers fed a starving mould).
- **The largest rewrite.** Walker energy moves into the ground, so `life`, `egain`, `breed`, the look's fed swell and every trait change. "About 8 numbers" undercounts, and its GPU cost is untimed.

### Plan 3: The slime as one living body

**Core.** Three conserved stocks: food in the crystal, food in the body, and the tubes. Crystals are chemostats that dim as they are drunk and refill at rest, and pumps share that stock. Walkers divide only when fed, ripe (a 140 s cell cycle) and crowded (a quorum). A fast burn and self-digestion fade a cut part, and lunges limited by fuel replace the surge clock.

**What it gets right.**
- **The best read.** Crystals breathe (the glow is the stock), slime brightness is fuel, and a front about to lunge shows it. All of it is simulation data.
- **The pump coupling is a spread.** A pump on a clean crystal holds the stock at 0.5. Under full slime the stock falls to 0.17, so clearing the crystal triples the pump's pay. I re-derived all of it (slime takes 0.50 at 25% cover and 0.80 at full cover; 0.67 slime and 0.17 pump with both).
- **Kills stick for a local reason.** Births come from fed, ripe walkers, so the limit shrinks as the living slime shrinks. The 12-07 test found that is what made kills stick work.
- **The fight-race formula is right and useful.** Regrowth = 1 − x / ln(1/(1−x)), where x is births at landing over the kill rate. My agent check of its planet 1 fight (90 kills/s, 15,500 walkers) gives 41-46% regrowth and a win at 4:54-5:20, against its 56% and 6:27. That is the same band.
- It avoids #659 on purpose: cover saturates, so size follows charge.
- It names its bends. Deleting the news passes saves about 0.2 ms a step on big planets (the code's own comment: `nspread` and `nab` take 0.19-0.20 ms on planet 11 on the 1070).

**Where it is wrong, vague or risky.**
- **The cell cycle leaks.** Rule 6 makes each walker wait between divisions; it does not cap the birth rate. At its food limit the body stops dividing, so every walker ages past 140 s and becomes ripe. After a cut, the survivors divide as soon as food lets them. My check (shared food, burn 0.02/s, from rest):

| Cut | Plan 3 says | From rest | Recently dividing |
|---|---|---|---|
| 25% | 37 s | 76 s (food-limited) | 76 s |
| 50% | 119 s | **25 s** | 113 s |
| 90% | 444 s | about 425 s | about 425 s |

  That is the 11-29 problem (a quarter cut back in 2-35 s) returning as a "ripeness bank". The quorum may blunt it, but that is untested.
- **The plan sits nearer the edge than it shows.** A walker dividing as fast as allowed bears once per τ, so the most a fight can see is N/τ = 0.71%/s, not ln2/τ = 0.5%/s. Put 0.71%/s into its own planet 1 formula and x = 1.23: the squad cannot win. Real fed, ripe and quorum shares will be lower, but the margin is thin.
- **Upkeep at 3.3× means a die-off at landing.** Most of a landing body is off its crystals: raising upkeep cut the slime 29% by 1:00 (food-flow report). At 0.02/s, a walker landing with 0.5 lasts 25 s. The plan lists the 11-12 cliff but not this.
- **Dead ends.** It revives the 11-13 starving dead end while keeping shared food (`egain`), so that re-test condition is unmet; its stage 2 crash test would catch it. Its cycle is the 11-30 "bud clock", whose GPU version held births below deaths (15.4k at 10:00); it proposes the untested variant without saying so.
- **Small slips.** A slime-plus-pump crystal is 0.67/0.17 in its table but 0.71/0.12 in its maths. The spread speed (0.56 cells/s) uses a D of 16 cells²/s with no source, though walkers run along trail at about 15 cells/s. A ×1.5 pump upgrade adds only +20%, then +15%, on a clean crystal: a large shop change it does not flag (his 11-28 "pump upgrading is way too good" may welcome it).

## 3. Side by side

| | Plan 1: Nurseries | Plan 2: Plumbing | Plan 3: One body |
|---|---|---|---|
| **Close** (tail) | Last nursery falls, the remnant withers: 100-160 s (honest) | Last crystal falls, the rest starves; claim under 120 s, untested | 60-90 s plus walking; needs the burn not to crash the body |
| **Effect** | Strong: births fixed per crystal, kills in the open stick, taking a nursery cuts about 5 births/s | Rests on cuts, which dead ends say rarely isolate anything | Good in a long fight; a partial cut from rest regrows in one burst |
| **Read** | Collars, waves in tubes, slow fresh ground | Thickness = flow, colour = sap; may not show | Best: crystal glow, fuel brightness, lunge tell |
| **Breathe** | Waves from a muster field (least sure rule); 48-87 s gaps if it pulses | No mechanism | Lunges with a 20-50 s refill; lull 35-50 s by formula |
| **Choose** | Richest: pump, drain or leave; push or hold; strike after a wave | Hold, cut, kill, pump (cut may not work) | Position moves x by a third; clearing a pump's crystal triples its pay |
| **GPU cost** | Under 0.15 ms; keeps the news passes | Unknown; at least one trail-sized pass | Under 0.1 ms, minus about 0.2 ms of news passes |
| **Build size** | Medium, 5 stages | Large, weeks | Medium, 2-day stages |
| **Tuning burden** | About 10 numbers plus per-type dials; muster is touchy | About 8 named, really more; G is a knife-edge | About 12; τ and the burn are touchy |
| **Fit with rulings** | Good; names its bends; the flag is a yes/no | Bends two picks without naming them | Good; names its bends |
| **Today's work that survives** | About three quarters | Under half | About two thirds |

## 4. Where they agree and where they truly differ

**All three agree, so these are likely right:**
1. Delete the counted size caps; births follow from food drunk at crystals, by walkers on them (the 12-07 hinge).
2. Carry goes back to one birth (his 11-30 "no banking").
3. Pumps and slime share a crystal, so clearing a pumped crystal raises its pay.
4. A pump's smell, not the CPU, draws raids; the surge clock goes.
5. The front is slow on fresh ground and fast along tubes.
6. Slime types are dials on one model, built on the GPU only, staged and gated on replays.

**Where they truly differ: the choices that are his.**

| Choice | Options | Trade-off |
|---|---|---|
| Where the slime breeds | Only on crystals (1) / wherever food reaches (2, 3) | A target you can see and take, against an organic body whose threads may thin |
| A pumped crystal | Slime gets nothing (1) / a share (2, 3) | A clear tower to siege, against a spread; the flag may dominate |
| How cut-off slime dies | Withering on news, kept (1) / starving on food (2, 3) | Proven and his pick, against one rule fewer but two dead ends' risk |
| Where food lives | In walkers (1, 3) / in the ground (2) | Cheap and known, against true supply lines at weeks of cost |
| Birth speed limit | Nursery room (1) / transport (2) / cell cycle (3) | Room is visible; the cycle leaks; transport is untested |
| Attack rhythm | Big waves after a build-up (1) / none (2) / local lunges that tire (3) | Long lulls you can plan for, against steady pressure that relaxes locally |
| Burn rate | Today's 0.006/s (1) / 0.02/s (3) | Slow but safe, against fast, readable starving with a landing die-off |

## 5. Ideas none of the plans has

1. **Nursery chemostat (Plans 1 and 3).** Births only on crystal cells, paid from Plan 3's crystal stock, with no per-walker cycle. A dim crystal is breeding and a bright one is free. Size follows charge (fixing Plan 1's area problem), the birth limit falls as drinkers die (fixing Plan 3's leak), and a pump shares the stock rather than flagging it. *Risk:* with a 40 s refill, a cleared crystal that is retaken breeds at full rate at once. Tune the refill time.
2. **Hunger tides in place of muster.** When a crystal's stock is drunk low, its hungry walkers leave together for the brightest crystal, a pump's smell or soldiers. This is Plan 3's patch-leaving made the wave. It needs no new field, and you can read where the wave goes from the glows. *Risk:* the crystals even out and it trickles; a local threshold on the stock may be needed.
3. **Slow veins.** A second, slow field grows only with traffic sustained over 30-60 s and fades as slowly. Food sharing and fast stepping use it. Walkers re-bridge a cut in 2 s, but the supply stays cut until the vein regrows. This is the only way I see for Plan 2's cut to meet the cutprobe's re-test (a held gap). The model is Kramar and Alim's tube memory. *Risk:* one more blur pass (about 0.05-0.1 ms). Re-run the Cut card count (`Reports/gun-cut-count-2026-11-17/raw/necks.sh`); if no part over 5% sits behind one cut, don't build it.
4. **Gorged walkers.** A walker that bites a soldier or a building is gorged for about 20 s: slow, bright and not hunting. After a winning bite its front goes quiet and shows fat, slow targets: Left 4 Dead's relax phase from walker state, not a clock, easing off a losing player. *Risk:* lulls come only after damage; pair it with idea 2.
5. **Honest pump spill.** Make a pump leak a small share of its draw, say 10%, into the ground as real food, not only smell. Pumps then feed nearby nurseries, and the slime comes out of hunger, as Factorio's spawners do. Upgrades leak more, so loud or quiet becomes a choice. *Risk:* it feeds a slime that is already winning. Keep the leak small and check that idle play does not lose at once.
6. **Seed carriers.** Only a walker born on a crystal (one brood bit) can found a nursery on a new crystal. Specks become brood and draw a shade brighter. Shooting brood in transit stops retakes, which keeps his specks and gives the squad a fourth verb. *Risk:* if brood is plentiful it changes nothing.
7. **Crystal kinds.** Give crystals different refill times: fast springs (small and quick) and deep wells (big and slow). Nurseries on springs bounce back, and wells are worth a pump. Planets gain variety from one number. *Risk:* one more roll to tune, readable only if the glow shows it.
8. **Your noise wakes the nursery.** Gunfire near a crystal adds to its muster (Plan 1) or its hunger (idea 2). A loud fight next to a nursery brings its wave sooner, so shields, long range and flanking become choices. *Risk:* it punishes the main verb, so keep it a small share.

## 6. Recommendation

**The smallest experiment that tells the plans apart:** three cores on his own replay. It is about two days of Enemy work. Each arm is a small `engine.wgsl` change behind a key, with the pace cap and kills stick off and the carry at 1. Behaviour and looks stay as today.

| Arm | Rule |
|---|---|
| N (Plan 1) | A parent buds only on or touching a crystal cell; the eat cap is lowered so a crystal needs most of its cells |
| C (Plan 3) | Cell cycle (140 s since the last division) plus a quorum of 6 in 24 |
| NC (idea 1) | N, with births paid from a crystal stock (the spare `_e` word in the crystal's record, the Pile) |
| Controls | Kills stick (main); food only with carry 1 (the 12-07 arm) |

Runs, with the deciding measure named first:
- (a) **His 12-06 planet 1 replay** (`research/fun/replay_arms.sh`, then `arm_read.py`, about 2.5 min an arm). Measures: regrowth to 4:00, and the slime at 3:00 over its landing. Pass: 60% or less, and 0.6 or less (kills stick: 53%, 0.49).
- (b) **A 50% cull at 5:00** (the engine's `cull` tool), idle hand, planets 1 and 2, 4 seeds: time back to 90%. This is where arm C should show its leak.
- (c) **Left alone for 10 minutes**, the same 8 maps: at least 1.0× landing and 80% of crystals held (his grow-alone ruling).
- Paired seeds and a sign test, with Holm's correction over the three measures. Under an hour on four Haiku runners.
- **For Plan 2, first re-run the Cut card count** on today's shapes, at no code cost. Under 5% behind one cut means its verb needs slow veins before anything else.

The replay cannot answer read, breathe or choose (his commands are fixed); his next logs and bot games will.

**Build order:**
1. Engine and tools: headless writes the play log. Every plan needs it.
2. The three-core experiment. The winner lands on by default with its "what is new" line, and the pace cap and kills stick go into one Experiments row.
3. Slow fresh ground (existing keys `step_by` and `trail_scale`; all three plans agree), with its own line.
4. Pumps share the crystal stock, and crystals glow with it (Plan 3): the biggest gain in read for little code.
5. Raids follow the pumps' smell (all agree). The surge clock gives way to lunges (Plan 3) or hunger tides (idea 2). Build Plan 1's muster only if his logs still show the longest lull under 40 s.
6. Slime types re-expressed one at a time.
7. Lab only: slow veins and Plan 2's sap, gated on the cut count.

**What to ask him** (each with my recommendation):
1. May the slime breed only on its crystals, or anywhere its food reaches? *Only on crystals.*
2. When a pump stands on a crystal, does the slime get nothing, or a share? *A share.*
3. Does cut-off slime keep withering (his 11-13 pick), or starve on food with a faster burn? *Keep withering for now.*
4. Do you want big waves after a visible build-up, or fronts that lunge and tire? *Lunges first; waves only if the lulls stay short.*
5. Is it OK to give the Enemy lane about two weeks of Milestone 2 to replace the size caps, stage by stage, each stage on by default? *Yes. He said on 12-07: "If it's a better idea, why not do it now".*

## 7. Sources

I opened nothing outside the repo, and did not re-check the plans' outside sources (Tero, Kramar and Alim, Booth, the Factorio wiki). In the repo: the rulings pages, the growth, economy and fun-metrics wiki pages, the fun-metrics, kills-stick, food-flow and cut-count reports, `dead-ends.md`, the replay scripts, and the code named above.
