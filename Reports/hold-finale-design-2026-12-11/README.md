<!-- Repo copy of the Claude Doc https://claude.ai/artifact/4R4G2zYwTqc5kG7iKMzib7 (rev 7, 2026-12-11), Direction and run. The live copy may carry Scott's comments. -->

# Hold planets and the home-world finale: design

2026-12-11, the Direction and run lane, for Scott (his card 12-10 21:32Z, "Design now, build in January").

## Summary

The run gets two new kinds of planet, both built in January after the slime fronts land (your card, 12-10 21:32Z: "Design now, build in January").

- **Hold planets** give the run's walls and turrets a job. Endless's beacon fight becomes a star-map fork you can pick at steps 4, 7 and 10. You hold a beacon while it charges, then wipe out the slime as on any planet.
- **The home-world finale** ends the run on a peak instead of a straggler hunt. Step 12's slime gets a heart on its start crystal, fed through veins from every crystal it holds. You cut the veins to make it mortal, it throws its whole body at you, and its death starves the rest.

Both keep your 12-04 19:02Z ruling ("new slime behaviours from the simulation only"). Waves come from the slime's own muster, fed by what it smells and eats, never from a clock. Both also answer the lesson of the 11-22 origin (`Reports/dead-ends.md`): a heart you can snipe without fighting the body makes the game easier, not harder.

Three questions for you are at the end, each with a recommendation. Nothing is built until you've seen this page.

## Hold planets

A Hold planet is one of the fork's choices at steps 4, 7 and 10. You hold a beacon at your landing while it charges, through waves that come faster as it nears full, then wipe out what is left. It is the run's one place where walls and turrets decide the fight. Your 11-28 to 12-10 runs built 0 to 3 turrets, against 8 to 14 in Endless.

**On the star map.** A Hold node sits beside the step's Safe, Fair and Hard nodes, with its own beacon mark. It reads at Fair on the curve. The slime is that step's species: the Trunk at step 4, the Sporer at 7, the Grudge at 10. So each Hold plays differently. The route is still drawn from the run's seed, so a saved run keeps its map.

**The map.** It comes from Endless's generator (`endless_map`), scaled to the step's size and biome. The beacon stands at the landing, ringed by the squad's crystals. The slime owns the crystals beyond, as on any planet. Its nests are not sealed, so you can push out and drain them once you're strong enough.

**The rule: the beacon charges from your pumps.** The food your pumps deliver also fills the beacon. It holds about 8 to 12 minutes of a good economy's pumping (first number, to be tuned). So a squad that only turtles charges slowly, and one that holds pumps far out charges fast but stretches thin. When the beacon is full, the hold phase ends. Its charge then fires once, as a wide burst that takes a share of every walker in range. After that, the planet is won the usual way, by wiping the slime out (your 11-26 00:08Z ruling).

**Waves from the muster, not a clock.** Endless sends a wave every 3:30, which your 12-04 ruling rules out for new slime behaviour. On a Hold planet the beacon is a scent the slime smells across the map, like the pump smell the slime-fight roadmap's phase 1 feeds into the muster. The scent grows with the beacon's charge. A wave goes when the step's front (its own attack, from Slime fights) fills its muster with the beacon as target. So waves come rarely at first and often near the end, by the simulation alone. That is the rhythm you asked for on 11-18: rare early, often later.

**What carries over from Endless.**

| Piece | From Endless | On a Hold planet |
| --- | --- | --- |
| Beacon | `Kind::Beacon`, 3,000 health | Same building; its fall loses the planet, as any planet loss does |
| Walls on the way | `Rules::wall_walk` 80, `Game::walled_way` | Same: walls are a long way round, not rock |
| Sale after a wave | One of three free, whole store every 5 | One of three free after each wave held; no whole store (the run's shop follows the planet) |
| Build time | 60 s before the first wave | 60 s, plus a turret credit at landing |
| Saving | `endless.sav` and the board | The run's own planet save |
| Mini-boss waves, edge pods | Every 5th and 3rd wave, on a count | Dropped: they are clocks. Mini-bosses come from the heart rule as on any planet |

**Rewards.** Half again a Fair planet's pay, like Hard, plus one turret upgrade card in the next shop. A Hold is a choice of fight, not a harder pip.

**Length.** The target is 12 to 20 minutes, about a Hard planet's. Three Holds add about an hour of a different kind of play to the run, which also helps your "at least 2 hours" (11-24 03:14Z).

## The home-world finale

Step 12 ends on a fight with the slime's heart, not on hunting the last walkers across the biggest map. It builds on your 11-16 04:58Z idea: "every planet there is a more boss like entity at the slime start crystal that you need to kill to win". It keeps that idea to the home world alone.

**Why the 11-22 origin failed, and the fix.** The origin heart of 11-22 to 11-26 could be sniped. A squad walked to it, broke it and won in one or two minutes without fighting the body (your 11-25 23:57Z: "the Slime heart makes the game even easier"). The dead-ends entry says to try again only with "a heart the squad cannot reach without first fighting through the body". Here the heart is fed, not armoured. While its veins run, it regrows faster than any squad can hurt it, so the only way in is through the crystals.

**The three phases**, each read from the simulation:

1. **The fed heart.** A lump of the slime's own walkers sits on its start crystal from landing. Every crystal the slime holds sends food to it along the tubes between them. They are drawn as veins, thick where more food flows (the plumbing idea from the slime-fight roadmap, cheap form). The heart regrows by the food arriving, so a fully fed heart shrugs off fire. You take the planet's crystals as usual, and each one taken cuts a vein you can see go pale.
2. **The last stand.** When the food reaching the heart falls below what it burns, it is starving. A starving heart is the strongest smell on the map, and the whole body's muster turns toward the squad. This is the slime's own front at full size, every species' attack the home world has. It is the run's biggest fight, and it comes when you've cut deepest, not on a clock.
3. **The break.** A starved heart takes damage that sticks. Breaking it stops all births. Every remaining walker then lives only on what it carries, at the home world's upkeep, and dies back within about 30 seconds unless it reaches a crystal. Then the end card and the run-won screen.

**How it differs from today's hearts.** Crystal hearts (from 11-26) stay on every other planet as mini-bosses, and a planet is still won at the last walker. On the home world, the heart's break makes the last walkers die back by starvation, which is a simulation rule. You may still chase a few that reach a crystal. This bends your 11-26 ruling that hearts "are not the win condition" for one planet only, and question 3 below asks about it.

**The check that it can't be sniped.** Before it lands, a bot squad of 15 rifles goes straight for the fed heart at step 12 Fair on 3 seeds. It must fail on all 3, A squad of the same size that first cuts the veins down to one must then break it on at least 2 of 3. (Today's bot walls at step 12, so this test starts from a save with the veins already cut.)

