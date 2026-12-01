# What biology suggests for the food economy (2026-11-30)

A helper's note for the food-flow exploration ([brief](brief.md),
[first exploration](README.md)). Scott asked for a food economy where size
and growth come from the simulation, with a speed limit on births ("Not real
living organism multiplys instantly given surplus resources"). This page asks
what real slime moulds and population biology do, and turns each finding
into a cheap rule for the walkers and crystals. Biology is inspiration, not
the bar: each rule says whether it would make the game more interesting and
what you would see.

**How it was made.** Papers found with PubMed and SciSpace (the Consensus
search was out of quota this month). Each claim links its paper; a bioRxiv or
other preprint is marked *preprint*. Game facts marked *(code)* were checked
in the working tree; numbers marked *(estimate)* are my arithmetic, not runs.
Nothing was built or run.

## The short answer

- A real slime's growth has **two limits, not one**: food, and a clock. On
  rich food *Physarum* divides all its nuclei together about every 8 hours;
  on poor food the wait stretches to days. Ecology's name for "growth is the
  smaller of a top speed and what the food allows" is Monod growth.
- **Crystals as springs** (README section 3) is a textbook chemostat: food in
  at a fixed rate, shared by whoever drinks. Theory says it settles at a
  fixed size, and that a machine drinking from the same spring (a pump) always
  keeps its share.
- **A per-walker birth clock** is the biological speed limit. With springs it
  gives the shape Scott asked for on 11-29: shallow cuts heal, deep cuts stick,
  and nothing is counted.
- **Stored food delays every response** (the "bank"). Biology does not
  remove the bank; it makes it visible. On rich food the real slime goes
  compact, slow and thick; when starved it goes thin, wide and searching.

## 1. How *Physarum* moves food

**What is known.** The slime is a network of tubes whose walls contract in
waves, pushing the inner fluid back and forth (shuttle streaming) about every
one to two minutes, at up to about 1 mm a second
([Langley 1977](https://scispace.com/papers/photon-correlation-analysis-of-protoplasmic-streaming-in-the-1hczb696bg);
[Kishimoto 1958](https://scispace.com/papers/rhythmicity-in-the-protoplasmic-streaming-of-a-slime-mold-38u25do5ru)),
while the body's front advances at most about 1 cm an *hour*
([Wohlfarth-Bottermann 1987](https://scispace.com/papers/dynamic-organization-and-force-production-in-cytoplasmic-1l5paew4h9)).
The contractions form one peristaltic wave across the whole body, tuned to
its size so that transport is greatest
([Alim 2013](https://doi.org/10.1073/pnas.1305049110)); a signal from food
rides the flow and strengthens the contractions as it travels
([Alim 2017](https://doi.org/10.1073/pnas.1618114114)). Tubes that carry more
flow thicken and those that carry less thin away
([Tero 2007](https://doi.org/10.1016/j.jtbi.2006.07.015);
[Tero 2010](https://doi.org/10.1126/science.1177894)), with a lag of one to
three minutes ([Marbach 2023](https://doi.org/10.7554/eLife.78100)); tubes
leading to a food source grow at the others' expense, so the network
"remembers" where food was
([Kramar & Alim 2021](https://doi.org/10.1073/pnas.2007815118)), and between
two foods the longer link collapses first
([Nakagaki 2007](https://scispace.com/papers/effects-of-amount-of-food-on-path-selection-in-the-transport-1aprvmod2d)).
A piece broken off does not die: it lives on as a small plasmodium and fuses
back when it meets the body
([Fessel 2012](https://scispace.com/papers/physarum-polycephalum-percolation-as-a-paradigm-for-428li6hk1g);
[Kakiuchi & Ueda 1999](https://scispace.com/papers/fragmentation-of-the-plasmodium-into-equally-sized-pieces-by-yekhbyce8c)).

**The key contrast.** In the real slime, food moves far faster than the body.
In the game it is the other way round *(estimate)*: shared food spreads 20-30
cells a minute (README), while a walker steps a full fine cell a step
(`step` 1.0, `big.rs:1532`; the Sprawler 1.5, `tiers.rs:146`, *code*) at 30
steps a second. So in the game the walkers are the tubes' flow: food mostly
travels as energy carried by walkers along trail (the Sprawler's shuttle, the
specks), and sharing only evens it out locally.

**In the game: food runs along the tubes.** In the sharing pass (`egain`),
scale how much two neighbours share by the trail between them (say the
smaller of the two cells' trail, over a reference). Food then runs along
cords and barely across open sheet. Cost *(estimate)*: eight more trail
reads a walker a step, about 0.01-0.03 ms at 75,000 walkers on the GTX 1070.
**What you would see:** a thick cord is a lifeline; cut it and the lobe
beyond pales from its far end while the core stays bright. **Fun:** yes, it
is the most *Physarum* thing on this page and makes "cut the cord" (the
Trunk's stated counter, `tiers.rs:45-51`) physical. **Risk:** it sits next to
two dead ends (lossy sharing and the 11-12 cliff, see the traps), so keep
withering on food news and try it only on the lab branch.

## 2. What limits growth

**What is known.** All nuclei in a plasmodium divide together, about every
8-9 hours at 25 °C on rich medium
([Hosoda 1973](https://scispace.com/papers/cytological-studies-on-mitosis-of-plasmodium-of-physarum-wtgxg9l4tj);
[Jockusch 1975](https://scispace.com/papers/modern-research-on-the-cell-cycle-and-mitosis-in-the-3hlnj88mfq));
RNA and protein grow steadily through the cycle
([Mohberg & Rusch 1969](https://scispace.com/papers/growth-of-large-plasmodia-of-the-myxomycete-physarum-z9ip7oopgd)),
so on rich food the body roughly doubles each cycle (my reading, not a
measured doubling time). On diluted food the wait between divisions
stretches to 2.5-5 days, and to 3-7 days on no food
([Telatnyk & Guttes 1972](https://scispace.com/papers/acceleration-of-nuclear-growth-and-advanced-initiation-of-4y6zvy3c2x)).
Division seems to be triggered when a factor that builds up with the body's
mass reaches enough per nucleus
([Sachsenmaier 1970](https://scispace.com/papers/advanced-initiation-of-synchronous-mitoses-in-physarum-4rw66h5r67)):
a "divide when you have grown enough" rule, much like the game's "bud at
energy 1.0". In microbes generally, growth rate rises with food and then
levels off at a top speed (Monod's curve,
[Amirian 2022](https://scispace.com/papers/extending-the-monod-model-of-microbal-growth-with-memory-1k63cvhc)),
and when food arrives cells wait anywhere from no time to more than a day
before dividing
([Collos 1986](https://scispace.com/papers/time-lag-algal-growth-dynamics-biological-constraints-on-4vg8by55p3)).

**In the game: a birth clock.** A walker may bud only when its energy is at
`birth_at` *and* it has waited T seconds since it was born or last budded.
That caps births at (walkers / T) a second with no counting: each walker
carries its own clock. Today's pace (0.5% of the slime a second) is the same
top speed as T of about 140 s (ln 2 / 0.005, *estimate*). With springs,
births become the smaller of the clock and the food: Monod growth.
Cost *(code and estimate)*: the engine already has a per-walker `age` word,
counted each step and reset for a newborn (`engine.wgsl:2274`, `:2600`), but
only while `explore` is on, and the Sprawler reads it to decide who explores,
so the clock needs its own counter or spare bits of that word: one read and
write a walker a step, under 0.01 ms.

**What it does to cuts** *(arithmetic, not run; food plentiful, clock T =
140 s)*: from a fraction f of its size the clock alone takes T x log2(0.9 /
f) to get back to 90%: a quarter cut 37 s, a half cut 2:00, three quarters
4:19, nine tenths 7:24. Near full size the spring binds instead, which slows
the shallow cuts (the README's springs toy: a quarter back in 1:22). So
**deep cuts stick and shallow ones heal**, the 11-29 "cuts stick" shape, from
a local rule instead of the counted pace and lottery.

**A look worth trying: growth beats.** *Physarum* divides in sync. If each
walker's clock is nudged toward its neighbours' (as energy is shared), the
body buds in waves: a visible swell of new walkers every T seconds, a rhythm
you could time an attack to. It is real births, not a painted pulse.
Cost *(estimate)*: like the sharing pass, 0.02-0.05 ms. **Fun:** high, and
new; a slime type could own it.

## 3. Starved, crowded, or rich

**What is known.** Starved in the dark, a plasmodium hardens into a
sclerotium (a dry, dormant crust) within about 2.5 days on 95% of plates
([Tanaka 2002](https://doi.org/10.1016/s0031-9422(02)00262-5)); it can lie
dormant for years and revives when wet
([Guttes & Guttes 1964](https://scispace.com/papers/chapter-3-mitotic-synchrony-in-the-plasmodia-of-physarum-2jg5qgsl8v)),
in a related species regaining half its activity in 9 hours
([Lynch & Henney 1973](https://scispace.com/papers/carbohydrate-metabolism-during-differentiation-4z27dfhtvp)).
Fruiting needs days of starvation first, then light commits it within 4-5
hours, and sugar blocks it
([Chapman & Coote 1982](https://doi.org/10.1099/00221287-128-7-1489);
[Golderer 2001](https://doi.org/10.1101/gad.890501)); a *preprint* finds a
minimum body size below which it never fruits
([Nishigami 2026](https://scispace.com/papers/allocation-pattern-of-fruiting-bodies-in-plasmodial-slime-ilx5558joekh)).
Short of food, it stops building a network and sends out fan-shaped
"satellites" that crawl away from the parent
([Lee 2018](https://scispace.com/papers/a-novel-growth-mode-of-physarum-polycephalum-during-38c27obh9k)).
On rich food it migrates much more slowly
([Knowles & Carlile 1978](https://scispace.com/papers/growth-and-migration-of-plasmodia-of-the-myxomycete-physarum-5gdxv7b4z3))
and builds a short, compact network with thick veins; on poor ground a long,
sparse one of thin veins
([Patino-Ramirez 2021](https://scispace.com/papers/substrate-and-cell-fusion-influence-on-slime-mold-network-2cgie8uru7);
[Dussutour 2010](https://doi.org/10.1073/pnas.0912198107)).

**In the game: hunger sets the shape.** Blend each walker's movement by its
own energy: a fed walker steps shorter and follows trail harder; a hungry one
steps longer, follows trail less and weighs the far smell more. Cost
*(estimate)*: one blend in the sense and move passes, about nothing.
**What you would see:** a slime on rich crystals sits in compact, bright
mats joined by thick cords; pump or drain its crystals and it thins and fans
out looking for food (and for your squad). You read the economy without a
gauge. **Fun:** yes; it also replaces the behaviours the README warns will
flip under springs (shuttle, far smell and fed swell all read energy).

**In the game: surplus feeds hearts.** With a birth clock, a fed walker that
must wait still eats, and that store (the bank) is what made a lost crystal
show late on 11-29. Biology keeps stores; storage always adds a lag, roughly
store divided by burn rate
([Pascual 1994](https://scispace.com/papers/periodic-response-to-periodic-forcing-of-the-droop-equations-5c1hv9a74e);
[Revilla & Weissing 2008](https://scispace.com/papers/nonequilibrium-coexistence-in-a-competition-model-with-2sn7ltmmqv)):
at today's numbers 1.0 / 0.006 is about 2:47 *(estimate)*. So make the store
something you can see and shoot: a crystal's full walkers that cannot bud pay
their surplus into that crystal's heart, instead of the 2-minute timer.
Cost *(estimate)*: one more per-crystal sum beside the ones `pilesum`
already makes. **What you would see:** leave a crystal alone and its slime
grows a heart; pump it or harass it and the heart stops growing. **Fun:**
high; it gives a reason to bother a crystal you cannot take yet. The bronze
dead end (condense, thicken) is about walkers toughening in place; hearts are
already in play, and only what feeds them changes.

**The Sporer, by the book, fruits when starving**, not when fed
(`tiers.rs:52`, *code*). A starving Sporer that bolts as spores would turn
"starve it" into a race. Interesting, but it changes that type's counter, so
it is Scott's call, not a default.

## 4. Exploring against exploiting, and several foods

**What is known.** After eating rich food, *Physarum* waits longer before
searching again, stays longer and searches close by; after poor food it
leaves sooner and searches wide
([Latty & Beekman 2009](https://scispace.com/papers/food-quality-affects-search-strategy-in-the-acellular-slime-21ulxhlduv);
[2015](https://doi.org/10.1242/jeb.116533)). Offered two food sources, the
amount of slime that gathers on each is in proportion to its concentration
times its area
([Nakagaki 2007](https://scispace.com/papers/effects-of-amount-of-food-on-path-selection-in-the-transport-1aprvmod2d)),
and offered patches of different protein and sugar, it covers them in the
proportions that give its best diet, about 2 protein to 1 sugar
([Dussutour 2010](https://doi.org/10.1073/pnas.0912198107); the ratio read
from the paper's text through SciSpace). Facing two uncertain options, it
spends effort on each in proportion to the reward it has had from it
([Reid 2016](https://doi.org/10.1098/rsif.2016.0030)), and it avoids ground
coated in its own old slime, a memory left outside the body
([Reid 2012](https://doi.org/10.1073/pnas.1215037109)). In ecology this is
*input matching* (foragers split between patches in the ratio of what each
patch supplies): fish do it with food that never runs out
([Milinski 1979](https://scispace.com/papers/evolutionarily-stable-feeding-strategy-in-sticklebacks-3om7to710c)),
though real animals under-use the richest patch a little
([Kennedy & Gray 1993](https://scispace.com/papers/can-ecological-theory-predict-the-distribution-of-foraging-5anms5p9zh)).

**In the game: thin crystals shed walkers.** With springs, a walker on a
crystal whose share this step is below twice its upkeep counts as hungry,
so it reads the far smell that already leads hungry walkers to crystals the
slime does not hold. Cost *(code and estimate)*: `share[i]` is already set
per crystal cell by `eat` (`engine.wgsl:3348-3383`); one read, about
nothing. **What you would see:** the slime's mass spreads over its crystals
in proportion to what each gives, so the map of slime is a map of food; pump
a crystal and part of its slime walks off to the others; a rich crystal
grows a big mat. **Fun:** yes; it lets you herd the slime by changing flows.

**Two kinds of food** (two crystal types needed in a ratio) would make
denying one type matter, but it doubles the energy state and is hard to read
and balance. Not now.

## 5. Population models with a flow of food

**What is known.** In the logistic model (growth slows as the population
nears its carrying capacity K, the most its surroundings support),
regrowth is fastest at half of K
([Quinn 2022](https://scispace.com/papers/population-regulation-3u7lk7w8);
[Maunder 2008](https://scispace.com/papers/maximum-sustainable-yield-6gkw8lpov8)).
A chemostat (a culture fed fresh food at a fixed rate) settles to one fixed
population or dies out
([Novick & Szilard 1950](https://doi.org/10.1126/science.112.2920.715);
[Lange & Oyarzun 1992](https://scispace.com/papers/the-attractiveness-of-the-droop-equations-2so1xpuj4u)),
and consumers held by their food regrow fastest closer to full than the
logistic's half-way point
([Barlow 1987](https://scispace.com/papers/harvesting-models-for-resource-limited-populations-3ufpdc8ulr)).
Three things slow or warp recovery: a delay before newborns breed makes
the population overshoot and swing
([Hutchinson's delayed logistic, via Walther 1985](https://scispace.com/papers/dynamics-of-feedback-systems-with-time-lag-2fqsk1rs08);
[Beddington & May 1975](https://scispace.com/papers/time-delays-are-not-necessarily-destabilizing-3fjmwwi2gf));
stored reserves decouple growth from supply and add lag (section 3); and the
Allee effect (fewer individuals grow slower each, so small groups can fail)
([Courchamp 1999](https://doi.org/10.1016/s0169-5347(99)01683-3)). Bigger
plasmodia survive stress better and fuse more when stressed
([Broersma & Rozen, *preprint*](https://scispace.com/papers/being-bigger-is-better-size-dependent-advantages-of-04kwm2ft7fog)).

**What this says about springs.** The README's finding (with springs a cut
slime regrows fastest when smallest) is the chemostat's shape: births are
paid by food in, not by how many parents there are. A per-walker clock
(section 2) puts the logistic's slow start back at small sizes: the
cheapest way to get "cuts stick" from biology.

**Optional rules, as traits of one slime type rather than defaults:**

- **Allee budding:** a walker buds only with at least m fed neighbours.
  A small remnant then regrows slowly or not at all; a big body is
  unaffected. **What you would see:** grind a slime below a threshold and it
  stops coming back, so a deep cut sticks for good. Specks and spores would
  need to be exempt or they could never found a colony. Cost: a neighbour
  count the sharing pass nearly has *(estimate)*. **Fun:** medium; it risks
  a yes-or-no threshold, against "an outcome is a spread".
- **Boom and bust:** a long birth clock plus springs makes the slime
  overshoot what its crystals feed and then starve back, so it breathes.
  **Fun:** a striking look with a built-in window to attack in, but swings
  are hard to balance, which Scott asked to avoid. A lab look only.

## 6. Competing for one source: slime against pumps

**What is known.** When several consumers share one limiting food supplied
at a fixed rate, the one that can live on the lowest food level (its
*break-even level*, called R*) wins and the others fade out
([Hsu, Hubbell & Waltman 1977](https://scispace.com/papers/a-mathematical-theory-for-single-nutrient-competition-in-17vutf48t5));
bacteria in real chemostats did as the theory said
([Hansen & Hubbell 1980](https://scispace.com/papers/single-nutrient-microbial-competition-qualitative-agreement-1sin882hno)),
and stores do not change the outcome
([Smith & Waltman 1994](https://scispace.com/papers/competition-for-a-single-limiting-resource-in-continuous-4ecvdt1y05)).
*Physarum* shares its food world with other microbes, and growth swings
between it and a yeast in a shared dish
([Epstein 2021](https://scispace.com/papers/complex-population-dynamics-in-a-spatial-microbial-ecosystem-53f5x21dng));
two plasmodia racing for one food are decided by hunger and head start
([Stirrup & Lusseau 2019, *preprint*](https://scispace.com/papers/getting-a-head-start-the-slime-mold-physarum-polycephalum-18js0rvquq)).

**In the game: pumps share the spring.** A pump is a consumer that never
starves (its break-even level is zero), so by the theory it always keeps its
draw. Rule: a running pump takes a share p of its crystal's flow (say half);
the slime's carrying capacity at that crystal falls by the same share. For a
tug of war, pump income can also fall with the slime's share of the drinking
(clear the slime, earn more). The 11-21 ruling stands: charge never falls
from pumping; only the flow is shared. Cost *(estimate)*: a subtraction per
crystal per second on the CPU, but it touches the squad's income
(Squad and arsenal lane), so a cross-lane change. **What you would see:**
around a running pump the slime thins and pales and some of it walks to
other crystals (section 4); a pump is income *and* a slow siege. **Fun:**
high, and it is the README's first idea with the theory behind it.

## Ranked: the five most promising

1. **Pumps share the spring** (section 6). Cheap, readable, makes the
   economy a fight you can see: income against the slime's food at the
   same crystal.
2. **A per-walker birth clock** (section 2), optionally synced into growth
   beats. The owner's speed limit as simulation: deep cuts stick, shallow
   cuts heal, and the counted pace and lottery can go.
3. **Hunger sets the shape** (section 3). Fed is compact, bright and thick;
   starving is thin, wide and searching. The economy reads at a glance, and
   it replaces the energy-reading behaviours springs would break.
4. **Thin crystals shed walkers** (section 4). The slime's spread matches
   its food; pumping or draining a crystal visibly herds it.
5. **Surplus feeds hearts** (section 3). The bank becomes a mini-boss you
   can see grow and can stop, instead of an invisible reserve that hides a
   lost crystal for minutes.

Worth a lab try after these: food running along tubes (section 1).

## Three traps

1. **Starving into dormancy** (sclerotium as a default response). Real, but
   the Larder crust (11-11) turned lean wins into stalemates, and a sleeping
   crust that pays upkeep starved in seconds (`sleep_upkeep`, 11-11), per
   `Reports/dead-ends.md`. Keep it to the Sleeper.
2. **Food that fades with distance, or withering by energy.** Real (far
   parts do get less), but lossy sharing (11-13) still let a cut piece die all
   at once and cost the slime its size, and withering by energy starved the
   fed body as well (11-13). Keep withering on food news.
3. **Holding size with scarce or hard-to-drink food** (a chemostat run near
   washout). Real, but it is the 11-12 cliff (eating 0.004 starved the slime
   on 9 of 16 seeds; 0.0045 left it 1.9x larger), and the README's springs
   toy shows the same cliff between 5% and 3.5% of the body on crystals.
   Drinking must stay easy.

## Claims I could not source

- Monod's own 1949 paper was not found in these tools; the curve is cited
  through Amirian 2022's description of it.
- "On rich food the body roughly doubles each nuclear cycle" is my reading
  of Mohberg & Rusch (8-hour cycles, steady RNA and protein growth), not a
  measured doubling time.
- Milinski's year (1979) is from memory; the linked record shows the
  journal's 2010 online date.
- The 2:1 protein-to-sugar optimum was read from the full text of
  Dussutour 2010 through SciSpace's extraction, not from the abstract.
- All game timings, frame costs and cut-recovery times above are my
  arithmetic, not runs.
