# Brief: a food economy for the slime (2026-11-30)

The shared brief for the exploration helpers. It describes the simulation
neutrally, says what the owner asked, and sets the rules. Read it whole, then
[README.md](README.md) (the first exploration, with a toy model).

## What the owner asked

Scott, 21:31Z: "How much of this is based on simulation and how much is hard
coded ... It would be interesting if everything could be determined by the
simulation: Crystals provide slime with x amount of food per second. Food is
needed to keep walkers alive, grow new walkers, etc. These same rules could
all just be downstream consequences of population mechanics. More crystals
allow you to [sustain] a larger population. excess food allows the population
to grow, etc." He does not want a system that is hard to balance or needs
rebalancing with every change.

21:56Z: "wasn't part of this that the slime was banking food. If there is no
banking it will help. There can also be a general speed limit at how fast new
walkers can be created. That is realistic. Not real living organism multiplys
instantly given surplus resources".

21:58Z: "Lets explore this idea in depth (and breadth. The [game] doesn't have
to exactly match the current. How can we make it better). This is such a key
aspect of the game play."

So the question is not "how do we reproduce today's numbers with food" but
"what food economy makes the best game", with today's play as the baseline to
beat, not the target to copy.

## The simulation, neutrally

The game is a squad roguelike: the player lands a squad of soldiers on a
planet held by a slime and wins the planet by killing its last walker. The
slime is a particle simulation on the GPU (`src/gpu/engine.wgsl`), in the
style of Jones's *Physarum* model:

- **Walkers.** Tens of thousands of particles (24,000 to 75,000 on a planet).
  Each has a position, a heading, energy, an age and a few state bits. Each
  step a walker reads three sensors ahead of it (trail, food scent, alarm,
  scar and other fields, weighted by the slime type), turns, moves, and lays
  trail where it stands. At most one walker stands on a fine cell.
- **Fields.** Trail (laid by walkers, spreads and decays: the visible tubes
  and network), food scent (laid by crystals, spreads), a far smell (a
  walking-distance field to chosen sources, rebuilt every 2 s on the CPU),
  alarm (laid where walkers are hurt), scar, and others.
- **Crystals.** Patches of charged cells on the map (about 7 to 25 a planet,
  150 to 1,050 fine cells each). The slime eats from them; the squad's pumps
  draw money from them, and the squad can drain one empty. The owner's ruling
  of 11-21: crystals never run out from the slime eating or the squad
  pumping; only the squad's drain empties one.
- **Food today.** A walker on a crystal cell gains up to 0.15 energy a second
  however many walkers there are (the crystal loses nothing). Energy evens out
  between neighbouring walkers (`energy_flow` 0.05 a step). Each walker pays
  0.006 a second upkeep (3x on barren ground). At zero it may starve. A part
  that has heard no "food news" for about 5 s withers. At energy 1.0 a walker
  buds a child onto a free cell beside it, if there is a free walker slot.
- **Counted rules on top** (`src/mould/larder_world/ceiling.rs`): because food
  never runs short, a "ceiling" sets the most walkers from the crystal charge
  the slime holds (a crystal is held at 10% of its cells covered), at most 3x
  its landing size (and the slots, 75,000 at most); births at most 0.5% of the
  slime a second; over the ceiling no births and upkeep up to x3. Today (PR
  #1015) the 3x roof needs three quarters of the planet's charge.
- **Behaviours that read food or energy:** the far smell leads hungry and calm
  walkers to crystals it does not hold; specks (walkers that break off and fly
  to a far crystal); the Sprawler's shuttle (fed walkers walk away from
  crystals, so threads reach between them); fruiting and spores (the Sporer);
  hearts (a dense crystal for 2 minutes grows an armoured lump, a mini-boss);
  strikers (under 60% of its peak, the edge facing the squad condenses into
  charging beads); raids and waves; the surge meter (food eaten fills it and
  sends a wave); the last stand.
- **Slime types** (`src/mould/tiers.rs`, one a planet): Drifter (droplets on
  crystals, faint threads), Sprawler (fast thin mesh), Trunk (cords and big
  bodies, walls of set slime round its crystals), Sporer (fruits into
  spores), Sleeper (dormant crust that wakes in waves), Swarmer (floods where
  it was hit), Grudge (comes back to where it was shot), Dozer (charges, then
  sleeps where it stopped).
- **The squad's tools:** soldiers with guns and gun cards, squads ordered
  around the map, walls, turrets, pumps (income from a crystal, a square-root
  curve), draining a crystal (empties it for money), devices (mines, mortar,
  sprayers, germ rounds that raise upkeep, gas, fire that burns starving
  slime), Starfall drops, a shop between planets. Most money comes from
  crystals.
- **What the owner values** (`CLAUDE.md`, `wiki/decisions.md`): fun over
  fidelity (biology is inspiration, not the bar); everything on screen is the
  simulation and looks like it; an outcome is a spread, not a yes or no;
  every tool must deliver something you can see; build first, balance later;
  the slime must never sit idle; given time and no soldier pressure, every
  slime takes every crystal and grows to its most; slime types differ in how
  they want crystals and react to losing one; a cut should stick for a while
  (11-29: "slime grow too quickly but also max out in size too low").
- **Limits:** new slime rules run on the GPU only; the frame budget is tight
  (60 fps at 4K on a GTX 1070, about 0.3 ms to spare); at most three
  off-by-default switches exist across the game and all are taken, so an
  experiment runs on a lab branch.

## Where to read

- `wiki/model/growth.md` (growth, the ceiling, regrowth, planet 2), its
  *Tried and rejected* section, and `wiki/model/scent-and-trail.md`.
- `Reports/dead-ends.md`: grep it for any mechanism before proposing it
  (food, eat, upkeep, energy, share, flow, starve, wither, bud, birth, room,
  ceiling, regrow, bank, cap).
- `wiki/decisions-game.md` and `wiki/decisions.md`: the owner's rulings.
- `wiki/world/economy.md` (the squad's money), `wiki/world/mould-tiers.md`.
- `Reports/slime-regrowth-2026-11-21/`, `Reports/slime-regrowth-2026-11-29/`,
  `Reports/slime-behaviour-plan-2026-11-30/`.
- Code: `src/gpu/engine.wgsl` passes `eat`, `life`, `breed`, `sense`;
  `src/mould/larder_world/ceiling.rs`; `src/mould/run.rs`; `src/mould/tiers.rs`.

## Rules for helpers

- Do not edit anything under `/home/claude/Slime-Mold` except your own output
  file in this folder. No git commands that change state, no cargo, no game
  runs (the machine's four cores are busy). Python in your own scratch folder
  under `/tmp/claude-0/-home-claude/7af1ffd4-38d3-555c-b722-cb2e7574aea7/scratchpad/`
  is fine.
- Write for Scott: plain words, full sentences, numbers with their source, a
  one-line gloss for any term. Say what the player would see.
- Mark what you checked in code or logs and what is your estimate.