## Building it in January

The work starts once the Sleeper's front lands (about Jan 7), split by the lanes that own the files. The Hold planet comes first, because it reuses the most.

| Lane | Hold planet | Finale |
| --- | --- | --- |
| Direction and run | The Hold node in `route.rs`, its pay and turret card, the beacon's charge size, `news/` lines | The step-12 tuning, the end card and run-won screen wording |
| Slime fights | The beacon's scent as a muster target, in the step's front | The fed heart, veins carrying food, the starving smell, die-back by upkeep (GPU engine only) |
| Squad and arsenal | Beacon kit and turret credit, the after-wave sale (from `endless.rs`) | Counters for the last stand: what you buy to survive the whole body |
| Look, sound and frames | Beacon charge read on the beacon itself, wave tells, a voice for the scent rising | Veins thick by flow and paling when cut, the heart's starving tell, the break |
| Engine and measurement | Bot plays Hold (builder arm), soft-lock sweep and save test on a Hold, frame cost | Snipe test, frame cost of the last stand on the 1070 |

**Passes before each lands** (bot numbers in the difficulty ledger, as your 12-10 card asks):

- **Hold:** the bot finishes a Hold at step 4 Fair on 2 of 3 seeds, with at least one turret built. A Hold runs 12 to 20 minutes. The first wave comes after 2 minutes, and the gaps in the second half are at most 0.6 times those in the first. No soft lock, and save and resume mid-wave works.
- **Finale:** the snipe test above fails 3 of 3, the cut-veins test passes 2 of 3, the last stand starts within 3 minutes of the heart starving, and the 1070 holds its frame budget through the last stand.

**Risks and fallbacks.**

- *Walls choke the scent's drive*, as in Endless on 12-01 18:05Z. Walls already cost steps (`wall_walk` 80), so the slime bites through the cheapest stretch. Keep it.
- *The muster never fills on a small Hold slime.* Then the beacon's scent also feeds the muster directly (A2 from the roadmap's phase 1), still a field, not a clock.
- *Veins don't read at zoom 6-12.* The heart's food arriving still drives the rule; the look follows, and Look's tell carries it.
- *The finale runs late.* Hold ships alone, and step 12 stays as today until the finale passes.

## Questions for you

Each one gets a card in the Direction thread with the recommended option first. Anything you don't answer goes ahead on the recommendation in January.

| Question | Recommended | Other options |
| --- | --- | --- |
| 1. Where do Hold planets go? | As a fork choice beside Safe, Fair and Hard at steps 4, 7 and 10, so you can skip them | Replace a whole step with a Hold (every run has three); only one Hold, at step 7 |
| 2. How is a Hold planet won? | Charge the beacon from your pumps, then wipe out the slime as on any planet | Won the moment the beacon is full (bends the 11-26 wipe-out ruling); survive a set number of waves (a count, close to a clock) |
| 3. What does breaking the home-world heart do? | Stops births, and the rest starves within about 30 s unless it reaches a crystal (bends the 11-26 hearts ruling for step 12 only) | It only stops births, and you wipe out the rest by hand; the whole body dies at once (a scripted end) |

Sources: [the 12-10 roadmap](https://claude.ai/artifact/9Q38ZoNYW1eu3Fxkxucvwa) (repo `Reports/roadmap-2026-12-10/README.md`); Endless's page `wiki/world/endless.md`; the origin designs `Reports/origin-design-2026-11-22/` and their `Reports/dead-ends.md` entry; your rulings in `wiki/decisions-game.md` (11-26 00:08Z, 12-04 19:02Z).
