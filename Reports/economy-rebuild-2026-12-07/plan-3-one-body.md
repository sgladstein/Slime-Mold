# The slime as one living body: an organism-first plan for the slime and its food

Design plan, organism lens, 2026-12-07. Nothing is built.

## 1. Thesis

Today the slime's size and pace come partly from food and partly from caps
counted once a second (the pace, kills stick, the surge clock). A real
plasmodium has none. It has three conserved stocks: **food
in the crystal, food in its body, and its tubes**. Its own tissue must drink
food at the source. The food travels through its own tubes. It becomes new
tissue at the pace of a cell cycle. Where food runs short, the body digests
itself and pulls back. This plan rebuilds the slime on those three stocks.
Kills stick because births follow living, fed tissue, and a crystal needs
tissue on it to be drunk. Fights breathe because a
lunge burns food that the tubes must bring up again. Threats can be read
because the body's edge moves at the pace of growth while its tubes run
fast. Pumps and the slime drink from one crystal stock, so where the player
builds and where he fights become choices. What he sees (crystal glow, slime
brightness, tube thickness) is these stocks, drawn directly.

## 2. The model

### 2.1 State

| Where | Quantity | Status | Drawn as |
|---|---|---|---|
| Crystal | **stock** R, 0 to 1 (how full now) | new, one word a pile (`_e` is spare) | glow |
| Crystal | charge (only the squad's draining lowers it) | kept | size |
| Walker | **energy** e, 0 to 1 | kept; the carry of 2 goes | brightness (today's fed swell) |
| Walker | **age** since its last division | new 16 bits (the explorers' `age`) | – |
| Cell | **trail** T, the tube | kept | tube thickness |
| Cell | **spill**: food left by walkers that starved there | new u32 a cell | – |

### 2.2 Rules

1. **Crystals are chemostats.** `dR/dt = ρ(1 − R) − R(b·m + pumps)`. A
   resting crystal refills over about 1/ρ seconds. Each of the m walkers on
   it takes a small share b of what is there, and a pump takes a bigger
   share. Nothing empties it (11-21 ruling). At steady state the slime's
   intake is `F·b·m / (ρ + b·m + pumps)`, where F is the crystal's most flow,
   set by its charge. That curve saturates as drinkers are added (Holling
   type II) and falls when a pump shares the crystal. Neither needs an extra
   number.
2. **Drinking.** A walker on a crystal cell gains `F·b·R/ρ` a second, up to
   e = 1. No walker banks more than one birth (11-30 "no banking").
3. **Upkeep.** Every walker pays u a second.
4. **Carrying.** Food moves along tubes in two ways. (a) Walkers carry it.
   Fed walkers walk out down the crystals' smell and hungry ones walk back up
   it: the Sprawler's shuttle (`thread_shuttle`) made the default, which is
   Physarum's shuttle streaming. (b) Neighbouring cells share food, as in
   today's `egain`, but each pair is weighted by the tube between them,
   `g(T) = T/(T + T₀)`. So the body is no longer one pool.
5. **Moving.** A walker's step is `v_front + (v_tube − v_front)·g(T)`. On a
   tube it moves at today's speed; at the bare growing edge it moves at about
   0.35 of that. These are the code's "fast tubes" keys (`step_by`,
   `trail_scale`).
6. **Dividing** needs three things at once: e ≥ 1 (cost 0.2, as today); an
   age of at least the **cell cycle** τ; and at least q others in the 5×5
   square round the walker (**quorum**). Both parent and child restart at age 0.
7. **Starving digests the body.** A walker at e = 0 dies (today's 0.01 a
   step) and leaves y of a walker's cost in its cell's spill, which its
   neighbours take up in the next share. A cut-off part lives on its own dead
   and shrinks smoothly.
8. **Lunging costs fuel.** A walker that smells prey (soldiers, pumps,
   buildings) dashes at twice its step if e ≥ 0.7. Dashing costs d extra a
   second, and the walker stops at e ≤ 0.2. This replaces the surge clock.
9. **Smell follows stock.** A crystal's far smell is R times today's dread
   gain. A dim, drunk crystal calls weakly; a rested one calls loudest.

### 2.3 The numbers

| Number | Default | Sets |
|---|---|---|
| u, upkeep | 0.02/s (today 0.006) | how fast hunger shows; a full walker lives 50 s unfed |
| τ, cell cycle | 140 s | most growth: ln 2/τ = 0.5% of itself a second |
| ρ, refill | 1/40 s | how soon a cleared crystal glows and calls again |
| m_h = ρ/b | 25% of a crystal's cells | drinkers that take half the flow; full cover takes 80% |
| y, digestion yield | 0.5 | how slowly a cut part fades |
| q, quorum | 6 of 24 | thin remnants cannot regrow |
| T₀, half tube | g ≈ 0.8 on a busy tube | tube speed and food flow |
| v_front | 0.35 of tube speed | approach time |
| d, dash cost | 0.12/s | lunge length and gap |

One number a planet stays counted: F per unit of charge, set at landing (as
`spring_auto` is) so that the landing crystals feed exactly the landing
walkers. Every further crystal the slime drinks grows it (11-30, "Each
crystal grows it").

### 2.4 On screen

Crystals **breathe**: heavy slime dims one to a fifth of its glow, and a
cleared one brightens back within about a minute. The slime shows its
**fuel**, brightest at its crystals and paler at its reach. A front about to
lunge is bright and a spent one pale: the telegraph is simulation data. A
cut part pales, then thins. Walkers race on tubes and creep at the rim.

## 3. Behaviour that falls out

| Behaviour | Cause (no clocks, no CPU targets) |
|---|---|
| Growing | Logistic toward K = total intake / u; fed, ripe, crowded walkers divide |
| Exploring | Hungry walkers follow the far smell to bright crystals; fed ones stay (as Physarum searches widely on poor food, Latty and Beekman 2009) |
| Never idle | At K only a new crystal grows it, and walkers on dim crystals keep leaving for bright ones; in time it drinks them all (11-30) |
| Leaving a drunk crystal | A crowd drinks the stock down, goes hungry and leaves; the crystal refills and calls them back (patch-leaving by experience, Latty and Beekman 2015) |
| Defending | Its mass and thick tubes sit at its crystals. Losing drinkers cuts intake, hunger follows, and hungry walkers hunt |
| Attacking soldiers | Prey smell plus fuel gives a lunge. A spent front must refill through its tube, so the supply line sets the gap between lunges |
| Attacking pumps | A pump lowers the stock, so the slime round it is the hungriest anywhere, and hungry walkers follow prey smell |
| Retaking | A cleared crystal refills in about 40 s and its smell rises with it, damped by dread while the dead lie there. A pump keeps it dim and quiet |
| Retreating | Starving tips digest themselves, so food flows back to the fed body, as a plasmodium retracts |
| Dying | Below the quorum no remnant can divide, so each kill there is final. A remnant off every crystal starves in under a minute |

## 4. The player's economy and the coupling

One bank, pumps as main income, no upkeep, draining by hand, the shop: all
kept. Two things change:

1. **Pumps drink from the same stock.** A pump pays its draw times R. Its
   draw is set so that on a clean crystal it holds R at 0.5 and pays today's
   amount. Each upgrade multiplies the draw by 1.5. The stock always refills,
   so a pump never empties its crystal ("Pumped crystals last forever", 11-15).
2. **The pump costs the slime too.** On a pumped crystal the slime gets 0.67
   of the flow instead of 0.8, and the slime there is the hungriest.

| Crystal | Glow R | Pump pays | Slime drinks |
|---|---|---|---|
| Clean, pump | 0.5 | 100% of today's | – |
| Full slime, no pump | 0.2 | – | 80% of F |
| Full slime, pump | 0.17 | about 33% | 67% of F |

Clearing a pumped crystal triples its pay, seen in the glow: "guarding has
to be more valuable" (11-14) with no guard-pay rule. Draining by hand still
lowers the charge, and the slime's K, for good. An option for stage 5: a
soldier the slime kills feeds the walkers on it.

## 5. The maths

Checked with the python toys in `toys/plan-3/` (no game run).

**Chemostat.** The slime gets `b·m/(ρ + b·m + p)` of F. The integrated ODE
matched this to three decimals. Examples: m at 25% cover gives the slime 0.50
of F; full cover, 0.80; full cover plus a pump, 0.71 to the slime and 0.12 to
the pump.

**Steady size.** `K = Σ F·b·m/(ρ + b·m + p) / u`. Normal cover saturates,
so K follows charge and not the type's shape. This avoids #659 (counted cover
starved planet 3).

**Regrowth after a cut.** Births are capped at r = ln 2/τ of fed, ripe
walkers, and fast upkeep makes K bind hard. Time back to 90% after a cut f is
`ln(0.9/(1 − f))/r`. For a 25% cut that is 36 s (toy, 6 maps: 55-95 s); for
50%, 118 s (toy 126-147 s); for 90%, 439 s (toy 446-477 s). A near-wipe sticks.

**A cut-off part.** It spends its reserve (mean e 0.6 / u ≈ 30 s), then
digests itself: `N(t) = N₀·e^(−u·t/(y·c))`, a half-life of about 17 s.

| u | Left at 20 s | 45 s | 90 s |
|---|---|---|---|
| 0.006 (today's) | 100% | 94% | 76% |
| **0.02** | **85%** | **53%** | **16%** |
| Owner's 11-13 wither pick | 74% | 41% | 15% |

At 0.02, food alone gives the fade he picked for withering, with no news
field. At today's upkeep a cut part would look untouched for a minute, the
"delayed yes/no" of the lossy-sharing dead end. So upkeep and F rise
together.

**Spread.** New ground needs new biomass, so it is taken at the Fisher-KPP
speed `2√(rD)`. At r 0.5%/s and D ≈ 16 cells²/s that is 0.56 cells/s (the toy
measured 0.45 while still converging), about 100 cells in 3 minutes. Living
walkers re-deploy at about 3.5 cells/s. Growth is slow and attack by living
mass is quick, which is a difference the player can read.

**The fight is a race.** While slime is in reach, the squad kills k a second
and the slime rebuilds r_eff·N. The planet's regrowth share then depends on
one ratio, `x = r_eff·N₀/k`:
`regrowth share = 1 − x / ln(1/(1 − x))`.

| x | 0.5 | 0.6 | 0.7 | 0.8 | 0.9 | ≥ 1 |
|---|---|---|---|---|---|---|
| Regrowth | 28% | 35% | 42% | 50% | 61% | the squad cannot win |

The band 35-60% is x from 0.6 to 0.9. A check on planet 1: N₀ 15,500,
k 90/s and r 0.5%/s give x 0.86 and 56% regrowth, a win at 6:35. His 12-06
replay under kills stick measured 53%. Here r_eff is r times the share of
walkers that are fed, ripe and crowded. Fighting at crystals, cutting tubes
and pumping all lower it. At r_eff 0.35%/s the same squad wins at 4:24 with
35% regrowth. **Position moves x by a third, as much as firepower does**: that
is the "choose" lever.

**Lunge rhythm.** A lunge lasts `(0.7 − 0.2)/(d + u)` = 3.6 s, inside Left
4 Dead's 3-5 s peak. A front refills in `0.5/s_f`, where s_f is the net food
it gets a second: 20 s on a good tube, 50 s at the end of a long one. Add a
new front's walk from the body, and the longest lull comes to 35-50 s.

**Predictions against the bands.** The toy's scripted squad never won a map
(it spent its time walking), so these come from the formulas, not the toy.

| Metric | Band | E5 | Kills-stick replay | Predicted |
|---|---|---|---|---|
| Regrowth share | 35-60% | 76% | 53% | 35-55% (x 0.6-0.85) |
| Treadmill | < 15% | 25% | 6% | about 0 while x < 0.9 |
| Clean-up tail | < 120 s | 181 s | – | 60-90 s plus walking; off-crystal remnants starve in about 45 s |
| Lost before 2 min | < 1 in 10 | 11/25 | – | fewer: it lands hungry (e 0.5 < 0.7) and cannot lunge until fed; first contact about 3x later |
| Approach window | ≥ 5 s | 2 s | – | about 5.7 s (2 s / 0.35) |
| Longest lull | ≥ 40 s | 29 s | – | 35-50 s |
| Orders a minute | ≥ 18 | 11 | – | up (no number): fewer emergencies, and position now matters |

## 6. Types and depth

Each type is a **life history**: its metabolism, cycle, transport and
answer to hunger (ecology's r- and K-strategies). Today's traits stay on top.

| Planet | Type | Life history | Hunger answer | Beaten by |
|---|---|---|---|---|
| 1 | Drifter | few tubes (high T₀); each droplet lives on its own crystal | pull in | taking crystals one by one |
| 2 | Sprawler | u ×1.5, cheap thin tubes, quorum 4, cycle 110 s | spread | walls across thin lines; its far threads starve fast |
| 3 | Trunk | cycle 200 s, very conductive trunks, high m_h | pull in | cutting a trunk starves all past it |
| 4 | Swarmer | cheap lunges (d ×0.5), short cycle | counterattack | kill zones; it spends itself |
| 5 | Sporer | starving tissue becomes spores flying to the brightest crystal | flee as spores | starving it where you stand |
| 6 | Sleeper | u ×0.1 asleep; the one type allowed a carry of 2 | wake and swarm | striking before it wakes |
| 7 | Grudge | today's scar tissue | strike where shot | moving between shots |
| 8 | Dozer | Swarmer lunges on Sleeper metabolism | waves | bait and strike |

**Depth.** The landing grows a fifth a planet (kept). The cycle shortens 5% a
planet (140 s to 98 s), so x climbs from about 0.6 to 0.85 if the shop
raises k as intended: harder, but in the band. Crystals get richer (F +10% a
planet), and ecology's paradox of enrichment predicts that richer food turns
a steady balance into cycles: deep slime should slosh between crystals in
waves (unmeasured).

## 7. Keep, replace, delete; GPU cost

**Kept:** walkers, trail, scent, far smell (weighted by stock), dread,
specks, mini-bosses, tier traits, birth energy and cost, crowd limit,
slots, `egain` (tube-weighted), the shuttle and `step_by` (now defaults),
pumps, ledger, the counted ceiling for Endless and the log.
**Replaced:** springs by the stock; carry 2 by a cap of 1; wither by
digestion; the surge clock by fuel; the fruit trigger "when the squad is
winning" by starvation (Sporer).
**Deleted:** `ceiling_pace`, `kills_stick`, `born_cap`, `spring_bank`,
`SPRING_FLOW`, `SPRING_FED`, `SPRING_DRINKERS`, the auto-raised
`crystal_eat`, `wither` and its three clock numbers, `surge_every`,
`Rules::broken`, the birth lottery. That is about fifteen numbers out and
nine in.

**GPU cost** (estimates, to time on the 1070): stock, drink, cycle and
lunge are a word or a compare each (≈ 0). The quorum counts a 5×5 only for
ready walkers, well under 1% a step (< 0.02 ms). Tube sharing adds 8 trail
reads in `egain_k` (0.02-0.04 ms). The spill is an atomic add on a death
(< 0.01 ms; 4 bytes a cell). Under 0.1 ms a frame at 100k walkers in all,
and deleting the wither news passes (`ngather`, `nspread`, `nhear`) should
save more.

## 8. Build and test in stages

Each stage lands **on**, with its "what is new" line, and the rule it
replaces becomes one Experiments row (at most three off at once). Checks run
on the software GPU, with paired seeds, sign tests and the measure named
first.

| Stage | Build | Pass | If it fails |
|---|---|---|---|
| 0 (2 d) | Stock; pumps draw from it; glow = R | Alone, size at 1/2/5/10 min within ±20% of today on planets 1-2 (6 paired seeds); a pump pays ≥ 90% clean and 25-45% under full slime; dimming shows in a film at zoom 6 and 12 | Retune F per charge only |
| 1 (2 d) | Cycle and quorum; delete pace and kills stick | His 12-06 planet 1 replay: slime at 4:00 0.30-0.45 of landing, regrowth 35-60%; alone, a 50% cut back to 90% in 90-180 s, a 90% cut not back in 6 min | Lengthen τ; lower q if it stalls |
| 2 (2 d) | Upkeep 0.02 with F ×3.3, cap 1, digestion; delete wither and `broken` | Held ring cut: 65-90% left at 20 s, 35-60% at 45 s, ≤ 25% at 90 s; uncut size within 10% of stage 1; idle does not win, nothing ends under a minute, no soft lock | If the whole body crashes after a cut, raise T₀ so sharing stays local |
| 3 (2 d) | Tube speed and sharing | Approach window median ≥ 5 s in headless (needs Engine's `near` lines there); the body visibly paler at its reach | If it is harmless (E3), v_front to 0.5 |
| 4 (1 d) | Fuel lunges; delete the surge clock | Static squad, planet 1: lunges 3-5 s, median gap 20-45 s, longest lull ≥ 40 s | Lower the prey level |
| 5 | Types as life histories; optional predation | Each counter works in a film; the run bot clears planets 1-3 | Per type |

Then his next logs are read against the bands; no playtest is asked for.

## 9. Risks and what I am least sure of

- **Supply lines may not bite** (least sure). Walkers cross about 30 cells a
  second, and cut tubes reconnected within 2 s (the cutprobe dead end). The
  slow bare edge helps, but only a *held* gap (a wall, a shield, a squad)
  truly starves what is past it. Stage 3 must film it.
- **The 11-12 cliff.** Fast upkeep on one shared pool starved everything at
  once. Here there is no single pool (cap 1, tube-weighted sharing,
  digestion), but stage 2's crash test is the gate.
- **Pump coupling can snowball** against a losing player. If it does, pumps
  draw before the slime.
- **The quorum may stop thin types** (the Sprawler's threads, small specks).
  It is set per type, and specks land as a crowd.
- **Too easy again** (E3). v_front and τ are the dials; x says where to aim.
- **Toy limits.** Patches, no space, no walker motion: it confirmed the
  formulas only; the tail depends on geography it lacks.
- **Rulings bent.** The 12-01 carry of 2 goes back to 11-30 "no banking",
  with F making up the size. The 11-13 wither curve is matched by food, not
  kept as a rule. The 11-15 surge becomes fuel-driven, so lunges no longer
  come on a 30 s beat.

## 10. Sources (opened for this plan)

- Alim et al. 2013, *Random network peristalsis in Physarum polycephalum organizes fluid flows across an individual*, PNAS: https://pmc.ncbi.nlm.nih.gov/articles/PMC3746869
- Tero et al. 2010, *Rules for biologically inspired adaptive network design*, Science: https://pdodds.w3.uvm.edu/files/papers/others/2010/tero2010a.pdf
- Kramar and Alim 2021, *Encoding memory in tube diameter hierarchy of living flow network*, PNAS: https://pmc.ncbi.nlm.nih.gov/articles/PMC7958412
- Reid et al. 2012, *Slime mold uses an externalized spatial "memory" to navigate in complex environments*, PNAS: https://pmc.ncbi.nlm.nih.gov/articles/PMC3491460
- Latty and Beekman 2015, *Slime moulds use heuristics based on within-patch experience*, J. Exp. Biol.: https://cob.silverchair.com/jeb/article-split/218/8/1175/14496/Slime-moulds-use-heuristics-based-on-within-patch
- Latty and Beekman 2009, *Food quality affects search strategy in the acellular slime mould*, Behav. Ecol.: https://ideas.repec.org/a/oup/beheco/v20y2009i6p1160-1167.html
- *Physarum polycephalum*, Wikipedia: https://en.wikipedia.org/wiki/Physarum_polycephalum
- Jones 2011, *Influences on the formation and evolution of Physarum polycephalum inspired emergent transport networks*: https://ics-websites.science.uu.nl/docs/vakken/b2nb/stuff/Influences%20on%20the%20formation%20and%20evolution%20of%20Physarum%20Polycephalum%20inspired%20emergent%20transport%20networks%20-%20J.%20Jones%20-%202011.pdf
- *Paradox of enrichment*, Wikipedia: https://en.wikipedia.org/wiki/Paradox_of_enrichment
- *Allee effect*, Wikipedia: https://en.wikipedia.org/wiki/Allee_effect
- West, Brown and Enquist 2001, *A general model for ontogenetic growth*, Nature (abstract): https://ideas.repec.org/a/nat/nature/v413y2001i6856d10.1038_35098076.html; course notes: https://e.math.cornell.edu/people/belk/modeling/OntogeneticGrowth.pdf
- Chen et al. 2015, clonal integration in *Potentilla reptans*, Front. Plant Sci.: https://pmc.ncbi.nlm.nih.gov/articles/PMC4387473
- Repo: the fun-metrics, kills-stick and food-flow reports, `dead-ends.md`, the growth, economy and tiers wiki pages, `engine.wgsl` (`life`, `egain`, `breed`, `born`, `eat`, `pilesum`), `gpu/mod.rs`, `ceiling.rs`, `shapes.rs`.
