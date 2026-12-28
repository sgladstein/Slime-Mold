// One species' own settings (`BigParams::species_sets`, `Params::sets`):
// sensor angle and reach, turn and step, scent reach, deposit, keep,
// blocked share, grazing weight, crowd limit and explorer stage.
struct Set {
    sa: f32, so: f32, ra: f32, st: f32,
    sso: f32, deposit: f32, keep: f32, bdep: f32,
    // `cap`: the species' birth cap (`BigParams::species_cap`, u32 max for
    // none), read only in a garden; the set's spare word, 11-14.
    graze_w: f32, crowd: u32, explore: u32, cap: u32,
};
// A lump's steering (`BigParams::lumps`, big.rs `Lump`): the fine cell it
// heads for (x | y << 16), its pull, its leash as `Lump::leash_k` (0 none)
// and its members' haste (0 is 1).
// `armour` and `bite` the mini-bosses' strength (`big::Lump`); `ring` its
// band round `aim` (`Lump::ring`, 0 none); `spin` its turn about its
// members' centre (`Lump::spin`, 0 none; the row's last word, its pad
// until 2026-11-20).
struct Lump { aim: u32, pull: f32, lk: f32, haste: f32, armour: u32, bite: u32, ring: f32, spin: f32 };
struct Params {
    w: u32, h: u32, n: u32, crowd: u32,
    s_turn: u32, s_blocked: u32, s_claim: u32, s_jump: u32,
    sa: f32, ra: f32, so: f32, sso: f32,
    st: f32, deposit: f32, keep: f32, scent_keep: f32,
    respawn: f32, pull: f32, bx: f32, by: f32,
    br: f32, knee: f32, gamma: f32, s_pull: u32,
    wipe: u32, colour: u32, field: u32, curve: u32,
    tube: f32, fed: f32, cap: u32, s_wander: u32,
    // Jenson's looks (`BigParams`, 2026-11-11): settings set by the trail a
    // walker stands in (`sense_scale`, each `*_mod` as amp and exponent),
    // the sensing floor and wander.
    ss: f32, om_a: f32, om_e: f32, am_a: f32,
    am_e: f32, tm_a: f32, tm_e: f32, sm_a: f32,
    sm_e: f32, sfloor: f32, wander: f32, catch_at: f32,
    // Contagion: off while `sick_steps` is 0. `infect` makes every walker
    // within `ir` of (`ix`, `iy`) sick at the tick's start. A sick walker
    // pays `sick_up` times the upkeep (`BigParams::sick_upkeep`, the
    // toolkit's germ; claimed 2026-11-14 from the spare `_p1`).
    // `gas_keep` (`_p0` until 11-14) is the gas cloud's keep a step
    // (`BigParams::gas_keep`; the host sends 0 until a cloud is laid).
    sick_steps: u32, immune: u32, infect: u32, gas_keep: f32,
    sick_dep: f32, sick_keep: f32, sick_speed: f32, sick_trail: f32,
    sick_reach: f32, sick_turn: f32, ix: f32, iy: f32,
    // Word 232 (`_p2` until 11-14) is the sleep gas's `gas_death`
    // (`BigParams::gas_death`, the gun rounds thread, C5): a gassed dormant
    // walker's chance a tick of dying, if over `sleep_death`. Word 231
    // (`_p1` until 11-14) is the germ's `sick_up`; word 233 (`_p3` until
    // 11-14) is a flung walker's step (`BigParams::fling_speed` x `step`,
    // the gun rounds' explosion); its deposit is in the fling row at the end.
    ir: f32, sick_up: f32, gas_death: f32, fling_st: f32,
    // The outside rules (`BigParams` of PR #55, Reports/outside-rules-2026-11-11.md),
    // all off at 0: species fields (`nsp`, 0 for none, else 2-4), cyclic
    // species, explorers (`explore` steps), blocked walkers' deposit share
    // and kept heading, the chance turn's power, size spread, area sensors.
    nsp: u32, cycle: u32, explore: u32, s_size: u32,
    avoid: f32, snext: f32, sprev: f32, edep: f32,
    espread: f32, bshare: f32, bkeep: u32, breset: f32,
    chance: f32, size_sp: f32, sensor_r: u32, s_chance: u32,
    // PR #56: a walker joins a species whose trail at its cell outweighs
    // its own `convert` times (0 off); grazing (`graze_w` 0 off). PR #58:
    // species 0 lays `boost` times the deposit.
    s_keep: u32, convert: f32, graze_w: f32, graze_eat: f32,
    graze_regrow: f32, boost: f32, upkeep: f32, birth_at: f32,
    // Growth (Larder World W0, `BigParams::upkeep`, 0 off): births cost
    // `birth_cost`; a walker at zero energy dies with chance `starve` a
    // step; a child takes slot k ^ (a keyed draw & `bmask`). `wither` and
    // `s_wither` (the row's spare words, borrowed by the slime-enemy
    // thread 2026-11-13): a walker that has heard of no food for its lag
    // dies with chance `wither` at each check (`life`; clock in `wclock`).
    birth_cost: f32, starve: f32, s_starve: u32, s_birth: u32,
    s_bclaim: u32, bmask: u32, wither: f32, s_wither: u32,
    // The Larder World (W1b, 2026-11-11: `BigParams`' crystals, terrain and
    // walls), off while `world` is 0. Its bits: CRYSTALS, WETS (wet ground,
    // or rubble a broken wall leaves), WALLS (a wall has been built),
    // TERRAIN (rock or wet ground to draw). `full` is `crystal_charge`;
    // `npc` the crystal cells `pcell` lists; `hp` the walls' full health.
    // `grid` is the mould grid's square, fine cells (`count`; 0 for none).
    world: u32, npiles: u32, npc: u32, grid: u32,
    full: f32, eat: f32, flow: f32, regrow: f32,
    wet_step: f32, bite: f32, wall_scent: f32, hp: f32,
    // The squad (Larder World W2a, `Engine::set_squad`): this frame's units
    // and shots in `SQ`, the trail that looks like slime, and the alarm a
    // hit lays with the alarm field on (`squad::SHOT_ALARM`).
    nunits: u32, nshots: u32, slime: f32, shot_alarm: f32,
    // The look's hits (`Engine::set_hits`, the world look's stand-in fight).
    // The player's own mould (`own_mould`, world bit GARDEN): its tend
    // entries this frame and where they start in `SQ.path` (`squad::TEND`).
    // Then the shots' sink (`squad::Frame::sink`, squared; 0 off): a hit's
    // blast sinks up to floor(`shot_sink` x its strike's r2) along its line.
    nhits: u32, ntend: u32, tend_at: u32, shot_sink: f32,
    // The species block (2026-11-11, the creature thread's species on the
    // GPU): whether each species uses its own `sets` entry (`per`), the
    // walker kinds (`mix_share`: 2 with the mix on, a walker's kind in bit
    // 8 of its `spec` word), conversion's square (`species_convert_r`), and
    // the second kind's multipliers (`mix_*`).
    // Two spare words of this row are a cut-off part's panic (11-13, the
    // slime-enemy thread, `BigParams::panic`): `panic_r2` the charge's
    // squared radius in fine cells, `panic` the haste (0 off).
    per: u32, kinds: u32, conv_r: u32, panic_r2: u32,
    mreach: f32, mangle: f32, mturn: f32, mstep: f32,
    mdep: f32, panic: f32, panic_creep: f32, panic_dash: u32,
    sets: array<Set, 4>,
    // The life cycle (2026-11-11, `BigParams::spore_rate` and below: the
    // tiers' Sporer, Sleeper and Swarmer, Reports/mould-tiers-2026-11-11.md).
    // `cyc` is on once any of its rules is or a strike has landed (the
    // CPU's `life` states, allocated then and kept); `alarm_on` with the
    // alarm field (`alarm_keep` > 0). A walker's state and timer are in its
    // `spec` word (`LIFE_*` below); the alarm is the germ fields' second
    // block, its relays and the cells' dormant walkers `gdep`'s second and
    // third, and spores' and sleepers' deposits `bdep`'s third and fourth.
    // `sleep_death` (PR #85) is a dormant walker's chance a tick of dying.
    // `wclock` (the row's spare word, borrowed by the slime-enemy thread
    // 2026-11-13) is withering's: its lag in steps (low 16 bits), the steps
    // between checks (next 8) and whether the news spread ends in its
    // second block (bit 24; `Engine::wither_clock`).
    cyc: u32, alarm_on: u32, s_fruit: u32, s_sleep: u32,
    s_land: u32, s_spore_h: u32, spore_steps: u32, spore_rest: u32,
    wake_steps: u32, sleep_rest: u32, s_sleep_die: u32, wclock: u32,
    spore_rate: f32, spore_scent: f32, spore_alarm: f32, spore_burst: f32,
    spore_st: f32, spore_reach: f32, spore_dep: f32, spore_land: f32,
    sleep_rate: f32, sleep_dep: f32, wake_scent: f32, wake_alarm: f32,
    alarm_keep: f32, alarm_w: f32, relay: f32, sleep_death: f32,
    // A strike (`Engine::strike`, the CPU's `BigDish::strike`), in fine
    // cells: its centre, kill radius, alarm and alarm radius; with a
    // toolkit burst (`Engine::burst`) also its crater's radius and fine
    // steps (the CPU's `BigDish::scorch_disc`; 0 lays none), and the
    // germ's radius (`kir`, the CPU's `BigDish::infect`; 0 infects none;
    // claimed 2026-11-14 from the spare `_l5`).
    kx: f32, ky: f32, kr: f32, kalarm: f32,
    kar: f32, kcr: f32, kcs: f32, kir: f32,
    // Soil (WM3, 2026-11-12; `BigParams::sand_keep` and on), read with
    // `world(SOIL)`: the trail on sand and on clay is x these after the
    // spread, and on barren ground upkeep is x `barren_up`. The row's last
    // word is the lure's pull (`lure`, 2026-11-18, the Enemy lane;
    // `Settings::lure_pull` while a lure's field is written, else 0, so a
    // game with no lure reads nothing more). It was one body's `eloss`
    // (lossy sharing, `BigParams::flow_loss`) from 2026-11-13 until this
    // engine's half of that rule was deleted on 11-17
    // (Reports/dead-ends.md).
    sand_keep: f32, clay_keep: f32, barren_up: f32, lure: f32,
    // One body (2026-11-12, `BigParams::energy_flow`, `hunger_scent`,
    // `hunger_at`; Reports/one-body-2026-11-12.md), read with growth on:
    // energy evens out between neighbouring cells (`esum`, `egain`), and a
    // hungry walker weighs the scent 1 + `hscent` x its hunger. The last
    // word is the far smell (`far_smell`, S2, 11-17; it held `fed_full`,
    // then heat in the sensors, `fire_weight`, both deleted 11-17).
    eflow: f32, hscent: f32, hat: f32, far: f32,
    // The crater (2026-11-12, `BigParams::scorch_keep`, `scorch_full`;
    // `squad::Frame::crater`): while a cell's countdown runs, its trail is
    // x 1 - (1 - `scorch_keep`) x min(1, steps left / `scorch_full`) after
    // the spread and the soil, and the countdown drops by one, once
    // `scorched` (flag bit 0; the CPU's `tick` once `scorch` is made). A
    // shot's hit sets the countdown on its struck agar cells to at least
    // `crater`, or with the cone (bit 1) fewer steps toward the rim.
    scorch_keep: f32, scorch_full: f32, crater: f32, scorched: u32,
    // The wave's pull (`wave`, 2026-11-20, `Engine::write_wave_field`;
    // 0 while no wave field is written), the heartbeat's lean (`heart`,
    // 2026-11-20, `Engine::heart`; 0 off), the fort's flag and the
    // tether. The first two words
    // were the lone step (2026-11-12, `BigParams::lone_step`: a walker
    // with few others round it stepped shorter), whose half in this engine
    // was deleted on 11-17 (Reports/dead-ends.md); the last was
    // `fed_crowd`'s until 11-17. `fort` (2026-11-18): 1 while the game has
    // written a fort mask (`fort_at`), else 0. `tether` (2026-11-18): the
    // walkers a marcher's next cell must touch (`tethered`), 0 off.
    wave: f32, heart: f32, fort: u32, tether: u32,
    // The fling row (11-14, `FLING_AT`): a flung walker's trail deposit
    // (`BigParams::fling_deposit`); it had word 231 until the germ took it.
    // Its three spare words were dense slime's condensing (11-14, the
    // condense thread). The first was free from 11-17 (`condense`, the
    // steps a walker had to be ripe, deleted) and is the heartbeat's clock
    // since 11-20: its period in steps (low 16 bits) and its wavelength in
    // fine cells (high 16; `heart_beat`). The specks keep the crowd
    // that makes a walker ripe (`ccrowd` low 16 bits, `condense_crowd`) and
    // its square's radius (bits 16-23, `condense_r`; bits 24-31 were
    // `thicken`'s, free since 11-17), and the stream of their draw (big.rs
    // `DRAW_ROAM`).
    fling_dep: f32, heart_clock: u32, ccrowd: u32, s_condense: u32,
    // Condensed slime breaks away (`BigParams::roam`, 11-14; Params grew
    // from 912 to 928 for this row): steps between chances to leave (0
    // off), how far its crystal must be and how near it lands, in whole
    // fine cells, and the share of choices sent.
    roam: u32, roam_far: u32, roam_land: u32, roam_share: f32,
    // The ground row (new ground kinds, 11-14; Params grew from 928 to
    // 944): a walker's step in deep water is x `deep_step` on top of
    // `wet_step` (`BigParams::deep_step`); deep water as a wall to the
    // slime (`Settings::deep_wall`, 11-20; `shut`; bit 1 `solid_walls`, bit 2
    // `no_eat`,
    // bits 3-15 the flinch's steps, `boss_flinch`; bits 16-31 the
    // crater's shut steps, `crater_shut`). The last two are the heartbeat's
    // source, in fine cells (2026-11-20, `heart_beat`).
    deep_step: f32, deep_wall: u32, heart_x: f32, heart_y: f32,
    // The surge row (11-15, the slime-enemy thread, `BigParams::surge_every`;
    // Params grew from 944 to 960): the steps between surges (0 off), the
    // creep's steps in the low half of `surge_ld` and the lunge's in the
    // high, the step the game's last surge began on (`surge_at`, 0 the
    // clock), and the lunge's haste. The reach is panic's (`panic_r2`), the
    // creep's pace `panic_creep`. Lean and lunge share a word (each at most
    // `SURGE_MAX`, 0xFFFF) since food-driven surges, so `surge_at` took no
    // new row.
    surge_every: u32, surge_ld: u32, surge_at: u32, surge_haste: f32,
    // The spray row (gun look, 2026-11-15; Params grew from 960 to 976, after the surge row):
    // a shot's spray (`squad::Frame::spray`): its longest flight in fine
    // steps (0 off), its first speed in dish cells a fine step and the
    // flight's reciprocal (`big::spray_inv`); then the fine steps a tick
    // (`BigParams::substeps`, the low byte), for a flung walker's flight a
    // tick, and above it the share of the kills that spray
    // (`big::spray_share_q`, of 65,536; `spray_picked`).
    spray_steps: u32, spray_st: f32, spray_inv: f32, tick_steps: u32,
    // The raid row (`BigParams::raid_at`, 2026-11-15, the defenses thread;
    // Params grew from 976 to 1008): the raid's first step (0 none), its
    // target (a fine cell, x | y << 16), its reach squared in whole fine
    // cells and its draw's stream; its share, the lean's steps (low half)
    // and the run's (high), the run's haste, and whether raiders follow the
// walking distance (`raid_dist`, after the dense cells in `news`).
    raid_at: u32, raid_to: u32, raid_r2: u32, s_raid: u32,
    raid_share: f32, raid_ld: u32, raid_haste: f32, raid_field: u32,
    // The lump rows (`BigParams::lumps`, 2026-11-16, the mini-boss thread;
    // Params grew from 1008 to 1152): whether any lump is on (or any
    // walker is condensed: the bite cells and the dense words are read
    // then), then the condensed strikers' three numbers (its three spare
    // words until 11-20, `condense`): a condensed walker's haste as it
    // charges (0 off: no walker is condensed then), the reach squared from
    // a soldier inside which a walker may condense (whole fine cells), and
    // the share that tries each time the pass runs (the reach in its low 24
    // bits, the most a striker takes in in bits 24-27, and bit 31: by the
    // units' walking distance); then each lump's row.
    lump_on: u32, cond: f32, cond_r2: u32, cond_share: f32,
    lumps: array<Lump, 4>,
    // The Mind row (the gun cards' Mind family, 2026-11-16; Params grew
    // from 1152 to 1168, after the lump rows; mod.rs's `MIND_AT`): whether
    // any walker has had a Mind status (`Engine::minds`), a spinning
    // walker's curl a step (radians), and two spare words.
    // The Sprawler's threads (2026-11-24, mod.rs's `Settings::thread_lanes`):
    // lanes N bits 0-3, trail ratio R x 10 bits 4-9, the shuttle's fed
    // share F x 10 bits 10-13; then the shuttle's weight W (0 off).
    mind_on: u32, spin_curl: f32, thread_lanes: u32, thread_shuttle: f32,
    // The scar row (the Grudge's habituation, 2026-11-17, the
    // simulation-use plan's step 0; Params grew from 1168 to 1184; mod.rs's
    // `SCAR_AT`): its keep a fine step (0 off), its gain on the alarm, its
    // weight in the sensors, and (its spare word until the plan's C1,
    // 11-17) whether dry slime burns (`fire_dry`, bit 0) and fed slime is
    // fireproof (`fire_fed`, bit 1; `slime_fire`).
    scar_keep: f32, scar_gain: f32, scar_w: f32, fire_dry: u32,
    // The crust row (`CRUST_AT`, the simulation-use plan's E1a, 2026-11-17):
    // the rise a fine step (0 off), the keep, the trail it needs, and the
    // word in `news` its block starts at.
    crust_rise: f32, crust_keep: f32, crust_trail: f32, crust_at: u32,
    // The crust's effects (`CRUST_FX_AT`, the plan's E1b and C2): its weight
    // in the sensors, fast ground, its worth as fuel (each 0 without the
    // crust) and the char that makes ground barren (0 off).
    crust_w: f32, crust_fast: f32, crust_fuel: f32, char_barren: f32,
    // The setting row (`SET_AT`, the plan's E2a): the scar a walker on
    // crust sets at (0 off, and 0 without the crust or the scar), the scar
    // it wakes under, the crust it needs, and its armour in blows.
    set_scar: f32, set_wake: f32, set_crust: f32, set_armour: u32,
    // Scar tissue (`TOUGH_AT`, the Grudge's, 2026-11-24): a blow on scar s
    // is shrugged off with chance `tough` x min(s / `tough_full`, 1) (0
    // off, and 0 without the scar); fire burns the scar off (`scar_burn`).
    // Then the Sleeper's dreaming (`dream`, 2026-11-24): a dormant walker
    // buds a dormant child with this chance a step (0 off, and 0 without
    // the birth ceiling or the life states).
    tough: f32, tough_full: f32, scar_burn: u32, dream: f32,
    // The wind (`WIND_AT`, a planet twist, 2026-11-24): the push on every
    // step a walker takes, in fine cells (0 none); then the blows an
    // ordinary walker takes (`blows`, 2026-11-26, the slime's toughness by
    // planet: 1 or less is one blow, as before) and a spare word.
    // Then the slime's levels (`grades`, 2026-11-26): the blows a level
    // adds in sixteenths (bits 0-7), its pace in 256ths (8-15) and its bite
    // in sixteenths (16-23); 0 off. A level is a crystal's (`Pile::_c`).
    wind_x: f32, wind_y: f32, blows: f32, grades: u32,
    // The hunt's pull (`hunt`, 2026-11-26, the Lab: 0 with no trail
    // written), the cull (`cull`, 2026-11-29, a measuring tool: each
    // ordinary walker dies with this chance a fine step, 0 off; the word
    // was the armoured tongue's blows, B of the owner's three, dropped at
    // his 11-28 08:56Z "focus on A"), the streaming body's
    // lean (`stream`, 2026-11-28, an experiment, 0 off) and a spare word.
    // Last, the streaming body's lanes (`stream_lanes`, 0 off).
    hunt: f32, cull: f32, stream: f32, stream_lanes: f32,
    // The prey trail (2026-11-28, the scent thread; mod.rs's `PREY_AT`,
    // the `prey` switch; `prey_at`): its keep a fine step (0 off), its
    // spread toward the 3 x 3 mean, the stamp a soldier lays and its keep
    // a step under a walker; then the lean's weight (the hunt's pull, 0
    // off), the fine cells of lean a step of the field's log, the floor it
    // is smelled from and the stamp's squared radius.
    prey_keep: f32, prey_spread: f32, prey_lay: f32, prey_eat: f32,
    prey_w: f32, prey_lambda: f32, prey_floor: f32, prey_r2: u32,
    // The body passes it on (2026-11-28; `news_at`): the fine steps a body
    // cell keeps the news that slime smelled the squad, its age and its
    // hops together (0 off); then the charge at what it smells
    // (`prey_charge_to`, 2026-11-29): the haste of a walker on the trail
    // (0 off), of one that has heard fresh news (0 off) and the share of
    // walkers that answer the news.
    news_mem: f32, prey_charge: f32, prey_rally: f32, prey_share: f32,
    // The charge's reach to a soldier (squared fine cells), how fresh news
    // must be to rally a walker (fine steps of its age and hops); then the
    // Trunk's spring (2026-12-01, `springs`): the fine steps a set walker
    // holds before it springs (0 off, today's setting) and the squared fine
    // cells a soldier must be within for a ring's set walker to sortie.
    prey_reach2: u32, prey_fresh: f32, set_spring: f32, fort_reach2: u32,
    // **Food springs** (12-01; on in the game since the owner's card of
    // 19:49Z, `Settings::spring`): each crystal gives `food_spring` x its
    // charge a fine step, shared by its drinkers, and a walker holds at
    // most `spring_bank` birth energies; 0 off. Then the word in `news`
    // where the squads' energy shields start (`Engine::shield_at` / 4, 0
    // none; `shield_w`), and the running total of births (`wstat[16]`) at
    // which the slime's births stop until the game moves it on, once a
    // game second (`born_cap`, kills stick, 2026-12-06; 0 off; `breed`).
    food_spring: f32, spring_bank: f32, shield_at: u32, born_cap: u32,
    // **The slime runs downhill** (2026-12-04, the owner's card at 07:00Z
    // on the planets' real height; `downhill`): a calm walker's lean down
    // the land (0 off, and 0 on a flat map), a walker's pace by the slope
    // along its heading. Then **dread** (2026-12-05, the thread "Slime
    // retakes cleared crystals"; `dread_step`): the keep a fine step of
    // what the squad's kills leave on the ground (0 off), and the dread
    // over which no child is born on a cell (`salted`, 0 off).
    downhill: f32, downhill_pace: f32, dread_keep: f32, dread_salt: f32,
    // **The budding allowance** (2026-12-08, the thread "Find what makes
    // slime fights fun"; `Settings::allowance`, 0 off): every walker adds `bud_rate`
    // a step to its cell's allowance (the germ fields' sixth block), which
    // spreads as the trail does and keeps `bud_keep` a step while over 0;
    // a parent buds only where it is over 0 (`breed`), and each birth
    // takes 1 from its cell (`born`, counted in `gdep`'s fourth block).
    // Then two of the front's (below): `muster_fed`, the share of the
    // birth line a walker fires from (0 = the line itself), and
    // `mass_spread`, the mass's own spread (0 = `muster_spread`).
    bud_rate: f32, bud_keep: f32, muster_fed: f32, mass_spread: f32,
    // **The biting front** (2026-12-09, the thread "Find what makes slime
    // fights fun"; `Rules::front`, in place of the raid clock): a slime
    // attacks when its own body says so, not on a timer (the owner's
    // 12-04 ruling: fields and local rules only).
    //
    // Muster: a cell holding a walker that is fed but cannot bud lays
    // `muster_lay` a step into the germ fields' seventh block, which moves
    // `muster_spread` of the way to its 3 x 3 mean and keeps `muster_keep`
    // a step, so it reads as the share of cells round it holding such a
    // walker. A fed walker where it is over `muster_q` (energy over
    // `muster_low`) fires: it marches at `muster_haste` for at most
    // `muster_steps`.
    muster_lay: f32, muster_keep: f32, muster_spread: f32, muster_q: f32,
    muster_haste: f32, muster_low: f32, muster_burn: f32, muster_steps: f32,
    // The call: where a walker fires the germ fields' eighth block is 1; it
    // runs a cell a step through cells whose muster is over `muster_q2`,
    // kept `call_keep` a hop, and a fed walker on such a cell that hears it
    // (over 0.3) fires too, so a ripe patch goes at once.
    muster_q2: f32, call_keep: f32, muster_smell_r: f32, lunge_steps: f32,
    // The massed front: a fired walker marches only to its hold ring,
    // `hold_margin` cells past the nearest unit's sight, and waits there;
    // holders fill the mass field (the ninth block: holders a cell, spread
    // and kept `mass_keep` a step). Where it passes `mass_go` the holders
    // lunge for the nearest unit at `lunge_haste` for `lunge_steps`,
    // burning `muster_burn` a step, and the go call (the tenth block) runs
    // through the mass so the whole front goes at once.
    mass_go: f32, mass_keep: f32, hold_margin: f32, lunge_haste: f32,
    // The fuel bite: a lunging walker touches as 1 + round(`lunge_bite` x
    // its energy), as a lump's member does (`dcount`), so a well-fed front
    // hurts and a starved one does not.
    lunge_bite: f32,
    // **Comeback waves** (2026-12-09, the slime-fight roadmap's phase 1,
    // A1; `Settings::muster_dread`): the dead the squad leaves feed the
    // muster. A cell holding any walker lays `muster_lay` x
    // `muster_dread` x d / (d + `muster_dread_half`) more, d its dread
    // (`dread_at`, the kills of about the last 20 s), and the spread
    // carries it into the fed body, so a beaten wave comes back sooner.
    // A first form that only raised a fed walker's lay did nothing: the
    // kills fall at the slime's edge, where no walker is fed.
    //
    // **The Sprawler's strikes** (2026-12-10, the roadmap's phase 3;
    // `Settings::muster_smell`, 0 off): its threads muster where they smell
    // soldiers. A cell holding a walker with an empty cell beside it (a
    // thread or an edge, not the packed body: a home disc near the landing
    // fired 2,800 walkers at 0:16 and wiped the squad) lays `muster_lay` x
    // `muster_smell` x the nearest smelling unit's closeness, 1 - distance
    // / `muster_smell_r` dish cells. The reach must pass the ~80 cells the
    // squad clears round itself, or no slime smells it. Planet 2 keeps the
    // muster on its cell (`muster_spread` 0): spread, a one-cell thread
    // leaked its muster sideways faster than it filled, and the 3 x 3 mean
    // made strikes fire at once from whole patches (the lab's batch 1: a
    // strike at 0:20-0:26 on 5 of 8 maps, the squad wiped on 5); kept, a
    // thread ripens by how long it has smelled the squad.
    muster_dread: f32, muster_dread_half: f32, muster_smell: f32,
    // **The Trunk's amber springs together** (12-10, the slime-fight
    // roadmap's phase 3; `Settings::amber`, 0 off): each shot that a set
    // walker's armour takes lays `amber` into its cell's muster, a cell
    // holding set walkers lays `muster_lay` x `amber_self` a step too (so
    // amber left alone fills over the front's tau), and a set walker
    // springs when its cell passes `muster_q`, or when the call reaches it
    // and its own cell holds `amber_q2` or more. The call runs through the
    // amber alone, so a charged patch springs at once; it replaces the hold
    // of `set_spring` (each walker on its own clock, 12-01). Then
    // `amber_spread` (12-11): the charge evens out over the amber.
    amber: f32, amber_q2: f32, amber_self: f32, amber_spread: f32,
    // **The levels mix at their borders** (12-11, `Settings::level_mix`, 0
    // off): each step a walker off a levelled crystal takes, with this
    // chance, the level of the walkers on a random cell beside its own
    // (`gdep` block 5, marked by `breed` each step; `level_vote`), so where
    // two levels' bodies meet the border interfingers and drifts instead of
    // standing as a straight line (Look, 12-10: "a map of countries"). The
    // crystals still anchor each region. Then three spare words.
    // The slow front's reach round the squad (`fresh_near`, 12-11, below in
    // `sense`): dish cells round a smelling soldier where every walker keeps
    // the tube's step on fresh ground. Then two spare words.
    level_mix: f32, fresh_near: f32,
    // **Hold at the ring** (2026-12-28, `Settings::hold_ring`): a marcher
    // fills the mass field only within this many cells of its hold ring
    // (0: anywhere, as before; `at_hold_ring`).
    hold_ring: f32,
    // **A wake you can watch** (2026-12-28, `Settings::wake_chance`): a
    // sleeper the alarm reaches wakes with this chance a step (0: at once).
    wake_chance: f32,
};
struct State { t: u32, top: f32, _a: u32, _b: u32 };
// A pile's crystal: its run of `pcell` (`start`, `count`), and from the
// last `pilesum` its cells still crystal, its charge and the share left
// (the CPU's `crystal_left`; 1 for a pile with no crystal left to hold).
// `full` is the pile's charge a full cell (`BigDish::pile_fill`: a map
// gives each crystal its own, else every pile's is `crystal_charge`).
// `centre`: the pile's centre as a fine cell, x | y << 16 (`BigDish::
// pile_centre`), where a panicking walker runs. `_b`: what the slime ate
// here in all, in 4096ths as a u32 (`KEEP`; sixteenths rounded a thin
// pile's bite to 0). `covered`: its cells with
// charge and a walker on them at the last `pilesum` (the slime's birth
// ceiling, `CEIL`; Rust's `PILE_WORDS`).
// Word 11, `quiet`: 1 - the crystal's far smell gain (`far_gain`, the
// CPU's `ceiling::far_gain`, 2026-12-04); 0, never written, is full.
// Word 12, `dread`: the dread on and round it (within twice its radius)
// at the last `pilesum` (the dead the squad left there, fading;
// 2026-12-05), then three spare.
struct Pile { start: u32, count: u32, cells: u32, centre: u32, sum: f32, left: f32, full: f32, _b: f32, covered: u32, _c: u32, _d: u32, quiet: f32, dread: f32, _e: u32, _f: u32, _g: u32 };
// Whether the slime holds pile `p`, as the CPU's ceiling counts it
// (`World::set_held`, word 10, `_d`: 2 held, 1 not, 0 unknown; 12-01, the
// behaviour plan's part two). Unknown falls back to the `reached` latch,
// so a world without a ceiling (and the CPU twin tests) reads the piles
// as before.
fn pile_dim(p: u32) -> bool {
    let h = piles[p]._d;
    if (h != 0u) { return h == 2u; }
    return atomicLoad(&reached[p]) != 0u;
}
// A wall being built (`Engine::build_wall`): the segment and its half
// width in fine cells, the health it starts with, the box of cells the
// `build` pass covers, whether it lets scent through, and how far a
// walker inside looks for a free cell (`evict`).
struct WallBuild { ax: f32, ay: f32, bx: f32, by: f32, r: f32, hp: f32, x0: u32, y0: u32, bw: u32, bh: u32, scent: u32, reach: u32 };

@group(0) @binding(0) var<uniform> P: Params;
@group(0) @binding(1) var<storage, read_write> S: State;
@group(0) @binding(2) var<storage, read_write> walkers: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read_write> intent: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read_write> icell: array<u32>;
@group(0) @binding(5) var<storage, read_write> occ: array<atomic<u32>>;
@group(0) @binding(6) var<storage, read_write> claim: array<atomic<u32>>;
@group(0) @binding(7) var<storage, read_write> dep: array<atomic<u32>>;
// Writable for the Larder World: a wall leaves the agar, rubble comes back.
@group(0) @binding(8) var<storage, read_write> agar: array<u32>;
@group(0) @binding(9) var<storage, read> lay: array<f32>;
@group(0) @binding(10) var<storage, read_write> trail_in: array<f32>;
@group(0) @binding(11) var<storage, read_write> trail_out: array<f32>;
@group(0) @binding(12) var<storage, read_write> scent_in: array<f32>;
@group(0) @binding(13) var<storage, read_write> scent_out: array<f32>;
@group(0) @binding(14) var<storage, read_write> hist: array<atomic<u32>>;
@group(0) @binding(15) var<storage, read_write> frame: array<u32>;
@group(0) @binding(16) var<storage, read> hud: array<u32>;
// Which pile a cell's food belongs to (index + 1, 0 for none), and whether
// the tube has reached each pile (the CPU's `BigDish::reached`).
@group(0) @binding(17) var<storage, read> pile: array<u32>;
@group(0) @binding(18) var<storage, read_write> reached: array<atomic<u32>>;
// Contagion (the CPU's `BigDish::sick` and `germ`): each walker's counter
// (0 healthy, over `immune` sick, 1..=`immune` immune), sick walkers' trail
// a cell (`sdep`, as `dep` counts the rest), sick walkers a cell for the
// germ (`gdep`), and the germ field. `gdep`'s fourth block counts the
// births a step on each cell that spend its budding allowance (`born`).
@group(0) @binding(19) var<storage, read_write> sick: array<u32>;
@group(0) @binding(20) var<storage, read_write> sdep: array<atomic<u32>>;
@group(0) @binding(21) var<storage, read_write> gdep: array<atomic<u32>>;
@group(0) @binding(22) var<storage, read_write> germ_in: array<f32>;
@group(0) @binding(23) var<storage, read_write> germ_out: array<f32>;
// The outside rules. `dep` and `sdep` hold a block of cells a species
// (species s at s x cells); explorers count apart in `edep` (healthy, then
// sick, a block each per species), and with `bshare` blocked walkers in
// `bdep` (ordinary, then explorers). Each species' trail field ping-pongs
// as the trail does (`sp_in`, `sp_out`), and each walker's age counts up
// a step while explorers are on (the CPU's `BigDish::age`).
@group(0) @binding(24) var<storage, read_write> edep: array<atomic<u32>>;
@group(0) @binding(25) var<storage, read_write> bdep: array<atomic<u32>>;
@group(0) @binding(26) var<storage, read_write> sp_in: array<f32>;
@group(0) @binding(27) var<storage, read_write> sp_out: array<f32>;
@group(0) @binding(28) var<storage, read_write> age: array<u32>;
// PR #56: the grass a cell (1 on agar at the start; eaten and regrown in
// place by the trail pass), walkers a cell after the move for the eating,
// and each walker's species (k % n at the start; `convert` changes it).
@group(0) @binding(29) var<storage, read_write> grass: array<f32>;
@group(0) @binding(30) var<storage, read_write> gcount: array<atomic<u32>>;
@group(0) @binding(31) var<storage, read_write> spec: array<u32>;
// Growth: each slot's energy, below 0 for an empty slot (the CPU's `alive`
// false). Read only while growth is on; one a slot.
@group(0) @binding(32) var<storage, read_write> energy: array<f32>;
// What each walker on a cell took from its crystal this tick (the CPU's
// `took`: a cell's n living walkers take equal shares), written by the
// Larder World's `eat` pass for crystal cells (0 elsewhere) and added to
// energy in `life`. A cell, not a slot: `life` reads it where the walker
// stands, and an empty slot never runs `life`.
@group(0) @binding(33) var<storage, read_write> share: array<f32>;
// The Larder World (W1b). `ground` a cell: its crystal's pile in the low
// byte (index + 1, 0 none: the CPU's `pile_of`), and the bits below.
// `charge` a crystal cell's charge, `health` a wall cell's; `bites` the
// blocked walkers that hit a wall cell this tick; `pcell` lists
// the crystal cells pile by pile, `piles` each pile's run and sums, and
// `wstat` counts bites (0) and broken cells (1). `wb` is the wall a
// `build` pass is building.
@group(0) @binding(34) var<storage, read_write> ground: array<u32>;
@group(0) @binding(35) var<storage, read_write> charge: array<f32>;
@group(0) @binding(36) var<storage, read_write> health: array<f32>;
@group(0) @binding(37) var<storage, read_write> bites: array<atomic<u32>>;
@group(0) @binding(38) var<storage, read> pcell: array<u32>;
@group(0) @binding(39) var<storage, read_write> piles: array<Pile>;
@group(0) @binding(40) var<storage, read_write> wstat: array<atomic<u32>>;
@group(0) @binding(41) var<storage, read> wb: WallBuild;
// The squad (W2a; `src/mould/squad.rs` holds the CPU twins, the order of a
// frame and the layout, `squad::pack`): units in and out, shots in and out,
// and the cells each shot's line crosses. A unit's cell and its squared
// radii are whole numbers, so both sides test the same integers. `kills`
// counts the walkers each shot killed.
struct SqUnit { x: u32, y: u32, touch2: u32, sight2: u32, take2: u32, take: f32, smell2: u32, smell: f32 };
// `heat`: fire's heat on the unit's cell (11-14, `squad::UnitOut::heat`).
struct SqUnitOut { touching: u32, aim: u32, took: f32, dense: u32, heat: f32, _s0: u32, _s1: u32, _s2: u32 };
// A shot's `r2` is its strike's, `ar2` its alarm's (`squad::SHOT_ALARM_R`) in its low 16 bits
// and a seeking shot's catch (`squad::Frame::catch`) in its high 16.
struct SqShot { start: u32, count: u32, r2: u32, ar2: u32 };
struct SqShotOut { hit: u32, _a: u32, _b: u32, _c: u32 };
// The flag in a unit's `sight2` and a shot's `count` (`squad::OVER`): it
// sees or flies over built walls (a turret, owner 2026-11-16 19:50Z;
// `over_wall`).
const OVER: u32 = 0x80000000u;
// The flag in a unit's `sight2` (`squad::PREY`): it leaves the prey trail
// (a soldier the mask does not hide; `prey_stamp`).
const PREY: u32 = 0x40000000u;
struct Squad { units: array<SqUnit, 512>, uout: array<SqUnitOut, 512>, shots: array<SqShot, 2048>, sout: array<SqShotOut, 2048>, path: array<u32> };
@group(0) @binding(42) var<storage, read_write> SQ: Squad;
@group(0) @binding(43) var<storage, read_write> kills: array<atomic<u32>>;
// The look (2026-11-11, src/world/look in the view): shots that landed this
// frame, `nhits` discs (x, y, r, _) in fine cells, which cut trail as the
// right mouse's wipe does; and a u32 a cell the view shades the world from:
// mould thickness (the trail's brightness), walkers on the cell, the wound
// (the thickness a hit took away, fading), and the scent, a byte each.
@group(0) @binding(44) var<storage, read> hits: array<vec4<f32>>;
@group(0) @binding(45) var<storage, read_write> look: array<u32>;
// One body's sums (`energy_flow`): a cell's ordinary walkers' energy in
// fixed point (x `ESCALE`) in the first block of cells, their count in the
// second. Fixed point, so the sum does not depend on the order the walkers
// add in; `life` clears each cell after `egain` has read it.
@group(0) @binding(46) var<storage, read_write> body: array<atomic<u32>>;
// The damage memory (the squad toolkit's layout, 2026-11-12): the crater
// countdown a cell in fine steps, whole numbers in f32 (the CPU's u16
// `BigDish::scorch`), in the first block; the scar in the second (the
// Grudge's threat memory, `BigDish::scar`; on the GPU since 2026-11-17:
// `scar_step` in the trail pass, `scar_at` in `sense_at`). Held as the f32's bits in atomics (`crater_at`,
// `crater_set`), so `cut` can take the larger of two overlapping cones'
// steps with `atomicMax` (2026-11-12, the technical lead): a non-negative
// float's bits sort as the float does. Before, `cut` wrote
// `max(crater[i], steps)` from a workgroup a shot, a race of the kind that
// lost harvest's adds on the GTX 1070 (`Reports/dead-ends.md`): two cones
// meeting on a cell could keep the smaller.
@group(0) @binding(47) var<storage, read_write> crater: array<atomic<u32>>;
// Food's news (`Settings::wither`, the CPU's `BigDish::news` and `heard`,
// 2026-11-13): the step each slot last heard of food, `P.n` words; then
// three blocks of cells: the latest news the walkers on each cell carry
// (`ngather`, cleared by `nhear`), and the spread's two turns (`nspread`,
// `nab`, `nba`), each written whole by the pass that writes it.
@group(0) @binding(48) var<storage, read_write> news: array<atomic<u32>>;
// Sleep gas (`BigDish::gas`, the squad toolkit's, on the GPU 11-14; the
// gun rounds thread, cloud plan C5), in `news` after its blocks (the
// device's 48 storage buffers a stage are all bound, so it borrows the
// slime-enemy thread's buffer, agreed in the ROADMAP's binding note):
// a header of `GAS_HEAD` words (the step now, written by the host before
// `gas` and `calm`; the points `calm` counts at; walkers gassed, summed
// over every `gas`), each point's (x, y, r) as f32 bits four words apart,
// each point's calm count, then a word a slot: the step its gas runs out
// at. The CPU counts its `gassed` down every step; here a slot is gassed
// while the step is before its word, so no pass runs while nobody is
// gassed. 0 is never gassed. Header word 3 is the explosion cards
// thread's; words 4 and 5 (11-14) are the gas cloud's linger in steps and
// its `gas_sleep` (f32 bits; `gasp`), written by the host with each cloud
// laid and with a dish (`gas_words`); 6 (2026-11-18) is the steps a
// walker woken from gas rests before gas can take it again
// (`gas_resting`), written with each gas and cloud; 7 (2026-11-18) the
// steps after a Mind status ends before it can take that walker again
// (`mindlay`), written with each status laid.
const GAS_HEAD: u32 = 8u;
const GAS_UNITS: u32 = 8u;
// GAS_HEAD + 4 and + 5 times `squad::UNITS_MAX` (512 since 2026-12-02;
// 1032 and 1288 at 256, 392 and 488 at 96), checked by `squad`'s
// `the_shader_holds_the_frame`.
const GAS_CALM: u32 = 2056u;
const GAS_SLOTS: u32 = 2568u;
fn gas_base() -> u32 { return P.n + 3u * P.w * P.h; }
fn gas_word(i: u32) -> u32 { return atomicLoad(&news[gas_base() + i]); }
// The dense block (condensing's, 11-14, the condense thread; it keeps the
// name), in `news` after the sleep gas's slots, as the gas borrowed the
// buffer: a header of `DENSE_HEAD` words, each slot's word (a speck's trip
// in `RIPE_BITS`, its mark and crystal, a lump's member and hits: the
// CPU's `BigDish::dense`), then a block of cells (free since 11-17: the
// condensed walkers on each cell), the raid's field and the lumps' bite
// cells. A dead slot's word is stale until `born` clears it. Header word 0
// is the room of a capped grow (`lumpform`, 11-24; free from 11-17, the
// mass `masscount` kept until then); words 1-3 hold a lump's
// forming (`lumpform`: the lump + 1, its centre cell, its reach squared)
// and 4-15 each lump's sums (`lumpsum`: x, y, members; 2026-11-16, the
// header grew from 4 words). Bits 16 and 17 of a slot's word (condensing's
// `DENSE_BIT` and `ABSORB_BIT`) are free.
const DENSE_HEAD: u32 = 16u;
// A breakaway's steps on its way (`SPECK_TRIP`, 600, fits in 12 bits).
// Until 2026-11-26 the low 16 bits; bits 12-14 are now its level.
const RIPE_BITS: u32 = 0xFFFu;
// **The slime's levels** (2026-11-26, the owner's "change slime color so
// there are 3-8 levels of slime ... one area on a later planet is the
// easier to kill orange slime and this other crystal is full of stronger
// more dangerous slime"): a walker's level, 0 to 7, in bits 12-14. A child
// born on a crystal with a level (`Pile::_c`, its level + 1) takes that
// crystal's; elsewhere its parent's. Each level takes more blows
// (`tough_walker`), steps faster (`sense`) and bites harder (`dcount`), by
// `P.grades`; the view colours the slime by it (view.wgsl's `level_rgb`).
const GRADE_SHIFT: u32 = 12u;
const GRADE_BITS: u32 = 0x7000u;
fn grade_of(k: u32) -> u32 { return (dense_word(k) & GRADE_BITS) >> GRADE_SHIFT; }
// A breakaway's mark and the crystal (pile) it runs for, bits 19-24 (the
// CPU's `ROAM`, `ROAM_SHIFT`); it goes for crystals with `ROAM_FRESH` left.
const ROAM_BIT: u32 = 0x40000u;
const ROAM_SHIFT: u32 = 19u;
const ROAM_FRESH: f32 = 0.8;
// An ordinary breakaway gives up after this many steps on its way (the
// CPU's `SPECK_TRIP`, 11-16).
const SPECK_TRIP: u32 = 600u;
fn roaming(k: u32) -> bool { return specks_on() && (dense_word(k) & ROAM_BIT) != 0u; }
// A lump's member (`BigParams::lumps`, the CPU's `lump_of`): its lump + 1
// in bits 25-27 of its word (0 none, or no lump on).
const LUMP_SHIFT: u32 = 25u;
const LUMP_BITS: u32 = 0xE000000u;
// A member's hits taken (`big::HURT_BITS`), cleared as it joins or leaves.
const HURT_SHIFT: u32 = 28u;
const HURT_BITS: u32 = 0xF0000000u;
fn lump_of(k: u32) -> u32 {
    if (P.lump_on == 0u) { return 0u; }
    return (dense_word(k) & LUMP_BITS) >> LUMP_SHIFT;
}
// **A condensed striker** (2026-11-20, `condense`): bit 16 of its word
// (condensing's old `DENSE_BIT`, free since 11-17; the view reads the same
// bit), and in `HURT_BITS` the walkers it took in that are left, each one
// blow it can take and one bite more. Never a lump's member (`lumpform`
// clears the bit as one joins), so the hits bits are its own.
const DENSE_BIT: u32 = 0x10000u;
// **The streaming body's side** (`stream`, 2026-11-28): bit 24 once a
// packed walker has taken a side (the top of a breakaway's crystal, free
// while `ROAM_BIT` is clear; every read of the crystal is behind it, and
// bits 16-17 are the view's, view.rs `set_dense`), bit 15 set when that
// side is out. In the slot's word, so the walker sort carries it with the
// walker (by slot
// parity, the first cut, the sort dealt every walker a new side once a
// game second: same-side neighbours 0.49 with the sort on, the Look
// lane's check). A birth, a breakaway's or a lump's word clears it, and the walker
// takes a side again the next time it is packed.
const SIDE_SET: u32 = 0x1000000u;
const SIDE_OUT: u32 = 0x8000u;
// The most walkers a striker takes in (`StrikerRules::most`, 1 to 15;
// bits 24-27 of `cond_r2`, 3 until 11-20's retune).
fn cond_most() -> u32 { return max((P.cond_r2 >> 24u) & 15u, 1u); }
fn condensed(k: u32) -> bool { return (P.cond > 0.0 || springs()) && (dense_word(k) & DENSE_BIT) != 0u; }
// A striker's charge, times its pace: the strikers' haste while they are on
// (`StrikerRules::haste`), else the sprung Trunk's own, the strikers' 3
// (`springs`), so the Trunk's charge from its first spring needs no
// striker pass.
fn charge_haste() -> f32 { if (P.cond > 0.0) { return P.cond; } return 3.0; }
// Specks are on (`roam`, 11-16, the owner's "Remove the bronze, keep the
// specks"; with growth). Until 11-17 this was `condenses()`, also on for
// condensing and thickening, both deleted.
fn specks_on() -> bool { return growth() && P.roam > 0u; }
// After the gas's words, a slot's Mind word each (`mind_of`, 2026-11-16).
fn dense_base() -> u32 { return gas_base() + GAS_SLOTS + 2u * P.n; }
// `sense` reads walker k's word once and keeps it here (`held_k`, NONE
// elsewhere): its lump, striker, breakaway and raid checks read it up to six
// times a walker, each an atomic load, which the compiler cannot merge
// (Direction's 4K job, 11-24: sense was 38% of planet 8's step on the
// GTX 1070). Only the walker's own thread writes its word, and `set_dense`
// keeps the copy, so the copy is the word.
var<private> held_k: u32 = 0xFFFFFFFFu;
var<private> held_word: u32;
fn dense_word(k: u32) -> u32 {
    if (k == held_k) { return held_word; }
    return atomicLoad(&news[dense_base() + DENSE_HEAD + k]);
}
fn hold_dense(k: u32) { held_word = atomicLoad(&news[dense_base() + DENSE_HEAD + k]); held_k = k; }
fn set_dense(k: u32, v: u32) {
    atomicStore(&news[dense_base() + DENSE_HEAD + k], v);
    if (k == held_k) { held_word = v; }
}
// Sets walker k's word to v, keeping its lump and hits (`big::KEPT`): a
// member stays one as it ripens, condenses or breaks (the CPU's the same).
fn set_dense_kept(k: u32, v: u32) { set_dense(k, (dense_word(k) & (LUMP_BITS | HURT_BITS)) | v); }
// A blow that would kill walker k only hurts it while it is a member of a
// lump whose `armour` is above its hits + 1 (`BigDish::armoured`); true if
// it took the blow so. One thread a walker writes its word.
// **Scar tissue** (`Settings::scar_tough`, the Grudge's on planet 7,
// 2026-11-24; the Lab's prototype, `Reports/lab-scar-tissue-2026-11-24/`):
// a blow on a walker standing on scar s misses with chance `tough` x
// min(s / `tough_full`, 1), each walker and step its own draw. A lump's
// member keeps its lump's armour instead. One scar read and one hash a
// blow; nothing a step.
fn scar_tough(k: u32) -> bool {
    if (P.tough <= 0.0) { return false; }
    let wk = walkers[k];
    let i = cell(wk.x, wk.y);
    if (i == NONE) { return false; }
    let p = P.tough * min(scar_at(i) / P.tough_full, 1.0);
    // Each blow the scar turns aside counts in `wstat[14]`, a running
    // total beside the kills' `wstat[3]` (11-25, Direction): the Grudge's
    // readout is the share of the squad's hits shrugged off, because the
    // share of the body on scar stayed at 1% of planet 7's slime at 3:00
    // (the scar is the kill zone, a sliver of 85,000-167,000 walkers).
    let shrugged = unit(keyed(P.s_starve, S.t, k ^ 0x71237123u)) < p;
    if (shrugged) { atomicAdd(&wstat[14], 1u); }
    return shrugged;
}
// **The slime toughens planet by planet** (`Settings::blows`, 2026-11-26,
// the owner's "the progression needs to be way stronger for the slime"
// after his 11-26 run: the squad's kills a second per soldier grew about
// 15 times from planet 1 to 6, the slime's size about 5): an ordinary
// walker takes `blows` blows to kill, counted in its word's hits bits
// (`HURT_BITS`, free outside a lump or a condensed striker; a birth clears
// them, joining a lump clears them, and they never heal). A fraction is
// a share of walkers taking one blow more, fixed by the slot, so 2.5 is
// half the slime at 2 and half at 3. One word read a blow; nothing a step.
fn tough_walker(k: u32) -> bool {
    let gb = f32(P.grades & 255u) / 16.0;
    var b = P.blows;
    if (gb > 0.0) { b += gb * f32(grade_of(k)); }
    if (b <= 1.0) { return false; }
    b = min(b, 15.0);
    var need = u32(floor(b));
    if (unit(lowbias32(k ^ 0xB10B5u)) < b - floor(b)) { need += 1u; }
    let wd = dense_word(k);
    let hurt = wd >> HURT_SHIFT;
    if (hurt + 1u >= min(need, 15u)) { return false; }
    set_dense(k, (wd & ~HURT_BITS) | ((hurt + 1u) << HURT_SHIFT));
    return true;
}
fn armoured(k: u32) -> bool {
    let lb = lump_of(k);
    // A condensed striker takes a blow for each walker it took in that is
    // left, losing one with each (`condense`).
    if (lb == 0u && condensed(k)) {
        let wd = dense_word(k);
        let left = wd >> HURT_SHIFT;
        if (left == 0u) { return false; }
        set_dense(k, (wd & ~HURT_BITS) | ((left - 1u) << HURT_SHIFT));
        return true;
    }
    // A set walker (`set_scar`) takes `set_armour` blows, counted in its
    // set word, as the CPU's `armoured`.
    if (lb == 0u && is_set(k)) {
        let w = set_word(k);
        if (set_blows(w) >= P.set_armour) { return false; }
        set_put(k, w + 1u);
        return true;
    }
    if (lb == 0u) { return scar_tough(k) || tough_walker(k); }
    let wd = dense_word(k);
    let hurt = wd >> HURT_SHIFT;
    // **A ward** (2026-11-26, `BossRules::ward_at`): bits 8-15 of the
    // armour are the share x 256 of the blows that glance off, uncounted,
    // so a member outlasts the 15 blows its 4 hurt bits can count.
    let a = P.lumps[lb - 1u].armour;
    let ward = (a >> 8u) & 255u;
    if (ward != 0u && unit(keyed(P.s_starve, S.t, k ^ (hurt << 24u) ^ 0x3A7Du)) * 256.0 < f32(ward)) { return true; }
    if (hurt + 1u >= min(a & 255u, 15u)) { return false; }
    set_dense(k, (wd & ~HURT_BITS) | ((hurt + 1u) << HURT_SHIFT));
    return true;
}
// Each cell's lump members' bite (`squad::bite_cells`), after the raid's
// field in the dense block.
fn bite_cell(i: u32) -> u32 { return atomicLoad(&news[dense_base() + DENSE_HEAD + P.n + 2u * P.w * P.h + i]); }
fn gassed_at(k: u32, t: u32) -> bool { return t < gas_word(GAS_SLOTS + k); }
// **Sleep wears off** (2026-11-18, Squad and arsenal's change to the gas
// passes; `BurstRules::gas_immune`): with header word 6 over 0, a walker
// still gassed, or woken from gas fewer than that many steps ago, is not
// gassed again, so no gas or cloud holds it asleep for longer than one
// sleep. The owner's playtest: Mist on the turrets "basically stopped
// everything" (a cloud along every shot kept the slime asleep in front of
// them for as long as they fired). 0 is the old rule.
fn gas_resting(k: u32, t: u32) -> bool {
    let im = gas_word(6u);
    if (im == 0u) { return false; }
    let end = gas_word(GAS_SLOTS + k);
    return end != 0u && t < end + im;
}
fn gas_sleep() -> f32 { return bitcast<f32>(gas_word(5u)); }

// **Mind statuses** (the gun cards' Mind family, 2026-11-16; the CPU's
// `big::MIND_BLIND` and on): a slot's word after the gas's, its kind in the
// top three bits and the step it runs out at in the low 29 (`MIND_T`).
// None is read until a walker has had one (`mind_on`; the Rust flag
// `Engine::minds` writes it, so the two cannot disagree).
const MIND_BLIND: u32 = 1u;
const MIND_SOUR: u32 = 2u;
const MIND_SPIN: u32 = 3u;
// Provoke (`big::MIND_DEAF`, the plan's B1): hears no food news.
const MIND_DEAF: u32 = 4u;
// Still (`big::MIND_STILL`, B2): no panic, surge, raid or breakaway, and
// no crystal (its share spilled).
const MIND_STILL: u32 = 5u;
// Marching (the front, 12-09): fired where the muster passed `muster_q`;
// runs for its hold ring until its fuel or its time runs out.
const MIND_MARCH: u32 = 6u;
// Lunging (the front): a massed holder's charge.
const MIND_LUNGE: u32 = 7u;
// The muster's cell word (`gdep`'s fifth block, the front): fed walkers in the low
// 12 bits, holders in the next 12, the muster's fire and the mass's go as
// flags (or'ed, so several walkers on a cell do not carry into them).
const MU_FED: u32 = 0xFFFu;
const MU_HOLD: u32 = 0x1000u;
const MU_FIRE: u32 = 0x40000000u;
const MU_GO: u32 = 0x80000000u;
// The Trunk's amber (`amber`): shots its set walkers' armour took this
// step on the cell, bits 24-29 (capped at 62, so no carry reaches MU_FIRE).
const MU_BLOW: u32 = 0x01000000u;
// A cell's amber charge this step from its mark `mk`: the shots its set
// walkers' armour took, and its own fill where walkers are set (the set
// count of the last tick).
fn amber_charge(i: u32, mk: u32) -> f32 {
    if (P.amber <= 0.0) { return 0.0; }
    var a = P.amber * f32((mk >> 24u) & 63u);
    if (P.amber_self > 0.0 && atomicLoad(&news[setc_at() + i]) > 0u) { a += P.muster_lay * P.amber_self; }
    return a;
}
fn amber_blow(k: u32, c: u32) {
    if (P.amber <= 0.0 || P.muster_lay <= 0.0 || c == NONE || !is_set(k)) { return; }
    let cells = P.w * P.h;
    if (((atomicLoad(&gdep[4u * cells + c]) >> 24u) & 63u) < 62u) { atomicAdd(&gdep[4u * cells + c], MU_BLOW); }
}
const MIND_T: u32 = 0x1FFFFFFFu;
fn mind_at() -> u32 { return gas_base() + GAS_SLOTS + P.n; }
// `sense` reads walker k's Mind word once (`held_mk`, as `held_k`): it and
// `panic_to` both ask. Written only by the game's own pass, never in `sense`.
var<private> held_mk: u32 = 0xFFFFFFFFu;
var<private> held_mind: u32;
fn hold_mind(k: u32) {
    if (P.mind_on == 0u) { return; }
    held_mind = atomicLoad(&news[mind_at() + k]);
    held_mk = k;
}
fn mind_of(k: u32, t: u32) -> u32 {
    if (P.mind_on == 0u) { return 0u; }
    var w = held_mind;
    if (k != held_mk) { w = atomicLoad(&news[mind_at() + k]); }
    if ((t & MIND_T) < (w & MIND_T)) { return w >> 29u; }
    return 0u;
}

fn crater_at(i: u32) -> f32 { return bitcast<f32>(atomicLoad(&crater[i])); }
fn crater_set(i: u32, v: f32) { atomicStore(&crater[i], bitcast<u32>(v)); }
// The scar (binding 47's second block, the CPU's `BigDish::scar`): where
// the mould was hurt and how often. Only the trail pass writes it, a
// thread a cell, so plain stores (the atomics are the crater's).
fn scars() -> bool { return alarms() && P.scar_keep > 0.0; }
// The crust (`BigDish::crust`): each fine step after the trail, an agar
// cell with a walker on it and trail of `crust_trail` or more gains
// `crust_rise` up to 1, every other cell keeps `crust_keep`. `t` is the
// cell's trail this step (0 on a cell a shot or the wipe cut).
fn crust_step(i: u32, t: f32) {
    if (P.crust_rise <= 0.0) { return; }
    let k = P.crust_at + i;
    let c = bitcast<f32>(atomicLoad(&news[k]));
    var v = c * P.crust_keep;
    if (agar[i] != 0u && atomicLoad(&occ[i]) > 0u && t >= P.crust_trail) { v = min(c + P.crust_rise, 1.0); }
    atomicStore(&news[k], bitcast<u32>(v));
}
fn crust_of(i: u32) -> f32 { return bitcast<f32>(atomicLoad(&news[P.crust_at + i])); }
// **Setting** (`BigParams::set_scar`, the plan's E2a): each slot's word in
// `news` after the crust's block (0 not set, else set with word - 1 blows
// taken). Only the walker's own thread writes it.
fn set_word(k: u32) -> u32 { return atomicLoad(&news[P.crust_at + P.w * P.h + k]); }
fn set_put(k: u32, v: u32) { atomicStore(&news[P.crust_at + P.w * P.h + k], v); }
fn is_set(k: u32) -> bool { return P.set_scar > 0.0 && set_word(k) > 0u; }
// **The spring** (2026-12-01, the owner's pick on the thread "Revise or
// drop slime hardening": "Sets then springs, rings raid"). His note: the
// Trunk's setting "makes the slime freeze which means i can just kill it
// with no threat of attacking me" (11-20 already: "hardened slime doesn't
// attack you. It makes it easier"). Measured that day: 19-32% of planet
// 3's slime set at its peak against 40 rifles, and on one map of three a
// standoff in which the squad lost 11 health against 46 with setting off.
// So with `set_spring` on, setting is a wind-up: a walker shot into amber
// holds `set_spring` fine steps, then springs, out of the amber as a
// striker (`DENSE_BIT` with nothing taken in) charging the nearest soldier
// at `charge_haste`; one on a ring (`fort_at`) holds until a soldier is
// within `fort_reach2` and it has held as long, so a held crystal's ring
// sorties at a squad that comes near and fills again behind it. The set
// word is then the fine step it set at (bits 5-31, mod 2^27), bit 4 its
// ring's, and 1 + its blows (bits 0-3); with the spring off it is 1 +
// its blows, as before, so the tests that pin today's setting stand.
fn springs() -> bool { return P.set_scar > 0.0 && P.set_spring > 0.0; }
const SET_RING: u32 = 16u;
fn set_blows(w: u32) -> u32 { if (springs()) { return w & 15u; } return w; }
fn set_now() -> u32 { return S.t & 0x7FFFFFFu; }
fn set_held(w: u32) -> f32 { return f32((set_now() - (w >> 5u)) & 0x7FFFFFFu); }
// A soldier within `fort_reach2` of cell `i`, as the crow flies.
fn squad_by(i: u32) -> bool {
    let x = f32(i % P.w) + 0.5;
    let y = f32(i / P.w) + 0.5;
    for (var u = 0u; u < P.nunits; u++) {
        let dx = f32(SQ.units[u].x) + 0.5 - x;
        let dy = f32(SQ.units[u].y) + 0.5 - y;
        if (dx * dx + dy * dy <= f32(P.fort_reach2)) { return true; }
    }
    return false;
}
// Walker k springs: out of the amber, a striker that took nothing in.
fn spring(k: u32) {
    set_put(k, 0u);
    let wd = dense_word(k);
    set_dense(k, (wd & ~(HURT_BITS | RIPE_BITS | ROAM_BIT)) | DENSE_BIT);
}
// **The fort** (2026-11-18, the Enemy lane; the owner's note that day: he
// had thought the walls "would form protecting the core of the slime or the
// slime crystals giving them a base of sorts"): a mask the game writes, one
// word a `RAID_BLOCK` block in the fourth quarter of the cells' region of
// `news`, after the lure's (`Engine::write_fort`; `Game::time_fort` rings
// each crystal the slime holds). On a masked block a walker sets with no
// scar and does not wake, so the ring fills with set walkers and the
// bulwark rule makes it a wall. This engine only: the CPU's `set_step` has
// no fort (the owner's card, 11-17 19:21Z: no new CPU twin).
fn fort_at(i: u32) -> bool {
    if (P.fort == 0u) { return false; }
    let bw = (P.w + RAID_BLOCK - 1u) / RAID_BLOCK;
    let nb = bw * ((P.h + RAID_BLOCK - 1u) / RAID_BLOCK);
    let q = ((i / P.w) / RAID_BLOCK) * bw + (i % P.w) / RAID_BLOCK;
    return atomicLoad(&news[dense_base() + DENSE_HEAD + P.n + 3u * nb + q]) != 0u;
}
// Whether cell `j`'s 8 neighbours, cell `own` aside, hold `tether`
// walkers (the tether in `sense`).
fn tethered(j: u32, own: u32) -> bool {
    var n = 0u;
    let x = i32(j % P.w);
    let y = i32(j / P.w);
    for (var dy = -1; dy <= 1; dy++) {
        for (var dx = -1; dx <= 1; dx++) {
            let cx = x + dx;
            let cy = y + dy;
            if ((dx == 0 && dy == 0) || cx < 0 || cy < 0 || cx >= i32(P.w) || cy >= i32(P.h)) { continue; }
            let c = u32(cy) * P.w + u32(cx);
            if (c != own) { n += atomicLoad(&occ[c]); }
        }
    }
    return n >= P.tether;
}
// Walker k's setting this step on cell `here` (the CPU's `set_step`): a set
// walker wakes under `set_wake` of scar; an unset one sets on crust of
// `set_crust` or more with scar of `set_scar` or more. On the fort's mask
// (`fort_at`) it sets with no scar and stays set. True if it stays set. A
// lump's member never sets.
fn set_step(k: u32, here: u32) -> bool {
    if (P.set_scar <= 0.0 || lump_of(k) != 0u) { return false; }
    // A sprung striker runs on and never sets again (`springs`).
    if (springs() && (dense_word(k) & DENSE_BIT) != 0u) { return false; }
    let s = scar_at(here);
    let fort = fort_at(here);
    let w = set_word(k);
    if (w > 0u) {
        if (P.amber > 0.0 && P.muster_lay > 0.0 && !fort) {
            // With the amber on (and the front, which fills it), a walker
            // springs by its cell's muster, not its own hold; a ring's
            // walkers still sortie as before.
            let cells = P.w * P.h;
            let mv = germ_in[6u * cells + here];
            let called = germ_in[7u * cells + here] > 0.3 && mv >= P.amber_q2;
            if (mv > P.muster_q || called) {
                atomicOr(&gdep[4u * cells + here], MU_FIRE);
                spring(k);
                return false;
            }
        } else if (springs() && set_held(w) >= P.set_spring && (!fort || squad_by(here))) { spring(k); return false; }
        if (s < P.set_wake && !fort) { set_put(k, 0u); return false; }
        return true;
    }
    if ((s >= P.set_scar || fort) && crust_of(here) >= P.set_crust) {
        if (springs()) { set_put(k, (set_now() << 5u) | select(0u, SET_RING, fort) | 1u); } else { set_put(k, 1u); }
        return true;
    }
    return false;
}
fn crust_put(i: u32, v: f32) { atomicStore(&news[P.crust_at + i], bitcast<u32>(v)); }
fn scar_at(i: u32) -> f32 { return bitcast<f32>(atomicLoad(&crater[P.w * P.h + i])); }
// A cell's scar after this step's alarm `a` (the CPU's loop after the
// alarm's spread in `tick`): agar cells only.
fn scar_step(i: u32, a: f32) {
    if (scars() && agar[i] != 0u) {
        atomicStore(&crater[P.w * P.h + i], bitcast<u32>(scar_at(i) * P.scar_keep + P.scar_gain * a));
    }
}
// **Dread** (2026-12-05, the thread "Slime retakes cleared crystals"; the
// owner, 12-04 19:02Z: "I am not asking for any hardcoded behaviors", and
// 12-05 06:10Z, the slime "still just seem to go right back"). What the
// squad's kills leave on the ground: each walker the squad kills (a shot's
// strike, a burst, fire, a shatter or detonate) adds 1 to the cells round
// it, a ninth to each of its 3 x 3 (`dread_kill`, a count in ninths in the
// damage memory's fourth block), and each fine step a cell's dread (the
// third block) keeps `dread_keep` of itself and takes in that count
// (`dread_step`): a field with its own time, about 20 s, made only by
// kills. Starving and withering lay none. Two things read it: `pilesum`
// sums it on and round each crystal (`Pile::dread`), and the CPU's ceiling sets the
// crystal's far smell from that (`ceiling::dread_gain`: silent while the
// dead on it are many, then rising as they fade, so the squad's fire, not
// a clock, sets how long a cleared crystal stays quiet); and no child is
// born on a cell whose dread is over `dread_salt` (`salted`, in `breed`):
// where the squad keeps killing, the slime cannot regrow, only walk back
// in. The maths: `Reports/smell-return-2026-12-04/ideas-from-the-maths.md`
// (ideas 1 and 2). No CPU twin (the owner's card, 11-17 19:21Z).
const DREAD_FIELD: u32 = 2u;
const DREAD_DEP: u32 = 3u;
fn dread_at(i: u32) -> f32 { return bitcast<f32>(atomicLoad(&crater[DREAD_FIELD * P.w * P.h + i])); }
// A kill by the squad on cell `c`: a ninth of a dead to each cell of its
// 3 x 3 on the dish (integer adds, so the sum does not hang on the order
// the GPU's threads come in).
fn dread_kill(c: u32) {
    if (P.dread_keep <= 0.0 || c == NONE) { return; }
    let x = i32(c % P.w); let y = i32(c / P.w);
    let base = DREAD_DEP * P.w * P.h;
    for (var dy = -1; dy <= 1; dy++) {
        for (var dx = -1; dx <= 1; dx++) {
            let xx = x + dx; let yy = y + dy;
            if (xx < 0 || yy < 0 || xx >= i32(P.w) || yy >= i32(P.h)) { continue; }
            atomicAdd(&crater[base + u32(yy) * P.w + u32(xx)], 1u);
        }
    }
}
// A cell's dread a fine step on (the trail pass, a thread a cell): kept x
// `dread_keep` and the step's kills taken in; under 1e-4, 0.
fn dread_step(i: u32) {
    if (P.dread_keep <= 0.0) { return; }
    let c = P.w * P.h;
    let n = atomicExchange(&crater[DREAD_DEP * c + i], 0u);
    let d = dread_at(i) * P.dread_keep + f32(n) / 9.0;
    atomicStore(&crater[DREAD_FIELD * c + i], bitcast<u32>(select(d, 0.0, d < 1e-4)));
}
// No child is born where the squad keeps killing (`dread_salt`).
fn salted(j: u32) -> bool { return P.dread_salt > 0.0 && P.dread_keep > 0.0 && dread_at(j) > P.dread_salt; }
const ESCALE: f32 = 65536.0;

const NONE: u32 = 0xFFFFFFFFu;

// The outside rules' switches, read through these: the pipelines built with
// OUTSIDE false (every outside rule off, which `Engine::write_params` picks
// when none is on) compile the rules out. With them in, every pass paid for
// their branches even when off: on the software GPU, 24% more GPU time a
// frame on key 1 and 18% on key 4 (3 of 3 rounds each, 2026-11-11).
override OUTSIDE: bool = true;
fn nsp() -> u32 { if (OUTSIDE) { return P.nsp; } return 0u; }
fn explore() -> u32 { if (OUTSIDE) { return P.explore; } return 0u; }
fn bshare() -> f32 { if (OUTSIDE) { return P.bshare; } return 0.0; }
fn bkeep() -> u32 { if (OUTSIDE) { return P.bkeep; } return 0u; }
fn chance() -> f32 { if (OUTSIDE) { return P.chance; } return 0.0; }
fn size_sp() -> f32 { if (OUTSIDE) { return P.size_sp; } return 0.0; }
fn sensor_r() -> u32 { if (OUTSIDE) { return P.sensor_r; } return 0u; }
fn graze_w() -> f32 { if (OUTSIDE) { return P.graze_w; } return 0.0; }
fn growth() -> bool { if (OUTSIDE) { return P.upkeep > 0.0; } return false; }
fn per() -> bool { if (OUTSIDE) { return P.per != 0u; } return false; }
fn mixes() -> bool { if (OUTSIDE) { return P.kinds > 1u; } return false; }
fn conv_r() -> u32 { if (OUTSIDE) { return P.conv_r; } return 0u; }
// A species' own settings where it has them (`per`), else the global ones.
// With `per` the globals `explore`, `bshare` and `graze_w` are switches
// only (on if any species has one).
fn crowd_of(sp: u32) -> u32 { if (per()) { return P.sets[sp].crowd; } return P.crowd; }
// Walker k's crowd limit where it steps or breeds: its species' (`sp`).
// A fed walker's `fed_crowd` more was deleted 11-17 (Reports/dead-ends.md).
fn crowd_for(k: u32, sp: u32) -> u32 { return crowd_of(sp); }
// A move's crowd limit (the CPU's `move_crowd`): a lump's member steps
// into a cell holding `LUMP_CROWD` more (big.rs, 2026-11-16; 3 since the
// leech ring), so a lump formed in the thick of the body can pass through it.
const LUMP_CROWD: u32 = 3u;
fn move_crowd(k: u32, sp: u32) -> u32 {
    let c = crowd_for(k, sp);
    // A marching walker (the front) passes through the body as a lump's
    // does: a front stuck in its own body never arrived (the lab, 12-09).
    if (c > 0u && (lump_of(k) != 0u || marching(k))) { return c + LUMP_CROWD; }
    return c;
}
fn deposit_of(sp: u32) -> f32 { if (per()) { return P.sets[sp].deposit; } return P.deposit; }
fn keep_of(sp: u32) -> f32 { if (per()) { return P.sets[sp].keep; } return P.keep; }
fn bshare_of(sp: u32) -> f32 { if (per()) { return P.sets[sp].bdep; } return bshare(); }
fn graze_of(sp: u32) -> f32 { if (per()) { return P.sets[sp].graze_w; } return graze_w(); }
fn explore_of(sp: u32) -> u32 { if (per()) { return P.sets[sp].explore; } return explore(); }
fn cycles() -> bool { if (OUTSIDE) { return P.cyc != 0u; } return false; }
// The alarm field is on with `alarm_keep` over 0, with or without the
// states, as the CPU makes it with the dish: an alarm-only dish (the
// Swarmer) senses and spreads the alarm a shot lays. (It once also needed
// the states, which only a strike or spores or dormancy switch on, so a
// shot's alarm would have gone nowhere on such a dish.)
fn alarms() -> bool { if (OUTSIDE) { return P.alarm_on != 0u; } return false; }

// The life cycle's word in `spec`: bits 9-10 the state (the CPU's
// `LIFE_WALKER` 0, `LIFE_SPORE` 1, `LIFE_DORMANT` 2, `LIFE_DEAD` 3), bits
// 16-31 the timer (`life_t`), and two marks for this tick: `FRUIT`, set by
// `sense` for a walker that fruits and kept by `fate` on the new spore
// until `fly` (which it skips: it flies from the next tick), and `DOZE`,
// set by `sense` for one that falls dormant, cleared by `fate`.
const L_WALKER: u32 = 0u;
const L_SPORE: u32 = 1u;
const L_DORMANT: u32 = 2u;
const L_DEAD: u32 = 3u;
const FRUIT: u32 = 0x800u;
const DOZE: u32 = 0x1000u;
// `FLUNG` (bit 13, 11-14): a spore thrown by an explosion (`fling`, the
// CPU's `BigDish::flung`), not fruited: it flies straight at `fling_st`
// and lands with no rest. `alight` clears it.
const FLUNG: u32 = 0x2000u;
// A pinwheel's arms (`Lump::spin`).
const PIN_ARMS: f32 = 3.0;
// How much harder than the lump's pull a member leans into its arm, and
// how far an arm trails per cell out (radians), so the arms curve like a
// pinwheel's. At 1x and straight spokes (11-20 first film) the march's
// own pull smeared the arms into a bar.
const PIN_LEAN: f32 = 3.0;
const PIN_TWIST: f32 = 0.08;
// A lump whose thrown members fly over walls (`big::LUMP_LOFT`), and one
// whose thrown members fly at its aim (`big::LUMP_HOME`).
const LUMP_LOFT: u32 = 0x10000u;
const LUMP_HOME: u32 = 0x20000u;
// **A buried lump** (`big::LUMP_UNDER`, a Burrower whole underground,
// 12-02 evening): its members on the ground leave it (`fate`) and travel
// as flung walkers with their timer held at `UNDER_TT` or more (`fly`):
// off the cells' count, so they take no room and pass under the slime;
// missed by shots and blasts, as every walker in flight is (`strike`,
// `kill`); laying no trail, biting nothing, eating nothing. They are
// counted in their lump's sums still (`lumpsum`), so the body keeps its
// centre and count. Once the bit is gone they land where they are.
const LUMP_UNDER: u32 = 0x40000u;
const UNDER_TT: u32 = 0xFF00u;
// A buried member's step, times its lump's haste and a walker's step: at
// a whole step (the first cut) a Burrower at its haste (3.9) went 100 dish
// cells in its first second down on the owner's planet 1, a jump with
// nothing to watch; ordinary walkers wander and crowd, so a lump walks at
// well under its step. About 28 cells a second at this, twice a hunter.
const UNDER_PACE: f32 = 0.2;
// A pouncer's ball in the air (`LUMP_HOME`, `fly`): its radius as a share
// of the body's packed one (a crouched body takes off at about 0.65 of it,
// so about 0.7 of its take-off size), and the share of the gap past it a
// member closes each step.
const BALL_R: f32 = 0.45;
const BALL_RATE: f32 = 0.15;
fn lump_word(lb: u32) -> u32 { if (lb == 0u) { return 0u; } return P.lumps[lb - 1u].armour; }
// Slot k is a thrown member of a leaping lump (`LUMP_HOME`) in the air.
fn home_flier(k: u32) -> bool {
    let w = spec[k];
    return lives(k) && ((w >> 9u) & 3u) == L_SPORE && (w & FLUNG) != 0u && (lump_word(lump_of(k)) & LUMP_HOME) != 0u;
}
// Slot k is a buried member travelling (as above).
fn under_flier(k: u32) -> bool {
    let w = spec[k];
    return lives(k) && ((w >> 9u) & 3u) == L_SPORE && (w & FLUNG) != 0u && (w >> 16u) >= UNDER_TT && (lump_word(lump_of(k)) & LUMP_UNDER) != 0u;
}
// How far a turning lump's leash reaches out along its arms and in
// between them, as a share of its disc's radius (`lump_leash`).
const PIN_STAR: f32 = 0.8;
// And how hard its pull turns outward along an arm: 1 - PIN_PUSH x the
// arm's cosine of the pull (2 is as hard out on an arm as in between).
const PIN_PUSH: f32 = 1.5;
// A turning lump's leash, times its disc's (the arms take room).
const PIN_REACH: f32 = 2.0;
// A turning lump's hub, where members are free, and its arms' half width
// (to each side of an arm's middle, at least 2 cells), as shares of its
// leash's disc's radius.
const PIN_HUB: f32 = 0.3;
const PIN_ARM: f32 = 0.2;
// `DOOM` (bit 14, gun look 2026-11-15): a flung spore that is a shot's
// spray droplet (the CPU's `BigDish::doomed`): a struck walker thrown out of
// the hit (`strike`). It slows to a stop, lays nothing, and dies where it
// lands (`fly`).
const DOOM: u32 = 0x4000u;
// `SOWN` (bit 15, 2026-11-20, fruiting): a spore a ripe fruit threw
// (`fling` with `kir` 2, `Engine::sow_pass`). It flies straight out and
// lands where its throw ends (it homed by scent as a fruited spore does
// until 11-21, and the scent led it to the squad: `fly`), drawn in the air as
// a flung walker is (its fourth word its flight, `draw_specks`) so the
// burst reads, and it lands with no rest. `alight` clears it.
const SOWN: u32 = 0x8000u;
fn state(k: u32) -> u32 { if (!cycles()) { return L_WALKER; } return (spec[k] >> 9u) & 3u; }
// An ordinary walker (the CPU's `active`): living, and not a spore,
// dormant or dead.
fn ordinary(k: u32) -> bool { return lives(k) && state(k) == L_WALKER; }
// The alarm on cell i (0 with no alarm field).
fn alarm_at(i: u32) -> f32 {
    if (!alarms() || i == NONE) { return 0.0; }
    return germ_in[P.w * P.h + i];
}
// Whether slot k holds a living walker (always, with growth off).
fn lives(k: u32) -> bool { return !growth() || energy[k] >= 0.0; }
// The walkers eat the grass with grazing or growth on (the CPU makes the
// grass field for either), but not growth on crystals with grazing off:
// the CPU makes no grass then, and here it would regrow from 0 and feed
// the walkers (the world twin test: grass 306 after one tick).
fn grazes() -> bool { return graze_w() != 0.0 || (growth() && !world(CRYSTALS)); }
const TAU: f32 = 6.2831855;

// The Larder World's switches (`P.world`) and a cell's `ground` bits.
const CRYSTALS: u32 = 1u;
const WETS: u32 = 2u;
const WALLS: u32 = 4u;
const TERRAIN: u32 = 8u;
const SOIL: u32 = 16u;
// The gardeners' world (`own_mould`, 2026-11-12): the player's own mould is
// species `OWN_SP`, and the squad's passes see the enemy alone: a shot stops
// at the enemy's trail (the trail less the player's), strikes only the
// enemy's walkers and clears only its trail, and a unit's reads count the
// enemy's walkers (`occ` less the player's, counted into `gcount`, which
// only a grazing world uses: `GpuWorld::garden` refuses one). Eating runs
// on every cell, so charge the gardeners spread on open ground is eaten as
// the CPU's eat does (on the CPU any cell's charge is food).
const GARDEN: u32 = 32u;
// The dish has plants (`plant_words` in `news`; mod.rs `WORLD_PLANTS`).
const PLANTS: u32 = 64u;
// The slime eats without emptying a crystal (mod.rs `WORLD_KEEP`).
const KEEP: u32 = 128u;
// The slime's births stop at a ceiling, species 0's `cap` (mod.rs
// `WORLD_CEIL`), outside a garden too.
const CEIL: u32 = 256u;
// Thrown slime slides along rock (mod.rs `WORLD_SLIDE`, owner's card
// 2026-12-12 08:41Z: a shield's throw in a cave goes on down the tunnel).
const SLIDE: u32 = 512u;
const OWN_SP: u32 = 3u;
const PILE_BITS: u32 = 0xFFu;
const WET: u32 = 0x100u;
const WALL: u32 = 0x200u;
const SCENT_WALL: u32 = 0x400u;
const ROCK: u32 = 0x800u;
fn world(b: u32) -> bool { return (P.world & b) != 0u; }
fn garden() -> bool { return world(GARDEN); }
// The enemy's trail and walkers on cell i (all of them outside a garden).
fn enemy_trail(i: u32) -> f32 {
    if (garden()) { return trail_in[i] - sp_in[OWN_SP * P.w * P.h + i]; }
    return trail_in[i];
}
fn enemy_occ(i: u32) -> u32 {
    if (garden()) { return atomicLoad(&occ[i]) - atomicLoad(&gcount[i]); }
    return atomicLoad(&occ[i]);
}
// A cell's soil kind (the ground word's bits 12-15; big.rs `SOIL_SAND`
// and on), 0 (plain) with the dish's soil off.
const SOIL_SAND: u32 = 1u;
const SOIL_CLAY: u32 = 2u;
const SOIL_BARREN: u32 = 3u;
// Deep water (big.rs `SOIL_DEEP`): a slow step, no births.
const SOIL_DEEP: u32 = 4u;
fn soil(i: u32) -> u32 {
    if (!world(SOIL)) { return 0u; }
    return (ground[i] >> 12u) & 15u;
}
// **The land's height** (2026-12-04, the planets' real height, PR #1171;
// the ground word's bits 16-31, `BigDish::elev`): 65535 for `ELEV_FULL`
// fine cells, 0 everywhere on a flat or designed map (mod.rs
// `world_data`).
const ELEV_FULL: f32 = 64.0;
fn elev_at(i: u32) -> f32 { return f32(ground[i] >> 16u) * (ELEV_FULL / 65535.0); }
// The fine cells either side `downhill_at` reads the height over: two
// smooth the generator's terraces (a bank a cell or two wide) into one
// slope, as a walker's few-cell sensors would feel it.
const DOWN_REACH: f32 = 2.0;
// A walker's pace by the slope (`downhill_pace`): never under half its
// step uphill nor over 1.6 times it down (and never over 1.5 cells, the
// crust's cap, so a step skips no thin rock).
const DOWN_SLOW: f32 = 0.5;
const DOWN_FAST: f32 = 1.6;
// **The way down** where a walker stands (`downhill`, 2026-12-04, the
// owner's card at 07:00Z: real height changes play, the slime runs
// downhill): the land's fall per fine cell along x and y, from its height
// `DOWN_REACH` cells either side. A side off the dish, in rock or behind a
// wall reads as the walker's own cell, so a cliff the walker cannot enter
// neither pushes nor pulls it (rock's spine stands above the land round
// it); deep water lies low and is open, so the slime runs down to a
// river's bank and stops there (`deep_shut`).
fn downhill_at(x: f32, y: f32, here: u32) -> vec2<f32> {
    let e0 = elev_at(here);
    let xp = elev_or(cell(x + DOWN_REACH, y), e0);
    let xm = elev_or(cell(x - DOWN_REACH, y), e0);
    let yp = elev_or(cell(x, y + DOWN_REACH), e0);
    let ym = elev_or(cell(x, y - DOWN_REACH), e0);
    return vec2<f32>(xm - xp, ym - yp) / (2.0 * DOWN_REACH);
}
// Cell `j`'s height, or `e0` off the dish and where no walker goes.
fn elev_or(j: u32, e0: f32) -> f32 {
    if (j == NONE || agar[j] == 0u) { return e0; }
    return elev_at(j);
}
// **Deep water is a wall to the slime** (`deep_wall`, 2026-11-20, the
// owner: "Deep water shouldn't be traversable by player or slime"; until
// then the slime crawled through at `deep_step`). With it on, cell j is
// deep water a walker on dry or shallow ground never steps or jumps into,
// and a sensor reads it as rock, so the slime hugs a river's bank and
// crosses by its fords and bridges, as soldiers do. A walker already in
// deep water (flung, or a map's start) may still step on through it at
// `deep_step` until it reaches a bank; were it held, a walker five cells
// into a river could never leave and a planet won on its last walker would
// never end. No CPU twin (the owner's card, 11-17 19:21Z).
fn deep_shut(j: u32) -> bool { return (P.deep_wall & 1u) != 0u && soil(j) == SOIL_DEEP; }
// **A hit's hole stays open while it is fresh** (`crater_shut`,
// 2026-11-21, the Look lane's A2 with Direction; the owner, 11-12:
// sustained fire carves "a bigger and bigger hole that doesn't refill
// while being shot at"). Cell j is closed to walkers, as deep water is,
// while its crater countdown is above the `deep_wall` word's high 16 bits
// (steps; 0xFFFF off). The countdown starts at `crater` on a hit's cells
// and fewer toward its rim (the cone), so the rim drops under it first and
// the hole closes from the rim in. Until then the hole refilled in a
// median 0.5 to 0.9 s while its ember lasted 2 s
// (Reports/larder-crater-2s-2026-11-14.md). No CPU twin.
// A shot's crater only: one whose countdown is still over `crater`, the
// guns' (2 s), was written by a blast, a mine, det cord or the Blast card
// (20 s, `kcs`) and is never shut, else det cord stood as a wall to the
// slime for 19 s and a blast left a no-go disc (the review lane, 11-21).
// Such a crater still passes through the shut window in its last 2 s and
// is shut for about 1 s then, as the cells cannot tell who wrote them.
fn crater_shut(j: u32) -> bool {
    let t = P.deep_wall >> 16u;
    // Off: no read of the crater (an atomic load, three a walker in `sense`).
    if (t == 0xFFFFu) { return false; }
    let c = crater_at(j);
    return c > f32(t) && c <= P.crater;
}
// **A wall holds until it is worn through** (`solid_walls`, 2026-11-21,
// the owner: "Sometimes slime is able to get through my walls even when
// they have no burrowed a full hole yet"; bit 1 of the `deep_wall` word).
// A step tested only the cell it lands in, so a step longer than a wall is
// thick (a surge's, a raid's, a striker's or the heartbeat's lunge at 2 to
// 3 times the pace, or a spore's flight at 3) jumped it whole, and a step
// slanting past a corner slipped between two wall cells that touch only
// there (a slanted wall's edge, or a hole worn in a staircase). With it on,
// a step or flight from (x0, y0) to (x1, y1) is stopped by the first built
// wall cell it crosses on the way (every cell the segment passes through,
// Amanatides and Woo's walk; the end cell is the caller's own test). Only
// built walls (`WALL`): rock keeps the old rule, so the CPU twin tests on
// rock still match. The first wall cell crossed, or NONE; a step of about
// one cell crosses at most two cells, so this costs a few reads, and only
// on a dish with a wall built. No CPU twin (the owner's card, 11-17 19:21Z).
fn solid() -> bool { return (P.deep_wall & 2u) != 0u && world(WALLS); }
// **The squads' energy shields** (owner 2026-12-03 22:35Z: "one energy
// bubble", raised by a key, "holds the slime off", his own shots pass; the
// shields thread). The CPU shapes each raised bubble from its soldiers
// (`larder_world/shields.rs`) and writes a word a cell into `news` from
// `P.shield_at + SH_HEAD`: bits 0-3 the bubble's slot (1-15; 0 none), bit 4
// inside it, bits 8-15 the distance to its edge in quarter cells, bits
// 16-23 the way out (a turn in 256ths), bits 24-31 the walkers that pressed
// on the cell this frame (counted here; the CPU's next write clears them,
// and the view lights the skin by them, so a dent glows where slime pushes).
// A walker may not step or fly into a bubble from outside it (or from
// another bubble): it is blocked as at a wall, and the block is counted
// against the bubble's charge (`P.shield_at + 64 + slot`). Slime inside when
// it was raised stays and may walk out. A walker on its outer band is
// pushed out (`SH_PLOW`), so a moving bubble plows the slime before it.
// No CPU twin (the owner's card, 11-17 19:21Z).
const SH_HEAD: u32 = 80u;
const SH_IN: u32 = 16u;
// The outer band that plows, quarter cells.
const SH_PLOW: u32 = 10u;
fn shield_w(c: u32) -> u32 {
    if (P.shield_at == 0u || c == NONE) { return 0u; }
    return atomicLoad(&news[P.shield_at + SH_HEAD + c]);
}
// Whether a walker at `here` may not enter `there`: inside a bubble it is
// not already inside.
fn shield_shut(there: u32, here: u32) -> bool {
    if (P.shield_at == 0u) { return false; }
    let a = shield_w(there);
    if ((a & SH_IN) == 0u) { return false; }
    let b = shield_w(here);
    return (b & SH_IN) == 0u || (b & 15u) != (a & 15u);
}
// The intent flag (`intent.w`) of a walker a bubble's band puts outside its
// skin (`move`): `walk` lets it land there past any crowd.
const SH_OUT: f32 = 4.0;
// Where a walker at (x, y) in a bubble's band lands pushed out along `h`,
// `d` cells from the skin: the first of three places a cell apart from just
// past the skin that is open ground outside every bubble, with no built wall
// or deep water crossed into; z 0 none (it is only turned out).
fn shield_out(x: f32, y: f32, h: f32, d: f32, here: u32) -> vec3<f32> {
    let u = vec2<f32>(cos(h), sin(h));
    for (var i = 0u; i < 3u; i++) {
        let r = d + 0.6 + f32(i);
        let p = vec2<f32>(x, y) + u * r;
        let c = cell(p.x, p.y);
        if (c == NONE || agar[c] == 0u || (shield_w(c) & SH_IN) != 0u) { continue; }
        if (deep_shut(c) && !deep_shut(here)) { continue; }
        if (wall_between(x, y, p.x, p.y) != NONE) { continue; }
        return vec3<f32>(p, 1.0);
    }
    return vec3<f32>(0.0);
}
// A walker that pressed on bubble cell `c` (`shield_shut`): the bubble's
// charge count and the cell's own.
fn shield_press(c: u32) {
    let w = shield_w(c);
    atomicAdd(&news[P.shield_at + 64u + (w & 15u)], 1u);
    if ((w >> 24u) < 255u) { atomicAdd(&news[P.shield_at + SH_HEAD + c], 1u << 24u); }
}

fn wall_between(x0: f32, y0: f32, x1: f32, y1: f32) -> u32 {
    if (!solid()) { return NONE; }
    var cx = i32(floor(x0));
    var cy = i32(floor(y0));
    let ex = i32(floor(x1));
    let ey = i32(floor(y1));
    let dx = x1 - x0;
    let dy = y1 - y0;
    let sx = select(-1, 1, dx > 0.0);
    let sy = select(-1, 1, dy > 0.0);
    // The distance along the segment (0 to 1) to the next column and row
    // line, and between lines.
    let big = 1.0e9;
    var tx = big;
    var ty = big;
    var dtx = big;
    var dty = big;
    if (abs(dx) > 1.0e-6) {
        dtx = 1.0 / abs(dx);
        tx = (select(f32(cx), f32(cx + 1), dx > 0.0) - x0) / dx;
    }
    if (abs(dy) > 1.0e-6) {
        dty = 1.0 / abs(dy);
        ty = (select(f32(cy), f32(cy + 1), dy > 0.0) - y0) / dy;
    }
    for (var n = 0u; n < 64u; n++) {
        if (cx == ex && cy == ey) { return NONE; }
        if (tx < ty) {
            cx += sx;
            tx += dtx;
        } else if (ty < tx) {
            cy += sy;
            ty += dty;
        } else {
            // Through a corner exactly: both cells beside it count, so two
            // wall cells touching there shut it.
            let a = cell(f32(cx + sx) + 0.5, f32(cy) + 0.5);
            let b = cell(f32(cx) + 0.5, f32(cy + sy) + 0.5);
            if (a != NONE && b != NONE && (ground[a] & WALL) != 0u && (ground[b] & WALL) != 0u) { return a; }
            cx += sx;
            cy += sy;
            tx += dtx;
            ty += dty;
        }
        if (cx == ex && cy == ey) { return NONE; }
        if (cx < 0 || cy < 0) { return NONE; }
        let j = cell(f32(cx) + 0.5, f32(cy) + 0.5);
        if (j != NONE && (ground[j] & WALL) != 0u) { return j; }
    }
    return NONE;
}
// **Rock between** (the shield's Pulse and Repulse in caves, owner's card
// 2026-12-12 08:41Z, "Rock blocks, throws go down tunnel"): whether the
// straight line from (x0, y0) to (x1, y1) crosses a cell that is not agar
// (rock, a built wall, off the dish), the start cell left out; through a
// corner exactly, both cells beside it must be. `wall_between`'s march, at
// most 256 cells (a shield's reach is under 100 fine cells).
fn rock_between(x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
    var cx = i32(floor(x0));
    var cy = i32(floor(y0));
    let ex = i32(floor(x1));
    let ey = i32(floor(y1));
    let dx = x1 - x0;
    let dy = y1 - y0;
    let sx = select(-1, 1, dx > 0.0);
    let sy = select(-1, 1, dy > 0.0);
    let big = 1.0e9;
    var tx = big;
    var ty = big;
    var dtx = big;
    var dty = big;
    if (abs(dx) > 1.0e-6) {
        dtx = 1.0 / abs(dx);
        tx = (select(f32(cx), f32(cx + 1), dx > 0.0) - x0) / dx;
    }
    if (abs(dy) > 1.0e-6) {
        dty = 1.0 / abs(dy);
        ty = (select(f32(cy), f32(cy + 1), dy > 0.0) - y0) / dy;
    }
    for (var n = 0u; n < 256u; n++) {
        if (cx == ex && cy == ey) { return false; }
        if (tx < ty) {
            cx += sx;
            tx += dtx;
        } else if (ty < tx) {
            cy += sy;
            ty += dty;
        } else {
            let a = cell(f32(cx + sx) + 0.5, f32(cy) + 0.5);
            let b = cell(f32(cx) + 0.5, f32(cy + sy) + 0.5);
            if ((a == NONE || agar[a] == 0u) && (b == NONE || agar[b] == 0u)) { return true; }
            cx += sx;
            cy += sy;
            tx += dtx;
            ty += dty;
        }
        let j = cell(f32(cx) + 0.5, f32(cy) + 0.5);
        if (j == NONE || agar[j] == 0u) { return true; }
    }
    return false;
}
// Where a burst with sight (the strike row's last word -(r + 1), r its
// reach in fine cells; `Engine::sight`) sees (x, y) from: the centre if
// it stands on agar and the line is clear (z 1), else the nearest unit
// within r of the centre with a clear line (z 2), else none (z 0).
fn seen_from(x: f32, y: f32) -> vec3<f32> {
    let c = cell(P.kx, P.ky);
    if (c != NONE && agar[c] != 0u && !rock_between(P.kx, P.ky, x, y)) { return vec3<f32>(P.kx, P.ky, 1.0); }
    let r = -P.kir - 1.0;
    var best = vec3<f32>(0.0);
    var bd = 1.0e30;
    for (var u = 0u; u < P.nunits; u++) {
        let ux = f32(SQ.units[u].x) + 0.5;
        let uy = f32(SQ.units[u].y) + 0.5;
        let ox = ux - P.kx;
        let oy = uy - P.ky;
        if (ox * ox + oy * oy > r * r) { continue; }
        let d = (ux - x) * (ux - x) + (uy - y) * (uy - y);
        if (d >= bd || rock_between(ux, uy, x, y)) { continue; }
        bd = d;
        best = vec3<f32>(ux, uy, 2.0);
    }
    return best;
}
// The most a trail keeps of its spread value a step, soil and all (the
// scents review, 2026-11-28, finding 1, Reports/scent-review-2026-11-28):
// clay keeps 1.05, so a keep of 0.952 or more on clay grew every step
// instead of fading, and the viewer's slider (to 0.999, carried into the
// game by slime-tweaks.txt) at 0.99 put 2e22 on planet 1's trail by 0:40
// and drew the whole map as slime. No shipped tier reaches it (the
// Trunk's 0.95 on clay is 0.9975), and under it the sums are the same
// bits as before.
const KEEP_MOST: f32 = 0.998;
// Whether every cell round fine cell i holds a walker or is not ground
// (the streaming body's walkers inside a body, `stream`): a walker at the
// edge keeps the body's own rules, so the streams stay inside it.
fn packed(i: u32) -> bool {
    let x = i32(i % P.w);
    let y = i32(i / P.w);
    for (var dy = -1; dy <= 1; dy++) {
        for (var dx = -1; dx <= 1; dx++) {
            let nx = x + dx;
            let ny = y + dy;
            if (nx < 0 || ny < 0 || nx >= i32(P.w) || ny >= i32(P.h)) { continue; }
            let j = u32(ny) * P.w + u32(nx);
            if (agar[j] != 0u && atomicLoad(&occ[j]) == 0u) { return false; }
        }
    }
    return true;
}
// What the trail on cell i keeps of its spread value (the CPU's `tick`
// multiplies after the spread, and the trail after the species' sum).
fn soil_keep(i: u32) -> f32 {
    let k = soil(i);
    if (k == SOIL_SAND) { return P.sand_keep; }
    if (k == SOIL_CLAY) { return P.clay_keep; }
    return 1.0;
}
// Whether scent spreads through cell j: agar, or a wall that lets it
// through (`wall_scent` > 0; the CPU's `scent_agar` on the fine grid).
fn open(j: u32) -> bool {
    if (agar[j] != 0u) { return true; }
    return world(WALLS) && (ground[j] & SCENT_WALL) != 0u;
}

fn lowbias32(v: u32) -> u32 {
    var x = v;
    x ^= x >> 16u; x *= 0x7FEB352Du; x ^= x >> 15u; x *= 0x846CA68Bu;
    return x ^ (x >> 16u);
}
// The CPU's `keyed`, with the seed and use folded into `s` on the CPU.
fn keyed(s: u32, t: u32, walker: u32) -> u32 {
    return lowbias32(walker ^ lowbias32(lowbias32(s) ^ t));
}
fn unit(x: u32) -> f32 { return f32(x >> 8u) / 16777216.0; }

fn cell(x: f32, y: f32) -> u32 {
    if (x < 0.0 || y < 0.0) { return NONE; }
    let cx = u32(x); let cy = u32(y);
    if (cx >= P.w || cy >= P.h) { return NONE; }
    return cy * P.w + cx;
}
fn scent_at(x: f32, y: f32) -> f32 {
    let i = cell(x, y);
    if (i == NONE) { return 0.0; }
    return scent_in[i];
}
// Species fields in use: one block of cells each (one, the plain one, when
// species are off).
fn nsp1() -> u32 { return max(nsp(), 1u); }
// The count blocks: one a species and kind (kind 1's after kind 0's).
fn nblk() -> u32 { return nsp1() * select(1u, 2u, mixes()); }
fn blk(sp: u32, kd: u32) -> u32 { return kd * nsp1() + sp; }

// The trail a walker of species `sp` reads at cell j: the trail, or its
// own field weighed against the others' (the CPU's `trail_seen`, its
// expressions in its order).
fn seen(j: u32, sp: u32) -> f32 {
    if (nsp() == 0u) { return trail_in[j]; }
    let c = P.w * P.h;
    let own = sp_in[sp * c + j];
    if (P.cycle != 0u && nsp() >= 3u) {
        let nx = sp_in[((sp + 1u) % nsp()) * c + j];
        let pv = sp_in[((sp + nsp() - 1u) % nsp()) * c + j];
        return own + P.snext * nx + P.sprev * pv - P.avoid * (trail_in[j] - own - nx - pv);
    }
    return (1.0 + P.avoid) * own - P.avoid * trail_in[j];
}

// One cell, or with `sensor_r` the sum over the agar cells of the square
// around it, row by row as the CPU sums it (the centre decides the wall).
fn trail_at(i: u32, sp: u32) -> f32 {
    let r = sensor_r();
    if (r == 0u) { return seen(i, sp); }
    let x = i % P.w; let y = i / P.w;
    var sum = 0.0;
    for (var yy = y - min(y, r); yy < min(y + r + 1u, P.h); yy++) {
        for (var xx = x - min(x, r); xx < min(x + r + 1u, P.w); xx++) {
            let j = yy * P.w + xx;
            if (agar[j] != 0u) { sum += seen(j, sp); }
        }
    }
    return sum;
}

// How far upwind a sensor smells the crystals, in steps of wind
// (`sense_at`): 12 at the twist's 0.25 is about 3 of the Sprawler's steps.
// 24 also held the windy maps, the body farther off its food.
const WIND_LEAD: f32 = 12.0;

fn sense_at(x: f32, y: f32, a: f32, so: f32, sso: f32, sp: u32, gw: f32, sw: f32) -> f32 {
    let c = cos(a); let s = sin(a);
    let i = cell(x + c * so, y + s * so);
    if (i == NONE || agar[i] == 0u || deep_shut(i) || crater_shut(i)) { return -1.0e6; }
    // **The wind carries the crystals' scent** (2026-12-01, the thread
    // "Make every slime grow when left alone"; it pushed every step before,
    // and the Sprawler crept off its crystals and starved alone on every
    // windy map, `Reports/slime-grows-alone-2026-12-01/`): a sensor smells
    // the scent from `WIND_LEAD` steps' worth of wind upwind of where it
    // stands, so the body settles on its food's downwind side and leans,
    // but does not drift off it. Its trail stays where it lies: read
    // upwind too, the body streamed off downwind along its own trail
    // (run seed 1796057740, planet 2: off its home crystal by 1:00).
    let wx = -P.wind_x * WIND_LEAD; let wy = -P.wind_y * WIND_LEAD;
    // `sw` is 1, or more for a hungry walker (`hunger_scent`); x 1 is exact.
    var v = trail_at(i, sp) + sw * scent_at(x + c * sso + wx, y + s * sso + wy);
    // Grazing: fresh grass smells good (the CPU's `graze_weight`, the
    // walker's species' own with `per`).
    if (gw != 0.0) { v += gw * grass[i]; }
    // The alarm (`alarm_weight`): over 0 the mould swarms to a wound,
    // under 0 it flees one.
    // The scar beside it (`scar_weight`), summed with the alarm first as
    // the CPU's `sense` sums them.
    if (scars()) { v += P.alarm_w * alarm_at(i) + P.scar_w * scar_at(i); } else if (alarms()) { v += P.alarm_w * alarm_at(i); }
    // The crust (`crust_weight`), last as on the CPU.
    if (P.crust_w != 0.0) { v += P.crust_w * crust_of(i); }
    return v;
}

// Walker k's species: its own (`spec`'s low byte, which conversion
// changes), or the one plain field.
fn species_of(k: u32) -> u32 {
    if (nsp() == 0u) { return 0u; }
    return spec[k] & 0xFFu;
}

// Walker k's kind (`mix_share`): 1 for the second kind, fixed for its life
// and passed to its children.
fn kind_of(k: u32) -> u32 {
    if (!mixes()) { return 0u; }
    return (spec[k] >> 8u) & 1u;
}

// Whether walker k eats grass: everyone, but with species' own settings
// only a species that grazes, unless growth feeds on the grass (no
// crystals), as the CPU's `eats`.
fn eats(k: u32) -> bool {
    if (!per()) { return true; }
    return (growth() && !world(CRYSTALS)) || P.sets[species_of(k)].graze_w != 0.0;
}

// Whether walker k is still an explorer: younger than `explore` steps, or
// with `espread` its own share of them, from a draw on k alone (the CPU's
// `explores`).
fn explores(k: u32) -> bool {
    var n = f32(explore_of(species_of(k)));
    if (P.espread > 0.0) {
        let u = unit(keyed(P.s_size, 0u, k | 0x80000000u));
        n *= 1.0 + P.espread * (2.0 * u - 1.0);
    }
    return f32(age[k]) < n;
}

// v^e as the CPU's `powf` gives it at v = 0 (0, or 1 when e is 0); WGSL's
// `pow` leaves 0 undefined.
fn pow0(v: f32, e: f32) -> f32 {
    if (v <= 0.0) { return select(0.0, 1.0, e == 0.0); }
    return pow(v, e);
}

// A cut-off part panics (`BigParams::panic`, the CPU's `panic_haste` and
// `panic_target`): a walker whose news is older than the lag runs for the
// nearest unit of the squad within `panic_r2` (ties to the first), else
// for the nearest crystal with more than `PANIC_LEFT` of its charge left;
// whole cells, so both engines pick the same. For `wclock`'s lean (bits
// 25-31) after the lag runs out it steers there at `panic_creep` of its
// pace (the CPU clamps it above 0), then `panic` times as fast; a charge
// at a unit bolts only for `panic_dash` steps (0 always), then creeps again. (x, y, haste); (-1, -1, 0) when calm.
const PANIC_LEFT: f32 = 0.02;
// Whether `panic_to`'s goal is a unit (a panic charge or a surge), so the
// walker may go down the units' walking distance (S1).
var<private> goal_unit: bool;
fn panic_to(k: u32, here: u32) -> vec3<f32> {
    goal_unit = false;
    // A lump's member neither panics, raids, surges nor breaks away: past
    // its leash it runs back to the lump's centre (the CPU's `lump_leash`).
    let lb = lump_of(k);
    if (lb != 0u) {
        let f = lump_flinch(here);
        if (f.z > 0.0) { return f; }
        return lump_leash(lb - 1u, k);
    }
    // A still walker (`MIND_STILL`) neither breaks away, raids, panics nor
    // surges.
    if (mind_of(k, S.t) == MIND_STILL) { return vec3<f32>(-1.0, -1.0, 0.0); }
    // A condensed striker (`condense`) charges the nearest soldier,
    // wherever it is, at `cond` of its pace, down the units' walking
    // distance where there is one (`goal_unit`).
    if (condensed(k)) {
        let cx = i32(here % P.w);
        let cy = i32(here / P.w);
        var best = -1;
        var bx = 0;
        var by = 0;
        for (var u = 0u; u < P.nunits; u++) {
            let dx = i32(SQ.units[u].x) - cx;
            let dy = i32(SQ.units[u].y) - cy;
            let d2 = dx * dx + dy * dy;
            if (best < 0 || d2 < best) { best = d2; bx = i32(SQ.units[u].x); by = i32(SQ.units[u].y); }
        }
        if (best >= 0) {
            goal_unit = true;
            return vec3<f32>(f32(bx) + 0.5, f32(by) + 0.5, charge_haste());
        }
    }
    // A breakaway (`roam`) runs for its crystal at its own pace, and
    // does not panic.
    if (roaming(k)) {
        let c = piles[(dense_word(k) >> ROAM_SHIFT) & 63u].centre;
        return vec3<f32>(f32(c & 0xFFFFu) + 0.5, f32(c >> 16u) + 0.5, 1.0);
    }
    // The front: a marching walker runs for its hold ring round the
    // nearest unit, a lunging one for the unit itself.
    if (marching(k)) {
        let cx = i32(here % P.w);
        let cy = i32(here / P.w);
        var best = -1;
        var bx = 0;
        var by = 0;
        var bu = 0u;
        for (var u = 0u; u < P.nunits; u++) {
            let dx = i32(SQ.units[u].x) - cx;
            let dy = i32(SQ.units[u].y) - cy;
            let d2 = dx * dx + dy * dy;
            if (best < 0 || d2 < best) { best = d2; bx = i32(SQ.units[u].x); by = i32(SQ.units[u].y); bu = u; }
        }
        if (best >= 0) {
            goal_unit = true;
            if (lunging(k)) { return vec3<f32>(f32(bx) + 0.5, f32(by) + 0.5, P.lunge_haste); }
            if (P.mass_go > 0.0) {
                // Holding: for the point on its own bearing
                // `hold_margin` cells past the unit's sight.
                let ring = sqrt(f32(SQ.units[bu].sight2 & (PREY - 1u))) + P.hold_margin;
                let d = sqrt(f32(best));
                if (d > 0.5) {
                    let tx = f32(bx) + f32(cx - bx) * ring / d;
                    let ty = f32(by) + f32(cy - by) * ring / d;
                    return vec3<f32>(tx + 0.5, ty + 0.5, P.muster_haste);
                }
            }
            return vec3<f32>(f32(bx) + 0.5, f32(by) + 0.5, P.muster_haste);
        }
    }
    // A raider runs for the raid's target and does not panic.
    let raid = raid_to(k, here);
    if (raid.z > 0.0) { return raid; }
    // A walker that smells the squad, or has fresh news of it, charges.
    let prey = prey_charge_to(k, here);
    if (prey.z > 0.0) { return prey; }
    if (P.panic <= 0.0) { return surge_to(here); }
    let heard = atomicLoad(&news[k]);
    // The age of its news (S.t + 1 is never before it).
    let age = S.t + 1u - min(heard, S.t + 1u);
    let lag = P.wclock & 0xFFFFu;
    let lean = (P.wclock >> 25u) & 0x7Fu;
    var haste = 0.0;
    if (age > lag + lean) { haste = P.panic; } else if (age > lag) { haste = P.panic_creep; }
    if (haste <= 0.0) { return surge_to(here); }
    let cx = i32(here % P.w);
    let cy = i32(here / P.w);
    var best = -1;
    var bx = 0;
    var by = 0;
    for (var u = 0u; u < P.nunits; u++) {
        let dx = i32(SQ.units[u].x) - cx;
        let dy = i32(SQ.units[u].y) - cy;
        let d2 = dx * dx + dy * dy;
        if (u32(d2) <= P.panic_r2 && (best < 0 || d2 < best)) { best = d2; bx = i32(SQ.units[u].x); by = i32(SQ.units[u].y); }
    }
    goal_unit = best >= 0;
    // The charge gives up (`BigParams::panic_dash`): past the lean and the
    // dash, a walker charging a unit creeps on.
    if (best >= 0 && P.panic_dash > 0u && age > lag + lean + P.panic_dash) { haste = P.panic_creep; }
    if (best < 0 && world(CRYSTALS)) {
        for (var p = 0u; p < P.npiles; p++) {
            if (piles[p].left <= PANIC_LEFT) { continue; }
            let c = piles[p].centre;
            let px = i32(c & 0xFFFFu);
            let py = i32(c >> 16u);
            let d2 = (px - cx) * (px - cx) + (py - cy) * (py - cy);
            if (best < 0 || d2 < best) { best = d2; bx = px; by = py; }
        }
    }
    if (best < 0) { return vec3<f32>(-1.0, -1.0, 0.0); }
    return vec3<f32>(f32(bx) + 0.5, f32(by) + 0.5, haste);
}

// Lump b's centre (whole cells averaged in whole cells, + 0.5) and
// members from `lumpsum` as the step began; members 0 for none.
fn lump_centre(b: u32) -> vec3<f32> {
    let at = dense_base() + 4u + 3u * b;
    let n = atomicLoad(&news[at + 2u]);
    if (n == 0u) { return vec3<f32>(-1.0, -1.0, 0.0); }
    return vec3<f32>(f32(atomicLoad(&news[at]) / n) + 0.5, f32(atomicLoad(&news[at + 1u]) / n) + 0.5, f32(n));
}

// **A mini-boss's walkers flinch out of a hit** (`Settings::boss_flinch`,
// 2026-11-21, Direction's job from the Look lane's exit test 2: the
// wanderer showed no hurt but its members' drawn tint). A lump's member on
// a crater cell (an armoured member a shot hurt and left standing,
// `armoured`) while its countdown is above the `deep_wall` word's bits
// 3-15 (steps; 0x1FFF off) runs down the crater's slope: the crater is
// deepest at the hit and shallower to its rim (`scorch_cone`), so of the 8
// cells 2 out it heads for the lowest, 4 cells on, at `FLINCH_HASTE` of its
// pace. A hit bites a hole into the body where it landed, ringed by the
// members it pushed out, `crater_shut` keeps them out of it while it is
// fresh, and then the leash and the pull close it. (x, y, haste); (-1, -1,
// 0) when calm. Nine reads, for a member on a crater cell only. No CPU
// twin.
// Tried the same day: the whole crater (2 s) blew a wanderer of 87 into
// specks that never regrouped and it lived 4 s under fire against 1 s; the
// first half (the run's) dents it into a C and it lives about 1 s more.
const FLINCH_HASTE: f32 = 1.5;
fn lump_flinch(here: u32) -> vec3<f32> {
    let t = (P.deep_wall >> 3u) & 0x1FFFu;
    if (t == 0x1FFFu || here == NONE) { return vec3<f32>(-1.0, -1.0, 0.0); }
    let c = crater_at(here);
    // A shot's crater only, as `crater_shut`: in a blast's 20 s crater a
    // member flinched for 19 s.
    if (c <= f32(t) || c > P.crater) { return vec3<f32>(-1.0, -1.0, 0.0); }
    let x = i32(here % P.w);
    let y = i32(here / P.w);
    var best = c;
    var bd = vec2<i32>(0, 0);
    var ways = array<vec2<i32>, 8>(
        vec2<i32>(2, 0), vec2<i32>(1, 1), vec2<i32>(0, 2), vec2<i32>(-1, 1),
        vec2<i32>(-2, 0), vec2<i32>(-1, -1), vec2<i32>(0, -2), vec2<i32>(1, -1));
    for (var d = 0u; d < 8u; d++) {
        let o = ways[d];
        let nx = x + o.x;
        let ny = y + o.y;
        if (nx < 0 || ny < 0 || nx >= i32(P.w) || ny >= i32(P.h)) { continue; }
        let j = u32(ny) * P.w + u32(nx);
        if (agar[j] == 0u) { continue; }
        let v = crater_at(j);
        if (v < best) { best = v; bd = o; }
    }
    if (bd.x == 0 && bd.y == 0) { return vec3<f32>(-1.0, -1.0, 0.0); }
    return vec3<f32>(f32(x + 2 * bd.x) + 0.5, f32(y + 2 * bd.y) + 0.5, FLINCH_HASTE);
}

// A rope lump's nearest point to (x, y) (`Lump::ring` under 0): on the
// line from its aim to the cell in its `spin` word's bits.
fn rope_at(l: Lump, x: f32, y: f32) -> vec2<f32> {
    // Its far end as a whole number x + 4096 y (`big::rope_end`).
    let e = u32(max(l.spin, 0.0) + 0.5);
    let ax = f32(l.aim & 0xFFFFu) + 0.5; let ay = f32(l.aim >> 16u) + 0.5;
    let ex = f32(e % 4096u) + 0.5; let ey = f32(e / 4096u) + 0.5;
    let vx = ex - ax; let vy = ey - ay;
    let t = clamp(((x - ax) * vx + (y - ay) * vy) / max(vx * vx + vy * vy, 1.0e-3), 0.0, 1.0);
    return vec2<f32>(ax + t * vx, ay + t * vy);
}

// Where lump b's member k runs: its centre, at its own pace, once farther
// than the leash (`Lump::leash_k` x members, squared); else calm.
fn lump_leash(b: u32, k: u32) -> vec3<f32> {
    let lk = P.lumps[b].lk;
    let c = lump_centre(b);
    if (c.z <= 0.0) { return vec3<f32>(-1.0, -1.0, 0.0); }
    let wk = walkers[k];
    // A rope (`Lump::ring` under 0, a Siphon's tendril, 12-02 evening):
    // farther than -ring from its line, it runs back to the line's nearest
    // point. The look thread asked for one thin rope from body to pump; a
    // ring round the pump left the tendril a separate blob there.
    if (P.lumps[b].ring < 0.0) {
        let q = rope_at(P.lumps[b], wk.x, wk.y);
        let rx = wk.x - q.x; let ry = wk.y - q.y;
        if (rx * rx + ry * ry > P.lumps[b].ring * P.lumps[b].ring) { return vec3<f32>(q.x, q.y, 1.0); }
        return vec3<f32>(-1.0, -1.0, 0.0);
    }
    // A ring (`Lump::ring`): out from the aim inside it, back past its band.
    let ring = P.lumps[b].ring;
    if (ring > 0.0) {
        let aim = P.lumps[b].aim;
        let ax = f32(aim & 0xFFFFu) + 0.5; let ay = f32(aim >> 16u) + 0.5;
        let rx = wk.x - ax; let ry = wk.y - ay;
        let d2 = rx * rx + ry * ry; let r2 = ring * ring;
        if (d2 < r2) { return vec3<f32>(wk.x + rx, wk.y + ry, 1.0); }
        if (lk > 0.0 && d2 > r2 + lk * c.z) { return vec3<f32>(ax, ay, 1.0); }
        return vec3<f32>(-1.0, -1.0, 0.0);
    }
    if (lk <= 0.0) { return vec3<f32>(-1.0, -1.0, 0.0); }
    let dx = wk.x - c.x; let dy = wk.y - c.y;
    var lim = lk * c.z;
    // A turning lump's leash is a star (`PIN_STAR`): out to 1 + PIN_STAR of
    // its disc along each arm, in to 1 - PIN_STAR between them, scaled to
    // hold the disc's area. The arms' lean alone (11-20 to 12-02) gathered
    // a clenched disc only to dappled patches: the look thread's film of
    // the Roller (12-02 17:02Z) had no spoke anywhere, and the owner saw
    // no arms (15:43Z). Between the arms a member past the star runs back
    // to the centre, and the lean takes it on into an arm.
    let spin = P.lumps[b].spin;
    if (spin != 0.0) {
        let r = sqrt(dx * dx + dy * dy);
        let ph = PIN_ARMS * (spin * f32(S.t) - atan2(dy, dx) + PIN_TWIST * r);
        let g = 1.0 + PIN_STAR * cos(ph);
        lim = lim * PIN_REACH * PIN_REACH * g * g / (1.0 + 0.5 * PIN_STAR * PIN_STAR);
        if (dx * dx + dy * dy > lim) { return vec3<f32>(c.x, c.y, 1.0); }
        // Off its arm (more than `PIN_ARM` cells to the side of the
        // nearest's middle), past the hub: it runs across to the arm at
        // its own distance out, as a ring's member runs to its band.
        let off = ph - TAU * round(ph / TAU);
        let a = atan2(dy, dx) + off / PIN_ARMS;
        let disc = sqrt(lk * c.z);
        if (r > PIN_HUB * disc && abs(off) / PIN_ARMS * r > max(PIN_ARM * disc, 2.0)) {
            return vec3<f32>(c.x + r * cos(a), c.y + r * sin(a), 1.0);
        }
        return vec3<f32>(-1.0, -1.0, 0.0);
    }
    if (dx * dx + dy * dy > lim) { return vec3<f32>(c.x, c.y, 1.0); }
    return vec3<f32>(-1.0, -1.0, 0.0);
}

// The body surges (`BigParams::surge_every`, the CPU's `surge_haste` and
// `nearest_threat`): on one clock for the dish, the first a whole period
// in, or once from the step the game sets (`surge_at`, when the slime has
// eaten enough), a calm walker (not panicking, not breaking away) within
// `panic_r2` of a unit runs for the nearest (ties to the first), at
// `panic_creep` of its pace for the lean's steps, then at `surge_haste`
// for the lunge's. (x, y, haste); (-1, -1, 0) when calm. The units are
// searched only while a surge runs.
fn surge_to(here: u32) -> vec3<f32> {
    let t = S.t + 1u;
    // The game's surge (`surge_at`) or the clock's, the first a whole
    // period in, as the CPU's `surge_haste`.
    var started = P.surge_every;
    if (P.surge_at > 0u) { started = P.surge_at; }
    if (P.surge_every == 0u || t < started) { return vec3<f32>(-1.0, -1.0, 0.0); }
    var ph = t % P.surge_every;
    if (P.surge_at > 0u) { ph = t - P.surge_at; }
    let lean = P.surge_ld & 0xFFFFu;
    let dash = P.surge_ld >> 16u;
    var haste = 0.0;
    if (ph < lean) { haste = P.panic_creep; } else if (ph - lean < dash) { haste = P.surge_haste; }
    if (haste <= 0.0) { return vec3<f32>(-1.0, -1.0, 0.0); }
    let cx = i32(here % P.w);
    let cy = i32(here / P.w);
    var best = -1;
    var bx = 0;
    var by = 0;
    for (var u = 0u; u < P.nunits; u++) {
        let dx = i32(SQ.units[u].x) - cx;
        let dy = i32(SQ.units[u].y) - cy;
        let d2 = dx * dx + dy * dy;
        if (u32(d2) <= P.panic_r2 && (best < 0 || d2 < best)) { best = d2; bx = i32(SQ.units[u].x); by = i32(SQ.units[u].y); }
    }
    if (best < 0) { return vec3<f32>(-1.0, -1.0, 0.0); }
    goal_unit = true;
    return vec3<f32>(f32(bx) + 0.5, f32(by) + 0.5, haste);
}

// **The slime charges what it smells** (2026-11-29, the owner, 07:14Z:
// "I didn't really feel like it made a huge difference when some slime
// smelled me. so if it doesn't signficantly impact the slime behavior then
// it is pointless"; `Settings::prey_charge`, the `prey` switch). The
// trail's lean alone swapped one nudge for another of the same weight
// pointing the same way as the hunt's map, and 144 games changed no win
// (`Reports/smell-experiment-2026-11-28/`). Now smelling changes how the
// slime moves: a walker standing on the trail (over `prey_floor`) bolts for
// the nearest soldier within `prey_reach2` at `prey_charge` of its pace,
// down the units' walking distance as a surge does (`goal_unit`); a walker
// whose slime has heard the news fresher than `prey_fresh` (its age and
// its hops through the body together, so about that many cells of slime
// from where it was smelled) answers at `prey_rally`, if its draw is under
// `prey_share`. The trail is eaten where the charge runs over it, and the
// news ages a step a hop, so the charge ends where the smell does.
// (x, y, haste); (-1, -1, 0) when not. No CPU twin.
fn prey_charge_to(k: u32, here: u32) -> vec3<f32> {
    var haste = 0.0;
    if (P.prey_charge > 0.0 && P.prey_keep > 0.0 && prey_at(here) > P.prey_floor) {
        haste = P.prey_charge;
    } else if (P.prey_rally > 0.0 && P.news_mem > 0.0) {
        let v = news_at(here);
        if (v > 0.0 && f32(S.t) + 1.0 - v <= P.prey_fresh && unit(keyed(P.s_raid ^ 0x5052u, 0u, k)) < P.prey_share) { haste = P.prey_rally; }
    }
    if (haste <= 0.0) { return vec3<f32>(-1.0, -1.0, 0.0); }
    let cx = i32(here % P.w);
    let cy = i32(here / P.w);
    var best = -1;
    var bx = 0;
    var by = 0;
    for (var u = 0u; u < P.nunits; u++) {
        // A unit that leaves no trail (a building, a masked soldier) is
        // not what the slime smelled.
        if ((SQ.units[u].sight2 & PREY) == 0u) { continue; }
        let dx = i32(SQ.units[u].x) - cx;
        let dy = i32(SQ.units[u].y) - cy;
        let d2 = dx * dx + dy * dy;
        if (u32(d2) <= P.prey_reach2 && (best < 0 || d2 < best)) { best = d2; bx = i32(SQ.units[u].x); by = i32(SQ.units[u].y); }
    }
    if (best < 0) { return vec3<f32>(-1.0, -1.0, 0.0); }
    goal_unit = true;
    return vec3<f32>(f32(bx) + 0.5, f32(by) + 0.5, haste);
}

// A raid (`BigParams::raid_at`, the CPU's `raid_haste` and `raid_of`):
// from the raid's first step, through its lean at `panic_creep` and its run
// at `raid_haste`, a walker within the reach of the target (whole cells)
// that is not breaking away and whose draw keyed on the first step is under
// the share runs for the target. (x, y, haste); (-1, -1, 0) when not.
fn raid_to(k: u32, here: u32) -> vec3<f32> {
    let t = S.t + 1u;
    if (P.raid_at == 0u || t < P.raid_at || roaming(k) || lump_of(k) != 0u) { return vec3<f32>(-1.0, -1.0, 0.0); }
    let ph = t - P.raid_at;
    let lean = P.raid_ld & 0xFFFFu;
    let run = P.raid_ld >> 16u;
    var haste = 0.0;
    if (ph < lean) { haste = P.panic_creep; } else if (ph - lean < run) { haste = P.raid_haste; }
    if (haste <= 0.0) { return vec3<f32>(-1.0, -1.0, 0.0); }
    let dx = i32(here % P.w) - i32(P.raid_to & 0xFFFFu);
    let dy = i32(here / P.w) - i32(P.raid_to >> 16u);
    if (u32(dx * dx + dy * dy) > P.raid_r2) { return vec3<f32>(-1.0, -1.0, 0.0); }
    if (unit(keyed(P.s_raid, P.raid_at, k)) >= P.raid_share) { return vec3<f32>(-1.0, -1.0, 0.0); }
    return vec3<f32>(f32(P.raid_to & 0xFFFFu) + 0.5, f32(P.raid_to >> 16u) + 0.5, haste);
}

// A raid's walking distance to its target at cell `i` (`BigDish::
// raid_field`, 11-15), after the dense cells in `news`.
// Kept on blocks of `RAID_BLOCK` fine cells a side (big.rs's).
const RAID_BLOCK: u32 = 2u;
fn raid_dist(i: u32) -> u32 {
    let bw = (P.w + RAID_BLOCK - 1u) / RAID_BLOCK;
    let q = ((i / P.w) / RAID_BLOCK) * bw + (i % P.w) / RAID_BLOCK;
    return atomicLoad(&news[dense_base() + DENSE_HEAD + P.n + P.w * P.h + q]);
}
// The units' walking distance at cell `i` (`BigDish::units_field`, S1),
// in the word a cell after the slot words: each block's distance + 1, 0
// (none reaches, or no field) read as none.
fn units_dist(i: u32) -> u32 {
    let bw = (P.w + RAID_BLOCK - 1u) / RAID_BLOCK;
    let q = ((i / P.w) / RAID_BLOCK) * bw + (i % P.w) / RAID_BLOCK;
    let v = atomicLoad(&news[dense_base() + DENSE_HEAD + P.n + q]);
    if (v == 0u) { return 0xFFFFFFFFu; }
    return v - 1u;
}
// The far smell's walking distance at cell `i` (`BigDish::food_field`,
// S2): after the units' blocks in the same region, the same words, the
// distance + 1 in the low 24 bits; the top byte is the block's source
// (`food_src`, 2026-12-04).
fn food_word(i: u32) -> u32 {
    let bw = (P.w + RAID_BLOCK - 1u) / RAID_BLOCK;
    let nb = bw * ((P.h + RAID_BLOCK - 1u) / RAID_BLOCK);
    let q = ((i / P.w) / RAID_BLOCK) * bw + (i % P.w) / RAID_BLOCK;
    return atomicLoad(&news[dense_base() + DENSE_HEAD + P.n + nb + q]);
}
fn food_dist(i: u32) -> u32 {
    let v = food_word(i) & 0x00FFFFFFu;
    if (v == 0u) { return 0xFFFFFFFFu; }
    return v - 1u;
}
// **A lost crystal smells again slowly** (2026-12-04, the owner's pick:
// silent 20 s, then up to full over 40 s; `Rules::far_quiet`, `far_ramp`).
// The gain of the crystal whose far smell reaches cell `i`'s block (its
// source + 1 in the word's top byte, `World::set_far_field`; 0 a pump, a
// soldier or none): 1 - its pile's `quiet`. A walker turns to its highest
// sensor (an argmax), so the far smell's lean is a gate, not a speed: once
// its gap between sensors beats the other fields' there, the walker goes
// at full pace, and on open ground any weight over 0 does. A remnant that
// came back to a cleared crystal in 5 s comes back in about quiet +
// ramp x w*/w + travel, 27-36 s (w* the weight that beats its local
// contrast; measured 35 s with the clock held through the clearing, 30 s
// after the let-go with it running). The gain must be exactly 0 to hold
// the first walker; the ramp meters how many follow. Dimming the crystal's
// own scent instead moves its edge only with the log of its strength
// (`Reports/smell-return-2026-12-04/`, the 12-04 review and
// `ideas-from-the-maths.md`).
fn far_gain(i: u32) -> f32 {
    let s = food_word(i) >> 24u;
    if (s == 0u || s > min(P.npiles, 64u)) { return 1.0; }
    return clamp(1.0 - piles[s - 1u].quiet, 0.0, 1.0);
}
// **The lure's field** (2026-11-18, the Enemy lane, from the lab's
// steering prototype, Reports/lab-steering-2026-11-17): the walking
// distance to the nearest lure the player has standing, out to the lure's
// reach, after the far smell's blocks in the same region and in the same
// words (a block's distance + 1; 0 where no lure reaches, or with none).
// The game writes it once a game second (`Engine::write_lure_field`). It
// has no CPU twin (the owner's card, 11-17 19:21Z), and the region's
// fourth quarter is still free.
fn lure_dist(i: u32) -> u32 {
    let bw = (P.w + RAID_BLOCK - 1u) / RAID_BLOCK;
    let nb = bw * ((P.h + RAID_BLOCK - 1u) / RAID_BLOCK);
    let q = ((i / P.w) / RAID_BLOCK) * bw + (i % P.w) / RAID_BLOCK;
    let v = atomicLoad(&news[dense_base() + DENSE_HEAD + P.n + 2u * nb + q]);
    if (v == 0u) { return 0xFFFFFFFFu; }
    return v - 1u;
}
// **The slime's wave field** (2026-11-20, `Game::time_waves`): a slime
// losing walkers fast pulls back to two or three points out of the guns'
// reach round the squad, masses there, and then comes in from all of them
// at once. The field is the walking distance to the wave's points (the
// gathering points, then the soldiers), in the raid's region after the
// raid's own blocks, in the lure's words. Written once a game second
// (`Engine::write_wave_field`); no CPU twin.
fn wave_dist(i: u32) -> u32 {
    let bw = (P.w + RAID_BLOCK - 1u) / RAID_BLOCK;
    let nb = bw * ((P.h + RAID_BLOCK - 1u) / RAID_BLOCK);
    let q = ((i / P.w) / RAID_BLOCK) * bw + (i % P.w) / RAID_BLOCK;
    let v = atomicLoad(&news[dense_base() + DENSE_HEAD + P.n + P.w * P.h + nb + q]);
    if (v == 0u) { return 0xFFFFFFFFu; }
    return v - 1u;
}
fn wave_near(x: f32, y: f32, a: f32, so: f32, dh: u32) -> f32 {
    let i = cell(x + cos(a) * so, y + sin(a) * so);
    if (i == NONE) { return 0.0; }
    let d = wave_dist(i);
    if (d == 0xFFFFFFFFu) { return 0.0; }
    return f32(dh) - f32(d);
}
// **The hunt** (2026-11-26, the Lab; `Game::time_hunt`): the squad's
// trail. Each block holds the walking distance to the nearest place a
// soldier stood in the last seconds, that place's age added as distance
// (`Rules::hunt_lag` cells a second), out to `Rules::hunt_reach`. Down it
// a walker goes to the squad's path and then along it to where the squad
// is now; a path older than the reach allows has run cold and pulls
// nothing. In the raid's region's fourth quarter (after the raid's
// blocks, the wave's and the condensed band's); no CPU twin.
fn hunt_dist(i: u32) -> u32 {
    let bw = (P.w + RAID_BLOCK - 1u) / RAID_BLOCK;
    let nb = bw * ((P.h + RAID_BLOCK - 1u) / RAID_BLOCK);
    let q = ((i / P.w) / RAID_BLOCK) * bw + (i % P.w) / RAID_BLOCK;
    let v = atomicLoad(&news[dense_base() + DENSE_HEAD + P.n + P.w * P.h + 3u * nb + q]);
    if (v == 0u) { return 0xFFFFFFFFu; }
    return v - 1u;
}
fn hunt_near(x: f32, y: f32, a: f32, so: f32, dh: u32) -> f32 {
    let i = cell(x + cos(a) * so, y + sin(a) * so);
    if (i == NONE) { return 0.0; }
    let d = hunt_dist(i);
    if (d == 0xFFFFFFFFu) { return 0.0; }
    return f32(dh) - f32(d);
}
// **The prey trail** (2026-11-28, the scent thread's experiment;
// `Settings::prey_life`): the germ fields' fourth block, which soldiers
// stamp (`prey_stamp`) and which keeps, spreads and is eaten in the trail
// pass. The lean at a sensor: `prey_lambda` fine cells for each step of
// the field's log from here to there, at most the sensor's reach either
// way (the hunt's lean, `hunt_near`, is a walking distance's change over
// the same reach); a sensor past the trail reads the floor.
fn prey_at(i: u32) -> f32 {
    return germ_in[3u * P.w * P.h + i];
}
fn prey_near(x: f32, y: f32, a: f32, so: f32, lh: f32) -> f32 {
    let i = cell(x + cos(a) * so, y + sin(a) * so);
    if (i == NONE) { return 0.0; }
    let lp = log(max(prey_at(i), 0.01 * P.prey_floor));
    return clamp(P.prey_lambda * (lp - lh), -so, so);
}
// The body's news of the squad (the germ fields' fifth block; the trail
// pass): the step it was heard less its hops, 0 for none. The lean at a
// sensor: the hops nearer the news it is there, at most the sensor's
// reach either way, as the hunt's walking distance; a sensor on a cell
// with no news (no slime there) tells nothing.
fn news_at(i: u32) -> f32 {
    return germ_in[4u * P.w * P.h + i];
}
fn news_near(x: f32, y: f32, a: f32, so: f32, vh: f32) -> f32 {
    let i = cell(x + cos(a) * so, y + sin(a) * so);
    if (i == NONE) { return 0.0; }
    let v = news_at(i);
    if (v <= 0.0) { return 0.0; }
    return clamp(v - vh, -so, so);
}
// **The heartbeat** (2026-11-20, `Game::time_heart`): real slime mould
// pulses, its cytoplasm streaming out and back every minute or two in
// waves that run through the whole body. Here a beat runs outward from the
// slime's heart (its home crystal while it holds it, else its crystal with
// the most slime) every period: the phase at a walker falls with its
// distance from the heart, so each beat is a ring moving out through the
// body. On the beat a calm walker leans away from the heart and steps up
// to `HEART_HASTE` faster, so the edge swells toward whatever is round it;
// between beats it leans back. The unit vector from the heart and the beat
// (-1 to 1) at (x, y), or zeros with no heart.
const HEART_HASTE: f32 = 0.6;
fn heart_beat(x: f32, y: f32, t: u32) -> vec3<f32> {
    let per = P.heart_clock & 0xFFFFu;
    let len = f32(P.heart_clock >> 16u);
    if (per == 0u || len <= 0.0) { return vec3<f32>(0.0, 0.0, 0.0); }
    let dx = x - P.heart_x;
    let dy = y - P.heart_y;
    let d = max(sqrt(dx * dx + dy * dy), 1.0e-3);
    let s = sin(TAU * (f32(t % per) / f32(per) - d / len));
    return vec3<f32>(dx / d, dy / d, s);
}
// The lure at a sensor: how much nearer the lure its block is than the
// walker's own (`dh`). A block the field does not reach (rock, a wall, or
// past the lure's reach) reads no lean either way, as in the lab's rig
// whose weights this rule keeps: it is not the far smell's `FAR_WALL`
// penalty, so a walker at the field's rim is not pushed back in.
fn lure_near(x: f32, y: f32, a: f32, so: f32, dh: u32) -> f32 {
    let i = cell(x + cos(a) * so, y + sin(a) * so);
    if (i == NONE) { return 0.0; }
    let d = lure_dist(i);
    if (d == 0xFFFFFFFFu) { return 0.0; }
    return f32(dh) - f32(d);
}
fn food_at_sensor(x: f32, y: f32, a: f32, so: f32) -> f32 {
    let i = cell(x + cos(a) * so, y + sin(a) * so);
    if (i == NONE || agar[i] == 0u) { return -1.0e6; }
    return -f32(food_dist(i));
}
// A hungry walker's far smell at a sensor (the CPU's `near`): how much
// nearer its block is than the walker's own (`dh`), a block none reaches
// read as `FAR_WALL` farther.
const FAR_HUNGER: f32 = 0.5;
// The far smell's weight for a walker however fed, with the ceiling on
// (`sense`; until 2026-11-30 a walker under `FAR_HUNGER` read none).
const FAR_CALM: f32 = 0.3;
// How near a free crystal (sensor reaches of walking distance to its
// centre, the far smell's field) the Sprawler's shuttle lets a fed walker
// read its scent as any walker does (`sense`, 2026-11-30).
const SHUTTLE_FREE: f32 = 4.0;
const FAR_WALL: u32 = 16u;
fn far_near(x: f32, y: f32, a: f32, so: f32, dh: u32) -> f32 {
    let i = cell(x + cos(a) * so, y + sin(a) * so);
    if (i == NONE) { return 0.0; }
    return f32(dh) - f32(min(food_dist(i), dh + FAR_WALL));
}
fn units_at_sensor(x: f32, y: f32, a: f32, so: f32) -> f32 {
    let i = cell(x + cos(a) * so, y + sin(a) * so);
    if (i == NONE || agar[i] == 0u) { return -1.0e6; }
    return -f32(units_dist(i));
}
// A raider's sensor down that distance (the CPU's `by_field`): the least
// distance reads highest; a wall is still a wall.
fn raid_at_sensor(x: f32, y: f32, a: f32, so: f32) -> f32 {
    let i = cell(x + cos(a) * so, y + sin(a) * so);
    if (i == NONE || agar[i] == 0u) { return -1.0e6; }
    return -f32(raid_dist(i));
}

// A panicking walker's sensor: how far heading `a` points toward the
// target `g`; a wall is still a wall.
fn panic_at(x: f32, y: f32, a: f32, so: f32, g: vec3<f32>) -> f32 {
    let c = cos(a); let s = sin(a);
    let i = cell(x + c * so, y + s * so);
    if (i == NONE || agar[i] == 0u || deep_shut(i) || crater_shut(i)) { return -1.0e6; }
    return c * (g.x - x) + s * (g.y - y);
}

@compute @workgroup_size(256)
fn sense(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !lives(k)) { return; }
    let t = S.t;
    if (P.lump_on != 0u || P.cond > 0.0 || springs() || specks_on()) { hold_dense(k); }
    hold_mind(k);
    let wk = walkers[k];
    var h = wk.z;
    let here = cell(wk.x, wk.y);
    // Infect reaches every living walker, as the CPU's `infect` before the
    // tick, whatever its life state.
    if (P.sick_steps > 0u && P.infect != 0u) {
        let dx = wk.x - P.ix; let dy = wk.y - P.iy;
        if (dx * dx + dy * dy <= P.ir * P.ir) { sick[k] = P.sick_steps + P.immune; }
    }
    // The life cycle, before anything else the walker does, as the CPU's
    // move loop: spores, the dormant and the dead do not sense or move
    // (`fate` and `fly` take them); an ordinary walker with its timer at 0
    // may fruit (scent over `spore_scent`, plus `spore_burst` over
    // `spore_alarm` of alarm) or else fall dormant (under `wake_scent` and
    // `wake_alarm`), from the fields as the pass began, and then neither
    // senses nor moves this tick.
    if (cycles()) {
        let w = spec[k];
        if (((w >> 9u) & 3u) != L_WALKER) { icell[k] = NONE; return; }
        // Setting, before fruiting or dozing (the CPU's `set_step`).
        if (set_step(k, here)) { icell[k] = NONE; return; }
        if ((w >> 16u) == 0u) {
            let al = alarm_at(here);
            let sc = scent_at(wk.x, wk.y);
            var ch = 0.0;
            if (sc > P.spore_scent) { ch = P.spore_rate; }
            if (P.spore_burst > 0.0 && al > P.spore_alarm) { ch += P.spore_burst; }
            // A lump's member never fruits (11-24, planet 5's Sporer): a
            // spore is not `ordinary`, so `lumpsum` stopped counting it, and
            // a shot's alarm burst a heart into spores that read as cut
            // down. Engine's snipe batches (y1, GTX 1070): 8 soldiers broke
            // planet 5's heart in about 40 s whatever its armour (12 or 15)
            // or size (2,250 or 3,000). The heart holds; the body bursts.
            if (lump_of(k) != 0u) { ch = 0.0; }
            if (ch > 0.0 && unit(keyed(P.s_fruit, t, k)) < ch) {
                spec[k] = w | FRUIT;
                icell[k] = NONE;
                return;
            }
            // A lump's member never dozes (11-24, planet 8's Dozer): a
            // dormant walker is not `ordinary`, so `lumpsum` stopped
            // counting it and a heart whose members fell asleep read as cut
            // down. Engine's batch v (the Dozer at 1.4 times its size, the
            // squad standing off) had the origin break on its own at 140 to
            // 216 s with no walker killed, four maps of six. The heart
            // stays awake; the body round it still sleeps.
            if (P.sleep_rate > 0.0 && lump_of(k) == 0u && sc < P.wake_scent && al < P.wake_alarm && unit(keyed(P.s_sleep, t, k)) < P.sleep_rate) {
                spec[k] = w | DOZE;
                icell[k] = NONE;
                return;
            }
        }
    }
    else if (set_step(k, here)) { icell[k] = NONE; return; }
    // The CPU's `move_walkers` order: the walker's size, trail-set settings
    // from the trail where it stands, then catching and the sick walker's
    // changes.
    let sp = species_of(k);
    var so = P.so; var sa = P.sa; var ra = P.ra; var st = P.st; var sso = P.sso;
    if (per()) {
        let t = P.sets[sp];
        so = t.so; sa = t.sa; ra = t.ra; st = t.st; sso = t.sso;
    }
    // The second kind (`mix_*`), before the size as on the CPU. Its scent
    // reach stays: `mix_reach` does not make a walker smell farther.
    if (kind_of(k) == 1u) { so *= P.mreach; sa *= P.mangle; ra *= P.mturn; st *= P.mstep; }
    if (size_sp() > 0.0) {
        let sc = exp2(size_sp() * (2.0 * unit(keyed(P.s_size, 0u, k)) - 1.0));
        so *= sc; st *= sc;
    }
    var ex = false;
    if (explore() > 0u) { ex = explores(k); }
    // Wet ground and rubble: a shorter step (`wet_step`), where the CPU
    // takes it, after the size and before the trail-set settings.
    if (world(WETS) && (ground[here] & WET) != 0u) { st *= P.wet_step; }
    // Deep water: x `deep_step` more, after the wet step as on the CPU.
    if (soil(here) == SOIL_DEEP) { st *= P.deep_step; }
    // Fast ground (`crust_fast`): never past 1.5 cells by the crust
    // (`CRUST_STEP_CAP`).
    if (P.crust_fast > 0.0) { st = min(st * (1.0 + P.crust_fast * crust_of(here)), max(st, 1.5)); }
    // The step a full tube gives (`st_tube`, 12-11, the slow front): with
    // `fresh_near` on, an attacking walker (scared: marching, lunging,
    // surging, a striker; or in a raid lump) and any walker near the squad
    // keep it on fresh ground (below), so the slow front is the foragers'
    // spread over the map, not the fight.
    var st_tube = st;
    if (P.ss > 0.0) {
        let v = min(trail_in[here] * P.ss, 1.0);
        so = so + P.om_a * pow0(v, P.om_e);
        sa = sa + P.am_a * pow0(v, P.am_e);
        ra = ra + P.tm_a * pow0(v, P.tm_e);
        st_tube = max(st + P.sm_a, 0.0);
        st = max(st + P.sm_a * pow0(v, P.sm_e), 0.0);
    }
    if (P.sick_steps > 0u) {
        // (Infect was applied above.)
        var c = sick[k];
        if (c == 0u && germ_in[here] > P.catch_at) { c = P.sick_steps + P.immune; }
        sick[k] = c;
        if (c > P.immune) { st *= P.sick_speed; st_tube *= P.sick_speed; so *= P.sick_reach; ra *= P.sick_turn; }
    }
    // A Mind status (`mind_of`): it changes the readings and the turn
    // below, whatever made them, so it reaches panicking, surging and
    // raiding walkers too.
    let mk = mind_of(k, t);
    let gw = graze_of(sp);
    // Hunger (`hunger_scent`, the CPU's `hunger`): 1 - energy / `hunger_at`,
    // floored at 0, from the energy as the tick began.
    var sw = 1.0;
    if (growth() && P.hscent > 0.0 && P.hat > 0.0) { sw = 1.0 + P.hscent * max(1.0 - energy[k] / P.hat, 0.0); }
    // The Sprawler's threads, the shuttle (`thread_shuttle` W, fed share F
    // in `thread_lanes` bits 10-13): a walker fed past F of its birth
    // energy reads the crystals' scent x -W, so it walks out from its
    // crystal along the trail and back up the scent once hungry, two-way
    // traffic that lays the ridges the lanes gather on (the Lab, 11-24: the
    // shuttle alone left the body packed, lanes alone made one lump).
    // The Lab feared fed walkers leave a crystal's middle bare and cut the
    // slime's ceiling (`ceiling.rs`, its covered crystal cells): the
    // shuttle alone changes the cover by under 3% (test world, seeds 5-6,
    // 10-60 s); it is the lanes that cut it, by packing walkers into fewer
    // cells. Tried and reverted (11-24): no shuttle on a crystal cell (no
    // change), and no lane step into or out of one (cover fell further,
    // 471 to 332 cells, as the walkers stacked off the crystal instead).
    // On planet 2 the slime holds as many crystals and its ceiling is the
    // same with the threads on (27,691 both ways to 150 s, run seed 1).
    // **Not off a crystal it does not hold** (2026-11-30, the behaviour
    // plan's review): by 10:00 alone on the owner's planet 2, 79% of the
    // Sprawler was fed past F and read every crystal's scent backwards, so
    // it walked off the free crystals too; with the shuttle off it held 5
    // crystals and 63% of the charge at 5:00 against 2 and 34% (run
    // 1796057728:2h, one seed; 150 s, above, was too short to see it).
    // Within `SHUTTLE_FREE` sensor reaches of a free crystal (the far
    // smell's sources, `Game::far_sources`) a fed walker reads the scent
    // as any walker does; the threads still run between held crystals.
    let free_near = P.far > 0.0 && world(CEIL) && food_dist(here) <= u32(SHUTTLE_FREE * so);
    // **Only a packed walker shuttles out** (2026-12-05, the owner: "the
    // sprawler seems to spend most of its time off its crystals and seems
    // to starve itsself"): under springs the fed line is `SPRING_FED` 0.3,
    // which every walker drinking on a crystal is over, so at landing the
    // whole body read the scent backwards and left its crystal in 10-20 s
    // (his planet 2: 451 covered cells at 0:10, 8 at 1:00) and, sized by
    // food, starved. Now only a walker with every cell round it full
    // (`packed`) walks out: the overflow of a full crystal still lays the
    // spokes; the rest eat. Alone on his map, 5:00: 20,287 walkers against
    // 11,240, mean crystal cover 311 cells against 136. Tried and dropped:
    // a smell leash (shuttle only where the scent is at least 3), which left
    // the crystal as fast (Reports/sprawler-shuttle-2026-12-05).
    if (P.thread_shuttle > 0.0 && growth() && !free_near && energy[k] >= f32((P.thread_lanes >> 10u) & 15u) / 10.0 * P.birth_at && packed(here)) { sw = -P.thread_shuttle; }
    // A cut-off walker panics: its sensors read only the way to its
    // target, and its step is `panic` times as long (the CPU's order:
    // after the sick walker's changes).
    let goal = panic_to(k, here);
    let scared = goal.x >= 0.0;
    let lb = lump_of(k);
    // **The slow front** (`fresh_near`, 2026-12-11, the Slime fights lane,
    // for the owner's "the slime still gets to every crystal almost
    // immediately"): with the fresh-ground step low (`step`, `step_by`,
    // `trail_scale`, the tier's keys), foragers spread over the map slowly,
    // and every walker within `fresh_near` dish cells of a smelling soldier
    // keeps the tube's step, as attackers do. Lab #1313, 16-32 maps a batch:
    // the slow front alone (no reach round the squad) cut soldiers lost
    // 123 to 19-21, as the slime crawled onto the squad. A loop over the
    // units, as the march's in `panic_to`: every thread reads the same unit,
    // so its reads are shared. Shape E's fast tubes (`fresh_near` 0) stay
    // as they were.
    var near_sq = false;
    if (P.ss > 0.0 && P.fresh_near > 0.0 && !scared && lb == 0u) {
        let hx = f32(here % P.w); let hy = f32(here / P.w);
        for (var u = 0u; u < P.nunits; u++) {
            if (SQ.units[u].smell <= 0.0) { continue; }
            let dx = f32(SQ.units[u].x) - hx; let dy = f32(SQ.units[u].y) - hy;
            if (dx * dx + dy * dy < P.fresh_near * P.fresh_near) { near_sq = true; break; }
        }
    }
    if (P.ss > 0.0 && P.fresh_near > 0.0 && (scared || lb != 0u || near_sq)) { st = st_tube; }
    if (scared) { st *= goal.z; }
    // A lump's members keep its pace (`Lump::haste`; the leash's run is at
    // 1 above).
    if (lb != 0u && P.lumps[lb - 1u].haste > 0.0) { st *= P.lumps[lb - 1u].haste; }
    // A level's pace (`GRADE_BITS`, `P.grades` bits 8-15).
    if (lb == 0u && ((P.grades >> 8u) & 255u) != 0u) { st *= 1.0 + f32((P.grades >> 8u) & 255u) / 256.0 * f32(grade_of(k)); }
    // **The heartbeat** (`heart_beat`): a calm walker's pace swells as the
    // beat passes outward through it.
    var beat = vec3<f32>(0.0, 0.0, 0.0);
    if (P.heart > 0.0 && lb == 0u && !scared) {
        beat = heart_beat(wk.x, wk.y, t);
        st *= 1.0 + HEART_HASTE * max(beat.z, 0.0);
    }
    // The way down the land here (`downhill_at`), for the lean and the
    // pace below; none on a flat map (both weights 0).
    var down = vec2<f32>(0.0, 0.0);
    if (P.downhill > 0.0 || P.downhill_pace > 0.0) { down = downhill_at(wk.x, wk.y, here); }
    var f: f32; var fl: f32; var fr: f32;
    var out = false;
    var sdir = vec2<f32>(0.0, 0.0);
    // **The streaming body's sides** (`stream`, 2026-11-28): a calm packed
    // walker streams in, up the crystals' scent where it stands (a unit
    // vector from the scent two cells either side), or out down it, by its
    // side (`SIDE_OUT`), taken at random the first time it is packed. The
    // heading as the side was tried on the Look lane's check and dropped:
    // a blocked walker's new heading flips it, and the lanes were gone
    // (same-side neighbours 0.50 with the sort on or off).
    var sgrad = vec2<f32>(0.0, 0.0);
    var inward = true;
    if (P.stream > 0.0 && lb == 0u && !scared && packed(here)) {
        let gx = scent_at(wk.x + 2.0, wk.y) - scent_at(wk.x - 2.0, wk.y);
        let gy = scent_at(wk.x, wk.y + 2.0) - scent_at(wk.x, wk.y - 2.0);
        let gl = sqrt(gx * gx + gy * gy);
        if (gl > 1.0e-6) {
            sgrad = vec2<f32>(gx, gy) / gl;
            var wd = dense_word(k);
            if ((wd & SIDE_SET) == 0u) {
                wd = wd | SIDE_SET | select(0u, SIDE_OUT, (keyed(P.s_turn, t, k ^ 0x51DEu) & 1u) != 0u);
                set_dense(k, wd);
            }
            inward = (wd & SIDE_OUT) == 0u;
        }
    }
    if (scared && P.raid_field != 0u && raid_to(k, here).z > 0.0 && raid_dist(here) != 0xFFFFFFFFu) {
        f = raid_at_sensor(wk.x, wk.y, h, so);
        fl = raid_at_sensor(wk.x, wk.y, h - sa, so);
        fr = raid_at_sensor(wk.x, wk.y, h + sa, so);
    } else if (scared && goal_unit && units_dist(here) != 0xFFFFFFFFu) {
        // Charging a unit down the units' walking distance (S1; the CPU's
        // `by_units`).
        f = units_at_sensor(wk.x, wk.y, h, so);
        fl = units_at_sensor(wk.x, wk.y, h - sa, so);
        fr = units_at_sensor(wk.x, wk.y, h + sa, so);
    } else if (scared && P.far > 0.0 && lb == 0u && roaming(k) && mk != MIND_STILL && food_dist(here) != 0xFFFFFFFFu && far_gain(here) > 0.0) {
        // A speck down the far smell (S2; the CPU's `by_food`). Not where
        // it leads to a crystal in its quiet (`far_gain` 0, 12-04): there
        // it heads straight for its own crystal (`roam_pick` skips one).
        f = food_at_sensor(wk.x, wk.y, h, so);
        fl = food_at_sensor(wk.x, wk.y, h - sa, so);
        fr = food_at_sensor(wk.x, wk.y, h + sa, so);
    } else if (scared) {
        f = panic_at(wk.x, wk.y, h, so, goal);
        fl = panic_at(wk.x, wk.y, h - sa, so, goal);
        fr = panic_at(wk.x, wk.y, h + sa, so, goal);
    } else {
        f = sense_at(wk.x, wk.y, h, so, sso, sp, gw, sw);
        fl = sense_at(wk.x, wk.y, h - sa, so, sso, sp, gw, sw);
        fr = sense_at(wk.x, wk.y, h + sa, so, sso, sp, gw, sw);
        // Explorers steer to the lowest reading; a wall stays a wall.
        if (ex) {
            if (f > -1.0e5) { f = -f; }
            if (fl > -1.0e5) { fl = -fl; }
            if (fr > -1.0e5) { fr = -fr; }
        }
        // **The streaming body's lanes** (`stream_lanes`, 2026-11-28): a
        // packed walker of the outgoing half (heading down the scent) reads its
        // smell turned over, so it keeps off the trail's ridges that the
        // incoming half follows, and lays none (`walk`): the ridges are
        // the incoming lanes and the troughs between them the outgoing.
        // With one trail for both, a block's moves ran one way no more than
        // at random (0.30-0.33 against 0.35).
        if (P.stream_lanes > 0.0 && (sgrad.x != 0.0 || sgrad.y != 0.0) && !inward) {
            out = true;
            if (f > -1.0e5) { f = -f; }
            if (fl > -1.0e5) { fl = -fl; }
            if (fr > -1.0e5) { fr = -fr; }
        }
        // A lump's pull (`Lump::pull`), on top of what it smells.
        if (lb != 0u && P.lumps[lb - 1u].pull != 0.0) {
            let l = P.lumps[lb - 1u];
            var dx = f32(l.aim & 0xFFFFu) + 0.5 - wk.x;
            var dy = f32(l.aim >> 16u) + 0.5 - wk.y;
            // A ring's pulls away from its members' centre (the CPU's), so
            // where they bunch they spread round it.
            let lc = lump_centre(lb - 1u);
            if (l.ring > 0.0 && lc.z > 0.0) { dx = wk.x - lc.x; dy = wk.y - lc.y; }
            // A rope's pulls to its line, so it stays thin along it.
            if (l.ring < 0.0) { let q = rope_at(l, wk.x, wk.y); dx = q.x - wk.x; dy = q.y - wk.y; }
            let r = max(sqrt(dx * dx + dy * dy), 1.0e-3);
            // A turning lump's pull (`Lump::spin`): full between its arms,
            // turned outward along them (`PIN_STAR`), so the body packs
            // into spokes out to its star leash (`lump_leash`) instead of
            // a disc round its aim.
            var pull = l.pull;
            // Only round its own centre: marching to an aim off its body
            // (a Roller's roll), every member pulls, or it stood still (a
            // lump turning in arms walked 0.5 cells in 4 s against 21.5).
            let gx = f32(l.aim & 0xFFFFu) + 0.5 - lc.x;
            let gy = f32(l.aim >> 16u) + 0.5 - lc.y;
            if (l.spin != 0.0 && l.ring >= 0.0 && lc.z > 0.0 && gx * gx + gy * gy < l.lk * lc.z) {
                let ax = wk.x - lc.x; let ay = wk.y - lc.y;
                let ar = sqrt(ax * ax + ay * ay);
                pull = pull * max(0.0, 1.0 - PIN_PUSH * cos(PIN_ARMS * (l.spin * f32(S.t) - atan2(ay, ax) + PIN_TWIST * ar)));
            }
            f += pull * (cos(h) * dx + sin(h) * dy) / r;
            fl += pull * (cos(h - sa) * dx + sin(h - sa) * dy) / r;
            fr += pull * (cos(h + sa) * dx + sin(h + sa) * dy) / r;
        }
        // A lump's arms (`Lump::spin`, the Pinwheel, 2026-11-20): round
        // its members' centre, `PIN_ARMS` spokes turn at `spin` radians a
        // step, and each member leans along the tangent toward the
        // nearest, as hard as the lump's pull, so the body gathers into
        // arms that sweep round. A plain lean along the tangent (its
        // first version) only turned a disc, which looks the same at
        // every turn: no arms showed on the owner's planets 3 and 4.
        if (lb != 0u && P.lumps[lb - 1u].spin != 0.0 && P.lumps[lb - 1u].ring >= 0.0) {
            let lc = lump_centre(lb - 1u);
            if (lc.z > 0.0) {
                let l = P.lumps[lb - 1u];
                let rx = wk.x - lc.x;
                let ry = wk.y - lc.y;
                let r = max(sqrt(rx * rx + ry * ry), 1.0e-3);
                let to_arm = sin(PIN_ARMS * (l.spin * f32(S.t) - atan2(ry, rx) + PIN_TWIST * r));
                let s = PIN_LEAN * abs(l.pull) * to_arm;
                let tx = -ry / r;
                let ty = rx / r;
                f += s * (cos(h) * tx + sin(h) * ty);
                fl += s * (cos(h - sa) * tx + sin(h - sa) * ty);
                fr += s * (cos(h + sa) * tx + sin(h + sa) * ty);
            }
        }
        // The far smell (S2; the CPU's): a walker leans down the walking
        // distance to the crystals the slime does not hold, then to the
        // squad (`Game::far_sources`), x its hunger, and at least
        // `FAR_CALM` however fed (2026-11-30, the behaviour plan: only
        // walkers half hungry read it until then, and on the owner's
        // planet 2 half the body was fed past that by 5:00; with every
        // calm walker reading it at 0.3 the slime held 5 crystals and 47%
        // of the charge at 5:00 alone against 2 and 34%, and with only
        // its sources changed, 3 and 36%; run 1796057728:2h, one seed).
        if (lb == 0u && P.far > 0.0 && growth() && P.hat > 0.0) {
            let g = max(1.0 - energy[k] / P.hat, 0.0);
            let dh = food_dist(here);
            // With the ceiling only (`CEIL`, a run planet): the CPU engine
            // and its twin keep the hunger gate (the owner's card 11-17:
            // no new CPU twin).
            let calm = world(CEIL);
            // x the gain of the crystal it leads to (`far_gain`, 12-04):
            // none from one the slime lost under 20 s ago.
            let fg = select(1.0, far_gain(here), dh != 0xFFFFFFFFu);
            if ((g >= FAR_HUNGER || calm) && dh != 0xFFFFFFFFu && fg > 0.0) {
                let w = P.far * select(g, max(g, FAR_CALM), calm) * fg;
                if (f > -1.0e5) { f += w * far_near(wk.x, wk.y, h, so, dh); }
                if (fl > -1.0e5) { fl += w * far_near(wk.x, wk.y, h - sa, so, dh); }
                if (fr > -1.0e5) { fr += w * far_near(wk.x, wk.y, h + sa, so, dh); }
            }
        }
        // **The lure** (2026-11-18; `lure_dist`): a calm walker inside a
        // lure's reach leans down the walking distance to it, x `lure`,
        // on top of everything it smells, fed or hungry. Only this branch
        // reads it: a panicking, surging, raiding or breakaway walker is
        // on its own errand and a mini-boss's member follows its body, so
        // a lure draws the body at rest and is no shield from a charge.
        // Blind and Sour change it below like any reading: a blind walker
        // does not see the lure, and a soured one runs from it.
        // No hunger gate (the far smell's): the lab's weights (10 a steady
        // stream, 30 empties a colony in 45 s) were measured without one.
        if (lb == 0u && P.lure > 0.0) {
            let dh = lure_dist(here);
            if (dh != 0xFFFFFFFFu) {
                if (f > -1.0e5) { f += P.lure * lure_near(wk.x, wk.y, h, so, dh); }
                if (fl > -1.0e5) { fl += P.lure * lure_near(wk.x, wk.y, h - sa, so, dh); }
                if (fr > -1.0e5) { fr += P.lure * lure_near(wk.x, wk.y, h + sa, so, dh); }
            }
        }
        // **The prey trail** (2026-11-28, the scent thread's experiment;
        // `prey_at`): a calm walker that smells the squad's trail (over
        // `prey_floor` where it stands) leans up it, x the hunt's pull, as
        // the hunt's lean: along the trail toward where the squad is now
        // (the newer the stronger) and in from its sides. Up close the
        // trail it smells takes the hunt's place; away from it the hunt's
        // walking distance (below) leads it there, as the crystals' scent
        // and their far smell share the work (the owner's question, 11-28:
        // a spreading smell alone reached 10 to 20 fine cells and the slime
        // played as if no hunt were on).
        var on_prey = false;
        if (lb == 0u && P.prey_w > 0.0) {
            let ph = prey_at(here);
            if (ph > P.prey_floor) {
                on_prey = true;
                let lh = log(ph);
                if (f > -1.0e5) { f += P.prey_w * prey_near(wk.x, wk.y, h, so, lh); }
                if (fl > -1.0e5) { fl += P.prey_w * prey_near(wk.x, wk.y, h - sa, so, lh); }
                if (fr > -1.0e5) { fr += P.prey_w * prey_near(wk.x, wk.y, h + sa, so, lh); }
            }
        }
        // The body's news (`news_at`): a calm walker that does not smell
        // the trail itself but whose slime has heard of it leans toward
        // where the news came from, by the hunt's pull, along the slime
        // that carried it. Slime that has not heard follows the hunt's
        // field (below), which stays on with the news.
        var on_news = false;
        if (lb == 0u && !on_prey && P.news_mem > 0.0 && P.prey_w > 0.0) {
            let vh = news_at(here);
            if (vh > 0.0) {
                on_news = true;
                if (f > -1.0e5) { f += P.prey_w * news_near(wk.x, wk.y, h, so, vh); }
                if (fl > -1.0e5) { fl += P.prey_w * news_near(wk.x, wk.y, h - sa, so, vh); }
                if (fr > -1.0e5) { fr += P.prey_w * news_near(wk.x, wk.y, h + sa, so, vh); }
            }
        }
        // **The hunt** (2026-11-26, the Lab; `hunt_dist`): a calm walker
        // on the squad's trail leans down it, x `hunt`, as the lure's
        // lean. Calm only: a charging walker keeps its charge. Not where
        // the prey trail is smelled (above), which leads it there.
        if (lb == 0u && P.hunt > 0.0 && !on_prey && !on_news) {
            let dh = hunt_dist(here);
            if (dh != 0xFFFFFFFFu) {
                // The Lab's haste (a longer step on the trail) is gone:
                // it changed nothing (63,002 walkers killed against 61,340
                // without, Reports/lab-hunt-2026-11-26) and would have been
                // a key left off (Enemy, 11-28).
                if (f > -1.0e5) { f += P.hunt * hunt_near(wk.x, wk.y, h, so, dh); }
                if (fl > -1.0e5) { fl += P.hunt * hunt_near(wk.x, wk.y, h - sa, so, dh); }
                if (fr > -1.0e5) { fr += P.hunt * hunt_near(wk.x, wk.y, h + sa, so, dh); }
            }
        }
        // The heartbeat's lean, outward on the beat and home between.
        if (beat.z != 0.0) {
            let w = P.heart * beat.z;
            if (f > -1.0e5) { f += w * (cos(h) * beat.x + sin(h) * beat.y); }
            if (fl > -1.0e5) { fl += w * (cos(h - sa) * beat.x + sin(h - sa) * beat.y); }
            if (fr > -1.0e5) { fr += w * (cos(h + sa) * beat.x + sin(h + sa) * beat.y); }
        }
        // **The streaming body** (`stream`, 2026-11-28, the Enemy lane's
        // experiment for the Look lane's veins, the owner's 08:26Z pick
        // "Land it, then real veins", off by default): every calm packed
        // walker takes a side by its heading (`inward`, above), streaming
        // in up the crystals' scent or out down it, x `stream`; packed
        // walkers going opposite ways swap cells (`walk`), so the body
        // moves inside without a free cell and lays trail where it moves.
        // The far smell's blocks
        // (`food_dist`, tried first) are 8 cells wide and flat inside one,
        // so its lean was 0 for nearly every packed walker.
        if (sgrad.x != 0.0 || sgrad.y != 0.0) {
            let w = select(-P.stream, P.stream, inward);
            sdir = sgrad * sign(w);
            if (f > -1.0e5) { f += w * (cos(h) * sgrad.x + sin(h) * sgrad.y); }
            if (fl > -1.0e5) { fl += w * (cos(h - sa) * sgrad.x + sin(h - sa) * sgrad.y); }
            if (fr > -1.0e5) { fr += w * (cos(h + sa) * sgrad.x + sin(h + sa) * sgrad.y); }
        }
        // **The slime runs downhill** (`downhill`, 2026-12-04, the owner's
        // card at 07:00Z): a calm walker leans down the land, x `downhill`
        // x the fall a sensor's reach ahead (fine cells, as the far smell's
        // and the lure's leans count cells nearer), so the body pours into
        // valleys and pools on a river's banks, and climbs a hill only up
        // a strong trail or scent. A mini-boss's member follows its body.
        if (lb == 0u && P.downhill > 0.0 && (down.x != 0.0 || down.y != 0.0)) {
            let w = P.downhill * so;
            if (f > -1.0e5) { f += w * (cos(h) * down.x + sin(h) * down.y); }
            if (fl > -1.0e5) { fl += w * (cos(h - sa) * down.x + sin(h - sa) * down.y); }
            if (fr > -1.0e5) { fr += w * (cos(h + sa) * down.x + sin(h + sa) * down.y); }
        }
        // **The wave** (2026-11-20; `wave_dist`): a calm walker inside the
        // wave's field leans down it, x `wave`, as the lure's. Calm only,
        // as the lure: a walker already charging keeps its charge.
        if (lb == 0u && P.wave > 0.0) {
            let dh = wave_dist(here);
            if (dh != 0xFFFFFFFFu) {
                if (f > -1.0e5) { f += P.wave * wave_near(wk.x, wk.y, h, so, dh); }
                if (fl > -1.0e5) { fl += P.wave * wave_near(wk.x, wk.y, h - sa, so, dh); }
                if (fr > -1.0e5) { fr += P.wave * wave_near(wk.x, wk.y, h + sa, so, dh); }
            }
        }
    }
    // Blind reads 0 and Sour the negative, after whatever made the
    // readings (the CPU's `big::mind_reads`: x 0 and x -1); a wall stays a
    // wall. A blind walker turns by the plain rule alone, off walls.
    if (mk == MIND_BLIND || mk == MIND_SOUR) {
        let m = select(-1.0, 0.0, mk == MIND_BLIND);
        if (f > -1.0e5) { f *= m; }
        if (fl > -1.0e5) { fl *= m; }
        if (fr > -1.0e5) { fr *= m; }
    }
    let blind = mk == MIND_BLIND;
    if (!scared && !blind && P.wander > 0.0 && unit(keyed(P.s_wander, t, k | 0x80000000u)) < P.wander) {
        h = unit(keyed(P.s_wander, t, k | 0x40000000u)) * TAU;
    } else if (!scared && !blind && P.sfloor > 0.0 && max(max(f, fl), fr) < P.sfloor) {
        if ((keyed(P.s_wander, t, k) & 1u) == 0u) { h += ra; } else { h -= ra; }
    } else if (!scared && !blind && chance() > 0.0) {
        // The chance turn: a side by a draw, then toward it with chance
        // g^e / (f^e + g^e), readings floored at 0 (the CPU's `chance_exp`).
        let left = (keyed(P.s_chance, t, k) & 1u) == 0u;
        let fe = pow0(max(f, 0.0), chance());
        let ge = pow0(max(select(fr, fl, left), 0.0), chance());
        var turn = 0.5;
        if (fe + ge > 0.0) { turn = ge / (fe + ge); }
        if (unit(keyed(P.s_chance, t, k | 0x80000000u)) < turn) {
            if (left) { h -= ra; } else { h += ra; }
        }
    } else if (f > fl && f > fr) {
    } else if (f < fl && f < fr) {
        if ((keyed(P.s_turn, t, k) & 1u) == 0u) { h += ra; } else { h -= ra; }
    } else if (fl < fr) {
        h += ra;
    } else if (fr < fl) {
        h -= ra;
    }
    // A spinning walker curls after its turn, every step (the CPU's).
    if (mk == MIND_SPIN) { h += P.spin_curl; }
    // **The wind** (a planet twist, 2026-11-24, the Lab's prototype in
    // `Reports/lab-twists-2026-11-24/`) pushed every step downwind here
    // until 2026-12-01; it now carries the crystals' scent (`sense_at`).
    // **The streaming body's steer** (`stream_lanes` 3, 2026-11-28): a
    // packed streaming walker heads straight up or down the crystals'
    // scent, within half a turn step, where its sensors' lean (modes 0-2)
    // was lost in the blocked walkers' random new headings.
    if (P.stream_lanes > 2.5 && (sdir.x != 0.0 || sdir.y != 0.0)) {
        h = atan2(sdir.y, sdir.x) + (unit(keyed(P.s_turn, t, k ^ 0x5EA3u)) - 0.5) * ra;
    }
    // **Downhill is quick, uphill slow** (`downhill_pace`, 2026-12-04):
    // every walker's step, calm or charging, x 1 + `downhill_pace` x the
    // land's fall per cell along its heading, between `DOWN_SLOW` and
    // `DOWN_FAST`, so a raid pours down a slope and toils up one, and a
    // squad on a hill sees the slime come slowly.
    if (P.downhill_pace > 0.0 && (down.x != 0.0 || down.y != 0.0)) {
        let fall = cos(h) * down.x + sin(h) * down.y;
        st = min(st * clamp(1.0 + P.downhill_pace * fall, DOWN_SLOW, DOWN_FAST), max(st, 1.5));
    }
    // A shield's outer band pushes its walker out (`SH_PLOW`), the way out
    // the CPU wrote for the cell: it is put down just past the skin, there
    // whatever the crowd (`SH_OUT`). Until 12-04 the band only turned the
    // walker's heading out, and a walker steps a fraction of a cell into a
    // crowd that often blocks it, so a moving squad's bubble ran over the
    // slime before it and left it inside (the owner, 12-04 06:48Z: "A
    // moving squad with a shield up needs to push slime out of the way.
    // Slime shouldn't be able to cross the shield border once it is up").
    if (P.shield_at > 0u) {
        let sw = shield_w(here);
        let sd = (sw >> 8u) & 255u;
        if ((sw & SH_IN) != 0u && sd <= SH_PLOW) {
            h = f32((sw >> 16u) & 255u) * (TAU / 256.0);
            let out_to = shield_out(wk.x, wk.y, h, f32(sd) * 0.25, here);
            if (out_to.z > 0.0) {
                intent[k] = vec4<f32>(out_to.x, out_to.y, h, SH_OUT);
                icell[k] = cell(out_to.x, out_to.y);
                return;
            }
        }
    }
    let nx = wk.x + cos(h) * st;
    let ny = wk.y + sin(h) * st;
    let there = cell(nx, ny);
    // **The tether** (`tether`, 2026-11-18, the Enemy lane, from the Lab's
    // one-body prototype, Reports/lab-body-2026-11-18; the owner's play
    // notes that day: "Seeing the individual walkers doesn't bother me when
    // I am attacking a big slime blob and the walkers surge towards me, but
    // when they all leave the blob and most of what I see is individual
    // walkers that is problematic"). A walker on its own way out from the
    // body (a breakaway, a cut-off walker making for food: scared, not
    // raiding and not charging a unit) steps only into a cell whose 8
    // neighbours, its own cell aside, hold `tether` walkers; else it is
    // blocked there as at a wall (a new heading, or about-turn where the
    // blocked keep keeps it) and stays, so it goes out in a band touching
    // the rest. Not a raider: a raid leaves the body one walker wide, and
    // no cell ahead of a file touches two others, so a tether of 2 kept
    // the Lab's raid home (20 to 41 kills in its first 17 s against 379,
    // holding the heading or turning about alike); a raid goes as one
    // body by its march instead (`RaidRules::march`). The charge at a
    // unit (a surge, a panic charge) is left as it was, and a lump's
    // member is held by its leash. GPU only (the owner's card, 11-17
    // 19:21Z: no CPU twin). Eight more reads a step, for such a walker
    // stepping into a new cell only.
    if (P.tether > 0u && scared && lb == 0u && !goal_unit && there != NONE && there != here && raid_to(k, here).z <= 0.0 && !tethered(there, here)) {
        intent[k] = vec4<f32>(wk.x, wk.y, h + 0.5 * TAU, 0.0);
        icell[k] = NONE;
        return;
    }
    // A built wall the step would cross (`solid_walls`): blocked there, as
    // at the wall's own cell, so it bites that cell.
    if (there != NONE && there != here) {
        let wc = wall_between(wk.x, wk.y, nx, ny);
        if (wc != NONE) {
            intent[k] = vec4<f32>(f32(wc % P.w) + 0.5, f32(wc / P.w) + 0.5, h, 0.0);
            icell[k] = NONE;
            return;
        }
    }
    var aim = NONE;
    var swap = 0.0;
    if (there != NONE) {
        if (there == here) {
            aim = there;
        } else if (agar[there] != 0u && !shield_shut(there, here) && !(deep_shut(there) && !deep_shut(here)) && !(crater_shut(there) && !crater_shut(here)) && (move_crowd(k, sp) == 0u || atomicLoad(&occ[there]) < move_crowd(k, sp) + thread_room(lb == 0u && !scared, there, here) + stream_room(k, lb == 0u && !scared, here))) {
            aim = there;
            if (crowd_of(sp) > 0u) { atomicMin(&claim[there], keyed(P.s_claim, t, k)); }
        } else if (P.stream > 0.0 && lb == 0u && !scared && agar[there] != 0u && !shield_shut(there, here) && crowd_of(sp) == 1u && atomicLoad(&occ[there]) == 1u && atomicLoad(&occ[here]) == 1u) {
            // The streaming body's swap (`stream`): a calm walker blocked
            // by one walker asks to trade cells with it, its ask the cell it
            // comes from; `walk` trades only where the two asked each other.
            aim = there;
            swap = 1.0;
            atomicMin(&claim[there], here);
        }
    }
    // Bit 1 of the fourth word: an outgoing lane walker, which lays no
    // trail (`walk`); bit 0 a swap.
    intent[k] = vec4<f32>(nx, ny, h, swap + select(0.0, 2.0, out));
    icell[k] = aim;
}

@compute @workgroup_size(256)
fn walk(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !lives(k)) { return; }
    // Walkers that do not move this tick (the life cycle): no step, claim,
    // deposit or grazing. The dead and those that fruit or fall dormant
    // count their counters down here, as the CPU counts every walker's;
    // the dormant and spores count theirs in `fate` and `alight`, after
    // they may wake or land (an ordinary walker then is sick, an explorer,
    // by the counters before the count).
    if (cycles()) {
        let w = spec[k];
        let st = (w >> 9u) & 3u;
        if (st != L_WALKER || (w & (FRUIT | DOZE)) != 0u) {
            if (st == L_WALKER || st == L_DEAD) { tally(k); }
            return;
        }
    }
    // A set walker (`set_scar`) neither moves, lays nor grazes; its
    // counters count as a dozing one's.
    if (is_set(k)) { tally(k); return; }
    let t = S.t;
    let aim = icell[k];
    let wk = walkers[k];
    let here = cell(wk.x, wk.y);
    var wins = false;
    if (aim != NONE) {
        if ((u32(intent[k].w) & 1u) != 0u) {
            // The streaming body's swap (`stream`): only where each of the
            // two cells' asks is the other's, so both walkers trade and no
            // cell holds two.
            wins = aim != here && atomicLoad(&claim[aim]) == here && atomicLoad(&claim[here]) == aim;
        } else {
            wins = aim == here || crowd_of(species_of(k)) == 0u || atomicLoad(&claim[aim]) == keyed(P.s_claim, t, k) || (u32(intent[k].w) & 4u) != 0u;
        }
    }
    var at = here;
    if (wins) {
        if (aim != here) {
            atomicSub(&occ[here], 1u);
            atomicAdd(&occ[aim], 1u);
        }
        walkers[k] = vec4<f32>(intent[k].xyz, 0.0);
        at = aim;
    } else {
        // Blocked: Jones's rule, a new heading; or (`bkeep`) the heading it
        // chose, bar a reset with chance `breset` (the CPU's `blocked_keep`).
        var bh = unit(keyed(P.s_blocked, t, k)) * TAU;
        if (bkeep() != 0u && unit(keyed(P.s_keep, t, k)) >= P.breset) { bh = intent[k].z; }
        // A packed streaming walker keeps its steered heading when blocked
        // (`stream_lanes` 3; the Look lane's 11-28 ask): the steer sets it
        // again next step anyway, and the view reads a walker's heading for
        // the veins, which a random one made speckle (their check, sort
        // off: moved 36% to 28%, block flow 0.45 to 0.41, same side 0.855
        // to 0.851).
        if (P.stream_lanes > 2.5 && P.stream > 0.0 && packed(here)) { bh = intent[k].z; }
        // A walker a wall blocks bites the wall cell it tried to enter
        // (the CPU's `bite_walls`; the `walls` pass applies the bites).
        if (world(WALLS)) {
            let tc = cell(intent[k].x, intent[k].y);
            if (tc != NONE && (ground[tc] & WALL) != 0u) { atomicAdd(&bites[tc], 1u); }
        }
        // A walker a shield blocks presses on it (`shield_press`).
        if (P.shield_at > 0u) {
            let tc = cell(intent[k].x, intent[k].y);
            if (tc != here && shield_shut(tc, here)) { shield_press(tc); }
        }
        walkers[k] = vec4<f32>(wk.x, wk.y, bh, 0.0);
    }
    // Trail: a walker that moved lays it where it landed; with the capped
    // square-root deposit every walker counts where it stands after the
    // move (`trail` shares the cell's deposit among them). Sick walkers and
    // explorers are counted apart, for `sick_trail` and `edep`, each in its
    // species' block; with `bshare` (and no cap) a blocked walker counts
    // where it stands.
    var ill = false;
    if (P.sick_steps > 0u) { ill = sick[k] > P.immune; }
    var ex = false;
    if (explore() > 0u) { ex = explores(k); }
    let c = P.w * P.h;
    let o = blk(species_of(k), kind_of(k)) * c + at;
    // Grazing: every walker that eats (`eats`) eats where it stands after
    // the move.
    if (grazes() && eats(k)) { atomicAdd(&gcount[at], 1u); }
    // An outgoing lane walker lays no trail (`stream_lanes`).
    let lane_out = aim != NONE && (u32(intent[k].w) & 2u) != 0u;
    if (lane_out) {
    } else if (P.cap > 0u || wins) {
        if (ex) {
            atomicAdd(&edep[o + select(0u, nblk() * c, ill)], 1u);
        } else if (ill) {
            atomicAdd(&sdep[o], 1u);
        } else {
            atomicAdd(&dep[o], 1u);
        }
    } else if (bshare() > 0.0) {
        atomicAdd(&bdep[o + select(0u, nblk() * c, ex)], 1u);
    }
    // Sick walkers lay germ where they stand, then every counter falls by
    // one (before any jump, as on the CPU).
    if (P.sick_steps > 0u) {
        if (ill) { atomicAdd(&gdep[at], 1u); }
        let n = sick[k];
        if (n > 0u) { sick[k] = n - 1u; }
    }
    // Ages count up after the deposit, before any jump, in the CPU's u16.
    if (explore() > 0u) { age[k] = min(age[k] + 1u, 65535u); }
}

// **The Sprawler's threads, lanes** (2026-11-24, the Lab's prototype built
// into the Sprawler; mod.rs's `Settings::thread_lanes`; GPU only). A calm
// walker blocked by a full cell may still step in, up to N more walkers
// there, when that cell holds R times its own cell's trail: walkers gather
// on the trail's ridges and the cells they leave stay bare, so the packed
// body opens into spokes (with the shuttle; planet 2, seeds 1-3: holes 25
// to 29% of the body's outline against 0 to 8%, the walkers within 5%).
// Tried first and not kept (`Reports/dead-ends.md`): Jones's shrink, a
// walker in a full 5x5 dying, which took the slime from 19,825 to 4,073.
// **The streaming body's room** (`stream_lanes` 2, 2026-11-28): a calm
// packed walker of the streaming body may step into a cell one more walker
// than the crowd allows, so a stream leaves holes behind it to move into.
// On a full body with one walker a cell, the two halves swapping through
// each other sorted into blocks of one side that could not move (each
// side's moves ran one way 0.39 against 0.35 at random).
fn stream_room(k: u32, calm: bool, here: u32) -> u32 {
    if (P.stream_lanes < 1.5 || P.stream <= 0.0 || !calm) { return 0u; }
    return select(0u, 1u, packed(here));
}
fn thread_room(calm: bool, there: u32, here: u32) -> u32 {
    let n = P.thread_lanes & 15u;
    // Crystal cells too: keeping them to one walker a cell cut the covered
    // crystal cells further (see `sense`, the shuttle).
    if (n == 0u || !calm) { return 0u; }
    let r = f32((P.thread_lanes >> 4u) & 63u) / 10.0;
    return select(0u, n, trail_in[there] > r * trail_in[here]);
}

// Growth (Larder World W0), after the move, three passes, as the CPU's
// `live_and_die`. `life`: each walker gains its equal share of what its
// cell's grass loses this tick (min(grass / n, eat) for the n walkers on
// it; the trail pass eats it after), pays `upkeep`, and at zero dies with
// chance `starve`, leaving its cell (and clearing the cell's claim, so a
// birth can claim it this tick as on the CPU, which clears move claims
// before births). Only dispatched with growth on.
@compute @workgroup_size(256)
fn life(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    // Only ordinary walkers eat, pay upkeep and starve: a spore or a
    // dormant walker keeps its energy (the CPU's `live_and_die`).
    if (k >= P.n || !ordinary(k)) { return; }
    let wk = walkers[k];
    let i = cell(wk.x, wk.y);
    // One body's sums are read (`egain`); clear them for the next tick.
    // Every cell `esum` added to holds an ordinary walker, which runs here.
    if (P.eflow > 0.0) { atomicStore(&body[i], 0u); atomicStore(&body[P.w * P.h + i], 0u); }
    // A part cut off from its food withers (`wither`, before the upkeep as
    // on the CPU): at each check a walker that has heard of no food for
    // its lag may die, whatever it still holds.
    if (P.wither > 0.0 && S.t % max((P.wclock >> 16u) & 0xFFu, 1u) == 0u && S.t + 1u > atomicLoad(&news[k]) + (P.wclock & 0xFFFFu) && !roaming(k) && raid_to(k, i).z <= 0.0 && lump_of(k) == 0u) {
        if (unit(keyed(P.s_wither, S.t, k)) < P.wither) {
            atomicSub(&occ[i], 1u);
            atomicStore(&claim[i], NONE);
            energy[k] = -1.0;
            // Withered (`wstat[18]`, a running total for the play log).
            atomicAdd(&wstat[18], 1u);
            return;
        }
    }
    // **The cull** (`cull`, 2026-11-29, the regrowth graphs: the owner
    // asked how the slime grows back after a quarter to nine tenths of it
    // is killed): a measuring tool, never on in a game; each ordinary
    // walker dies with chance `cull` this fine step, as a starving one.
    if (P.cull > 0.0 && unit(keyed(P.s_starve ^ 0xC0FFu, S.t, k)) < P.cull) {
        atomicSub(&occ[i], 1u);
        atomicStore(&claim[i], NONE);
        energy[k] = -1.0;
        atomicAdd(&wstat[17], 1u);
        return;
    }
    let n = f32(atomicLoad(&occ[i]));
    var g = 0.0;
    if (eats(k)) { g = min(grass[i] / n, P.graze_eat); }
    // Barren ground costs `barren_up` times the upkeep (WM3).
    var up = P.upkeep;
    if (soil(i) == SOIL_BARREN || charred(i)) { up = P.upkeep * P.barren_up; }
    // A sick walker pays more (the CPU's `sick_upkeep`, after the barren
    // ground's factor as there): the toolkit's germ kills by hunger.
    if (P.sick_steps > 0u && sick[k] > P.immune) { up *= P.sick_up; }
    // A still walker spills its crystal share (`MIND_STILL`).
    var sh = share[i];
    if (mind_of(k, S.t) == MIND_STILL) { sh = 0.0; }
    let e = (energy[k] + g + sh) - up;
    if (e > 0.0) {
        // With food springs a walker holds at most `spring_bank` birth
        // energies (2, "carry"; 1 was the owner's 11-30 "no banking", which
        // left the body off the crystals unable to breed) and wastes what
        // it would eat past that, so the slime's size follows its food.
        energy[k] = select(e, min(e, P.birth_at * max(P.spring_bank, 1.0)), P.food_spring > 0.0);
        return;
    }
    // A held body's member does not starve (the CPU's `live_and_die`).
    if (lump_of(k) == 0u && unit(keyed(P.s_starve, S.t, k)) < P.starve) {
        atomicSub(&occ[i], 1u);
        atomicStore(&claim[i], NONE);
        energy[k] = -1.0;
        // Starved (`wstat[17]`, a running total for the play log, 11-30:
        // with births, whether its growth waits on food).
        atomicAdd(&wstat[17], 1u);
    } else {
        energy[k] = 0.0;
    }
}

// One body (`energy_flow`, the CPU's `flow_energy`), after eating and
// before `life`: `esum` adds each ordinary walker's energy and a count to
// its cell; `egain` moves each walker's energy by `eflow` x the sum over
// the eight cells round its own that hold walkers of (their mean - its
// cell's mean), over its cell's count, floored at 0. Pairs give and take
// alike, so energy is kept (to the fixed point's rounding). Lossy sharing
// (`eloss`, the CPU's `flow_loss`, 2026-11-13: what a cell took arrived
// x 1 - `eloss`, so food had a reach) was deleted from this engine on
// 11-17: it shortened a cut part's wait but the part still died at once,
// and it cost shape C 30% of its size; withering took the job
// (Reports/dead-ends.md). Only dispatched with growth and `energy_flow` on.
//
// When the news runs too (`withers`), `ngesum` and `nhgain` (below the
// news) do these with the news's own walker passes, a thread a walker
// each: neither reads what the other writes, so a step is the same to the
// bit, with two reads of every walker fewer (the performance thread,
// 2026-12-02).
fn esum_k(k: u32, i: u32) {
    atomicAdd(&body[i], u32(round(max(energy[k], 0.0) * ESCALE)));
    atomicAdd(&body[P.w * P.h + i], 1u);
}

@compute @workgroup_size(256)
fn esum(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !ordinary(k)) { return; }
    let wk = walkers[k];
    esum_k(k, cell(wk.x, wk.y));
}

// Each cell's count is read once and its mean worked out from it, the
// same sum as before to the bit (until 12-02 `emean` read the count again
// for every neighbour that had one: 24 reads to 16 on a full ring).
fn egain_k(k: u32, i: u32) {
    let c = P.w * P.h;
    let ni = atomicLoad(&body[c + i]);
    let m = f32(atomicLoad(&body[i])) / ESCALE / f32(ni);
    let x = i32(i % P.w); let y = i32(i / P.w);
    var f = 0.0;
    for (var q = 0u; q < 8u; q++) {
        let d = NEIGH8[q];
        let nx = x + d.x; let ny = y + d.y;
        if (nx < 0 || ny < 0 || nx >= i32(P.w) || ny >= i32(P.h)) { continue; }
        let j = u32(ny) * P.w + u32(nx);
        let nj = atomicLoad(&body[c + j]);
        if (nj > 0u) {
            let df = f32(atomicLoad(&body[j])) / ESCALE / f32(nj) - m;
            f += df;
        }
    }
    energy[k] = max(energy[k] + P.eflow * f / f32(ni), 0.0);
}

@compute @workgroup_size(256)
fn egain(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !ordinary(k)) { return; }
    let wk = walkers[k];
    egain_k(k, cell(wk.x, wk.y));
}
// The CPU's order round a cell.
const NEIGH8 = array<vec2<i32>, 8>(vec2(1, 0), vec2(1, 1), vec2(0, 1), vec2(-1, 1), vec2(-1, 0), vec2(-1, -1), vec2(0, -1), vec2(1, -1));

// Food's news (`wither`, the CPU's `hear_food`), after eating and before
// `life`. `ngather`: a walker that took crystal this step (its cell's
// `share`) hears it now, and each cell gets the latest news its walkers
// carry (at least 1, so a cell with walkers is never 0). Then `nspread`
// and its turns: a cell with walkers takes the latest of its own and the
// eight round it, a cell with none stays 0, `wither_reach` times. Then
// `nhear`: each walker takes its cell's news if later than its own.
// Whole numbers and a max, so the order the threads run in changes
// nothing.
fn ngather_k(k: u32, i: u32) {
    // A provoked walker hears nothing, not even its own eating (`MIND_DEAF`).
    // Nor does a still one, which took none (`MIND_STILL`).
    let mk = mind_of(k, S.t);
    if (share[i] > 0.0 && mk != MIND_DEAF && mk != MIND_STILL) { atomicStore(&news[k], S.t + 1u); }
    atomicMax(&news[P.n + i], atomicLoad(&news[k]));
}

@compute @workgroup_size(256)
fn ngather(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !ordinary(k)) { return; }
    let wk = walkers[k];
    ngather_k(k, cell(wk.x, wk.y));
}

// One turn of the spread, from block `src` into block `dst` of the cells'
// blocks (0 the gathered one, 1 and 2 the turns'), a thread a cell.
// (Tried 12-01, the performance thread: a 16 x 16 tile a workgroup read
// once into workgroup memory, as `trail`. On the 1070 it was even on
// planet 11, `nspread` and `nab` 0.204 to 0.192 ms a step, and slower on
// planet 12, 0.174 to 0.239, where little of the dish holds news and a
// cell with none reads only its own word; so a thread a cell stays.)
fn nturn(i: u32, src: u32, dst: u32) {
    let c = P.w * P.h;
    let v = atomicLoad(&news[P.n + src * c + i]);
    var best = v;
    if (v > 0u) {
        let x = i32(i % P.w); let y = i32(i / P.w);
        for (var q = 0u; q < 8u; q++) {
            let d = NEIGH8[q];
            let nx = x + d.x; let ny = y + d.y;
            if (nx < 0 || ny < 0 || nx >= i32(P.w) || ny >= i32(P.h)) { continue; }
            best = max(best, atomicLoad(&news[P.n + src * c + u32(ny) * P.w + u32(nx)]));
        }
    }
    atomicStore(&news[P.n + dst * c + i], best);
}

@compute @workgroup_size(256)
fn nspread(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= P.w * P.h) { return; }
    nturn(gid.x, 0u, 1u);
}

@compute @workgroup_size(256)
fn nab(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= P.w * P.h) { return; }
    nturn(gid.x, 1u, 2u);
}

@compute @workgroup_size(256)
fn nba(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= P.w * P.h) { return; }
    nturn(gid.x, 2u, 1u);
}

fn nhear_k(k: u32, i: u32) {
    let c = P.w * P.h;
    // The spread ends in its second turn's block with an even reach.
    let last = select(1u, 2u, ((P.wclock >> 24u) & 1u) == 1u);
    if (mind_of(k, S.t) != MIND_DEAF) { atomicMax(&news[k], atomicLoad(&news[P.n + last * c + i])); }
    // The gathered block was read by `nspread` only; every cell with news
    // in it holds a walker that runs here, so it is clear for next step.
    atomicStore(&news[P.n + i], 0u);
}

@compute @workgroup_size(256)
fn nhear(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !ordinary(k)) { return; }
    let wk = walkers[k];
    nhear_k(k, cell(wk.x, wk.y));
}

// The news's walker passes with one body's (`esum`, `egain`) and the
// specks' (`ripen`), a thread a walker, when they run (2026-12-02, the
// performance thread: each pass read every walker's place, life and kind
// again). `ngesum` gathers and sums before the spread, which reads only
// the news; `nhgain` hears, gains, then ripens. None reads what another
// writes: `esum` and `egain` touch `body` and the walker's energy, which
// the news passes never read; `ripen` reads the crowd, the crystals and
// its own words, and `egain` leaves every ordinary walker ordinary
// (energy floored at 0). So each walker ends the step as with the passes
// one after another, to the bit.
@compute @workgroup_size(256)
fn ngesum(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !ordinary(k)) { return; }
    let wk = walkers[k];
    let i = cell(wk.x, wk.y);
    ngather_k(k, i);
    esum_k(k, i);
}

@compute @workgroup_size(256)
fn nhgain(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !ordinary(k)) { return; }
    let wk = walkers[k];
    let i = cell(wk.x, wk.y);
    nhear_k(k, i);
    egain_k(k, i);
}

@compute @workgroup_size(256)
fn nhgainr(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !ordinary(k)) { return; }
    let wk = walkers[k];
    let i = cell(wk.x, wk.y);
    nhear_k(k, i);
    egain_k(k, i);
    ripen_k(k, wk);
}

// The slot a parent's child takes this tick: k xor one keyed mask, so each
// empty slot has one parent.
fn child_of(k: u32, t: u32) -> u32 {
    return k ^ (keyed(P.s_birth, t, 0xFFFFFFFFu) & P.bmask);
}

// Where parent k's child lands: one of the eight cells beside it.
fn birth_spot(k: u32, t: u32) -> vec2<f32> {
    let d = keyed(P.s_birth, t, k) % 8u;
    var dx = array<f32, 8>(1.0, 1.0, 0.0, -1.0, -1.0, -1.0, 0.0, 1.0);
    var dy = array<f32, 8>(0.0, 1.0, 1.0, 1.0, 0.0, -1.0, -1.0, -1.0);
    let wk = walkers[k];
    return vec2<f32>(wk.x + dx[d], wk.y + dy[d]);
}

// `breed`: a parent with `birth_at` energy or more whose child slot is
// empty aims at a free agar cell beside it (claimed, lowest key wins, with
// the crowd limit) and keeps it in `icell`; `born` lands the winners.
@compute @workgroup_size(256)
fn breed(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n) { return; }
    icell[k] = NONE;
    let t = S.t;
    // The levels' marks (`level_mix`): each walker's cell holds, of this
    // step's walkers on it, the level (+ 1, low 4 bits) of the one with the
    // highest key, and the step in the high 16 bits, which `level_vote`
    // checks; atomicMax, so the order threads run in does not matter (no
    // race, the GPU repeat holds). `trail` clears the block each step: the
    // lab's stamp alone let a mark from step 65535 outrank every later one
    // once the 16 bits wrapped (73 minutes at 15 steps a second).
    if (P.level_mix > 0.0 && lives(k)) {
        let wk = walkers[k];
        let mc = cell(wk.x, wk.y);
        if (mc != NONE) {
            atomicMax(&gdep[5u * P.w * P.h + mc], ((t & 0xFFFFu) << 16u) | (keyed(P.s_birth, t, k ^ 0x1E7E1u) & 0xFFF0u) | (grade_of(k) + 1u));
        }
    }
    let b = child_of(k, t);
    // **It grows while it sleeps** (`Settings::dream`, the Sleeper's on
    // planet 6, 2026-11-24; the Lab's prototype): a dormant walker buds a
    // dormant child with chance `dream` a step, at no energy cost, under
    // the same ceiling and into the same free cells.
    let dream = P.dream > 0.0 && lives(k) && state(k) == L_DORMANT && b < P.n && !lives(b) && unit(keyed(P.s_birth, t, k ^ 0x3C3C3C3Cu)) < P.dream;
    // A ring's set walker still buds with the spring on (`springs`): the
    // ring is the slime's barracks, not dead weight.
    if (!dream && (!ordinary(k) || (is_set(k) && !(springs() && (set_word(k) & SET_RING) != 0u)) || energy[k] < P.birth_at || b >= P.n || lives(b))) { return; }
    // **The budding allowance** (`bud_rate`, 2026-12-08): a parent buds
    // only where its cell's is over 0. Each walker earns its share into the
    // field, which fades unless spent; a walker the squad kills earns no
    // more, so a kill takes its share of births with it and frees none
    // elsewhere, where the ceiling's pace with kills stick (`born_cap`) was
    // one count for the whole slime. Read here, before this tick's `trail`.
    // A marching walker (the front) does not bud on its way.
    if (!dream && marching(k)) { return; }
    if (!dream && P.bud_rate > 0.0) {
        let pc = cell(walkers[k].x, walkers[k].y);
        if (pc == NONE || germ_in[5u * P.w * P.h + pc] <= 0.0) { return; }
    }
    // A garden's birth caps (`species_cap`): a parent divides only while
    // its side held fewer than its cap as the pass began (`capcount`), as
    // the CPU's `held`; the enemy in word 6, the player's mould in 7.
    // A side can pass its cap by at most one step's births (every parent
    // in the step that read "under" divides), on both engines alike. Keep
    // it so: an atomic counter here would make who is born depend on the
    // order the threads run, and the twin with the CPU would break.
    if (garden()) {
        let sp = species_of(k);
        let held = select(atomicLoad(&wstat[6]), atomicLoad(&wstat[7]), sp == OWN_SP);
        if (held >= P.sets[sp].cap) { return; }
    } else if (world(CEIL) && (atomicLoad(&wstat[6]) >= P.sets[0].cap || (P.born_cap > 0u && atomicLoad(&wstat[16]) >= P.born_cap))) {
        // The slime's birth ceiling (`Game::time_ceiling`, 11-21): the
        // walkers its covered crystal holds, counted as a garden's side.
        // **Kills stick** (`born_cap`, 2026-12-06): and no more births in
        // a game second than the room the ceiling gave as it began. The
        // cap counts the living, so a walker killed in the second made
        // room again, and a fed parent anywhere budded into it: in the
        // owner's 12-06 planet 1 game the slime he killed on one crystal
        // was born again on the others the same second (66% of it in
        // seconds of heavy killing), and every area he cleared had
        // filled again by the time he cleared the next.
        return;
    } else if (world(CEIL) && !dream) {
        // **No more births in a step than its room** (11-29, the owner's
        // "cuts stick"): with more parents ready than walkers it has room
        // for under its cap (`capcount`'s counts as the pass began), each
        // buds with chance room / ready. Without it every parent that
        // banked energy at its ceiling budded in the step after a cut,
        // whatever the cap (`Rules::ceiling_pace`): planet 1 regrew 1.5% a
        // second after a 78% cut at a pace of 0.5%. A chance on every
        // ready parent instead (the first try) starved the slime from its
        // landing: shared energy sits over `birth_at` only for moments.
        var room = f32(P.sets[0].cap - atomicLoad(&wstat[6]));
        if (P.born_cap > 0u) { room = min(room, f32(P.born_cap - atomicLoad(&wstat[16]))); }
        let ready = f32(atomicLoad(&wstat[15]));
        if (ready > room && unit(keyed(P.s_birth ^ 0xB0D0B0Du, t, k)) * ready >= room) { return; }
    }
    let at = birth_spot(k, t);
    let j = cell(at.x, at.y);
    // The parent's species' crowd limit (`crowd_for`).
    let cr = crowd_for(k, species_of(k));
    // No child lands on barren ground (WM3) or in deep water.
    // Nor where the squad keeps killing (`salted`, 2026-12-05).
    if (j == NONE || agar[j] == 0u || (cr > 0u && atomicLoad(&occ[j]) >= cr) || soil(j) == SOIL_BARREN || soil(j) == SOIL_DEEP || charred(j) || crater_shut(j) || salted(j)) { return; }
    // A dreamt bud only on ground the sleepers lie on: one on the crystals'
    // scent woke at once, and its waking's alarm woke the body round it
    // (the Lab's first try: waves of 100,000 waking with no shot fired).
    if (dream && scent_at(at.x, at.y) > P.wake_scent * 0.5) { return; }
    // Not past a built wall's corner (`solid_walls`).
    let pw = walkers[k];
    if (wall_between(pw.x, pw.y, at.x, at.y) != NONE) { return; }
    if (cr > 0u) { atomicMin(&claim[j], keyed(P.s_bclaim, t, k)); }
    icell[k] = j;
}

// **The levels mix at their borders** (`level_mix`, a chance a step): the
// walker takes the level marked this step (`breed`) on a random cell beside
// its own, as a voter does, unless it stands on a levelled crystal, whose
// births hold each region to its crystal's level. Born children only on
// free cells, so a rule at birth alone left the packed bodies' borders
// straight; every walker voting makes them interfinger and drift. Here,
// after `breed` has marked every cell, so no thread reads a mark another
// is writing; each thread writes only its own walker's word.
fn level_vote(k: u32, t: u32) {
    let wk = walkers[k];
    let c = cell(wk.x, wk.y);
    if (c == NONE) { return; }
    let pg = ground[c] & PILE_BITS;
    if (pg != 0u && pg <= P.npiles && piles[pg - 1u]._c != 0u) { return; }
    let d = NEIGH8[keyed(P.s_birth, t, k ^ 0x6E656967u) % 8u];
    let nx = i32(c % P.w) + d.x;
    let ny = i32(c / P.w) + d.y;
    if (nx < 0 || ny < 0 || nx >= i32(P.w) || ny >= i32(P.h)) { return; }
    let m = atomicLoad(&gdep[5u * P.w * P.h + u32(ny) * P.w + u32(nx)]);
    if ((m & 15u) != 0u && (m >> 16u) == (t & 0xFFFFu)) {
        set_dense(k, (dense_word(k) & ~GRADE_BITS) | (((m & 15u) - 1u) << GRADE_SHIFT));
    }
}

@compute @workgroup_size(256)
fn born(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n) { return; }
    let j = icell[k];
    let t = S.t;
    // Only a walker that lived as `breed` ran votes. A slot whose parent
    // (`child_of` is its own inverse) aimed into it this step is a child
    // being born in this very pass: its parent's thread writes its `spec`
    // and its word below, so `lives(k)` here read it dead or alive by the
    // order the threads ran, and the GTX 1070's repeat games parted on
    // its word (Engine's probe f3, 12-17: 5:3 Hard, tick 816, pass `born`,
    // only the dense words of slots 115k-131k differing, every input the
    // same). `breed` aims a parent only at a dead slot, so a slot alive
    // then never has a parent aiming at it.
    let pa = child_of(k, t);
    let newborn = pa < P.n && icell[pa] != NONE;
    if (P.level_mix > 0.0 && !newborn && lives(k) && unit(keyed(P.s_birth, t, k ^ 0x4C455645u)) < P.level_mix) { level_vote(k, t); }
    if (j == NONE || (crowd_of(species_of(k)) > 0u && atomicLoad(&claim[j]) != keyed(P.s_bclaim, t, k))) { return; }
    let b = child_of(k, t);
    // A dreamt child (`dream`) costs its sleeping parent nothing: it takes
    // the parent's energy as it is, and sleeps as it does (below).
    let dreamt = P.dream > 0.0 && state(k) == L_DORMANT;
    let half = max((energy[k] - P.birth_cost) * 0.5, 0.0);
    if (dreamt) {
        energy[b] = max(energy[k], 0.0);
    } else {
        energy[k] = half;
        energy[b] = half;
    }
    atomicAdd(&occ[j], 1u);
    // The budding allowance (`bud_rate`): the birth spends 1 of its
    // parent's cell's, counted so that two births on a cell in a step both
    // count (`trail` takes the count off before the spread).
    if (P.bud_rate > 0.0) {
        let pc = cell(walkers[k].x, walkers[k].y);
        if (pc != NONE) { atomicAdd(&gdep[3u * P.w * P.h + pc], 1u); }
    }
    // Born (`wstat[16]`, a running total for the play log, 11-30).
    atomicAdd(&wstat[16], 1u);
    let at = birth_spot(k, t);
    walkers[b] = vec4<f32>(at, unit(keyed(P.s_birth, t, k | 0x80000000u)) * TAU, 0.0);
    if (explore() > 0u) { age[b] = 0u; }
    if (P.sick_steps > 0u) { sick[b] = 0u; }
    // A child is not gassed (the CPU zeroes the slot's `gassed`), nor has
    // a Mind status (its `mind`).
    atomicStore(&news[gas_base() + GAS_SLOTS + b], 0u);
    atomicStore(&news[mind_at() + b], 0u);
    // The child is its parent's species and kind, and an ordinary walker
    // with its timer at 0.
    if (nsp() > 0u || mixes() || cycles()) { spec[b] = spec[k] & 0x1FFu; }
    // A dreamt child sleeps as its parent, its rest timer full.
    if (dreamt) { spec[b] = (spec[k] & 0x1FFu) | (L_DORMANT << 9u) | (min(P.sleep_rest, 65535u) << 16u); }
    // A child knows what its parent heard (`wither`).
    if (P.wither > 0.0 || P.panic > 0.0) { atomicStore(&news[b], atomicLoad(&news[k])); }
    // A child is an ordinary walker, not a speck (`roam`), and in no lump
    // (the word is cleared whatever is on: a lump's member may have held
    // the slot; the CPU clears it whenever it keeps the words).
    // Its level (`GRADE_BITS`): the crystal's it is born on, if that has
    // one, else its parent's.
    var lv = grade_of(k);
    let pg = ground[j] & PILE_BITS;
    if (pg != 0u && pg <= P.npiles && piles[pg - 1u]._c != 0u) { lv = min(piles[pg - 1u]._c - 1u, 7u); }
    set_dense(b, lv << GRADE_SHIFT);
    // Nor set (`set_scar`): the word is there whenever the crust is.
    if (P.crust_at > 0u) { set_put(b, 0u); }
}

// Conversion (PR #56), after the move and its deposit, before any jump: a
// walker joins the species with the most trail at its cell (with cyclic
// species, only the previous one, which chases it) if that trail outweighs
// its own `convert` times. The trail is the field after this tick's
// deposit and before the spread, as the CPU reads it. Only dispatched with
// species and `convert` on.
@compute @workgroup_size(256)
fn convert(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !lives(k)) { return; }
    let wk = walkers[k];
    let i = cell(wk.x, wk.y);
    var all = 0.0;
    if (P.cap > 0u) { all = counted(i); }
    let own = species_of(k);
    let ov = weigh(own, i, all);
    var best = own;
    var bv = ov;
    if (P.cycle != 0u && nsp() >= 3u) {
        best = (own + nsp() - 1u) % nsp();
        bv = weigh(best, i, all);
    } else {
        for (var s = 0u; s < nsp(); s++) {
            if (s != own) {
                let v = weigh(s, i, all);
                if (v > bv) { best = s; bv = v; }
            }
        }
    }
    // The kind (bit 8) stays.
    if (best != own && bv > P.convert * ov) { spec[k] = (spec[k] & 0xFFFFFF00u) | best; }
}

// Species s's trail as conversion weighs it at cell i: the cell's, after
// this tick's deposit; or with `conv_r` the sum over the (2r+1)-square
// round it, clipped at the dish's edge (the CPU's summed-area tables, in
// f64 there; here the `rows` pass's row sums in `sp_out`, which the trail
// pass overwrites after, summed down the column).
fn weigh(s: u32, i: u32, all: f32) -> f32 {
    let c = P.w * P.h;
    let r = conv_r();
    if (r == 0u) { return sp_in[s * c + i] + laid_by(s, i, all); }
    let x = i % P.w; let y = i / P.w;
    var sum = 0.0;
    for (var yy = y - min(y, r); yy < min(y + r + 1u, P.h); yy++) { sum += sp_out[s * c + yy * P.w + x]; }
    return sum;
}

// Conversion's square, first half: each species' trail after this tick's
// deposit, summed along the cell's row over x - r to x + r (clipped), into
// `sp_out`. Only dispatched with conversion on and `conv_r` above 0. A
// workgroup takes 256 cells of one row (`ROW_CHUNK`): it works out each
// cell's trail after the deposit once, for its cells and r either side,
// into `tile`, then each cell sums its row from there. (A first version
// had each cell work out all 2r + 1 of its row's values itself: at r 8 the
// pass took longer than the rest of the tick, 136-142 ms of GPU ticks a
// frame against 61-63 without the square on the software GPU.)
const ROW_CHUNK: u32 = 256u;
const ROW_R: u32 = 64u;
var<workgroup> tile: array<f32, 1536>;
@compute @workgroup_size(256)
fn rows(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_id) li: vec3<u32>) {
    let chunks = (P.w + ROW_CHUNK - 1u) / ROW_CHUNK;
    let y = wg.x / chunks;
    let x0 = (wg.x % chunks) * ROW_CHUNK;
    let r = min(conv_r(), ROW_R);
    let c = P.w * P.h;
    // Cell x0 - r + q of the row in tile[4q + s], 0 off the dish.
    for (var q = li.x; q < ROW_CHUNK + 2u * r; q += ROW_CHUNK) {
        let gx = i32(x0 + q) - i32(r);
        var all = 0.0;
        let on = gx >= 0 && gx < i32(P.w) && y < P.h;
        let j = y * P.w + u32(max(gx, 0));
        if (on && P.cap > 0u) { all = counted(j); }
        for (var s = 0u; s < 4u; s++) {
            var v = 0.0;
            if (on && s < nsp()) { v = sp_in[s * c + j] + laid_by(s, j, all); }
            tile[4u * q + s] = v;
        }
    }
    workgroupBarrier();
    let x = x0 + li.x;
    if (x >= P.w || y >= P.h) { return; }
    let i = y * P.w + x;
    var sums = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
    for (var xx = x - min(x, r); xx < min(x + r + 1u, P.w); xx++) {
        let q = xx + r - x0;
        for (var s = 0u; s < nsp(); s++) { sums[s] += tile[4u * q + s]; }
    }
    for (var s = 0u; s < nsp(); s++) { sp_out[s * c + i] = sums[s]; }
}

// Where walker k jumps this tick, if it does (w = 1): the pull (to a disc
// at the mouse) first, then respawn (anywhere), each by its own keyed
// draws; the heading by respawn's (the CPU's `respawn_walkers`).
fn jump_of(k: u32, t: u32) -> vec4<f32> {
    var at = vec2<f32>(0.0, 0.0);
    if (P.pull > 0.0 && unit(keyed(P.s_pull, t, 4u * k)) < P.pull) {
        let a = unit(keyed(P.s_pull, t, 4u * k + 1u)) * TAU;
        let r = sqrt(unit(keyed(P.s_pull, t, 4u * k + 2u))) * P.br;
        at = vec2<f32>(P.bx + cos(a) * r, P.by + sin(a) * r);
    } else if (P.respawn > 0.0 && unit(keyed(P.s_jump, t, 4u * k)) < P.respawn) {
        at = vec2<f32>(unit(keyed(P.s_jump, t, 4u * k + 1u)) * f32(P.w), unit(keyed(P.s_jump, t, 4u * k + 2u)) * f32(P.h));
    } else {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }
    return vec4<f32>(at, unit(keyed(P.s_jump, t, 4u * k + 3u)) * TAU, 1.0);
}

// Jumps come after the move, as on the CPU: a walker steps (and lays its
// trail where it stepped), then may jump. A jump off the agar is lost. With
// no crowd limit it lands here; with one, it claims its cell (lowest walker
// wins, the CPU's order) and `land` moves the winners. Only dispatched while
// respawn or the pull is on.
@compute @workgroup_size(256)
fn jump(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n) { return; }
    icell[k] = NONE;
    // Only ordinary walkers jump (the CPU's `respawn_walkers`).
    if (!ordinary(k)) { return; }
    let j = jump_of(k, S.t);
    if (j.w == 0.0) { return; }
    let to = cell(j.x, j.y);
    if (to == NONE || agar[to] == 0u || deep_shut(to) || crater_shut(to)) { return; }
    let wk = walkers[k];
    let here = cell(wk.x, wk.y);
    let cr = crowd_of(species_of(k));
    if (cr == 0u && per()) {
        // With species' own crowd limits a walker of a species with none
        // claims the cell it jumps to as well and lands in `land` with the
        // limited ones (always dispatched with `per`), so a limited walker
        // later in the CPU's walker order loses the cell to it, as on the
        // CPU, while one earlier wins it and both land, as there; and every
        // jump here reads the cells as the pass began, so none races
        // another's move. (A first version moved them here: a limited
        // walker could then read a cell before or after an unlimited one
        // left it.)
        atomicMin(&claim[to], k);
        icell[k] = to;
        return;
    }
    if (cr == 0u) {
        if (to != here) {
            atomicSub(&occ[here], 1u);
            atomicAdd(&occ[to], 1u);
        }
        walkers[k] = vec4<f32>(j.xyz, 0.0);
        // A walker that jumps starts its life again (the CPU's respawn).
        if (explore() > 0u) { age[k] = 0u; }
        return;
    }
    // A cell claimed by a step this tick now holds its winner, so it is
    // full and never claimed here: the claim's stale keys cannot win.
    if (atomicLoad(&occ[to]) >= cr) { return; }
    atomicMin(&claim[to], k);
    icell[k] = to;
}

@compute @workgroup_size(256)
fn land(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n) { return; }
    let to = icell[k];
    // A walker of a species with no crowd limit lands whatever the claim.
    if (to == NONE || (crowd_of(species_of(k)) > 0u && atomicLoad(&claim[to]) != k)) { return; }
    let wk = walkers[k];
    atomicSub(&occ[cell(wk.x, wk.y)], 1u);
    atomicAdd(&occ[to], 1u);
    walkers[k] = vec4<f32>(jump_of(k, S.t).xyz, 0.0);
    if (explore() > 0u) { age[k] = 0u; }
}

// The cell's walkers that share a capped deposit: every species and class
// (with the cap each walker counts where it stands). Integer counts, so
// the sum is exact in any order.
fn counted(j: u32) -> f32 {
    let c = P.w * P.h;
    let m = nblk();
    var n = 0.0;
    for (var s = 0u; s < m; s++) {
        let o = s * c + j;
        n += f32(atomicLoad(&dep[o]));
        if (P.sick_steps > 0u) { n += f32(atomicLoad(&sdep[o])); }
        if (explore() > 0u) { n += f32(atomicLoad(&edep[o])) + f32(atomicLoad(&edep[o + m * c])); }
    }
    // The cell's dormant walkers: the CPU shares by `occ`, which holds them.
    if (cycles()) { n += f32(atomicLoad(&gdep[2u * c + j])); }
    return n;
}

// The trail species s gets on cell j this tick: `deposit` a walker that
// moved (the sick lay `sick_trail` times as much, explorers `edep` times),
// with `bshare` that share of it a blocked walker, or with `cap` the CPU's
// capped square-root deposit, deposit x sqrt(min(n, cap)) shared by the
// cell's n walkers (`all`, from `counted`). With the outside rules off the
// expressions are the looks build's, so its dishes run as they did. The
// deposit and blocked share are the species' own with `per`, and the
// second kind's walkers (`mix_*`) lay `mdep` times as much.
fn laid(s: u32, j: u32, all: f32) -> f32 {
    var l = laid_kind(s, 0u, j, all);
    if (mixes()) { l += P.mdep * laid_kind(s, 1u, j, all); }
    return l;
}

fn laid_kind(s: u32, kd: u32, j: u32, all: f32) -> f32 {
    var l = moved_kind(s, kd, j, all);
    // The life cycle: a spore lays `spore_dep` of the global deposit where
    // it flew to, a dormant walker `sleep_dep` where it lies (the CPU's
    // `life_step`, through `lay`). A flung spore (11-14) counts 65536 in
    // the spores' block and lays `fling_dep`: a streak along its throw.
    if (cycles()) {
        let c = P.w * P.h;
        let o = blk(s, kd) * c + j + 2u * nblk() * c;
        let sp = atomicLoad(&bdep[o]);
        l += P.deposit * (P.spore_dep * f32(sp & 0xFFFFu) + P.fling_dep * f32(sp >> 16u) + P.sleep_dep * f32(atomicLoad(&bdep[o + nblk() * c])));
    }
    return l;
}

fn moved_kind(s: u32, kd: u32, j: u32, all: f32) -> f32 {
    let c = P.w * P.h;
    let m = nblk();
    let o = blk(s, kd) * c + j;
    let dp = deposit_of(s);
    let a = f32(atomicLoad(&dep[o]));
    if (P.cap == 0u && P.sick_steps == 0u && explore() == 0u && bshare() == 0.0) { return dp * a; }
    var b = 0.0;
    if (P.sick_steps > 0u) { b = f32(atomicLoad(&sdep[o])); }
    var w = a + P.sick_trail * b;
    if (explore() > 0u) {
        w += P.edep * (f32(atomicLoad(&edep[o])) + P.sick_trail * f32(atomicLoad(&edep[o + m * c])));
    }
    if (P.cap == 0u) {
        var l = dp * w;
        let bs = bshare_of(s);
        if (bs > 0.0) {
            l += dp * bs * (f32(atomicLoad(&bdep[o])) + P.edep * f32(atomicLoad(&bdep[o + m * c])));
        }
        return l;
    }
    if (all == 0.0) { return 0.0; }
    return dp * sqrt(min(all, f32(P.cap))) / all * w;
}

// The trail species s lays on cell j this tick, with species 0's boost
// (the CPU's `species_boost`, applied to each of its walkers' deposits).
fn laid_by(s: u32, j: u32, all: f32) -> f32 {
    let l = laid(s, j, all);
    if (s == 0u) { return l * P.boost; }
    return l;
}

// The trail's 3 x 3 spread reads every cell's trail after this tick's
// deposit nine times, once for itself and once for each neighbour, and the
// deposit is the costly part: `counted` and `laid` read the deposit
// counters (atomics, which skip the GPU's first cache) block by block. So
// a workgroup takes a 16 x 16 tile of cells (`TRAIL_TILE`), works out each
// value once for the tile and its one-cell rim into workgroup memory, and
// each cell sums its 3 x 3 from there, in the same order with the same
// terms, so the result is the same to the bit (2026-12-01, the performance
// thread: on the 1070 the trail pass was 19% of planet 11's GPU step and
// 26% of planet 12's, the most of any pass there; tiled it went from 0.620
// to 0.492 ms a step on planet 11 and from 1.158 to 0.842 on planet 12,
// and a planet 11 league game played the same). The same tiling as `rows`
// below.
const TRAIL_TILE: u32 = 16u;
// The nearest smelling unit's closeness to cell (x, y): 1 on it, falling
// to 0 at `muster_smell_r` dish cells (the Sprawler's strikes, 12-10).
fn smell_near(x: u32, y: u32) -> f32 {
    var near = 0.0;
    for (var u = 0u; u < P.nunits; u++) {
        if (SQ.units[u].smell <= 0.0) { continue; }
        let dx = f32(SQ.units[u].x) - f32(x);
        let dy = f32(SQ.units[u].y) - f32(y);
        near = max(near, 1.0 - sqrt(dx * dx + dy * dy) / P.muster_smell_r);
    }
    return near;
}
const TRAIL_RIM: u32 = 18u;
// Tile cell k (k = row x TRAIL_RIM + column, the rim included): on the
// agar or not, each species' trail after the deposit (`[4k + s]`; the one
// trail in `[4k]` with no species), the germ's and the alarm's.
var<workgroup> trail_on: array<u32, 324>;
var<workgroup> trail_v: array<f32, 1296>;
var<workgroup> trail_g: array<f32, 324>;
var<workgroup> trail_a: array<f32, 324>;
var<workgroup> trail_b: array<f32, 324>;
var<workgroup> trail_m: array<f32, 324>;
@compute @workgroup_size(256)
fn trail(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    let c = P.w * P.h;
    let tiles = (P.w + TRAIL_TILE - 1u) / TRAIL_TILE;
    let x0 = (wg.x % tiles) * TRAIL_TILE;
    let y0 = (wg.x / tiles) * TRAIL_TILE;
    // The germ spreads as the trail does, with its own keep; so does the
    // alarm (the germ fields' second block), with each waking walker's
    // relay laid first (the CPU adds them in `life_step`, before the spread).
    let germs = P.sick_steps > 0u;
    let al = alarms();
    let buds = P.bud_rate > 0.0;
    let mus = P.muster_lay > 0.0;
    let capped = P.cap > 0u;
    // The tile's values, off the dish and off the agar left unset: only a
    // cell inside the rim sums, and only its neighbours on the agar.
    for (var k = li; k < TRAIL_RIM * TRAIL_RIM; k += 256u) {
        let gx = x0 + k % TRAIL_RIM;
        let gy = y0 + k / TRAIL_RIM;
        var on = 0u;
        if (gx >= 1u && gy >= 1u && gx <= P.w && gy <= P.h) {
            let j = (gy - 1u) * P.w + gx - 1u;
            on = agar[j];
            if (on != 0u) {
                var all = 0.0;
                if (capped) { all = counted(j); }
                if (nsp() == 0u) {
                    trail_v[4u * k] = trail_in[j] + laid(0u, j, all);
                } else {
                    for (var s = 0u; s < nsp(); s++) { trail_v[4u * k + s] = sp_in[s * c + j] + laid_by(s, j, all); }
                }
                if (germs) { trail_g[k] = germ_in[j] + P.sick_dep * f32(atomicLoad(&gdep[j])); }
                if (al) { trail_a[k] = germ_in[c + j] + P.relay * f32(atomicLoad(&gdep[c + j])); }
                if (buds) { trail_b[k] = germ_in[5u * c + j] - f32(atomicLoad(&gdep[3u * c + j])); }
                if (mus) { trail_m[k] = germ_in[6u * c + j]; }
            }
        }
        trail_on[k] = on;
    }
    workgroupBarrier();
    let x = x0 + li % TRAIL_TILE; let y = y0 + li / TRAIL_TILE;
    if (x >= P.w || y >= P.h) { return; }
    let i = y * P.w + x;
    // Dread fades and takes in the step's kills (a cell's own, so before
    // any of the returns below).
    dread_step(i);
    // A pile is reached once tube lies on it: the CPU marks it at the end
    // of a tick from that tick's trail, which is this tick's `trail_in`, so
    // the scent pass below lays this tick's food as the CPU's next tick does.
    let pi = pile[i];
    if (pi != 0u && trail_in[i] > P.tube) { atomicMax(&reached[pi - 1u], 1u); }
    // Grazing: the walkers on the cell each eat `graze_eat` (floored at 0,
    // one at a time, as the CPU does), then the grass regrows. In place:
    // only the next tick's sense pass reads it.
    if (grazes() && agar[i] != 0u) {
        var g = grass[i];
        let eaters = atomicLoad(&gcount[i]);
        for (var q = 0u; q < eaters && g > 0.0; q++) { g = max(g - P.graze_eat, 0.0); }
        grass[i] = g + P.graze_regrow * (1.0 - g);
    }
    var gone = agar[i] == 0u || x == 0u || y == 0u || x + 1u == P.w || y + 1u == P.h;
    // The right mouse wipes trail and germ, as the looks report's knife.
    if (!gone && P.wipe != 0u) {
        let dx = f32(x) + 0.5 - P.bx; let dy = f32(y) + 0.5 - P.by;
        gone = dx * dx + dy * dy <= P.br * P.br;
    }
    // Shots: a hit cuts as the wipe does, and the cell's wound takes the
    // thickness it cut (what the shot destroyed, not a drawn splash). The
    // wound fades about 0.8% a tick (half in about 0.75 s).
    var wound = (look[i] >> 16u) & 255u;
    wound -= min(wound, max(wound / 128u, 1u));
    for (var q = 0u; q < P.nhits; q++) {
        let hp = hits[q];
        let dx = f32(x) + 0.5 - hp.x; let dy = f32(y) + 0.5 - hp.y;
        if (agar[i] != 0u && dx * dx + dy * dy <= hp.z * hp.z) {
            wound = max(wound, u32(bright(trail_in[i]) * 255.0));
            gone = true;
        }
    }
    look[i] = (look[i] & 0xFF00FFFFu) | (wound << 16u);
    // The gas cloud (the germ fields' third block, 11-14; the CPU's
    // `gas_cloud`): the same 3x3 mean over the agar x `gas_keep`, 0 off the
    // agar and on the rim, as `spread` does. Shots and the wipe leave it:
    // the CPU's cut does not touch the cloud.
    if (P.gas_keep > 0.0) {
        var cl = 0.0;
        if (agar[i] != 0u && x != 0u && y != 0u && x + 1u != P.w && y + 1u != P.h) {
            var csum = 0.0; var cn = 0.0;
            for (var dy = 0u; dy < 3u; dy++) {
                for (var dx = 0u; dx < 3u; dx++) {
                    let j = (y + dy - 1u) * P.w + x + dx - 1u;
                    if (agar[j] != 0u) { csum += germ_in[2u * c + j]; cn += 1.0; }
                }
            }
            cl = csum / cn * P.gas_keep;
        }
        germ_out[2u * c + i] = cl;
    }
    // The prey trail (the germ fields' fourth block, 2026-11-28, the scent
    // thread's experiment; `Settings::prey_life`): `prey_spread` of the way
    // to its 3 x 3 mean over the agar, x its keep, and x `prey_eat` where a
    // walker stands (the slime that follows it eats it); 0 off the agar and
    // on the rim. Shots and the wipe leave it: a fight does not wash out
    // the squad's smell.
    if (P.prey_keep > 0.0) {
        var pv = 0.0;
        if (agar[i] != 0u && x != 0u && y != 0u && x + 1u != P.w && y + 1u != P.h) {
            var psum = 0.0; var pn = 0.0;
            for (var dy = 0u; dy < 3u; dy++) {
                for (var dx = 0u; dx < 3u; dx++) {
                    let j = (y + dy - 1u) * P.w + x + dx - 1u;
                    if (agar[j] != 0u) { psum += germ_in[3u * c + j]; pn += 1.0; }
                }
            }
            pv = mix(germ_in[3u * c + i], psum / pn, P.prey_spread) * P.prey_keep;
            if (atomicLoad(&occ[i]) > 0u) { pv *= P.prey_eat; }
        }
        germ_out[3u * c + i] = pv;
        // **The body passes it on** (the owner's idea, 11-28 15:57Z: "if
        // one Walker can smell you that information goes to all connected
        // slime"; the germ fields' fifth block, `Settings::prey_news`): a
        // cell holding slime that smells the trail (over `prey_floor`)
        // hears the news now, the step's count plus one; every other cell
        // holding slime takes the freshest of its eight neighbours', one
        // step older a hop, so the news runs a cell a fine step and only
        // through connected slime: a cell with no walker and no tube (the
        // trail over `tube`, as a crystal counts as reached) holds none,
        // and a piece cut off hears nothing. (Walkers alone first: the
        // body is a sparse net of walkers, one cell's gap broke the news,
        // and planet 2 played as if no hunt were on, 11-28.) News older,
        // in its age and hops together, than `news_mem` fine steps is
        // dropped. (Tried on the branch and cut: a hop over bare agar at
        // a few steps of age a cell, and slime in a soldier's sight
        // hearing at once; without the hunt map neither brought the bite
        // back, 11-28.) The hunt map still leans a walker no smell or
        // news reaches.
        if (P.news_mem > 0.0) {
            var nv = 0.0;
            let body = atomicLoad(&occ[i]) > 0u || trail_in[i] > P.tube;
            if (body && x != 0u && y != 0u && x + 1u != P.w && y + 1u != P.h) {
                nv = germ_in[4u * c + i];
                for (var q = 0u; q < 8u; q++) {
                    let d = NEIGH8[q];
                    let o = germ_in[4u * c + u32(i32(y) + d.y) * P.w + u32(i32(x) + d.x)];
                    if (o > 0.0) { nv = max(nv, o - 1.0); }
                }
                let now = f32(S.t) + 1.0;
                if (pv > P.prey_floor) { nv = now; }
                if (now - nv > P.news_mem) { nv = 0.0; }
            }
            germ_out[4u * c + i] = nv;
        }
    }
    if (gone) {
        trail_out[i] = 0.0;
        if (germs) { germ_out[i] = 0.0; }
        if (al) { germ_out[c + i] = 0.0; scar_step(i, 0.0); }
        // A shot or the wipe leaves the allowance as it is (it spends and
        // fades again once the cell is back).
        if (buds) { germ_out[5u * c + i] = germ_in[5u * c + i] - f32(atomicLoad(&gdep[3u * c + i])); }
        // The muster stays as it was, but the Trunk's amber still charges
        // here (`amber_charge`): a cell a shot cut this step is the amber
        // that took the blow.
        if (mus) { germ_out[6u * c + i] = germ_in[6u * c + i] + amber_charge(i, atomicLoad(&gdep[4u * c + i])); germ_out[7u * c + i] = 0.0; germ_out[8u * c + i] = 0.0; germ_out[9u * c + i] = 0.0; }
        for (var s = 0u; s < nsp(); s++) { sp_out[s * c + i] = 0.0; }
        if ((P.scorched & 1u) != 0u) {
            let left = crater_at(i);
            if (left > 0.0) { crater_set(i, left - 1.0); }
        }
        crust_step(i, 0.0);
        return;
    }
    var gsum = 0.0; var asum = 0.0; var bsum = 0.0; var msum = 0.0; var n = 0.0;
    if (nsp() == 0u) {
        var sum = 0.0;
        for (var dy = 0u; dy < 3u; dy++) {
            for (var dx = 0u; dx < 3u; dx++) {
                let k = (y - y0 + dy) * TRAIL_RIM + x - x0 + dx;
                if (trail_on[k] != 0u) {
                    sum += trail_v[4u * k];
                    if (germs) { gsum += trail_g[k]; }
                    if (al) { asum += trail_a[k]; }
                    if (buds) { bsum += trail_b[k]; }
                    if (mus) { msum += trail_m[k]; }
                    n += 1.0;
                }
            }
        }
        let f = soil_keep(i);
        if (P.keep * f > KEEP_MOST) {
            trail_out[i] = sum / n * KEEP_MOST;
        } else {
            trail_out[i] = sum / n * P.keep * f;
        }
    } else {
        // Each species' field spreads as the trail would; the trail is
        // their sum, in species order (the CPU's `tick`).
        var sums = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
        for (var dy = 0u; dy < 3u; dy++) {
            for (var dx = 0u; dx < 3u; dx++) {
                let k = (y - y0 + dy) * TRAIL_RIM + x - x0 + dx;
                if (trail_on[k] != 0u) {
                    for (var s = 0u; s < nsp(); s++) { sums[s] += trail_v[4u * k + s]; }
                    if (germs) { gsum += trail_g[k]; }
                    if (al) { asum += trail_a[k]; }
                    if (buds) { bsum += trail_b[k]; }
                    if (mus) { msum += trail_m[k]; }
                    n += 1.0;
                }
            }
        }
        // Soil after the sum, as the CPU: each field and the trail x the
        // cell's keep.
        let f = soil_keep(i);
        var total = 0.0;
        var held = 0.0;
        var over = false;
        for (var s = 0u; s < nsp(); s++) {
            let ks = keep_of(s);
            let v = sums[s] / n * ks;
            // Capped as the one-species trail above (`KEEP_MOST`).
            var kept = v * f;
            if (ks * f > KEEP_MOST) { kept = sums[s] / n * KEEP_MOST; over = true; }
            sp_out[s * c + i] = kept;
            total += v;
            held += kept;
        }
        if (over) { trail_out[i] = held; } else { trail_out[i] = total * f; }
    }
    if (germs) { germ_out[i] = gsum / n * P.sick_keep; }
    // The budding allowance: the 3 x 3 mean (births spent), faded only
    // while over 0 (a debt is not forgiven), then each walker's share.
    if (buds) {
        var nb = bsum / n;
        if (nb > 0.0) { nb *= P.bud_keep; }
        germ_out[5u * c + i] = nb + f32(atomicLoad(&occ[i])) * P.bud_rate;
    }
    // The front's muster: part of the way to the 3 x 3 mean, faded, then
    // the cell's mark.
    if (mus) {
        let own = trail_m[(y - y0 + 1u) * TRAIL_RIM + x - x0 + 1u];
        var nm = mix(own, msum / n, P.muster_spread) * P.muster_keep;
        // **The amber charges as a body** (`amber_spread`, 12-11, the Slime
        // fights lane on Look's check): on a set cell the charge also goes
        // part of the way to the mean of the set cells beside it, so the
        // shot amber heats as a whole for some seconds before it springs
        // (the Trunk's tell; Look draws the heat on the set cells). With
        // the charge on the cell alone (amber 0.4 a blow, or 0.1), a patch
        // sprang within a second, or showed a thin haze on a few edge cells.
        if (P.amber_spread > 0.0 && atomicLoad(&news[setc_at() + i]) > 0u) {
            var ams = 0.0; var amn = 0.0;
            for (var dy = 0u; dy < 3u; dy++) {
                for (var dx = 0u; dx < 3u; dx++) {
                    let gx = x + dx; let gy = y + dy;
                    if (gx < 1u || gy < 1u || gx > P.w || gy > P.h) { continue; }
                    if (atomicLoad(&news[setc_at() + (gy - 1u) * P.w + gx - 1u]) == 0u) { continue; }
                    ams += trail_m[(y - y0 + dy) * TRAIL_RIM + x - x0 + dx];
                    amn += 1.0;
                }
            }
            nm = mix(nm, ams / max(amn, 1.0) * P.muster_keep, P.amber_spread);
        }
        let mk = atomicLoad(&gdep[4u * c + i]);
        // (Not on the Trunk's amber: its walkers' fed marks would fill the
        // amber on a clock.)
        if ((mk & MU_FED) > 0u && P.amber <= 0.0) {
            nm += P.muster_lay;
        }
        nm += amber_charge(i, mk);
        // Comeback waves: the squad's dead on an occupied cell lay too.
        if (P.muster_dread > 0.0 && atomicLoad(&occ[i]) > 0u) {
            let d = dread_at(i);
            nm += P.muster_lay * P.muster_dread * d / (d + max(P.muster_dread_half, 1e-6));
        }
        // The Sprawler's strikes: its threads and edges ripen where they
        // smell soldiers, the packed body does not.
        if (P.muster_smell > 0.0 && P.muster_smell_r > 0.0 && atomicLoad(&occ[i]) > 0u && !packed(i)) {
            nm += P.muster_lay * P.muster_smell * smell_near(x, y);
        }
        // Fired here this step: the muster is spent, and the call goes out.
        var call = 0.0;
        if ((mk & MU_FIRE) != 0u) {
            nm = 0.0;
            call = 1.0;
        } else if (P.amber > 0.0 && atomicLoad(&news[setc_at() + i]) > 0u && x > 0u && y > 0u && x + 1u < P.w && y + 1u < P.h) {
            // The Trunk's call runs through the amber.
            for (var q = 0u; q < 8u; q++) {
                let d = NEIGH8[q];
                call = max(call, germ_in[7u * c + u32(i32(y) + d.y) * P.w + u32(i32(x) + d.x)] * P.call_keep);
            }
        } else if (P.muster_q2 > 0.0 && own > P.muster_q2 && x > 0u && y > 0u && x + 1u < P.w && y + 1u < P.h) {
            for (var q = 0u; q < 8u; q++) {
                let d = NEIGH8[q];
                call = max(call, germ_in[7u * c + u32(i32(y) + d.y) * P.w + u32(i32(x) + d.x)] * P.call_keep);
            }
        }
        germ_out[6u * c + i] = nm;
        germ_out[7u * c + i] = call;
        // The mass: part of the way to its 3 x 3 mean, kept, plus
        // the cell's holders; the go call where a holder went, else the
        // loudest neighbour's x `call_keep` through cells holding a mass.
        if (P.mass_go > 0.0) {
            let mo = germ_in[8u * c + i];
            var mm = 0.0;
            var mn = 0.0;
            var go = 0.0;
            for (var dy = -1; dy <= 1; dy++) {
                for (var dx = -1; dx <= 1; dx++) {
                    let j = u32(i32(y) + dy) * P.w + u32(i32(x) + dx);
                    if (agar[j] != 0u) {
                        mm += germ_in[8u * c + j];
                        mn += 1.0;
                        if (dx != 0 || dy != 0) { go = max(go, germ_in[9u * c + j] * P.call_keep); }
                    }
                }
            }
            let holds = f32((mk >> 12u) & 0xFFFu);
            germ_out[8u * c + i] = mix(mo, mm / max(mn, 1.0), select(P.muster_spread, P.mass_spread, P.mass_spread > 0.0)) * P.mass_keep + holds * (1.0 - P.mass_keep);
            if ((mk & MU_GO) != 0u) { go = 1.0; } else if (mo < 0.3 * P.mass_go) { go = 0.0; }
            germ_out[9u * c + i] = go;
        }
    }
    if (al) {
        let na = asum / n * P.alarm_keep;
        germ_out[c + i] = na;
        scar_step(i, na);
    }
    // The crater, after the soil, on the trail and each species' field.
    if ((P.scorched & 1u) != 0u) {
        let left = crater_at(i);
        if (left > 0.0) {
            let f = 1.0 - (1.0 - P.scorch_keep) * min(left / P.scorch_full, 1.0);
            trail_out[i] *= f;
            for (var s = 0u; s < nsp(); s++) { sp_out[s * c + i] *= f; }
            crater_set(i, left - 1.0);
        }
    }
    crust_step(i, trail_out[i]);
}

// The scent's 3 x 3 spread read each cell's ground, lay, pile and scent
// nine times, a thread a cell. Now a workgroup takes a 16 x 16 tile of
// cells and reads the tile and its one-cell rim once into workgroup memory
// (each cell's scent plus what it lays, or not open), then spreads from
// there, adding the same terms in the same order, so the scent is the same
// to the bit (2026-12-02, the performance thread: scent was 14% of planet
// 11's GPU step on the 1070 and 19% of planet 12's; tiled it went from
// 0.436 to 0.240 ms a step on planet 11 and from 0.799 to 0.509 on planet
// 12, and a planet 11 league game played the same).
var<workgroup> scent_on: array<u32, 324>;
var<workgroup> scent_v: array<f32, 324>;
@compute @workgroup_size(256)
fn scent(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    let tiles = (P.w + TRAIL_TILE - 1u) / TRAIL_TILE;
    let x0 = (wg.x % tiles) * TRAIL_TILE;
    let y0 = (wg.x / tiles) * TRAIL_TILE;
    // Tile cell k is dish cell (x0 + k % 18 - 1, y0 + k / 18 - 1).
    for (var k = li; k < TRAIL_RIM * TRAIL_RIM; k += 256u) {
        let gx = x0 + k % TRAIL_RIM;
        let gy = y0 + k / TRAIL_RIM;
        var on = 0u;
        if (gx >= 1u && gy >= 1u && gx <= P.w && gy <= P.h) {
            let j = (gy - 1u) * P.w + gx - 1u;
            if (open(j)) {
                on = 1u;
                // A reached pile lays `fed` of its scent (the CPU's
                // `fed_scent`), and a crystal its share left of that.
                // Since 12-01 a crystal the ceiling counts lays `fed` only
                // while the slime holds it (`pile_dim`): under `crystal_keep`
                // the latch made a crystal lost an hour ago as faint as one
                // it sits on, so nothing drew the slime back to it (the
                // behaviour plan's finding 1; on planet 2 of run 1796057729
                // main walked off its two big crystals after 5:00, let them
                // go and shrank to 33,714 walkers, and with this grew to
                // 60,357). Held ones stay faint: full smell on held food
                // packed the slime onto it (dead ends 11-07, 11-10).
                var l = lay[j];
                let pj = pile[j];
                if (l != 0.0 && pj != 0u) {
                    if (pile_dim(pj - 1u)) { l *= P.fed; }
                    if (world(CRYSTALS)) { l *= piles[pj - 1u].left; }
                }
                scent_v[k] = scent_in[j] + l;
            }
        }
        scent_on[k] = on;
    }
    workgroupBarrier();
    let x = x0 + li % TRAIL_TILE;
    let y = y0 + li / TRAIL_TILE;
    if (x >= P.w || y >= P.h) { return; }
    let i = y * P.w + x;
    atomicStore(&claim[i], NONE);
    if (P.sick_steps > 0u) { atomicStore(&gdep[i], 0u); }
    if (cycles()) { atomicStore(&gdep[P.w * P.h + i], 0u); atomicStore(&gdep[2u * P.w * P.h + i], 0u); }
    // The births that spent the budding allowance, taken off in `trail`.
    if (P.bud_rate > 0.0) { atomicStore(&gdep[3u * P.w * P.h + i], 0u); }
    if (P.muster_lay > 0.0) { atomicStore(&gdep[4u * P.w * P.h + i], 0u); }
    // The levels' marks (`level_mix`), set in `breed`, read in `born`.
    if (P.level_mix > 0.0) { atomicStore(&gdep[5u * P.w * P.h + i], 0u); }
    // Cleared whenever the walk pass counts (`grazes`), not only with
    // `graze_w`: with growth on and grazing's weight 0 the counts piled up
    // tick on tick, so every walker that had ever stood on a cell ate its
    // grass again (found 2026-11-11 reading for the species port; the
    // one-tick twin started from fresh counts and could not see it).
    if (grazes()) { atomicStore(&gcount[i], 0u); }
    // The counts, a block a species (and a class).
    let c = P.w * P.h;
    let m = nblk();
    for (var s = 0u; s < m; s++) {
        let o = s * c + i;
        atomicStore(&dep[o], 0u);
        if (P.sick_steps > 0u) { atomicStore(&sdep[o], 0u); }
        if (explore() > 0u) { atomicStore(&edep[o], 0u); atomicStore(&edep[o + m * c], 0u); }
        if (bshare() > 0.0) { atomicStore(&bdep[o], 0u); atomicStore(&bdep[o + m * c], 0u); }
        if (cycles()) { atomicStore(&bdep[o + 2u * m * c], 0u); atomicStore(&bdep[o + 3u * m * c], 0u); }
    }
    if (i == 0u) { S.t = S.t + 1u; }
    // This cell's place in the tile, rim included.
    let ki = (y - y0 + 1u) * TRAIL_RIM + x - x0 + 1u;
    if (scent_on[ki] == 0u || x == 0u || y == 0u || x + 1u == P.w || y + 1u == P.h) { scent_out[i] = 0.0; return; }
    var sum = 0.0; var n = 0.0;
    for (var dy = 0u; dy < 3u; dy++) {
        for (var dx = 0u; dx < 3u; dx++) {
            let k = (y - y0 + dy) * TRAIL_RIM + x - x0 + dx;
            if (scent_on[k] != 0u) {
                sum += scent_v[k];
                n += 1.0;
            }
        }
    }
    var v = sum / n * P.scent_keep;
    // A wall lets `wall_scent` of the scent spread into it stay.
    if (world(WALLS) && (ground[i] & SCENT_WALL) != 0u) { v *= P.wall_scent; }
    scent_out[i] = v;
}

// What a pixel is drawn from: the trail, or walkers a cell.
fn shown(i: u32) -> f32 {
    if (P.field == 1u) { return f32(atomicLoad(&occ[i])); }
    return trail_in[i];
}

// The soft curve's reference, p99.9 of the shown field over cells above 0:
// a 512-bin histogram of log2 (8 bins an octave from 2^-16 to 2^48), summed
// in workgroup memory first so the global bins see one add a workgroup. (It
// had 256 bins, to 2^16, until the review of 2026-11-11: a trail laid at
// 2,000 passed that and 0.66% of cells clipped to full brightness.)
const BINS: u32 = 512u;
var<workgroup> local: array<atomic<u32>, 512>;

@compute @workgroup_size(256)
fn histogram(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    atomicStore(&local[li], 0u);
    atomicStore(&local[li + 256u], 0u);
    workgroupBarrier();
    let i = gid.x;
    if (i < P.w * P.h) {
        let v = shown(i);
        if (v > 0.0) {
            let b = u32(clamp((log2(v) + 16.0) * 8.0, 0.0, f32(BINS - 1u)));
            atomicAdd(&local[b], 1u);
        }
    }
    workgroupBarrier();
    for (var j = li; j < BINS; j += 256u) {
        let c = atomicLoad(&local[j]);
        if (c > 0u) { atomicAdd(&hist[j], c); }
    }
}

@compute @workgroup_size(1)
fn top() {
    var total = 0u;
    for (var j = 0u; j < BINS; j++) { total += atomicLoad(&hist[j]); }
    let want = max(total / 1000u, 1u);
    var seen = 0u;
    var b = BINS;
    loop {
        if (b == 0u) { break; }
        b -= 1u;
        seen += atomicLoad(&hist[b]);
        if (seen >= want) { break; }
    }
    // The bin's upper edge.
    S.top = exp2((f32(b) + 1.0) / 8.0 - 16.0);
    for (var j = 0u; j < BINS; j++) { atomicStore(&hist[j], 0u); }
}

// A value's brightness, 0 to 1, by the picked curve.
fn bright(v: f32) -> f32 {
    if (v <= 0.0) { return 0.0; }
    if (P.curve == 0u) { return 1.0 - exp(-v / P.knee); }
    return pow(clamp(v / S.top, 0.0, 1.0), P.gamma);
}

@compute @workgroup_size(256)
fn draw(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= P.w * P.h) { return; }
    let v = shown(i);
    let g = bright(v);
    var c = vec3<f32>(0.0, 0.0, 0.0);
    if (agar[i] == 0u) {
        if (P.colour == 0u) {
            c = vec3<f32>(8.0, 14.0, 18.0);
            // The Larder World as the CPU's `BigDish::image` draws it: a
            // wall's brightness is its health (a worn wall dims toward the
            // rock colour), rock apart from the world's edge.
            if (P.world != 0u) {
                let g = ground[i];
                if ((g & WALL) != 0u) {
                    var left = 1.0;
                    if (P.hp > 0.0) { left = min(health[i] / P.hp, 1.0); }
                    let a = 0.25 + 0.75 * max(left, 0.0);
                    c = vec3<f32>(34.0 + 116.0 * a, 30.0 + 120.0 * a, 28.0 + 130.0 * a);
                } else if ((g & ROCK) != 0u) {
                    c = vec3<f32>(34.0, 30.0, 28.0);
                }
            }
        }
    } else if (nsp() > 0u && P.field == 0u) {
        // Species: each field in its own colour through the same curve
        // (the soft curve's reference is the total's), the colours added
        // (examples/bigdish.rs `style=species`), on the amber ground or black.
        if (P.colour == 0u) {
            let sg = 1.0 - exp(-scent_in[i] / 60.0);
            c = vec3<f32>(12.0 + 30.0 * sg, 22.0 + 26.0 * sg, 26.0 + 10.0 * sg);
        }
        let cols = array<vec3<f32>, 4>(vec3<f32>(255.0, 170.0, 60.0), vec3<f32>(60.0, 200.0, 220.0), vec3<f32>(190.0, 110.0, 255.0), vec3<f32>(120.0, 230.0, 90.0));
        for (var s = 0u; s < nsp(); s++) { c += cols[s] * bright(sp_in[s * P.w * P.h + i]); }
    } else if (P.colour == 0u) {
        // The game's amber (`BigDish::image`): scent tints the ground.
        let sg = 1.0 - exp(-scent_in[i] / 60.0);
        var base = vec3<f32>(12.0 + 30.0 * sg, 22.0 + 26.0 * sg, 26.0 + 10.0 * sg);
        // The Larder World (`BigDish::image`): wet ground bluer; a
        // crystal's glow is its charge, full bright cyan, drained ground
        // again, with nothing drawn in between.
        if (P.world != 0u) {
            if ((ground[i] & WET) != 0u) { base = vec3<f32>(base.x * 0.7, base.y * 0.9, base.z + 16.0); }
            let pg = ground[i] & PILE_BITS;
            if (world(CRYSTALS) && pg != 0u && piles[pg - 1u].full > 0.0) { base += (vec3<f32>(140.0, 235.0, 255.0) - base) * (charge[i] / piles[pg - 1u].full); }
        }
        c = base + (vec3<f32>(255.0, 190.0, 90.0) - base) * g;
    } else {
        c = vec3<f32>(255.0 * g);
    }
    // Grazing: the grass in green under the mould, so the bare ground a
    // body leaves behind shows.
    if (graze_w() != 0.0 && agar[i] != 0u) { c += vec3<f32>(6.0, 30.0, 10.0) * grass[i]; }
    // With contagion on, the germ in red, full at four times the catch
    // level (the looks report's `style=sick`).
    if (P.sick_steps > 0u && agar[i] != 0u) {
        let gs = sqrt(clamp(germ_in[i] / (4.0 * max(P.catch_at, 1.0e-6)), 0.0, 1.0));
        c = vec3<f32>(max(c.x, 255.0 * gs), c.y * (1.0 - 0.8 * gs), c.z * (1.0 - 0.8 * gs));
    }
    // The gas cloud (11-14) as a violet haze over the ground and the mould
    // in it, the field itself: 40% strong where the cloud is at the level
    // that puts a walker to sleep (`gas_sleep`), faint as it thins (at
    // twice that, the first try, a volley's cloud washed the whole screen
    // violet). Added, so the mould under it keeps its own colour too.
    if (P.gas_keep > 0.0 && agar[i] != 0u) {
        let gh = 1.0 - exp(-germ_in[2u * P.w * P.h + i] / max(2.0 * gas_sleep(), 1.0e-3));
        c += vec3<f32>(45.0, 22.0, 90.0) * gh;
    }
    // The crater on the ground (owner, 2026-11-14 08:40Z, of the scorch
    // and alarm trails: "They should be visible though" "100%"), the field
    // itself, added as the gas is so the mould on it keeps its colour.
    // Crater (`crater_at`, fine steps left) is an ember, full while at
    // least `scorch_full` steps are left and fading as the count runs out:
    // it is the burn Scorch leaves. On 11-12 04:38Z the owner turned down a
    // dark char painted at every shot's hit; this is no paint: it is on
    // exactly the cells the mould shuns, for exactly as long, and gone when
    // the field is.
    // The alarm is not painted here since 2026-11-17 (the look lane, this
    // pass only). It was a sharp green by the same rule (a yellow was lost
    // on the gold mould, 11-14), full from an alarm of about 20, made for
    // the Alarm trail card, which Bait replaced the same day (09:02Z).
    // Since the flinch (11-15) every shot lays an alarm of 50, so the green
    // lay over the ground and the slime round a firing squad all game: the
    // view takes this colour as the slime's hue and the soil's tint, so the
    // slime went lime and the ground mint in cell-sized blobs (planning
    // review, 11-17). The view now shows the alarm itself, on the slime it
    // acts on, as the slime's own colour (`view.wgsl`, `flush_at`;
    // `Reports/flinch-look-2026-11-17/`).
    if (P.world != 0u && agar[i] != 0u) {
        if ((P.scorched & 1u) != 0u) {
            let left = crater_at(i);
            if (left > 0.0) {
                let cf = min(left / max(P.scorch_full, 1.0), 1.0);
                c += vec3<f32>(120.0, 36.0, 8.0) * cf;
            }
        }
    }
    // The look the view shades from (byte 2, the wound, is the trail pass's).
    let thick = u32(clamp(g, 0.0, 1.0) * 255.0);
    let crowd = min(atomicLoad(&occ[i]), 255u);
    let smell = u32(clamp(1.0 - exp(-scent_in[i] / 60.0), 0.0, 1.0) * 255.0);
    look[i] = thick | (crowd << 8u) | (look[i] & 0x00FF0000u) | (smell << 24u);
    // The panel, premultiplied, over the dish.
    let o = hud[i];
    let a = f32(o >> 24u) / 255.0;
    let hc = vec3<f32>(f32(o & 255u), f32((o >> 8u) & 255u), f32((o >> 16u) & 255u));
    c = hc + c * (1.0 - a);
    let q = vec3<u32>(clamp(c, vec3<f32>(0.0), vec3<f32>(255.0)));
    frame[i] = q.x | (q.y << 8u) | (q.z << 16u) | (255u << 24u);
}

// ---- The Larder World's passes (W1b, 2026-11-11) ----
// The CPU's order in a fine step: the move (blocked walkers bite walls),
// then eating, then conversion and jumps, then the trail and the scent.
// Here: `walls` and the crystal passes run after `walk` and before
// `convert` and the jumps, each only while the world has what it acts on.

// The bites a wall cell took this tick, applied as the CPU's `bite_walls`
// does (one `wall_bite` at a time); at 0 it turns to rubble: agar again,
// wet, open to scent. A thread a cell; only dispatched once a wall exists.
@compute @workgroup_size(256)
fn walls(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= P.w * P.h) { return; }
    let n = atomicLoad(&bites[i]);
    if (n == 0u) { return; }
    atomicStore(&bites[i], 0u);
    atomicAdd(&wstat[0], n);
    var hp = health[i];
    for (var q = 0u; q < n; q++) { hp -= P.bite; }
    if (hp <= 0.0 && (ground[i] & WALL) != 0u) {
        ground[i] = (ground[i] & ~(WALL | SCENT_WALL)) | WET;
        agar[i] = 1u;
        health[i] = 0.0;
        atomicAdd(&wstat[1], 1u);
    } else {
        health[i] = hp;
    }
}

// Eating (the CPU's `eat_crystals`): the n walkers on a crystal cell each
// take min(`eat`, charge / n), from the charge as the pass began, one
// after another floored at 0. A thread a listed crystal cell.
@compute @workgroup_size(256)
fn eat(@builtin(global_invocation_id) gid: vec3<u32>) {
    let q = gid.x;
    // In a garden every cell (a thread each), else the crystal cells.
    var i = q;
    if (garden()) {
        if (q >= P.w * P.h) { return; }
    } else {
        if (q >= P.npc) { return; }
        i = pcell[q];
    }
    var t = 0.0;
    // The origin's die-back (`Settings::no_eat`, bit 2): nobody eats.
    if ((P.deep_wall & 4u) != 0u) {
        share[i] = 0.0;
        return;
    }
    let n = atomicLoad(&occ[i]);
    // With the life cycle a dormant walker counts in n, as on the CPU, but
    // takes nothing (only ordinary walkers eat).
    var eaters = n;
    if (cycles()) { eaters = n - atomicLoad(&gdep[2u * P.w * P.h + i]); }
    if (((ground[i] & PILE_BITS) != 0u || garden()) && n > 0u) {
        var c = charge[i];
        t = min(P.eat, c / f32(n));
        // **Food springs** (11-30 / 12-01, `Settings::spring`): the crystal
        // gives `food_spring` x its charge a fine step, shared among its
        // drinkers (last tick's covered cells), never more than `eat` each.
        if (P.food_spring > 0.0 && world(KEEP) && !garden()) {
            let p = (ground[i] & PILE_BITS) - 1u;
            t = min(P.eat, P.food_spring * max(piles[p].sum, 0.0) / max(f32(piles[p].covered), 1.0));
        }
        // With `KEEP` (2026-11-21, the owner: crystals never run out from
        // eating, only the squad empties one) the cell keeps its charge:
        // the walkers take their share and `pilesum` counts it.
        if (t > 0.0 && !world(KEEP)) {
            for (var m = 0u; m < eaters; m++) { c = max(c - t, 0.0); }
            charge[i] = c;
        }
    }
    share[i] = t;
}

// Each pile's charge and cells still crystal, summed in a workgroup (one a
// pile): each thread a stride of the pile's run, then a tree. The CPU sums
// in f64; this f32 tree is within a few parts in 10^7 of it. Also the
// share left, for the scent.
var<workgroup> psum: array<f32, 256>;
var<workgroup> pcnt: array<u32, 256>;
var<workgroup> pate: array<f32, 256>;
var<workgroup> pcov: array<u32, 256>;
var<workgroup> pdread: array<f32, 256>;

@compute @workgroup_size(256)
fn pilesum(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    let p = wid.x;
    let start = piles[p].start;
    let count = piles[p].count;
    var s = 0.0;
    var c = 0u;
    var a = 0.0;
    var v = 0u;
    var dr = 0.0;
    let keep = world(KEEP);
    let dreads = P.dread_keep > 0.0;
    for (var q = li; q < count; q += 256u) {
        let i = pcell[start + q];
        if ((ground[i] & PILE_BITS) == p + 1u) {
            s += charge[i];
            c += 1u;
            if (charge[i] > 0.0 && atomicLoad(&occ[i]) > 0u) { v += 1u; }
            // What the slime ate here this tick (`KEEP`): each ordinary
            // walker's share, as `eat` gave it.
            if (keep) {
                var eaters = atomicLoad(&occ[i]);
                if (cycles()) { eaters = eaters - atomicLoad(&gdep[2u * P.w * P.h + i]); }
                a += share[i] * f32(eaters);
            }
        }
    }
    // The dead on and round it (`dread_at`): every cell within twice the
    // radius of its first cells (its listed run, which the squad's
    // draining does not shrink) of its centre. A squad camped on a crystal
    // kills the slime coming in at its rim, not on it: in the 12-05
    // clearing test, summed over its own cells alone, the dead fell from
    // 306 after the first wipe to 62 at the let-go while the bursts killed
    // hundreds round the rim, so the crystal called the slime back within
    // seconds of the let-go.
    if (dreads) {
        let cc = piles[p].centre;
        let cx = i32(cc & 0xFFFFu);
        let cy = i32(cc >> 16u);
        let rr = 2.0 * sqrt(f32(count) / 3.14159265);
        let R = i32(ceil(rr));
        let side = u32(2 * R + 1);
        for (var q = li; q < side * side; q += 256u) {
            let x = cx - R + i32(q % side);
            let y = cy - R + i32(q / side);
            let dx = f32(x - cx);
            let dy = f32(y - cy);
            if (x < 0 || y < 0 || x >= i32(P.w) || y >= i32(P.h) || dx * dx + dy * dy > rr * rr) { continue; }
            dr += dread_at(u32(y) * P.w + u32(x));
        }
    }
    psum[li] = s;
    pcnt[li] = c;
    pate[li] = a;
    pcov[li] = v;
    pdread[li] = dr;
    workgroupBarrier();
    for (var k = 128u; k > 0u; k >>= 1u) {
        if (li < k) {
            psum[li] += psum[li + k];
            pcnt[li] += pcnt[li + k];
            pate[li] += pate[li + k];
            pcov[li] += pcov[li + k];
            pdread[li] += pdread[li + k];
        }
        workgroupBarrier();
    }
    if (li == 0u) {
        // A running total in 4096ths, as a u32 in the pile's eighth word
        // (`Engine::pile_eaten` reads it; a world that flows sums twice a
        // tick, which the host halves).
        if (keep) { piles[p]._b = bitcast<f32>(bitcast<u32>(piles[p]._b) + u32(round(pate[0] * 4096.0))); }
        let full = piles[p].full * f32(pcnt[0]);
        piles[p].sum = psum[0];
        piles[p].cells = pcnt[0];
        piles[p].covered = pcov[0];
        // The dead on and round it, fading (0 with dread off).
        piles[p].dread = pdread[0];
        var left = 1.0;
        if (full > 0.0) { left = max(psum[0] / full, 0.0); }
        piles[p].left = left;
    }
}

// Flow (`crystal_flow`): each crystal cell's charge relaxes toward its
// pile's mean, then regrows (`crystal_regrow`) toward full, as the CPU's
// `eat_crystals` does after the eating. A thread a listed crystal cell.
@compute @workgroup_size(256)
fn flow(@builtin(global_invocation_id) gid: vec3<u32>) {
    let q = gid.x;
    if (q >= P.npc) { return; }
    let i = pcell[q];
    let p = ground[i] & PILE_BITS;
    if (p == 0u) { return; }
    var c = charge[i];
    if (P.flow > 0.0) {
        let mean = piles[p - 1u].sum / f32(piles[p - 1u].cells);
        c += P.flow * (mean - c);
    }
    let full = piles[p - 1u].full;
    if (P.regrow > 0.0 && c < full) { c += P.regrow * (full - c); }
    charge[i] = c;
}

// A wall (`Engine::build_wall`, the CPU's `build_wall`): the agar cells
// whose centres lie within `wb.r` of the segment leave the agar and lose
// their trail and charge (a crystal cell leaves its pile); scent cells
// under it lose their scent and, unless the wall lets scent through,
// close. A thread a cell of the wall's box.
@compute @workgroup_size(256)
fn build(@builtin(global_invocation_id) gid: vec3<u32>) {
    let q = gid.x;
    if (q >= wb.bw * wb.bh) { return; }
    let x = wb.x0 + q % wb.bw;
    let y = wb.y0 + q / wb.bw;
    if (x >= P.w || y >= P.h) { return; }
    let i = y * P.w + x;
    let px = f32(x) + 0.5;
    let py = f32(y) + 0.5;
    let dx = wb.bx - wb.ax;
    let dy = wb.by - wb.ay;
    let len2 = max(dx * dx + dy * dy, 1.0e-6);
    let t = clamp(((px - wb.ax) * dx + (py - wb.ay) * dy) / len2, 0.0, 1.0);
    let ex = px - wb.ax - t * dx;
    let ey = py - wb.ay - t * dy;
    if (sqrt(ex * ex + ey * ey) > wb.r) { return; }
    let was_open = agar[i] != 0u || (ground[i] & SCENT_WALL) != 0u;
    if (agar[i] != 0u) {
        agar[i] = 0u;
        var g = (ground[i] & ~PILE_BITS) | WALL;
        if (wb.scent != 0u) { g |= SCENT_WALL; }
        ground[i] = g;
        health[i] = wb.hp;
        charge[i] = 0.0;
        trail_in[i] = 0.0;
        trail_out[i] = 0.0;
        let c = P.w * P.h;
        for (var s = 0u; s < nsp(); s++) {
            sp_in[s * c + i] = 0.0;
            sp_out[s * c + i] = 0.0;
        }
    }
    if (was_open) {
        scent_in[i] = 0.0;
        scent_out[i] = 0.0;
    }
}

// A walker a new wall covers looks for the nearest free agar cell, ring by
// ring out to `wb.reach`, in the CPU's order within a ring, and claims it
// (lowest walker wins); `settle` moves the winners to its centre and
// `unclaim` clears the claims. `Engine::build_wall` runs rounds until no
// walker finds a cell, so walkers that lost one try the next. The CPU
// moves them one at a time in walker order, so the cells they land on can
// differ.
//
// One with nowhere free near stayed in the wall, as on the CPU, until
// 2026-11-22 (the owner: "sometimes walkers get stuck in walls/doors when
// building and it becomes a problem for winning"): in slime packed one a
// cell wider than the reach it found nothing, and there no gun's shot
// reached it (`stops`) and a step of a cell could not leave a wall thicker
// than that (`wall_between`), so the planet's mass never reached 0. Now
// `build_wall` runs more rounds four times as far, then one with the
// top bit of `wb.reach` set (`squeeze`): the nearest agar cell, full or
// not, no claim, so every walker it covers comes out, over the crowd limit
// for a while if it must (the crowd limit only stops a walker stepping
// into a full cell; one over it thins as the slime moves).
fn squeeze() -> bool {
    return (wb.reach & 0x80000000u) != 0u;
}

@compute @workgroup_size(256)
fn evict(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n) { return; }
    icell[k] = NONE;
    // Only a living walker, as the CPU's `build_wall`: an empty slot
    // (growth) keeps a stale place and no count. (Before 2026-11-11 an
    // empty slot under a new wall moved too, taking 1 from a count that did
    // not hold it, which could wrap to 2^32 - 1 and close the cell for
    // good, and adding a walker nobody was to the cell it found.) Spores
    // and the dead hold no cell (the life cycle).
    if (!lives(k)) { return; }
    let st = (spec[k] >> 9u) & 3u;
    if (P.cyc != 0u && st == L_DEAD) { return; }
    // A spore in flight over the new wall is moved too, in the last round
    // (`squeeze`), to the nearest agar cell, still flying: it holds no
    // cell, so no count or claim (2026-11-23, the owner's planet 5, the
    // Sporer: 26 spores stayed over his walls to the end. A spore steps
    // only onto agar with no wall between, so one inside a wall thicker
    // than its step never moved again, never landed, and no shot kills a
    // spore, so the planet could not be won; the CPU leaves them).
    let spore = P.cyc != 0u && st == L_SPORE;
    let squeezed = squeeze();
    if (spore && !squeezed) { return; }
    let wk = walkers[k];
    let here = cell(wk.x, wk.y);
    if (here == NONE || agar[here] != 0u) { return; }
    let cx = i32(wk.x);
    let cy = i32(wk.y);
    let reach = i32(wb.reach & 0x7FFFFFFFu);
    for (var d = 1; d <= reach; d++) {
        for (var oy = -d; oy <= d; oy++) {
            let edge = oy == -d || oy == d;
            var ox = -d;
            loop {
                if (ox > d) { break; }
                let nx = cx + ox;
                let ny = cy + oy;
                if (nx >= 0 && ny >= 0 && nx < i32(P.w) && ny < i32(P.h)) {
                    let j = u32(ny) * P.w + u32(nx);
                    if (spore && agar[j] != 0u) {
                        walkers[k] = vec4<f32>(f32(nx) + 0.5, f32(ny) + 0.5, wk.z, wk.w);
                        return;
                    }
                    if (agar[j] != 0u && (squeezed || P.crowd == 0u || atomicLoad(&occ[j]) < P.crowd)) {
                        if (P.crowd > 0u && !squeezed) { atomicMin(&claim[j], k); }
                        icell[k] = j;
                        // Walkers that found a cell this round (`build_wall`
                        // runs rounds until none does).
                        atomicAdd(&wstat[2], 1u);
                        return;
                    }
                }
                if (edge) { ox += 1; } else { ox += 2 * d; }
            }
        }
    }
}

@compute @workgroup_size(256)
fn settle(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n) { return; }
    let j = icell[k];
    if (j == NONE) { return; }
    if (P.crowd > 0u && !squeeze() && atomicLoad(&claim[j]) != k) { return; }
    let wk = walkers[k];
    atomicSub(&occ[cell(wk.x, wk.y)], 1u);
    atomicAdd(&occ[j], 1u);
    walkers[k] = vec4<f32>(f32(j % P.w) + 0.5, f32(j / P.w) + 0.5, wk.z, 0.0);
    icell[k] = NONE;
}

@compute @workgroup_size(256)
fn unclaim(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= P.w * P.h) { return; }
    atomicStore(&claim[i], NONE);
}

// ---------------------------------------------- the squad (Larder World W2a)
// The CPU twins and the order of a frame: `src/mould/squad.rs`. Before the
// frame's first tick: `shots`, then `strike` and `cut`, then `smell`; after
// its last: `units` and `harvest`.

// The largest r with r * r <= r2.
fn isqrt(r2: u32) -> i32 {
    var r = 0;
    loop {
        let n = r + 1;
        if (u32(n * n) > r2) { break; }
        r = n;
    }
    return r;
}

// Whether a shot stops at cell i: slime, or a walker in a crater (which
// holds no trail; `squad::shots`), or a set walker (`set_scar`), which
// lays none either. Without the last, set slime whose trail had faded let
// every bullet through: the owner's planet 3 round of 2026-11-19 ended on
// 41 set walkers that 3,200 shots in 85 s never hit (`setc_at`'s count
// is last tick's, as `stops` reads the trail).
fn stops(i: u32) -> bool {
    return enemy_trail(i) >= P.slime || ((P.scorched & 1u) != 0u && crater_at(i) > 0.0 && enemy_occ(i) > 0u) || (P.set_scar > 0.0 && atomicLoad(&news[setc_at() + i]) > 0u);
}

// What a seeking shot's catch strikes (`squad::trace`): a cell that stops
// a shot or holds a live walker.
fn seeks(i: u32) -> bool {
    return stops(i) || enemy_occ(i) > 0u;
}

// A seeking shot's catch at cell i of its line (`squad::caught`): out to
// `reach` cells along (sx, sy) both ways, nearest first, the plus side
// before the minus, the first cell that `seeks`; a side ends at the dish's
// edge or the first cell off the agar.
fn caught(i: u32, sx: i32, sy: i32, reach: u32) -> u32 {
    let x = i32(i % P.w);
    let y = i32(i / P.w);
    var open_p = true;
    var open_m = true;
    for (var o = 1; o <= i32(reach); o++) {
        if (open_p) {
            let cx = x + o * sx;
            let cy = y + o * sy;
            if (cx >= i32(P.w) || cy >= i32(P.h)) {
                open_p = false;
            } else {
                let c = u32(cy) * P.w + u32(cx);
                if (agar[c] == 0u) { open_p = false; } else if (seeks(c)) { return c; }
            }
        }
        if (open_m) {
            let cx = x - o * sx;
            let cy = y - o * sy;
            if (cx < 0 || cy < 0) {
                open_m = false;
            } else {
                let c = u32(cy) * P.w + u32(cx);
                if (agar[c] == 0u) { open_m = false; } else if (seeks(c)) { return c; }
            }
        }
        if (!open_p && !open_m) { break; }
    }
    return NONE;
}

// Each shot walks its cells and stops at the first off the agar (a wall or
// rock: no hit) or the first that looks like slime (the hit), or a walker
// in a crater (2026-11-12). A seeking shot (its catch in `ar2`'s high 16
// bits, `squad::pack`; the gun-system review's step C, 2026-11-16) stops
// at a live walker on its line too, and with a catch, if its line misses,
// strikes the first cell beside it that stops a shot or holds a walker
// (`caught`), not sunk (`squad::trace`; catching beside before the line's
// own hit struck the thin fringe and killed fewer). The owner, 2026-11-11 16:48Z: "Gun fire should
// hit the first slime in its path". With the sink (`shot_sink`, 2026-11-12)
// the blast then sinks in: on along the line while the cells are agar and
// within the sink's reach of the first hit, to the last that stops a shot
// (`squad::sink`).
@compute @workgroup_size(256)
fn shots(@builtin(global_invocation_id) gid: vec3<u32>) {
    let q = gid.x;
    if (q >= P.nshots) { return; }
    let s = SQ.shots[q];
    // Its seek (`squad::SEEKS`, `squad::CATCH`): it stops at live walkers
    // too, and its catch.
    let seek = s.ar2 >> 16u;
    let walks = (seek & 0x8000u) != 0u;
    let reach = seek & 0x7FFFu;
    let over = (s.count & OVER) != 0u;
    let count = s.count & ~OVER;
    // Across the line's longer leg (`squad::catch_side`).
    var sx = 0;
    var sy = 1;
    if (reach > 0u && count > 0u) {
        let a = SQ.path[s.start];
        let b = SQ.path[s.start + count - 1u];
        if (abs(i32(b % P.w) - i32(a % P.w)) < abs(i32(b / P.w) - i32(a / P.w))) { sx = 1; sy = 0; }
    }
    var hit = NONE;
    var m = 0u;
    // Its height from its first cell, for a scarp's face it goes down
    // (`falls`, `squad::face_ways`).
    var top = 0u;
    if (count > 0u) { top = ground[SQ.path[s.start]] >> 16u; }
    for (; m < count; m++) {
        let i = SQ.path[s.start + m];
        if (agar[i] == 0u) {
            // A turret's shell flies on over a wall (`squad::shots`).
            if (over && over_wall(i)) { continue; }
            if (falls(i, top)) { top = ground[i] >> 16u; continue; }
            break;
        }
        top = ground[i] >> 16u;
        if (stops(i) || (walks && enemy_occ(i) > 0u)) { hit = i; break; }
    }
    // A line that misses: a seeking shot with a catch looks beside it, up
    // to where it ended, for slime or a walker, and strikes the first.
    if (hit == NONE && reach > 0u) {
        for (var n = 0u; n < m; n++) {
            let c = caught(SQ.path[s.start + n], sx, sy, reach);
            if (c != NONE) { SQ.sout[q].hit = c; return; }
        }
    }
    if (hit != NONE && P.shot_sink > 0.0) {
        let reach2 = u32(floor(P.shot_sink * f32(s.r2)));
        let hx = i32(hit % P.w);
        let hy = i32(hit / P.w);
        var deep = hit;
        for (var n = m + 1u; n < count; n++) {
            let c = SQ.path[s.start + n];
            let dx = i32(c % P.w) - hx;
            let dy = i32(c / P.w) - hy;
            if (agar[c] == 0u || u32(dx * dx + dy * dy) > reach2) { break; }
            if (stops(c)) { deep = c; }
        }
        hit = deep;
    }
    SQ.sout[q].hit = hit;
}

// A spray droplet's own flight and pace (the CPU's `big::spray_timer`,
// `big::spray_pace`), keyed on its slot alone: the longer half of `steps`,
// and 0.35 to 1 of the spray's first speed.
fn spray_hash(k: u32) -> u32 { return lowbias32(k ^ 0x5BD1E995u); }
fn spray_timer(k: u32, steps: u32) -> u32 {
    let s = max(steps, 1u);
    return s - spray_hash(k) % ((s + 1u) / 2u);
}
fn spray_pace(k: u32) -> f32 { return 0.35 + 0.65 * unit(spray_hash(k)); }
// Whether slot `k`'s kill sprays at the row's share (the CPU's
// `big::spray_picked`): its own hash, apart from the flight's and pace's.
fn spray_picked(k: u32) -> bool { return (lowbias32(k ^ 0x68E31DA4u) >> 16u) < (P.tick_steps >> 8u); }

// Whether cell c is inside shot q's strike.
fn struck(c: u32, q: u32) -> bool {
    let hit = SQ.sout[q].hit;
    if (hit == NONE) { return false; }
    let dx = i32(c % P.w) - i32(hit % P.w);
    let dy = i32(c / P.w) - i32(hit / P.w);
    return u32(dx * dx + dy * dy) <= SQ.shots[q].r2;
}

// A living walker on a struck cell dies as a starving one does (`life`),
// counted for the first shot that struck it. Growth must be on: an empty
// slot is how a walker dies here.
@compute @workgroup_size(256)
fn strike(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !lives(k)) { return; }
    // Spores in flight and the dead are missed (`squad::shots`); a struck
    // walker is dead as well as gone (the CPU's `kill`).
    let st = state(k);
    if (st == L_SPORE || st == L_DEAD) { return; }
    // In a garden the player's walkers are not struck (`Garden::shots`).
    if (garden() && species_of(k) == OWN_SP) { return; }
    let wk = walkers[k];
    let c = cell(wk.x, wk.y);
    for (var q = 0u; q < P.nshots; q++) {
        if (struck(c, q)) {
            // A lump's armoured member is hurt (`armoured`), not counted (it
            // lost no mass).
            amber_blow(k, c);
            if (armoured(k)) { return; }
            atomicSub(&occ[c], 1u);
            atomicStore(&claim[c], NONE);
            atomicAdd(&kills[q], 1u);
            dread_kill(c);
            // **The spray** (`squad::Frame::spray`, gun look 2026-11-15):
            // it flies out of the hit as a droplet, straight out from the
            // hit cell's middle, mirrored back across the shot's line when
            // that points the way the shot went (from its first cell), for
            // its own share of `spray_steps` (`spray_timer`), and dies where
            // it lands. Kills are counted here, as without it.
            if (P.spray_steps > 0u && spray_picked(k)) {
                let hit = SQ.sout[q].hit;
                let s = SQ.shots[q];
                let hx = i32(hit % P.w); let hy = i32(hit / P.w);
                let tm = spray_timer(k, P.spray_steps);
                let f0 = SQ.path[s.start];
                let fw = vec2<f32>(f32(hx - i32(f0 % P.w)), f32(hy - i32(f0 / P.w)));
                var v = vec2<f32>(wk.x - (f32(hx) + 0.5), wk.y - (f32(hy) + 0.5));
                let dt = v.x * fw.x + v.y * fw.y;
                let ff = fw.x * fw.x + fw.y * fw.y;
                if (dt > 0.0 && ff > 0.0) { v -= (2.0 * dt / ff) * fw; }
                spec[k] = (spec[k] & 0x1FFu) | (L_SPORE << 9u) | FLUNG | DOOM | (tm << 16u);
                walkers[k] = vec4<f32>(wk.x, wk.y, atan2(v.y, v.x), 1.0);
                return;
            }
            energy[k] = -1.0;
            if (cycles()) { spec[k] = (spec[k] & 0xFFFF01FFu) | (L_DEAD << 9u); }
            return;
        }
    }
}

// A strike clears the trail on its cells: a workgroup a shot, a thread a
// cell of the 15 x 15 box round its hit (radius 7 at most, `squad::R_MAX`),
// so the pass costs the shots, not the world. Two shots clearing one cell
// write the same 0.
@compute @workgroup_size(256)
fn cut(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    let q = wid.x;
    let hit = SQ.sout[q].hit;
    if (q >= P.nshots || hit == NONE || li >= 225u) { return; }
    let x = i32(hit % P.w) + i32(li % 15u) - 7;
    let y = i32(hit / P.w) + i32(li / 15u) - 7;
    if (x < 0 || y < 0 || x >= i32(P.w) || y >= i32(P.h)) { return; }
    let i = u32(y) * P.w + u32(x);
    if (struck(i, q)) {
        // The look's wound (byte 2, which the trail pass fades): the
        // thickness the strike cut, as a stand-in hit's (`set_hits`). The
        // game's shots cut here, not in the trail pass, so without this
        // the window showed the cut but no wound (W2c, 2026-11-12). Two
        // strikes on one cell may race on it; only the picture differs.
        let cut = u32(bright(enemy_trail(i)) * 255.0);
        let had = (look[i] >> 16u) & 255u;
        look[i] = (look[i] & 0xFF00FFFFu) | (max(had, cut) << 16u);
        if (garden()) {
            // Only the enemy's trail goes: every species' but the player's,
            // and the shared trail down to the player's.
            let c = P.w * P.h;
            for (var s = 0u; s < nsp(); s++) {
                if (s != OWN_SP) { sp_in[s * c + i] = 0.0; }
            }
            trail_in[i] = sp_in[OWN_SP * c + i];
        } else {
            trail_in[i] = 0.0;
        }
        // The crater (`squad::Frame::crater`) on the struck agar cells, the
        // longer of the two. Without the cone every shot in a frame writes
        // the same steps.
        // With the cone (flag bit 1, `BigParams::scorch_cone`) a cell gets
        // fewer steps by its squared distance from the hit, in whole
        // numbers as the CPU's `shots` computes them.
        if (P.crater > 0.0 && agar[i] != 0u) {
            var steps = P.crater;
            if ((P.scorched & 2u) != 0u) {
                let dx = x - i32(hit % P.w);
                let dy = y - i32(hit / P.w);
                let c = u32(P.crater);
                steps = f32(c - c * u32(dx * dx + dy * dy) / (SQ.shots[q].r2 + 1u));
            }
            // Steps are whole and at least 0, so their bits sort as they
            // do and two overlapping cones keep the larger, in any order.
            atomicMax(&crater[i], bitcast<u32>(steps));
        }
    }
}

// A hit lays the alarm (`squad::SHOT_ALARM`) on each agar cell within
// `SHOT_ALARM_R` times its radius (`ar2`), as the CPU's `shots` does after
// the cut, with the alarm field on. One workgroup, the shots in order, and
// each cell always added to by the same thread (`owned_from`), so two
// discs on one cell add in the CPU's order and never race.
// Until 2026-11-12 a thread took a cell of the shot's box by its place in
// the box, with a storage barrier after each shot; on the GTX 1070 threads
// that met on a cell that way lost each other's adds (the smell and harvest
// passes below, written the same way, changed the farm's game from run to
// run there), though llvmpipe hid it.
@compute @workgroup_size(256)
fn shout(@builtin(local_invocation_index) li: u32) {
    let c = P.w * P.h;
    let tx = i32(li % 16u);
    let ty = i32(li / 16u);
    for (var q = 0u; q < P.nshots; q++) {
        let hit = SQ.sout[q].hit;
        if (hit == NONE) { continue; }
        let ar2 = SQ.shots[q].ar2 & 0xFFFFu;
        let r = isqrt(ar2);
        let hx = i32(hit % P.w);
        let hy = i32(hit / P.w);
        for (var y = owned_from(hy - r, ty); y <= hy + r; y += 16) {
            for (var x = owned_from(hx - r, tx); x <= hx + r; x += 16) {
                let dx = x - hx;
                let dy = y - hy;
                if (x >= 0 && y >= 0 && x < i32(P.w) && y < i32(P.h) && u32(dx * dx + dy * dy) <= ar2) {
                    let i = u32(y) * P.w + u32(x);
                    if (agar[i] != 0u) { germ_in[c + i] += P.shot_alarm; }
                }
            }
        }
    }
}

// The first whole number at or after `lo` that is `t` mod 16: a thread's
// first row or column in a box, when thread `tx + 16 ty` owns every cell
// whose x is `tx` mod 16 and y is `ty` mod 16. A pass that adds to cells
// from many discs in one workgroup goes through its own cells only, so a
// cell is read and written by one thread, in order, and needs no barrier.
fn owned_from(lo: i32, t: i32) -> i32 {
    return lo + ((t - lo) % 16 + 16) % 16;
}

// The squad's three unit passes (`smell`, `units`, `harvest`) each ran on
// one thread until 2026-11-12, a unit's whole disc or sight walked alone:
// at scale 8 a unit's sight is about 3,700 blocks of 16 cells, and on the
// GTX 1070 the `units` pass alone took 10.4 ms of a 100k step's 31.7 ms,
// `smell` 3.9 ms and `harvest` 0.8 ms (`bench passes=N`). Now the threads of
// a workgroup share the cells; each result is the same as the one
// thread's, bit for bit (the squad twin tests in `mouldgpu`). A cell that
// several units' discs add to or take from is always one thread's
// (`owned_from`, and the harvest's columns): the first version shared
// them out by place in each disc's box with a storage barrier between
// units, which llvmpipe ran right and the 1070 did not (the farm's 20 s
// harvest at scale 2 came out 1,478 to 1,785 against 1,953, run to run).
// The one-thread passes are kept (`smell1`, `units1`, `harvest1`,
// `Engine::squad_one`) to compare on a GPU.

// **The prey trail's stamp** (2026-11-28, the scent thread's experiment;
// `Settings::prey_life`): `prey_lay` on the agar within the stamp's radius
// of a soldier at (cx, cy), as a max, so a crowd is no louder than one.
// The cells of the disc this thread owns (`owned_from`, a stride of `n`;
// 1 and offset 0 for one thread), as the smell's.
fn prey_stamp(cx: i32, cy: i32, tx: i32, ty: i32, n: i32) {
    let r = isqrt(P.prey_r2);
    let c = P.w * P.h;
    var y = cy - r;
    if (n > 1) { y = owned_from(cy - r, ty); }
    for (; y <= cy + r; y += n) {
        var x = cx - r;
        if (n > 1) { x = owned_from(cx - r, tx); }
        for (; x <= cx + r; x += n) {
            let dx = x - cx;
            let dy = y - cy;
            if (x >= 0 && y >= 0 && x < i32(P.w) && y < i32(P.h) && u32(dx * dx + dy * dy) <= P.prey_r2) {
                let i = u32(y) * P.w + u32(x);
                if (agar[i] != 0u) { germ_in[3u * c + i] = max(germ_in[3u * c + i], P.prey_lay); }
            }
        }
    }
}

// Each unit's smell on the agar cells of its disc. One workgroup, the units
// in order; each thread adds to its own cells of each disc (`owned_from`),
// so overlapping discs add up in the CPU's order without a race.
// Tried 2026-12-02, reverted: a workgroup a 64 x 64 tile, each disc clipped
// to it (same scent to the bit). Faster on the software GPU, slower on the
// GTX 1070 with 800 soldiers on planet 11: 0.72 to 1.13 ms a step (0.26 to
// 0.32 at 200). A squad's discs sit on a few tiles, so those tiles still
// take every unit in turn, and every tile reads every unit.
@compute @workgroup_size(256)
fn smell(@builtin(local_invocation_index) li: u32) {
    let tx = i32(li % 16u);
    let ty = i32(li / 16u);
    for (var u = 0u; u < P.nunits; u++) {
        let un = SQ.units[u];
        if (P.prey_keep > 0.0 && (un.sight2 & PREY) != 0u) { prey_stamp(i32(un.x), i32(un.y), tx, ty, 16); }
        if (un.smell <= 0.0) { continue; }
        let r = isqrt(un.smell2);
        let cx = i32(un.x);
        let cy = i32(un.y);
        for (var y = owned_from(cy - r, ty); y <= cy + r; y += 16) {
            for (var x = owned_from(cx - r, tx); x <= cx + r; x += 16) {
                let dx = x - cx;
                let dy = y - cy;
                if (x >= 0 && y >= 0 && x < i32(P.w) && y < i32(P.h) && u32(dx * dx + dy * dy) <= un.smell2) {
                    let i = u32(y) * P.w + u32(x);
                    if (agar[i] != 0u) { scent_in[i] += un.smell; }
                }
            }
        }
    }
}

// Whether every cell after the first on the line from (cx, cy) to (tx, ty)
// is agar: max(|dx|, |dy|) whole-cell steps, offsets truncated toward zero
// (`squad::sees`, the same cells). A unit aims only at a block it sees
// (2026-11-13): through a wall the game held the shot, so a squad beside a
// wall with thicker slime behind it fired at nothing in front.
// With `over` (a turret, `OVER`) it looks over built walls (`over_wall`;
// `squad::sees_over`).
// And it looks down a scarp's face (`falls`, `squad::sees_from`).
fn sees(cx: i32, cy: i32, tx: i32, ty: i32, over: bool) -> bool {
    let dx = tx - cx;
    let dy = ty - cy;
    let n = max(max(abs(dx), abs(dy)), 1);
    var top = ground[u32(cy) * P.w + u32(cx)] >> 16u;
    for (var k = 1; k <= n; k++) {
        let x = cx + dx * k / n;
        let y = cy + dy * k / n;
        let i = u32(y) * P.w + u32(x);
        if (agar[i] != 0u) { top = ground[i] >> 16u; continue; }
        if (over && over_wall(i)) { continue; }
        if (falls(i, top)) { top = ground[i] >> 16u; continue; }
        return false;
    }
    return true;
}

// **Down a scarp's face** (`squad::falls`; the owner, 12-05 06:14Z: "Also
// you cannot shot down a cliff that doesn't play right"): rock cell i is a
// face a line at height `top` passes, standing no more than `FACE_EYE`
// over it. On rock the ground word's high half holds the face's height,
// or `NO_FACE` where the rock is not a face (mod.rs `world_data`); the
// slime never reads the land's height on rock (`elev_or`).
const FACE_EYE: u32 = 1024u;
const NO_FACE: u32 = 0xFFFFu;
fn falls(i: u32, top: u32) -> bool {
    let e = ground[i] >> 16u;
    return (ground[i] & ROCK) != 0u && e != NO_FACE && e <= top + FACE_EYE;
}

// A built wall standing (`squad::over_wall`): the `walls` pass clears
// `WALL` when one breaks, and its rubble is agar.
fn over_wall(i: u32) -> bool {
    return agar[i] == 0u && (ground[i] & WALL) != 0u;
}

var<workgroup> rsum: array<u32, 256>;
var<workgroup> rbest: array<u32, 256>;
var<workgroup> rbi: array<u32, 256>;

// Each unit's walkers within `touch`, and the 4 x 4 block with the most
// walkers whose centre is within `sight` and that it sees (`sees`; ties to
// the first, row-major; the line is walked only for a block that would
// beat the thread's best, which picks the same block). A workgroup a unit: each thread takes every 256th cell of the touch disc's
// box and every 256th block of the sight's, in row-major order (so its own
// best is its first), then the threads reduce: the sums add, and the best
// block is the most walkers, ties to the lower index, as one thread
// walking them in order keeps.
@compute @workgroup_size(256)
fn units(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    let u = wid.x;
    if (u >= P.nunits) { return; }
    let un = SQ.units[u];
    let cx = i32(un.x);
    let cy = i32(un.y);
    let w = i32(P.w);
    let h = i32(P.h);
    // Whole walkers, as `squad::read`; the game weighs them per rule (`Rules::mass`).
    var touching = 0u;
    let r = isqrt(un.touch2);
    let side = u32(2 * r + 1);
    for (var j = li; j < side * side; j += 256u) {
        let dx = i32(j % side) - r;
        let dy = i32(j / side) - r;
        let x = cx + dx;
        let y = cy + dy;
        if (x < 0 || y < 0 || x >= w || y >= h || u32(dx * dx + dy * dy) > un.touch2) { continue; }
        touching += enemy_occ(u32(y * w + x));
        // A lump's member touches as 1 + its bite (`dcount`).
        if (P.lump_on != 0u) { touching += bite_cell(u32(y * w + x)); }
    }
    let b = 4;
    let nbw = (w + b - 1) / b;
    let nbh = (h + b - 1) / b;
    let over = (un.sight2 & OVER) != 0u;
    let sight2 = un.sight2 & ~(OVER | PREY);
    let rs = isqrt(sight2) + 2;
    let by0 = max(cy - rs, 0) / b;
    let by1 = min((cy + rs) / b, nbh - 1);
    let bx0 = max(cx - rs, 0) / b;
    let bx1 = min((cx + rs) / b, nbw - 1);
    var best = 0u;
    var bi = NONE;
    if (by1 >= by0 && bx1 >= bx0) {
        let bw = u32(bx1 - bx0 + 1);
        let nb = bw * u32(by1 - by0 + 1);
        for (var j = li; j < nb; j += 256u) {
            let bx = bx0 + i32(j % bw);
            let by = by0 + i32(j / bw);
            let mx = bx * b + b / 2 - cx;
            let my = by * b + b / 2 - cy;
            if (u32(mx * mx + my * my) > sight2) { continue; }
            var n = 0u;
            for (var y = by * b; y < min((by + 1) * b, h); y++) {
                for (var x = bx * b; x < min((bx + 1) * b, w); x++) {
                    n += enemy_occ(u32(y * w + x));
                }
            }
            if (n > best && sees(cx, cy, min(bx * b + b / 2, w - 1), min(by * b + b / 2, h - 1), over)) { best = n; bi = u32(by * nbw + bx); }
        }
    }
    rsum[li] = touching;
    rbest[li] = best;
    rbi[li] = bi;
    workgroupBarrier();
    for (var s = 128u; s > 0u; s = s >> 1u) {
        if (li < s) {
            rsum[li] += rsum[li + s];
            let ob = rbest[li + s];
            let oi = rbi[li + s];
            if (ob > rbest[li] || (ob == rbest[li] && oi < rbi[li])) {
                rbest[li] = ob;
                rbi[li] = oi;
            }
        }
        workgroupBarrier();
    }
    if (li == 0u) {
        SQ.uout[u].touching = rsum[0];
        SQ.uout[u].aim = rbi[0];
        SQ.uout[u].dense = rbest[0];
        SQ.uout[u].heat = unit_heat(un.x, un.y);
    }
}

var<workgroup> hc: array<f32, 256>;
var<workgroup> hrem: f32;
var<workgroup> hpieces: u32;
var<workgroup> hmask: array<atomic<u32>, 8>;
var<workgroup> hbits: array<u32, 8>;

// The harvest: in unit order, each unit with `take` takes up to that much
// charge from the crystal cells of its disc, cell by cell (row-major), as
// the CPU does. One workgroup, the units in order, and a disc's box in
// pieces of a row each (256 cells of it at most): the threads load the
// piece, thread 0 takes from it in order, the threads write back what it
// took, and the unit stops at the piece that filled it. A cell is always
// loaded and written by the thread whose number is its x mod 256, so two
// units on one crystal take in order, the second seeing what the first
// left, without a race.
// The units that take are found 256 at a time, a bit each, and only they
// are walked: every unit cost the pass a barrier, taking or not, and with
// 800 soldiers none taking it was 0.53 ms of a step on the GTX 1070
// (2026-12-02; 0.14 at 200). The same units take in the same order.
@compute @workgroup_size(256)
fn harvest(@builtin(local_invocation_index) li: u32) {
    let crystals = world(CRYSTALS);
    for (var base = 0u; base < P.nunits; base += 256u) {
        if (li < 8u) { atomicStore(&hmask[li], 0u); }
        workgroupBarrier();
        let v = base + li;
        if (v < P.nunits) {
            if (SQ.units[v].take > 0.0 && crystals) {
                atomicOr(&hmask[li / 32u], 1u << (li % 32u));
            } else {
                SQ.uout[v].took = 0.0;
            }
        }
        workgroupBarrier();
        if (li < 8u) { hbits[li] = atomicLoad(&hmask[li]); }
        for (var wd = 0u; wd < 8u; wd++) {
            var bits = workgroupUniformLoad(&hbits[wd]);
            while (bits != 0u) {
                let u = base + 32u * wd + firstTrailingBit(bits);
                bits = bits & (bits - 1u);
                harvest_unit(u, li);
            }
        }
    }
}

// Unit `u`'s harvest (`harvest`), which takes.
fn harvest_unit(u: u32, li: u32) {
    let un = SQ.units[u];
    let r = isqrt(un.take2);
    let side = u32(2 * r + 1);
    let segs = (side + 255u) / 256u;
    let cx = i32(un.x);
    let cy = i32(un.y);
    if (li == 0u) {
        hrem = un.take;
        hpieces = side * segs;
    }
    let pieces = workgroupUniformLoad(&hpieces);
    for (var q = 0u; q < pieces; q++) {
        // Piece q: row q / segs of the box, its 256-cell stretch q % segs;
        // this thread's cell of it, k along, is the one whose x is li
        // mod 256.
        let y = cy - r + i32(q / segs);
        let xs = cx - r + 256 * i32(q % segs);
        let x = xs + ((i32(li) - xs) % 256 + 256) % 256;
        let k = u32(x - xs);
        let dx = x - cx;
        let dy = y - cy;
        var i = NONE;
        var c = 0.0;
        if (x <= cx + r && x >= 0 && y >= 0 && x < i32(P.w) && y < i32(P.h) && u32(dx * dx + dy * dy) <= un.take2) {
            i = u32(y) * P.w + u32(x);
            c = charge[i];
        }
        hc[k] = c;
        workgroupBarrier();
        // Only the stretch's own cells (a box narrower than 256 leaves
        // the rest at 0): over all 256 the pass took 0.49 ms a step at
        // 5k walkers on the 1070, against 0.09 for the one-thread pass
        // (harvest1), and 1.33 against 0.77 at 100k (2026-11-12).
        let n = u32(min(256, cx + r - xs + 1));
        if (li == 0u) {
            var rem = hrem;
            for (var j = 0u; j < n && rem > 0.0; j++) {
                let cj = hc[j];
                if (cj > 0.0) {
                    let t = min(cj, rem);
                    hc[j] = cj - t;
                    rem = rem - t;
                }
            }
            hrem = rem;
        }
        workgroupBarrier();
        if (i != NONE && c > 0.0) { charge[i] = hc[k]; }
        if (workgroupUniformLoad(&hrem) <= 0.0) { break; }
    }
    if (li == 0u) { SQ.uout[u].took = un.take - hrem; }
}

// The three unit passes as they were before 2026-11-12, one thread each
// (`Engine::squad_one`): kept to compare the two on a GPU.
// Each unit's smell on the agar cells of its disc. One thread, units in
// order, so overlapping discs add up without a race.
@compute @workgroup_size(1)
fn smell1(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x != 0u) { return; }
    for (var u = 0u; u < P.nunits; u++) {
        let un = SQ.units[u];
        if (P.prey_keep > 0.0 && (un.sight2 & PREY) != 0u) { prey_stamp(i32(un.x), i32(un.y), 0, 0, 1); }
        if (un.smell <= 0.0) { continue; }
        let r = isqrt(un.smell2);
        for (var dy = -r; dy <= r; dy++) {
            for (var dx = -r; dx <= r; dx++) {
                let x = i32(un.x) + dx;
                let y = i32(un.y) + dy;
                if (x < 0 || y < 0 || x >= i32(P.w) || y >= i32(P.h) || u32(dx * dx + dy * dy) > un.smell2) { continue; }
                let i = u32(y) * P.w + u32(x);
                if (agar[i] != 0u) { scent_in[i] += un.smell; }
            }
        }
    }
}

// Each unit's walkers within `touch`, and the 4 x 4 block with the most
// walkers whose centre is within `sight` and that it sees (ties to the
// first, row-major).
@compute @workgroup_size(64)
fn units1(@builtin(global_invocation_id) gid: vec3<u32>) {
    let u = gid.x;
    if (u >= P.nunits) { return; }
    let un = SQ.units[u];
    let cx = i32(un.x);
    let cy = i32(un.y);
    let w = i32(P.w);
    let h = i32(P.h);
    // Whole walkers, as `squad::read`; the game weighs them per rule (`Rules::mass`).
    var touching = 0u;
    let r = isqrt(un.touch2);
    for (var dy = -r; dy <= r; dy++) {
        for (var dx = -r; dx <= r; dx++) {
            let x = cx + dx;
            let y = cy + dy;
            if (x < 0 || y < 0 || x >= w || y >= h || u32(dx * dx + dy * dy) > un.touch2) { continue; }
            touching += atomicLoad(&occ[u32(y * w + x)]);
            if (P.lump_on != 0u) { touching += bite_cell(u32(y * w + x)); }
        }
    }
    let b = 4;
    let nbw = (w + b - 1) / b;
    let nbh = (h + b - 1) / b;
    let over = (un.sight2 & OVER) != 0u;
    let sight2 = un.sight2 & ~(OVER | PREY);
    let rs = isqrt(sight2) + 2;
    let by0 = max(cy - rs, 0) / b;
    let by1 = min((cy + rs) / b, nbh - 1);
    let bx0 = max(cx - rs, 0) / b;
    let bx1 = min((cx + rs) / b, nbw - 1);
    var best = 0u;
    var bi = NONE;
    for (var by = by0; by <= by1; by++) {
        for (var bx = bx0; bx <= bx1; bx++) {
            let mx = bx * b + b / 2 - cx;
            let my = by * b + b / 2 - cy;
            if (u32(mx * mx + my * my) > sight2) { continue; }
            var n = 0u;
            for (var y = by * b; y < min((by + 1) * b, h); y++) {
                for (var x = bx * b; x < min((bx + 1) * b, w); x++) {
                    n += atomicLoad(&occ[u32(y * w + x)]);
                }
            }
            if (n > best && sees(cx, cy, min(bx * b + b / 2, w - 1), min(by * b + b / 2, h - 1), over)) { best = n; bi = u32(by * nbw + bx); }
        }
    }
    SQ.uout[u].touching = touching;
    SQ.uout[u].aim = bi;
    SQ.uout[u].dense = best;
    SQ.uout[u].heat = unit_heat(un.x, un.y);
}

// The harvest: in unit order, each unit with `take` takes up to that much
// charge from the crystal cells of its disc, cell by cell. One thread, so
// two units on one crystal take in order.
@compute @workgroup_size(1)
fn harvest1(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x != 0u) { return; }
    for (var u = 0u; u < P.nunits; u++) {
        let un = SQ.units[u];
        var took = 0.0;
        if (un.take > 0.0 && world(CRYSTALS)) {
            var rem = un.take;
            let r = isqrt(un.take2);
            var done = false;
            for (var dy = -r; dy <= r && !done; dy++) {
                for (var dx = -r; dx <= r; dx++) {
                    let x = i32(un.x) + dx;
                    let y = i32(un.y) + dy;
                    if (x < 0 || y < 0 || x >= i32(P.w) || y >= i32(P.h) || u32(dx * dx + dy * dy) > un.take2) { continue; }
                    let i = u32(y) * P.w + u32(x);
                    let c = charge[i];
                    if (c > 0.0) {
                        let t = min(c, rem);
                        charge[i] = c - t;
                        rem = rem - t;
                        if (rem <= 0.0) { done = true; break; }
                    }
                }
            }
            took = un.take - rem;
        }
        SQ.uout[u].took = took;
    }
}

// ------------------------------------------- the life cycle (2026-11-11)
// The CPU's `life_step`, after the move (and any wall bites) and before
// eating: `fate` (timers, the walkers that fruit or fall dormant, the
// dormant that lay and wake), `fly` (spores steer, fly, lay and claim a
// landing) and `alight` (the winners land). The
// strike (`Engine::strike`, the CPU's `BigDish::strike`) is `hit` and
// `kill`, on their own between ticks.

// A walker's counters after the tick's deposit (the CPU counts every
// walker's sick counter down and every living one's age up).
fn tally(k: u32) {
    if (P.sick_steps > 0u) {
        let n = sick[k];
        if (n > 0u) { sick[k] = n - 1u; }
    }
    if (explore() > 0u) { age[k] = min(age[k] + 1u, 65535u); }
}

// What a walker that became an ordinary one after the move (it woke or
// landed) does where it stands, as an ordinary walker does in `walk`: it
// counts for the capped deposit, grazes, and lays germ if sick. (Without
// the cap it lays no trail: on the CPU only a walker that moved does.)
fn now_active(k: u32, at: u32, ill: bool, ex: bool) {
    let c = P.w * P.h;
    let o = blk(species_of(k), kind_of(k)) * c + at;
    if (grazes() && eats(k)) { atomicAdd(&gcount[at], 1u); }
    if (P.cap > 0u) {
        if (ex) {
            atomicAdd(&edep[o + select(0u, nblk() * c, ill)], 1u);
        } else if (ill) {
            atomicAdd(&sdep[o], 1u);
        } else {
            atomicAdd(&dep[o], 1u);
        }
    }
    if (P.sick_steps > 0u && ill) { atomicAdd(&gdep[at], 1u); }
}

// A dormant walker's death this tick: `sleep_death`, or while gassed the
// larger of it and `gas_death` (the CPU's draw `DRAW_SLEEP_DIE` either way).
fn dies_asleep(k: u32) -> bool {
    var death = P.sleep_death;
    if (gassed_at(k, S.t)) { death = max(P.gas_death, death); }
    return death > 0.0 && unit(keyed(P.s_sleep_die, S.t, k)) < death;
}

fn ill_of(k: u32) -> bool { return P.sick_steps > 0u && sick[k] > P.immune; }
fn ex_of(k: u32) -> bool { return explore() > 0u && explores(k); }

@compute @workgroup_size(256)
fn fate(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n) { return; }
    let w = spec[k];
    var st = (w >> 9u) & 3u;
    var tm = w >> 16u;
    // Every ordinary or dormant slot's timer counts down, an empty one's
    // too, as on the CPU (a birth sets it to 0).
    if (st == L_WALKER || st == L_DORMANT) { tm = max(tm, 1u) - 1u; }
    if (!lives(k)) {
        spec[k] = (w & 0xFFFFu) | (tm << 16u);
        return;
    }
    let wk = walkers[k];
    let here = cell(wk.x, wk.y);
    let c = P.w * P.h;
    // A flung spore stays flung (and a spray droplet doomed) until it lands.
    var mark = w & (FLUNG | DOOM);
    if ((w & FRUIT) != 0u) {
        // It leaves its cell and takes a new heading; it flies from the
        // next tick.
        atomicSub(&occ[here], 1u);
        st = L_SPORE;
        tm = P.spore_steps;
        mark = FRUIT;
        walkers[k] = vec4<f32>(wk.x, wk.y, unit(keyed(P.s_spore_h, S.t, k)) * TAU, 0.0);
    } else if (st == L_WALKER && (lump_word(lump_of(k)) & LUMP_UNDER) != 0u) {
        // A buried lump's member goes under (`LUMP_UNDER`): it leaves its
        // cell and travels in `fly` from the next tick.
        atomicSub(&occ[here], 1u);
        st = L_SPORE;
        tm = 0xFFFFu;
        mark = FLUNG;
        walkers[k] = vec4<f32>(wk.x, wk.y, wk.z, 0.0);
    } else if ((w & DOZE) != 0u) {
        st = L_DORMANT;
        tm = P.sleep_rest;
        atomicAdd(&gdep[2u * c + here], 1u);
    } else if (st == L_DORMANT && dies_asleep(k)) {
        // It dies where it lies (`BigParams::sleep_death`, the CPU's draw
        // `DRAW_SLEEP_DIE`): its cell is freed, and its claim as a starving
        // walker's is (`life`), so a birth can take it this tick; with
        // growth its slot too. It lays nothing and is not counted dormant.
        // Its sick counter counts down as every slot's does on the CPU; it
        // ages only while its slot lives (without growth).
        atomicSub(&occ[here], 1u);
        atomicStore(&claim[here], NONE);
        st = L_DEAD;
        if (growth()) {
            energy[k] = -1.0;
            if (P.sick_steps > 0u && sick[k] > 0u) { sick[k] -= 1u; }
        } else {
            tally(k);
        }
    } else if (st == L_DORMANT) {
        // It lays, then wakes on scent, or on alarm once its timer is out
        // (every wake decided from the alarm as the tick began; the relays
        // add to it in `trail`).
        atomicAdd(&bdep[blk(species_of(k), kind_of(k)) * c + here + 3u * nblk() * c], 1u);
        let ill = ill_of(k);
        let ex = ex_of(k);
        // A gassed walker is deaf to scent; only alarm wakes it.
        if ((!gassed_at(k, S.t) && scent_at(wk.x, wk.y) > P.wake_scent) || (alarm_at(here) > P.wake_alarm && tm == 0u && (P.wake_chance <= 0.0 || unit(keyed(P.s_sleep, S.t, k ^ 0x5A5A5A5Au)) < P.wake_chance))) {
            st = L_WALKER;
            tm = P.wake_steps;
            if (alarms()) { atomicAdd(&gdep[c + here], 1u); }
            now_active(k, here, ill, ex);
        } else {
            atomicAdd(&gdep[2u * c + here], 1u);
        }
        tally(k);
    }
    spec[k] = (w & 0x1FFu) | (st << 9u) | mark | (min(tm, 65535u) << 16u);
}

// What a spore's sensor reads: the scent `spore_reach` out, a wall or the
// dish's edge -1e6.
fn spore_sense(x: f32, y: f32, a: f32) -> f32 {
    let i = cell(x + cos(a) * P.spore_reach, y + sin(a) * P.spore_reach);
    if (i == NONE || agar[i] == 0u) { return -1.0e6; }
    return scent_in[i];
}

@compute @workgroup_size(256)
fn fly(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n) { return; }
    icell[k] = NONE;
    if (!lives(k)) { return; }
    let w = spec[k];
    if (((w >> 9u) & 3u) != L_SPORE) { return; }
    if ((w & FRUIT) != 0u) { spec[k] = w & ~FRUIT; return; }
    let t = S.t;
    let wk = walkers[k];
    var h = wk.z;
    // T, before this tick's count: the first half of the flight straight,
    // the second steering by scent; at 0 it drifts straight.
    let tt = w >> 16u;
    // A flung spore (`FLUNG`) never homes, and flies at `fling_st`.
    let flung = (w & FLUNG) != 0u;
    // A fruit's sown spore (`SOWN`) never homes either, since 2026-11-21
    // (the bug hunt): the scent it climbed holds the soldiers' smell
    // (`smell`), a squad's far the strongest, so a burst came down on the
    // squad and bit at once (CI's run bot, run seed 2, planet 1: 2,533
    // sown at 5:59, 1,455 down round the squad at 6:02, 21 of 30 soldiers
    // bitten in 5 s, the planet lost). It flies straight out and lands
    // where its throw ends, scattering the slime round the fruit.
    let homing = !flung && (w & SOWN) == 0u && tt > 0u && tt <= P.spore_steps / 2u;
    if (P.spore_reach > 0.0 && homing) {
        let f = spore_sense(wk.x, wk.y, h);
        let fl = spore_sense(wk.x, wk.y, h - P.sa);
        let fr = spore_sense(wk.x, wk.y, h + P.sa);
        if (f > fl && f > fr) {
        } else if (f < fl && f < fr) {
            if ((keyed(P.s_spore_h, t, k | 0x80000000u) & 1u) == 0u) { h += P.ra; } else { h -= P.ra; }
        } else if (fl < fr) {
            h += P.ra;
        } else if (fr < fl) {
            h -= P.ra;
        }
    }
    // A homing lump's thrown member (`LUMP_HOME`, a Pouncer's leap) heads
    // for its lump's aim at the pace that lands it there as its flight
    // ends (its steps left, `tt`), so the body shrinks round its landing
    // point as it flies, as a thing thrown up and coming down does, and
    // lands in a heap that its splash spreads. Thrown along one heading it
    // kept its take-off outline the whole way (the owner, 21:28Z: "there
    // is no change in shape while in the air"); pulled to its lump's
    // centre it stalled, as the centre counts only members on the ground.
    let lh = lump_of(k);
    var pace = 1.0;
    // A buried member (`LUMP_UNDER`): the whole body slides as one from
    // its centre toward its lump's aim at its lump's pace, a member out
    // past the body's packed radius drawn back in, so it keeps its shape
    // underground; a held timer (`UNDER_TT`) whose lump is no longer
    // buried lands at once (below).
    let under_mark = flung && tt >= UNDER_TT;
    // Underground it passes under rock, crystals and water as under the
    // slime (on the owner's planet 1 a dive aimed past a crystal piled its
    // body round the crystal's edge, a ring 30 cells out that never
    // reached the squad); one still off the ground once its lump rose (or
    // let it go) stays under and makes for the lump's aim till it is out.
    let here_c = cell(wk.x, wk.y);
    let in_rock = here_c == NONE || agar[here_c] == 0u;
    let buried = (lump_word(lh) & LUMP_UNDER) != 0u;
    let under = under_mark && (buried || in_rock);
    var under_st = 0.0;
    if (under) {
        var v = vec2<f32>(cos(h), sin(h));
        var go = 1.0e6;
        if (lh != 0u) {
            let lc = lump_centre(lh - 1u);
            let aim = P.lumps[lh - 1u].aim;
            let ap = vec2<f32>(f32(aim & 0xFFFFu) + 0.5, f32(aim >> 16u) + 0.5);
            if (!buried) {
                let d = ap - wk.xy;
                go = length(d);
                if (go > 0.5) { v = d / go; }
            } else if (lc.z > 0.0) {
                v = vec2<f32>(0.0, 0.0);
                let d = ap - lc.xy;
                go = length(d);
                if (go > 0.5) { v = d / go; }
                let e = lc.xy - wk.xy;
                let el = length(e);
                let r = sqrt(lc.z / 3.14159265);
                if (el > r) { v += e / el * min((el - r) / max(r, 1.0), 1.0); }
            }
        }
        let hs = select(1.0, P.lumps[max(lh, 1u) - 1u].haste, lh != 0u && P.lumps[max(lh, 1u) - 1u].haste > 0.0);
        under_st = min(P.st * hs * UNDER_PACE, max(go, 0.25 * P.st * UNDER_PACE));
        if (length(v) > 1.0e-3) { h = atan2(v.y, v.x); } else { under_st = 0.0; }
    }
    // Since the owner's notes on the first cut (12-02 23:24Z: it "slowly
    // shrinks into a ball across its entire flight ... it should shrink
    // relatively quickly and not as small ... when it hits the ground go
    // back to the full size"): each member heading for the aim had the
    // body close on one point the whole way. Now the body's centre (its
    // flying members counted, `lumpsum`) moves to the aim to arrive as the
    // flight ends, each member keeping its place round it, and a member
    // out past `BALL_R` of the body's packed radius is drawn in by
    // `BALL_RATE` of the gap a step: a ball within a fifth of the flight,
    // held to the landing. A member with its flight over that finds its
    // cell full heads straight out from the centre, so the body lands
    // spreading back to its full size, not as a streak on along its way.
    if (!under && flung && lh != 0u && (P.lumps[lh - 1u].armour & LUMP_HOME) != 0u) {
        let lc = lump_centre(lh - 1u);
        if (lc.z > 0.0) {
            let e = wk.xy - lc.xy;
            let el = length(e);
            if (tt > 0u) {
                let aim = P.lumps[lh - 1u].aim;
                let ap = vec2<f32>(f32(aim & 0xFFFFu) + 0.5, f32(aim >> 16u) + 0.5);
                var sv = (ap - lc.xy) / f32(tt);
                let ball = BALL_R * sqrt(lc.z / 3.14159265);
                if (el > ball) { sv -= e / el * (el - ball) * BALL_RATE; }
                let sl = length(sv);
                if (sl > 1.0e-4) { h = atan2(sv.y, sv.x); }
                pace = clamp(sl / max(P.fling_st, 1.0e-3), 0.0, 3.0);
            } else {
                if (el > 0.5) { h = atan2(e.y, e.x); }
                pace = clamp(P.st / max(P.fling_st, 1.0e-3), 0.0, 1.0);
            }
        }
    }
    // It flies `spore_speed` x `step` ignoring the crowd, or, off the agar,
    // stays with a new heading. A spray droplet (`DOOM`) slows as it flies:
    // its pace x the first speed x (0.4 + 0.6 x its steps left x the
    // flight's reciprocal) (the CPU's f32 products).
    let doom = (w & DOOM) != 0u;
    var sst = select(P.spore_st, P.fling_st, flung) * pace;
    if (under) { sst = under_st; }
    if (doom) { sst = P.spray_st * spray_pace(k) * (0.4 + 0.6 * f32(tt) * P.spray_inv); }
    let nx = wk.x + cos(h) * sst;
    let ny = wk.y + sin(h) * sst;
    let j = cell(nx, ny);
    // A flung walker's fourth word is its flight a tick at this speed (dish
    // cells, over 0) while it flies, so the view draws it as a hot droplet
    // drawn out along that flight (`draw_specks`); `alight` puts it back to
    // 0. (It was 1 until the gun look, 11-15, the view's speck a square.)
    // A shot's spray droplet writes it below 0 (the bold spray, 11-15), so
    // the view draws a killed walker's droplet hot and a blast's living
    // throw in the mould's own gold.
    // Every flying spore writes it since 2026-11-20 night (the look lane's
    // ask, for the Sporer's own look): until then only a flung or sown one
    // did, and the Sporer's own spores (`spore_rate`, `spore_burst`, the
    // only tier that fruits them) flew with 0, so the view could not tell
    // them from the walkers on the ground and drew them as body.
    var fw = max(sst * f32(max(P.tick_steps & 255u, 1u)), 0.01);
    if (doom) { fw = -fw; }
    var at = vec4<f32>(nx, ny, h, fw);
    // A lofted lump's thrown member (`LUMP_LOFT`, a Siege's shell, 12-02
    // evening, the owner: a mortar that "shoots over walls") flies over
    // your walls; rock and water still stop it. A wall's cells are not
    // agar, so it flies through them too (only skipping `wall_between`,
    // the first cut, the shell still turned aside on the wall itself).
    let lft = lump_of(k);
    let lofted = flung && lft != 0u && (P.lumps[lft - 1u].armour & LUMP_LOFT) != 0u;
    let over = lofted || under;
    // A shield stops every flight, over walls or under the ground
    // (`shield_shut`: the owner, 12-03, "it stops everything").
    let sh = shield_shut(j, cell(wk.x, wk.y));
    if (sh) { shield_press(j); }
    let shut = j == NONE || sh || (agar[j] == 0u && !under && !(lofted && (ground[j] & WALL) != 0u));
    if (shut || (!over && wall_between(wk.x, wk.y, nx, ny) != NONE)) {
        // **It slides along rock** (`SLIDE`, owner's card 2026-12-12
        // 08:41Z, "throws go down tunnel"): a thrown walker, not a lump's
        // member, a droplet or one a bubble stopped, turns by the least of
        // half a radian, one or a right angle, either way (a coin for
        // which first), that is open and flies on along it, so a throw
        // into a cave's wall goes on down the tunnel. With none open, or
        // `SLIDE` off, it stops and takes a random heading, as before.
        var turned = false;
        if (world(SLIDE) && flung && lh == 0u && !doom && !under && !sh) {
            let coin = select(1.0, -1.0, (keyed(P.s_spore_h, t, k | 0x08000000u) & 1u) != 0u);
            for (var a = 1u; a <= 3u && !turned; a++) {
                for (var e = 0u; e < 2u && !turned; e++) {
                    let h2 = h + coin * select(1.0, -1.0, e == 1u) * select(0.5 * f32(a), 1.5707964, a == 3u);
                    let x2 = wk.x + cos(h2) * sst;
                    let y2 = wk.y + sin(h2) * sst;
                    let j2 = cell(x2, y2);
                    if (j2 == NONE || agar[j2] == 0u || shield_shut(j2, here_c) || wall_between(wk.x, wk.y, x2, y2) != NONE) { continue; }
                    at = vec4<f32>(x2, y2, h2, fw);
                    turned = true;
                }
            }
        }
        if (!turned) { at = vec4<f32>(wk.x, wk.y, unit(keyed(P.s_spore_h, t, k | 0x40000000u)) * TAU, fw); }
    }
    // Buried, it is drawn as no droplet (its fourth word 0) and lays no
    // flight; its timer holds.
    if (under) {
        at.w = 0.0;
        walkers[k] = at;
        tally(k);
        return;
    }
    walkers[k] = at;
    let i = cell(at.x, at.y);
    let c = P.w * P.h;
    // Its lump risen (no longer `LUMP_UNDER`), on open ground: it lands
    // now.
    let t2 = select(max(tt, 1u) - 1u, 0u, under_mark);
    // A spray droplet lays nothing and dies where it lands: its slot is
    // freed as a strike frees it (it left its cell when it was thrown).
    if (doom) {
        if (t2 == 0u) {
            energy[k] = -1.0;
            spec[k] = (w & 0x1FFu) | (L_DEAD << 9u);
            walkers[k].w = 0.0;
        } else {
            spec[k] = (w & 0xFFFFu) | (t2 << 16u);
        }
        tally(k);
        return;
    }
    // A spore whose flight is over on a cell that is not agar (a wall
    // built under it before 2026-11-23, or anything else that leaves one
    // there) can never land: it dies there, as a spray droplet does, so it
    // can't hold the planet's mass above 0 for good (the owner's planet 5).
    if (t2 == 0u && agar[i] == 0u) {
        if (growth()) { energy[k] = -1.0; }
        spec[k] = (w & 0x1FFu) | (L_DEAD << 9u);
        walkers[k].w = 0.0;
        tally(k);
        return;
    }
    atomicAdd(&bdep[blk(species_of(k), kind_of(k)) * c + i + 2u * nblk() * c], select(1u, 65536u, flung));
    spec[k] = (w & 0xFFFFu) | (t2 << 16u);
    // It lands with its timer out, or homing over `spore_land` of scent:
    // on agar under its species' crowd limit, the lowest keyed claim
    // winning (`CLAIM_LAND`), in `alight`. Every lander claims, as on the
    // CPU, a species without a limit too: its claim can beat a limited
    // species' spore to the cell, though it lands either way. (Claiming
    // only under a limit, the first version, let both land where species
    // with their own limits met: 13 walkers and 21 counts off in a burst
    // that lands at once.)
    let lands = t2 == 0u || (homing && P.spore_land > 0.0 && scent_at(at.x, at.y) > P.spore_land);
    let cr = crowd_of(species_of(k));
    if (lands && agar[i] != 0u && (cr == 0u || atomicLoad(&occ[i]) < cr)) {
        atomicMin(&claim[i], keyed(P.s_land, t, k));
        icell[k] = i;
        return;
    }
    tally(k);
}

@compute @workgroup_size(256)
fn alight(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n) { return; }
    let i = icell[k];
    if (i == NONE) { return; }
    let cr = crowd_of(species_of(k));
    let ill = ill_of(k);
    let ex = ex_of(k);
    let key = keyed(P.s_land, S.t, k);
    let won = atomicLoad(&claim[i]) == key;
    if (cr == 0u || won) {
        // The lowest claim clears the cell's: a loser reads the winner's
        // key or none, so loses either way, and the passes after meet fresh
        // claims. A spore of a species without a limit lands either way.
        if (won) { atomicStore(&claim[i], NONE); }
        atomicAdd(&occ[i], 1u);
        // A flung walker lands with no rest, and is no longer flung.
        let rest = select(min(P.spore_rest, 65535u), 0u, (spec[k] & (FLUNG | SOWN)) != 0u);
        spec[k] = (spec[k] & 0x1FFu) | (rest << 16u);
        walkers[k].w = 0.0;
        now_active(k, i, ill, ex);
    }
    tally(k);
}

// **A burst's rows only** (2026-12-02, the performance thread): `hit` and
// `ignite` ran a thread for every cell of the dish, a few times a step in
// a fight, for discs a few cells across (a bot game on planet 7 made 7
// such submits a step, 12,000 workgroups next to its ticks' 48,000). Now
// thread 0 is the first cell of the first row a disc can reach (its
// centre's row less the disc's whole-cell reach and one more), and the
// threads run to the end of its last row; `Engine::burst` and
// `Engine::discs` dispatch at least that many. Each cell does the same
// work as before, so the results are the same; the rows' bounds are
// whole cells round `i32(centre)` and `ceil(r)`, as the passes' own tests.
fn rows_from(y: i32) -> u32 { return u32(clamp(y, 0, i32(P.h))) * P.w; }

// The strike's cells: within `kr` its trail (each species' too) is
// cleared, within `kar` `kalarm` is added to the alarm on agar. As the
// CPU, the struck cells hold the points at whole-cell offsets (dx, dy)
// from the centre, by dx^2 + dy^2.
@compute @workgroup_size(256)
fn hit(@builtin(global_invocation_id) gid: vec3<u32>) {
    let c = P.w * P.h;
    let reach = i32(ceil(max(max(P.kr, P.kar), P.kcr))) + 1;
    let i = rows_from(i32(P.ky) - reach) + gid.x;
    if (i >= min(rows_from(i32(P.ky) + reach + 1), c)) { return; }
    let dx = f32(i32(i % P.w) - i32(P.kx));
    let dy = f32(i32(i / P.w) - i32(P.ky));
    let d2 = dx * dx + dy * dy;
    // Rock blocks a shield's (`seen_from`, 12-12): the trail behind it
    // stays.
    if (P.kr > 0.0 && d2 <= P.kr * P.kr && (P.kir >= 0.0 || seen_from(f32(i % P.w) + 0.5, f32(i / P.w) + 0.5).z > 0.0)) {
        // A burst takes both moulds alike in a garden too, as the CPU's
        // (`Garden::burst`, `Garden::cord`): the det cord is the player's
        // cut, for shaping their own mould as well as the enemy's.
        trail_in[i] = 0.0;
        for (var s = 0u; s < P.nsp; s++) { sp_in[s * c + i] = 0.0; }
    }
    if (P.alarm_on != 0u && d2 <= P.kar * P.kar && agar[i] != 0u) { germ_in[c + i] += P.kalarm; }
    // A burst's crater: the longer of the cell's and the burst's, on agar,
    // as `scorch_disc` (its own radius: a kit blast's crater, 7 dish
    // cells, is wider than its kill, 6).
    if (P.kcs > 0.0 && d2 <= P.kcr * P.kcr && agar[i] != 0u) { atomicMax(&crater[i], bitcast<u32>(P.kcs)); }
}

// The strike's walkers: every living one within `kr` that holds a cell
// dies (spores in flight are missed); with growth its slot is freed.
@compute @workgroup_size(256)
fn kill(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || (P.kr <= 0.0 && P.kir <= 0.0)) { return; }
    if (P.upkeep > 0.0 && energy[k] < 0.0) { return; }
    let w = spec[k];
    let st = (w >> 9u) & 3u;
    if (st == L_DEAD) { return; }
    let wk = walkers[k];
    let dx = wk.x - P.kx;
    let dy = wk.y - P.ky;
    let d = sqrt(dx * dx + dy * dy);
    // The germ (`kir`): every living walker in reach falls sick, immune or
    // not, a spore too, as the CPU's `infect` takes every living slot.
    if (P.kir > 0.0 && P.sick_steps > 0u && d <= P.kir) { sick[k] = P.sick_steps + P.immune; }
    if (st == L_SPORE || P.kr <= 0.0 || d > P.kr) { return; }
    // Rock blocks a shield's Pulse (`seen_from`, 12-12): slime in the
    // next tunnel lives.
    if (P.kir < 0.0 && seen_from(wk.x, wk.y).z == 0.0) { return; }
    // A lump's armoured member is hurt, not counted (`BigDish::strike`).
    if (armoured(k)) { return; }
    atomicAdd(&wstat[3], 1u);
    atomicSub(&occ[cell(wk.x, wk.y)], 1u);
    dread_kill(cell(wk.x, wk.y));
    spec[k] = (w & 0xFFFF01FFu) | (L_DEAD << 9u);
    if (P.upkeep > 0.0) { energy[k] = -1.0; }
}

// The living walkers (the CPU's `living`: a slot alive, with growth, and
// not dead) into `wstat[4]`, and with `grid` the mould grid (the CPU's
// `mould_grid`: each `grid`-cell square's walkers holding a cell, its
// `occ`) into `wstat[26..]` (24 until 12-26, (15 until 11-29, 16 until 11-30, 20 until
// 12-09), row by row; `Engine::record_count` clears both
// first and dispatches a thread for each slot and each cell. The game's
// packed readout copies them, so neither costs a read-back of its own (the
// count read the energy and `spec` back, 8 MB at 1M slots, until
// 2026-11-12). Energy is below 0 only with growth on (an empty or dead
// slot), and the state bits are 0 with the life cycle off. One atomic a
// living walker: a workgroup's sum through shared memory cost 1.5 ms a
// game step on software Vulkan (its barriers), this nothing measurable.
@compute @workgroup_size(256)
fn count(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k < P.n && energy[k] >= 0.0 && ((spec[k] >> 9u) & 3u) != L_DEAD) {
        atomicAdd(&wstat[4], 1u);
        // The player's own mould's share of them, in a garden.
        let own = garden() && species_of(k) == OWN_SP;
        if (own) { atomicAdd(&wstat[5], 1u); }
        // The walkers asleep (`wstat[12]`) and those standing on full scar
        // (`wstat[13]`, the Grudge's scar tissue at its strongest), for the
        // interface's per-second counts (Look's ask, 2026-11-24): one state
        // read, and one scar read with scar tissue on.
        if (((spec[k] >> 9u) & 3u) == L_DORMANT) { atomicAdd(&wstat[12], 1u); }
        // The specks out roaming (`wstat[19]`, the play log, 11-30).
        if (roaming(k)) { atomicAdd(&wstat[19], 1u); }
        if (P.tough > 0.0) {
            let wk = walkers[k];
            let i = cell(wk.x, wk.y);
            if (i != NONE && scar_at(i) >= P.tough_full) { atomicAdd(&wstat[13], 1u); }
        }
        // The front (12-09, `Game::time_front`): the walkers lunging
        // (`wstat[20]`) and the sums of their cells (21, 22), so the game
        // sees a wave and where it is with no read-back of its own, and
        // those marching or holding (23) and the sums of their cells (24,
        // 25; 12-26, so a squad's lobbed tool can find the holders before
        // they charge).
        if (P.amber > 0.0 && P.muster_lay > 0.0 && springs() && lump_of(k) == 0u && ((dense_word(k) & DENSE_BIT) != 0u || is_set(k))) {
            // The Trunk's sprung strikers count as the front's lunge (so a
            // spring is a wave in the play log and drops a core when
            // beaten), its set walkers as holding.
            if (is_set(k)) {
                let wk = walkers[k];
                atomicAdd(&wstat[23], 1u);
                atomicAdd(&wstat[24], u32(max(wk.x, 0.0)));
                atomicAdd(&wstat[25], u32(max(wk.y, 0.0)));
            } else {
                let wk = walkers[k];
                atomicAdd(&wstat[20], 1u);
                atomicAdd(&wstat[21], u32(max(wk.x, 0.0)));
                atomicAdd(&wstat[22], u32(max(wk.y, 0.0)));
            }
        } else if (marching(k)) {
            if (lunging(k)) {
                let wk = walkers[k];
                atomicAdd(&wstat[20], 1u);
                atomicAdd(&wstat[21], u32(max(wk.x, 0.0)));
                atomicAdd(&wstat[22], u32(max(wk.y, 0.0)));
            } else {
                let wk = walkers[k];
                atomicAdd(&wstat[23], 1u);
                atomicAdd(&wstat[24], u32(max(wk.x, 0.0)));
                atomicAdd(&wstat[25], u32(max(wk.y, 0.0)));
            }
        }
    }
    let g = P.grid;
    if (g > 0u && k < P.w * P.h) {
        let o = atomicLoad(&occ[k]);
        if (o > 0u) {
            let gw = (P.w + g - 1u) / g;
            atomicAdd(&wstat[26u + (k / P.w / g) * gw + (k % P.w) / g], o);
        }
    }
}

// ---------------------------------------------- the gardeners (own_mould)
// `Garden::do_task` on the GPU, before the frame's shots as the CPU's
// `World::tend` runs before its frame: each tend entry (`squad::TEND`, eight
// words: fine cell x, y, the task, the disc's squared radius, the trail a
// Road lays on each agar cell, the charge a Feed spreads on each) on the
// agar of its disc. One workgroup, entries in order, each cell one
// thread's (`owned_from`), so overlapping discs add in the CPU's order.
// Cut is not here: on the GPU the cut tool is the det cord, a burst.
@compute @workgroup_size(256)
fn tend(@builtin(local_invocation_index) li: u32) {
    let tx = i32(li % 16u);
    let ty = i32(li / 16u);
    let c = P.w * P.h;
    for (var j = 0u; j < P.ntend; j++) {
        let b = P.tend_at + 8u * j;
        let cx = i32(SQ.path[b]);
        let cy = i32(SQ.path[b + 1u]);
        let task = SQ.path[b + 2u];
        let r2 = SQ.path[b + 3u];
        let road = bitcast<f32>(SQ.path[b + 4u]);
        let feed = bitcast<f32>(SQ.path[b + 5u]);
        let r = isqrt(r2);
        for (var y = owned_from(cy - r, ty); y <= cy + r; y += 16) {
            for (var x = owned_from(cx - r, tx); x <= cx + r; x += 16) {
                let dx = x - cx;
                let dy = y - cy;
                if (x >= 0 && y >= 0 && x < i32(P.w) && y < i32(P.h) && u32(dx * dx + dy * dy) <= r2) {
                    let i = u32(y) * P.w + u32(x);
                    if (agar[i] == 0u) { continue; }
                    if (task == 1u) {
                        sp_in[OWN_SP * c + i] += road;
                        trail_in[i] += road;
                    } else if (task == 2u) {
                        charge[i] += feed;
                    }
                }
            }
        }
    }
}

// The player's walkers a cell into `gcount` (cleared first, `ownclear`):
// living, not a spore or dead, as `Garden::enemy_occ` leaves them out.
@compute @workgroup_size(256)
fn ownclear(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x < P.w * P.h) { atomicStore(&gcount[gid.x], 0u); }
}

// Each side's living walkers before a garden's births (`species_cap`,
// 11-14), as the CPU counts `lives`: `capclear` clears words 6 and 7,
// `capcount` adds the enemy (species 0) into 6 and the player's (3) into 7.
@compute @workgroup_size(1)
fn capclear() {
    atomicStore(&wstat[6], 0u);
    atomicStore(&wstat[7], 0u);
    atomicStore(&wstat[15], 0u);
}

@compute @workgroup_size(256)
fn capcount(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !lives(k)) { return; }
    let sp = species_of(k);
    if (sp == 0u) { atomicAdd(&wstat[6], 1u); } else if (sp == OWN_SP) { atomicAdd(&wstat[7], 1u); }
    // The slime's parents ready to bud under its birth ceiling (word 15,
    // 11-29; `breed`'s share of them).
    if (sp == 0u && !garden() && world(CEIL) && state(k) == L_WALKER && !is_set(k) && energy[k] >= P.birth_at) { atomicAdd(&wstat[15], 1u); }
    // The front's muster: a fed walker (it did not bud, or it would be under the
    // line) marks its cell; where the muster is over `muster_q` it fires
    // (marching for `muster_steps`, its cell's muster spent, `trail`); a
    // marching walker burns `muster_burn` a step and stops under
    // `muster_low`.
    if (P.muster_lay > 0.0 && sp == 0u && state(k) == L_WALKER) {
        let wk = walkers[k];
        let c = cell(wk.x, wk.y);
        if (c != NONE) {
            let mi = mind_at() + k;
            let cells = P.w * P.h;
            if (lunging(k)) {
                energy[k] = energy[k] - P.muster_burn;
                if (energy[k] < P.muster_low) { atomicStore(&news[mi], 0u); }
            } else if (marching(k)) {
                if (P.mass_go > 0.0) {
                    // Holding: it goes when the mass passes the
                    // line or the go call reaches it.
                    if (energy[k] < P.muster_low) {
                        atomicStore(&news[mi], 0u);
                    } else if (germ_in[8u * cells + c] > P.mass_go || germ_in[9u * cells + c] > 0.3) {
                        atomicStore(&news[mi], (MIND_LUNGE << 29u) | ((S.t + u32(P.lunge_steps)) & MIND_T));
                        atomicOr(&gdep[4u * cells + c], MU_GO);
                    } else if (at_hold_ring(c)) {
                        atomicAdd(&gdep[4u * cells + c], MU_HOLD);
                    }
                } else {
                    energy[k] = energy[k] - P.muster_burn;
                    if (energy[k] < P.muster_low) { atomicStore(&news[mi], 0u); }
                }
            } else {
                // It fires from `muster_fed` of the birth line (the
                // Sprawler's 0.1: its thread walkers are rarely at the line),
                // but only a walker at the line marks its cell fed.
                if (energy[k] >= P.birth_at * select(1.0, P.muster_fed, P.muster_fed > 0.0)) {
                    let mv = germ_in[6u * cells + c];
                    let called = P.muster_q2 > 0.0 && mv > P.muster_q2 && germ_in[7u * cells + c] > 0.3;
                    if (P.muster_haste > 0.0 && (mv > P.muster_q || called) && mind_of(k, S.t) == 0u) {
                        atomicStore(&news[mi], (MIND_MARCH << 29u) | ((S.t + u32(P.muster_steps)) & MIND_T));
                        atomicOr(&gdep[4u * cells + c], MU_FIRE);
                    }
                }
                if (energy[k] >= P.birth_at) { atomicAdd(&gdep[4u * cells + c], 1u); }
            }
        }
    }
}

// Whether a marcher in cell `c` stands at its hold ring (within
// `hold_ring` cells of it, or inside it), so it may fill the mass field
// (2026-12-28). Off (0), or with no unit, every marcher does, as before:
// then a whole body fired at once passed `mass_go` where it stood and
// lunged from far off, with no march or hold to see (the Sleeper, 12-27).
fn at_hold_ring(c: u32) -> bool {
    if (P.hold_ring <= 0.0 || P.nunits == 0u) { return true; }
    let cx = i32(c % P.w);
    let cy = i32(c / P.w);
    var best = -1;
    var bu = 0u;
    for (var u = 0u; u < P.nunits; u++) {
        let dx = i32(SQ.units[u].x) - cx;
        let dy = i32(SQ.units[u].y) - cy;
        let d2 = dx * dx + dy * dy;
        if (best < 0 || d2 < best) { best = d2; bu = u; }
    }
    let ring = sqrt(f32(SQ.units[bu].sight2 & (PREY - 1u))) + P.hold_margin;
    return sqrt(f32(best)) <= ring + P.hold_ring;
}

// The front: marching (its Mind word, read fresh: `capcount` writes it).
// A lunging one counts as marching too (it does not bud, and it passes
// through the body).
fn marching(k: u32) -> bool {
    if (P.muster_haste <= 0.0) { return false; }
    let w = atomicLoad(&news[mind_at() + k]);
    let m = w >> 29u;
    return (m == MIND_MARCH || m == MIND_LUNGE) && (S.t & MIND_T) < (w & MIND_T);
}
fn lunging(k: u32) -> bool {
    if (P.muster_haste <= 0.0 || P.mass_go <= 0.0) { return false; }
    let w = atomicLoad(&news[mind_at() + k]);
    return (w >> 29u) == MIND_LUNGE && (S.t & MIND_T) < (w & MIND_T);
}

@compute @workgroup_size(256)
fn owncount(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !lives(k) || species_of(k) != OWN_SP) { return; }
    let st = state(k);
    if (st == L_SPORE || st == L_DEAD) { return; }
    let wk = walkers[k];
    atomicAdd(&gcount[cell(wk.x, wk.y)], 1u);
}

// **Sleep gas** (`Engine::gas`, the CPU's `BigDish::gas`): every living
// ordinary or dormant walker within the strike row's radius `kr` of
// (`kx`, `ky`), fine cells, falls dormant with its timer at 0 and is
// gassed for `kcs` steps from the step now (the header's word 0). The
// distance is squared on both sides, so the same walkers are in.
@compute @workgroup_size(256)
fn gas(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !lives(k)) { return; }
    let w = spec[k];
    let st = (w >> 9u) & 3u;
    if (st != L_WALKER && st != L_DORMANT) { return; }
    let wk = walkers[k];
    let dx = wk.x - P.kx;
    let dy = wk.y - P.ky;
    if (dx * dx + dy * dy > P.kr * P.kr) { return; }
    if (gas_resting(k, gas_word(0u))) { return; }
    spec[k] = (w & 0x1FFu) | (L_DORMANT << 9u);
    atomicStore(&news[gas_base() + GAS_SLOTS + k], gas_word(0u) + u32(P.kcs));
    atomicAdd(&news[gas_base() + 2u], 1u);
}

// **The gas cloud laid** (`Engine::lay_gas`, the CPU's `BigDish::lay_gas`,
// 11-14): every agar cell at whole-cell offsets (dx, dy) from the cell of
// (`kx`, `ky`) with dx^2 + dy^2 <= `kr`^2 gains the strike row's `kalarm`
// (the dose; `lay_gas` writes its own row, so the word is free here; the
// spare `_l5` became the germ's `kir`) of cloud, in the field the next
// tick reads.
@compute @workgroup_size(256)
fn gaslay(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    let c = P.w * P.h;
    if (i >= c || agar[i] == 0u) { return; }
    let dx = i32(i % P.w) - i32(P.kx);
    let dy = i32(i / P.w) - i32(P.ky);
    if (f32(dx * dx + dy * dy) > P.kr * P.kr) { return; }
    germ_in[2u * c + i] = germ_in[2u * c + i] + P.kalarm;
}

// **Bait laid** (`Engine::lay_scent`, the CPU's `BigDish::lay_bait`,
// 11-14, the rounds' `Bait` trail): every agar cell `gaslay` would pick
// gains the strike row's `kalarm` of food scent, in the field the next
// tick reads, as the units' `smell` adds theirs.
@compute @workgroup_size(256)
fn baitlay(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= P.w * P.h || agar[i] == 0u) { return; }
    let dx = i32(i % P.w) - i32(P.kx);
    let dy = i32(i / P.w) - i32(P.ky);
    if (f32(dx * dx + dy * dy) > P.kr * P.kr) { return; }
    // x the row's `kar` (the keep: 0 is the `Smother` trail's wipe, 1
    // the bait's add; `lay_scent` writes its own row).
    scent_in[i] = scent_in[i] * P.kar + P.kalarm;
}

// **Sleep in the cloud** (the CPU's `gas_sleepers`, at the end of a tick
// with a cloud): every living ordinary or dormant walker on a cell with
// more cloud than `gas_sleep` (header word 5) falls (or stays) dormant, timer 0, and is
// gassed for at least the header's word 4 more steps. `scent` has moved
// the step on, so S.t is the CPU's step after this one.
@compute @workgroup_size(256)
fn gasp(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !lives(k)) { return; }
    let w = spec[k];
    let st = (w >> 9u) & 3u;
    if (st != L_WALKER && st != L_DORMANT) { return; }
    let wk = walkers[k];
    let c = P.w * P.h;
    if (germ_out[2u * c + cell(wk.x, wk.y)] <= gas_sleep()) { return; }
    if (gas_resting(k, S.t)) { return; }
    spec[k] = (w & 0x1FFu) | (L_DORMANT << 9u);
    let o = gas_base() + GAS_SLOTS + k;
    atomicMax(&news[o], S.t + gas_word(4u));
}

// **Calm** (the CPU's `BigDish::gassed_near`, which the game takes off a
// unit's `touching`): each gassed dormant walker within a point's r of it
// counts for that point (the header's word 1 points, their counts cleared
// by the host first). `GpuWorld::calm` runs it after a frame, only while
// a gas lasts (`Engine::gas_until`).
@compute @workgroup_size(256)
fn calm(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    // **Your own sleep gas** (2026-11-18, Squad and arsenal's change to
    // this pass; `Rules::doze`): thread k < the points also writes the
    // cloud at point k, in levels that put a walker to sleep, into the
    // point's fourth word. Both halves of the germ field's pair are read,
    // so the step's swap does not matter.
    if (k < gas_word(1u)) {
        let o = GAS_UNITS + 4u * k;
        let i = cell(bitcast<f32>(gas_word(o)), bitcast<f32>(gas_word(o + 1u)));
        var lv = 0.0;
        if (i != NONE) {
            let c = P.w * P.h;
            lv = max(germ_in[2u * c + i], germ_out[2u * c + i]) / max(gas_sleep(), 1.0e-6);
        }
        atomicStore(&news[gas_base() + o + 3u], bitcast<u32>(lv));
    }
    if (k >= P.n || !lives(k) || state(k) != L_DORMANT || !gassed_at(k, gas_word(0u))) { return; }
    let wk = walkers[k];
    let nu = gas_word(1u);
    for (var u = 0u; u < nu; u++) {
        let o = GAS_UNITS + 4u * u;
        let dx = wk.x - bitcast<f32>(gas_word(o));
        let dy = wk.y - bitcast<f32>(gas_word(o + 1u));
        let r = bitcast<f32>(gas_word(o + 2u));
        if (dx * dx + dy * dy <= r * r) { atomicAdd(&news[gas_base() + GAS_CALM + u], 1u); }
    }
}

// **The fling** (`Engine::fling`, the CPU's `BigDish::fling`; the gun
// rounds' explosion, 11-14): every living ordinary or dormant walker with
// `kr`^2 < d^2 <= `kar`^2 from (`kx`, `ky`), fine cells, leaves its cell
// and flies straight out as a flung spore: heading atan2(dy, dx), timer
// max(1, floor(`kcs` x ((`kar`^2 - d^2) x `kalarm`))), where this pass's
// strike row holds the reciprocal 1 / (`kar`^2 - `kr`^2) in `kalarm` (the
// host's f32, so both engines multiply the same numbers). Counted in the
// gas header's word 3. A push (`kir` 1, 2026-11-16; `squad::Burst::push`):
// every one flies along the heading `kcr` for the whole `kcs` steps.
// **A nest buds** (`kir` 3, `Engine::spawn_pass`, Endless 2026-12-01):
// empty slot k wakes with chance `kalarm` as an ordinary walker at a spot
// drawn evenly in the disc of `kar` round (`kx`, `ky`), where a child could
// land (`breed`'s tests), on half `birth_at`; made as `born` makes a child
// with no parent: the slime's species and first kind, its level the
// crystal's it lands on, its news fresh. The crowd is held by the add
// itself: a slot that finds the cell full takes its add back.
fn spawn_one(k: u32) {
    if (!growth() || lives(k)) { return; }
    let t = S.t;
    if (unit(keyed(P.s_birth ^ 0x5EED5EEDu, t, k)) >= P.kalarm) { return; }
    let a = unit(keyed(P.s_birth ^ 0x5EED0001u, t, k)) * TAU;
    let d = sqrt(unit(keyed(P.s_birth ^ 0x5EED0002u, t, k))) * P.kar;
    let x = P.kx + cos(a) * d;
    let y = P.ky + sin(a) * d;
    let j = cell(x, y);
    if (j == NONE || agar[j] == 0u || soil(j) == SOIL_BARREN || soil(j) == SOIL_DEEP || charred(j) || crater_shut(j)) { return; }
    if (wall_between(P.kx, P.ky, x, y) != NONE) { return; }
    let cr = crowd_of(0u);
    let o = atomicAdd(&occ[j], 1u);
    if (cr > 0u && o >= cr) {
        atomicSub(&occ[j], 1u);
        return;
    }
    energy[k] = P.birth_at * 0.5;
    walkers[k] = vec4<f32>(x, y, unit(keyed(P.s_birth ^ 0x5EED0003u, t, k)) * TAU, 0.0);
    if (explore() > 0u) { age[k] = 0u; }
    if (P.sick_steps > 0u) { sick[k] = 0u; }
    atomicStore(&news[gas_base() + GAS_SLOTS + k], 0u);
    atomicStore(&news[mind_at() + k], 0u);
    if (nsp() > 0u || mixes() || cycles()) { spec[k] = 0u; }
    if (P.wither > 0.0 || P.panic > 0.0) { atomicStore(&news[k], t); }
    var lv = 0u;
    let pg = ground[j] & PILE_BITS;
    if (pg != 0u && pg <= P.npiles && piles[pg - 1u]._c != 0u) { lv = min(piles[pg - 1u]._c - 1u, 7u); }
    set_dense(k, lv << GRADE_SHIFT);
    if (P.crust_at > 0u) { set_put(k, 0u); }
    atomicAdd(&news[gas_base() + 3u], 1u);
}

@compute @workgroup_size(256)
fn fling(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n) { return; }
    if (P.kir > 2.5) {
        spawn_one(k);
        return;
    }
    if (!lives(k)) { return; }
    let w = spec[k];
    let st = (w >> 9u) & 3u;
    if (st != L_WALKER && st != L_DORMANT) { return; }
    let wk = walkers[k];
    let dx = wk.x - P.kx;
    let dy = wk.y - P.ky;
    let d2 = dx * dx + dy * dy;
    if (d2 <= P.kr * P.kr || d2 > P.kar * P.kar) { return; }
    let steps = u32(P.kcs);
    var tm = clamp(u32(floor(P.kcs * ((P.kar * P.kar - d2) * P.kalarm))), 1u, max(steps, 1u));
    var head = atan2(dy, dx);
    // A sowing (`kir` 2, a ripe fruit bursting, 2026-11-20): every walker
    // in the disc leaves as a homing spore (`SOWN`), straight out from the
    // centre give or take a fifth of a radian, each for the whole `kcs`
    // steps, so the fruit throws its walkers over the planet and they come
    // down on food. One at the very centre takes its own heading.
    if (P.kir > 1.5) {
        let j = (unit(keyed(P.s_spore_h, S.t, k | 0x20000000u)) - 0.5) * 0.4;
        if (d2 < 1.0e-6) { head = unit(keyed(P.s_spore_h, S.t, k | 0x10000000u)) * TAU; }
        atomicSub(&occ[cell(wk.x, wk.y)], 1u);
        spec[k] = (w & 0x1FFu) | (L_SPORE << 9u) | SOWN | (max(steps, 2u) << 16u);
        walkers[k] = vec4<f32>(wk.x, wk.y, head + j, 1.0);
        atomicAdd(&news[gas_base() + 3u], 1u);
        return;
    }
    if (P.kir > 0.5) {
        tm = max(steps, 1u);
        head = P.kcr;
    }
    // Rock blocks a shield's throw (the row's last word below 0,
    // `seen_from`, owner's card 2026-12-12 08:41Z): only what the centre
    // sees is thrown straight out from it, and what only a soldier sees
    // (round a bend of a cave) straight away from that soldier, down its
    // tunnel; the slime behind rock stays.
    if (P.kir < 0.0) {
        let o = seen_from(wk.x, wk.y);
        if (o.z == 0.0) { return; }
        if (o.z > 1.5) {
            let ax = wk.x - o.x;
            let ay = wk.y - o.y;
            if (ax * ax + ay * ay > 1.0e-6) { head = atan2(ay, ax); }
        }
    }
    atomicSub(&occ[cell(wk.x, wk.y)], 1u);
    spec[k] = (w & 0x1FFu) | (L_SPORE << 9u) | FLUNG | (tm << 16u);
    walkers[k] = vec4<f32>(wk.x, wk.y, head, 1.0);
    atomicAdd(&news[gas_base() + 3u], 1u);
}

// ---- Slime breaks away, the specks (`BigParams::roam`; condensing's pass until 11-17) ----
// The ripe test (the CPU's, a speck's chance): cell `i` took crystal (`share`, as the news
// hears it), or the square of radius `ccrowd >> 16` round it, its own cell
// left out, holds at least `ccrowd & 0xFFFF` walkers (`occ_round`).
fn ripe_at(i: u32) -> bool {
    if (share[i] > 0.0) { return true; }
    let r = i32(max((P.ccrowd >> 16u) & 0xFFu, 1u));
    let cx = i32(i % P.w); let cy = i32(i / P.w);
    var n = 0u;
    for (var y = max(cy - r, 0); y <= min(cy + r, i32(P.h) - 1); y++) {
        for (var x = max(cx - r, 0); x <= min(cx + r, i32(P.w) - 1); x++) {
            if (x != cx || y != cy) { n += atomicLoad(&occ[u32(y) * P.w + u32(x)]); }
        }
    }
    return n >= (P.ccrowd & 0xFFFFu);
}
// The crystal a breakaway on fine cell (`cx`, `cy`) leaves for (the CPU's
// `roam_pick`): the nearest with `ROAM_FRESH` of its charge left at least
// `roam_far` fine cells away, the first on a tie; 64 when there is none.
// Since 12-01, not one the slime holds (`_d` 2, the CPU's ceiling): under
// `crystal_keep` every crystal stays fresh, so specks aimed at the nearest,
// usually one under the body, and 85% of trips ran out (the behaviour
// plan's counters). With every crystal held no speck leaves. Since 12-04
// not one the slime lost in the last `Rules::far_quiet` seconds either
// (`quiet` 1, `far_gain`).
fn roam_pick(cx: i32, cy: i32) -> u32 {
    let far = i32(P.roam_far);
    var best = -1;
    var bj = 64u;
    for (var p = 0u; p < min(P.npiles, 64u); p++) {
        if (piles[p].left < ROAM_FRESH || piles[p]._d == 2u || piles[p].quiet >= 1.0) { continue; }
        let c = piles[p].centre;
        let px = i32(c & 0xFFFFu); let py = i32(c >> 16u);
        let d2 = (px - cx) * (px - cx) + (py - cy) * (py - cy);
        if (d2 >= far * far && (best < 0 || d2 < best)) { best = d2; bj = p; }
    }
    return bj;
}
// `ripen`, before `life`: a speck lands, gives up or runs on, and an
// ordinary walker takes its chance to leave. Nobody dies in this pass, so
// every walker reads the cells as the CPU's first loop in `live_and_die`
// does. Until 11-17 it also ripened walkers toward condensing
// (`condense`), aged the absorbed's words and sent condensed walkers off;
// condensing and thickening were deleted (Reports/dead-ends.md).
// `ripen_k` is walker k's part, an ordinary walker's (`nhgainr` runs it
// after the news and one body's gain).
fn ripen_k(k: u32, wk: vec4<f32>) {
    if (P.roam == 0u) { return; }
    let wd = dense_word(k);
    // A condensed striker never leaves as a speck.
    if ((wd & DENSE_BIT) != 0u) { return; }
    // A breakaway (`roam`, 11-16, the CPU's specks) lands within
    // `roam_land` of its crystal or when it runs dry, or gives up after
    // `SPECK_TRIP` steps on its way (its low bits count them), and is
    // ordinary slime again.
    let cx = i32(floor(wk.x)); let cy = i32(floor(wk.y));
    if ((wd & ROAM_BIT) != 0u) {
        let j = (wd >> ROAM_SHIFT) & 63u;
        let trip = (wd & RIPE_BITS) + 1u;
        let c = piles[j].centre;
        let dx = i32(c & 0xFFFFu) - cx; let dy = i32(c >> 16u) - cy;
        let land = i32(P.roam_land);
        // Down the far smell (S2) it lands at the first untouched crystal
        // it reaches, whichever (the CPU's `fresh`).
        // Not at one in its quiet (`far_gain`, 12-04).
        let fc = cell(wk.x, wk.y);
        let fd = food_dist(fc);
        let fresh = P.far > 0.0 && fd != 0xFFFFFFFFu && i32(min(fd, 0x7FFFFFFFu)) <= land && far_gain(fc) > 0.0;
        let done = dx * dx + dy * dy <= land * land || fresh || piles[j].left <= PANIC_LEFT || trip >= SPECK_TRIP;
        set_dense(k, select((wd & ~RIPE_BITS) | trip, wd & GRADE_BITS, done));
        return;
    }
    // Specks take their chance on their slot's step, one in `roam`, crowded
    // or feeding then (the CPU's order and draw); no ripeness is kept. A
    // lump's member never leaves as a speck (the CPU's the same).
    if (lump_of(k) != 0u || (S.t + k) % P.roam != 0u || !world(CRYSTALS) || !ripe_at(cell(wk.x, wk.y))) { return; }
    let bj = roam_pick(cx, cy);
    if (bj < 64u && unit(keyed(P.s_condense, S.t, 0x80000000u | bj)) < P.roam_share) {
        set_dense(k, ROAM_BIT | (bj << ROAM_SHIFT) | (wd & GRADE_BITS));
    }
}

@compute @workgroup_size(256)
fn ripen(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || P.roam == 0u || !ordinary(k)) { return; }
    ripen_k(k, walkers[k]);
}

// Each cell's lump members' bite for the frame's reads (`bite_cell`, the
// CPU's `squad::bite_cells`), with a lump on: `dclear` a thread a cell,
// then `dcount` a thread a slot, every living member that holds a cell
// (not a spore or the dead), before `units`. Until 11-17 they also counted
// each cell's condensed walkers in the block's first cell words, which are
// free now (`condense`, deleted).
@compute @workgroup_size(256)
fn dclear(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x < P.w * P.h) {
        atomicStore(&news[dense_base() + DENSE_HEAD + P.n + 2u * P.w * P.h + gid.x], 0u);
    }
}

@compute @workgroup_size(256)
fn dcount(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !lives(k)) { return; }
    let lb = lump_of(k);
    // A condensed striker bites once more for each walker it took in that
    // is left (`condense`).
    var bite = 0u;
    if (lb != 0u) { bite = P.lumps[lb - 1u].bite; } else if (condensed(k)) { bite = dense_word(k) >> HURT_SHIFT; } else if (((P.grades >> 16u) & 255u) != 0u) {
        // A level's bite (`P.grades` bits 16-23, sixteenths a level).
        bite = u32(round(f32((P.grades >> 16u) & 255u) / 16.0 * f32(grade_of(k))));
    }
    // The fuel bite (the front): a lunging walker bites by its energy.
    if (P.lunge_bite > 0.0 && lunging(k)) { bite += u32(round(P.lunge_bite * max(energy[k], 0.0))); }
    if (bite == 0u) { return; }
    let st = state(k);
    if (st == L_SPORE || st == L_DEAD) { return; }
    let wk = walkers[k];
    let c = cell(wk.x, wk.y);
    if (c == NONE) { return; }
    atomicAdd(&news[dense_base() + DENSE_HEAD + P.n + 2u * P.w * P.h + c], bite);
}

// **Lumps** (held bodies, `BigParams::lumps`, 2026-11-16, the mini-boss
// thread): `lumpclear` clears each lump's sums (header words 4-15) and
// `lumpsum` adds each ordinary member's whole cell, before `sense` reads
// them (the CPU's `sum_lumps` at a fine step's start). Wrapping, as the
// CPU's sums wrap.
@compute @workgroup_size(1)
fn lumpclear() {
    for (var i = 4u; i < DENSE_HEAD; i++) { atomicStore(&news[dense_base() + i], 0u); }
}

@compute @workgroup_size(256)
fn lumpsum(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    // A buried member counts (`LUMP_UNDER`): its body keeps its centre
    // and count underground.
    // So does a leaping one (`LUMP_HOME`), so the ball in the air flies
    // round its own centre.
    if (k >= P.n || !(ordinary(k) || under_flier(k) || home_flier(k))) { return; }
    let lb = lump_of(k);
    if (lb == 0u) { return; }
    let wk = walkers[k];
    let at = dense_base() + 4u + 3u * (lb - 1u);
    atomicAdd(&news[at], u32(floor(wk.x)));
    atomicAdd(&news[at + 1u], u32(floor(wk.y)));
    atomicAdd(&news[at + 2u], 1u);
}

// A lump forms (`Engine::form_lump`, the CPU's `form_lump`), on its own
// between ticks: every ordinary walker (condensed or not, since the owner's
// "Remove the bronze", 2026-11-16) within the reach (header
// word 3, squared whole cells) of the centre (word 2, a fine cell; all
// ones for none, to release) joins lump word 1 - 1, leaving any breakaway
// or other lump; its old members elsewhere leave.
@compute @workgroup_size(256)
fn lumpform(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    // Only an ordinary walker joins; any slot leaves (a spore in flight
    // too, the CPU's the same).
    if (k >= P.n) { return; }
    let wd = dense_word(k);
    // Bit 8 of the lump word: grow (the CPU's `grow_lump`), only walkers
    // in no lump join and every member stays as it is.
    let word = atomicLoad(&news[dense_base() + 1u]);
    let mine = (word & 7u) << LUMP_SHIFT;
    let c = atomicLoad(&news[dense_base() + 2u]);
    let r2 = atomicLoad(&news[dense_base() + 3u]);
    let wk = walkers[k];
    let dx = i32(floor(wk.x)) - i32(c & 0xFFFFu);
    let dy = i32(floor(wk.y)) - i32(c >> 16u);
    // A condensed striker never joins (the review of 11-20 evening): its
    // word's hurt bits are the walkers it holds, and joining cleared them,
    // so every lump that formed by a striker (a mini-boss, a fruit, a
    // march) took that slime off the map.
    let within = ordinary(k) && (wd & DENSE_BIT) == 0u && c != 0xFFFFFFFFu && u32(dx * dx + dy * dy) <= r2;
    if ((word & 256u) != 0u) {
        // A capped grow (the room) is `lumpgrow`'s, not this pass's.
        if (within && (wd & LUMP_BITS) == 0u) {
            set_dense(k, (wd & ~(HURT_BITS | DENSE_BIT | ROAM_BIT | (63u << ROAM_SHIFT))) | mine);
        }
        return;
    }
    if (within) {
        set_dense(k, (wd & ~(LUMP_BITS | HURT_BITS | DENSE_BIT | ROAM_BIT | (63u << ROAM_SHIFT))) | mine);
    } else if ((wd & LUMP_BITS) == mine) {
        set_dense(k, wd & ~(LUMP_BITS | HURT_BITS));
    }
}

// **A capped grow** (`Engine::grow_lump` with a room: the origin's gather,
// 11-24; a mini-boss's regather; the Herald's surge, 12-02): lump word 1's
// lump takes in at most the room (header word 0) of the walkers `lumpform`'s
// grow would take, the nearest the centre first, ties by slot. One
// workgroup walks every slot twice: once to count the joiners by distance
// (256 bins of the reach squared), once to take every bin inside the cut
// and, in the cut's own bin, the first by slot, ranked by a scan.
//
// Why not `lumpform` with a shared count (as it was to 12-03): each joiner
// took one of the room with an `atomicSub` and the rest stayed out, so
// which walkers joined followed the order the GPU ran its threads in. The
// software GPU runs them in one order; the GTX 1070 doesn't, so from the
// Herald's capped surge (#1122) a bot game on his PC never played the
// same twice (the 1070's hashed pair, 12-03: the runs parted at the
// surge's first tick, same count, centres a cell or two apart).
var<workgroup> grow_bins: array<atomic<u32>, 256>;
var<workgroup> grow_scan: array<u32, 256>;
var<workgroup> grow_cut: vec2<u32>;
var<workgroup> grow_taken: u32;

// Slot k's bin in a capped grow (0 nearest), or 256 if it doesn't join.
fn grow_bin(k: u32) -> u32 {
    if (k >= P.n) { return 256u; }
    let wd = dense_word(k);
    let c = atomicLoad(&news[dense_base() + 2u]);
    let r2 = atomicLoad(&news[dense_base() + 3u]);
    if (c == 0xFFFFFFFFu || (wd & (LUMP_BITS | DENSE_BIT)) != 0u || !ordinary(k)) { return 256u; }
    let wk = walkers[k];
    let dx = i32(floor(wk.x)) - i32(c & 0xFFFFu);
    let dy = i32(floor(wk.y)) - i32(c >> 16u);
    let d2 = u32(dx * dx + dy * dy);
    if (d2 > r2) { return 256u; }
    return min(255u, u32(f32(d2) / (f32(r2) + 1.0) * 256.0));
}

@compute @workgroup_size(256)
fn lumpgrow(@builtin(local_invocation_index) t: u32) {
    atomicStore(&grow_bins[t], 0u);
    if (t == 0u) { grow_taken = 0u; }
    workgroupBarrier();
    for (var b = 0u; b < P.n; b += 256u) {
        let g = grow_bin(b + t);
        if (g < 256u) { atomicAdd(&grow_bins[g], 1u); }
    }
    workgroupBarrier();
    if (t == 0u) {
        let room = atomicLoad(&news[dense_base()]);
        var sum = 0u;
        var cut = vec2<u32>(256u, 0u);
        for (var i = 0u; i < 256u; i++) {
            let m = atomicLoad(&grow_bins[i]);
            if (sum + m > room) { cut = vec2<u32>(i, room - sum); break; }
            sum += m;
        }
        grow_cut = cut;
    }
    workgroupBarrier();
    let cut = grow_cut;
    let mine = (atomicLoad(&news[dense_base() + 1u]) & 7u) << LUMP_SHIFT;
    for (var b = 0u; b < P.n; b += 256u) {
        let k = b + t;
        let g = grow_bin(k);
        let at_cut = u32(g == cut.x);
        grow_scan[t] = at_cut;
        workgroupBarrier();
        // An inclusive scan of the cut's own bin over this block's slots.
        for (var s = 1u; s < 256u; s <<= 1u) {
            var v = 0u;
            if (t >= s) { v = grow_scan[t - s]; }
            workgroupBarrier();
            grow_scan[t] += v;
            workgroupBarrier();
        }
        let rank = grow_taken + grow_scan[t] - at_cut;
        if (g < cut.x || (at_cut == 1u && rank < cut.y)) {
            let wd = dense_word(k);
            set_dense(k, (wd & ~(HURT_BITS | DENSE_BIT | ROAM_BIT | (63u << ROAM_SHIFT))) | mine);
        }
        workgroupBarrier();
        if (t == 255u) { grow_taken += grow_scan[255]; }
        workgroupBarrier();
    }
}

// **Condensed strikers** (2026-11-20, the thread "Make the slime a more
// interesting enemy"; `Game::time_strikers`). The owner, 11-20 14:10Z: once
// the squad is big enough "the slime cannot touch them, so it doesn't matter
// how much slime their is", and condensing "and get tougher" was a way back
// "although the visuals and mechanics of that would need to be much
// improved". 14:16Z: hardened slime "doesn't attack you. It makes it
// easier." So a condensed walker charges.
//
// Run by the game once a game second late in a planet, off the frame:
// `condense`, a thread a slot, then `condlead`, a thread a `RAID_BLOCK`
// block. An ordinary calm walker within `cond_r2` of a soldier (the body's
// edge facing the squad) tries with chance `cond_share`; the tries in a
// block are counted on its word (the count in the top 8 bits). The first is
// its leader (its slot in the low 24); the next `cond_most()` are taken in,
// dying where they stand (not counted as kills); the rest stay as they
// are. Then the leader of a block with any taken in condenses, holding
// what it took in (`armoured`, `dcount`, `panic_to`), and the word is
// cleared. The mass is the same and so is the bite: the slime counts one
// walker less for each taken in. The words are the raid region's third
// quarter, after the raid's and the wave's blocks.
//
// The old condensing (11-14 to 11-17, Reports/dead-ends.md) packed thick
// slime anywhere: its lobes sat on their crystals and thick walkers stuck
// inside the body. This one condenses only the edge facing the squad, and
// every condensed walker charges.
//
// `condense` also counts the condensed walkers living into `wstat[8]` and
// what they hold into `wstat[9]`, and the walkers taken in into
// `wstat[10]`, and the walkers in the band (within reach, able to try)
// into `wstat[11]` (`Engine::condense` clears them first).
fn cond_word(q: u32) -> u32 {
    let nb = ((P.w + RAID_BLOCK - 1u) / RAID_BLOCK) * ((P.h + RAID_BLOCK - 1u) / RAID_BLOCK);
    return dense_base() + DENSE_HEAD + P.n + P.w * P.h + 2u * nb + q;
}

// Whether walker k is in the band facing the squad: an ordinary, calm,
// unheld walker within reach of a soldier by walking, where the units'
// walking distance is kept (bit 31 of `cond_r2`), else as the crow flies.
// By walking, slime across deep water or behind rock from the squad (the
// first films, planet 3: 2,000 of them pressed on a bank for a minute with
// the squad shooting across) never condenses: it could not charge. Its
// cell, or NONE.
fn cond_band(k: u32) -> u32 {
    let wd = dense_word(k);
    if ((wd & DENSE_BIT) != 0u || lump_of(k) != 0u || (wd & ROAM_BIT) != 0u || is_set(k) || mind_of(k, S.t) == MIND_STILL) { return NONE; }
    let wk = walkers[k];
    let here = cell(wk.x, wk.y);
    if (here == NONE) { return NONE; }
    let r2 = f32(P.cond_r2 & 0xFFFFFFu);
    if ((P.cond_r2 & 0x80000000u) != 0u) {
        let ud = units_dist(here);
        if (ud != 0xFFFFFFFFu && f32(ud) * f32(ud) <= r2) { return here; }
        return NONE;
    }
    for (var u = 0u; u < P.nunits; u++) {
        let dx = f32(SQ.units[u].x) + 0.5 - wk.x;
        let dy = f32(SQ.units[u].y) + 0.5 - wk.y;
        if (dx * dx + dy * dy <= r2) { return here; }
    }
    return NONE;
}

// Walker k's try this pass (`cond_share`, keyed on the tick and its slot):
// its cell, or NONE. The roll first, so the band's reach is looked up only
// for the few that roll (`condpick` asks of every slot).
fn cond_try(k: u32) -> u32 {
    if (k >= P.n || P.cond <= 0.0 || !ordinary(k)) { return NONE; }
    if (unit(keyed(P.s_condense, S.t, k ^ 0x2C1B3C6Du)) >= P.cond_share) { return NONE; }
    return cond_band(k);
}

@compute @workgroup_size(256)
fn condense(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || P.cond <= 0.0 || !ordinary(k)) { return; }
    let wd = dense_word(k);
    if ((wd & DENSE_BIT) != 0u) {
        atomicAdd(&wstat[8], 1u);
        atomicAdd(&wstat[9], wd >> HURT_SHIFT);
        return;
    }
    // The band's walkers, counted for the game's rate cap
    // (`StrikerRules::rate`): it sets the next pass's share from them.
    if (cond_band(k) != NONE) { atomicAdd(&wstat[11], 1u); }
}

// **Who leads and who is taken in** (12-05, the Engine lane's repeat hunt):
// one workgroup walks the slots in order, 256 at a time; each thread asks
// its slot's try (`cond_try`), and thread 0 hands them out in slot order:
// the first try in a block leads, the next `cond_most()` are taken in (dead
// where they stand, as `strike` kills, not counted), the rest stay.
//
// Why not in `condense` (as it was to 12-05): each try took its place in
// its block with an `atomicAdd`, so which walker led and which died
// followed the order the GPU ran its threads in. The software GPU runs them
// in one order; the GTX 1070 doesn't, so every bot game there parted from
// itself within a game second of the strikers coming on (the pass-by-pass
// hashes, 12-05: spec, occ, energy and news parted between two frames,
// walkers equal, at ticks 2235 and 2250, once a game second). The same as
// `lumpgrow` (12-03).
var<workgroup> cond_tries: array<u32, 256>;

@compute @workgroup_size(256)
fn condpick(@builtin(local_invocation_index) t: u32) {
    if (P.cond <= 0.0) { return; }
    let bw = (P.w + RAID_BLOCK - 1u) / RAID_BLOCK;
    let most = cond_most();
    for (var b = 0u; b < P.n; b += 256u) {
        cond_tries[t] = cond_try(b + t);
        workgroupBarrier();
        if (t == 0u) {
            for (var i = 0u; i < 256u; i++) {
                let here = cond_tries[i];
                if (here == NONE) { continue; }
                let k = b + i;
                let q = ((here / P.w) / RAID_BLOCK) * bw + (here % P.w) / RAID_BLOCK;
                let v = atomicLoad(&news[cond_word(q)]);
                let c = v >> 24u;
                if (c == 0u) {
                    atomicStore(&news[cond_word(q)], (1u << 24u) | (k & 0xFFFFFFu));
                } else if (c <= most) {
                    atomicStore(&news[cond_word(q)], v + (1u << 24u));
                    atomicAdd(&wstat[10], 1u);
                    atomicSub(&occ[here], 1u);
                    spec[k] = (spec[k] & 0xFFFF01FFu) | (L_DEAD << 9u);
                    if (P.upkeep > 0.0) { energy[k] = -1.0; }
                }
            }
        }
        workgroupBarrier();
    }
}

// **The last stand wakes the sleepers** (`Engine::rouse`, 2026-11-24, the
// Dozer: "cut it to a quarter and all of it comes", and a dormant walker
// neither senses nor moves, so a last stand on a sleeping body sent only
// its waking part). Between ticks, once: every living dormant walker
// wakes as an alarm wakes it in `fate` (its timer to `wake_steps`), bar a
// gassed one, which the squad put to sleep. The cell counts are laid
// afresh each tick, so only the state changes here.
@compute @workgroup_size(256)
fn rouse(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !lives(k)) { return; }
    let w = spec[k];
    if (((w >> 9u) & 3u) != L_DORMANT || gassed_at(k, S.t)) { return; }
    spec[k] = (w & 0x1FFu) | (L_WALKER << 9u) | (min(P.wake_steps, 65535u) << 16u);
}

@compute @workgroup_size(256)
fn condlead(@builtin(global_invocation_id) gid: vec3<u32>) {
    let nb = ((P.w + RAID_BLOCK - 1u) / RAID_BLOCK) * ((P.h + RAID_BLOCK - 1u) / RAID_BLOCK);
    if (gid.x >= nb) { return; }
    let v = atomicLoad(&news[cond_word(gid.x)]);
    if (v == 0u) { return; }
    atomicStore(&news[cond_word(gid.x)], 0u);
    let took = min((v >> 24u) - 1u, cond_most());
    if (took == 0u) { return; }
    let k = v & 0xFFFFFFu;
    let wd = dense_word(k);
    set_dense(k, (wd & ~(HURT_BITS | RIPE_BITS)) | DENSE_BIT | (took << HURT_SHIFT));
}

// **Plants** (2026-11-14, the CPU's `mould::plants`): in `news` after the
// condensing block, `PLANT_HEAD` words of numbers (`plant_words` in
// mod.rs: the rates a plant step, fire's, char's, each plant kind's cap,
// pace, dry and burn, up to four lights for `ignite`, and in word 45 the
// fire steps run, 46-48 flicker, ember and full), then eight blocks a cell: the soil's capacity (0 on
// crystals, rock, rim), the plant kind, the plants (A current, B the
// step's out), fire's heat (A, B), the char and the moisture. Absent when the dish has no plants (the passes don't run).
// Every `plant_every` game ticks, after the tick's passes, as the CPU's
// `plant_tick` after its tick: `plant` (A to B, kinds in place), `fire`
// (heat A to B, eating plants B, char in place), `pcopy` (B to A) and
// `firekill` (walkers on hot cells die as `strike` kills them). The
// numbers are the CPU's, summed in the same order.
const PLANT_HEAD: u32 = 64u;
// (Word 49 on: up to three lights for `ignite`, four words each; words
// 32-44 held them, three words each, until 11-14.)
// After the dense cells, the raid's field and the bite cells
// (`gpu::dense_words`).
fn plant_base() -> u32 { return dense_base() + DENSE_HEAD + P.n + 3u * P.w * P.h; }
fn pw(o: u32) -> u32 { return atomicLoad(&news[plant_base() + o]); }
fn pf(o: u32) -> f32 { return bitcast<f32>(pw(o)); }
fn pblk(b: u32, i: u32) -> u32 { return plant_base() + PLANT_HEAD + b * P.w * P.h + i; }
fn pget(b: u32, i: u32) -> f32 { return bitcast<f32>(atomicLoad(&news[pblk(b, i)])); }
// Char that makes ground barren (`char_barren`, C2; the CPU's `charred`):
// no child is born on it and upkeep there is `barren_up` times.
fn charred(i: u32) -> bool { return P.char_barren > 0.0 && pget(PB_CHAR, i) >= P.char_barren; }
fn pset(b: u32, i: u32, v: f32) { atomicStore(&news[pblk(b, i)], bitcast<u32>(v)); }
const PB_CAP: u32 = 0u;
const PB_KIND: u32 = 1u;
const PB_A: u32 = 2u;
const PB_B: u32 = 3u;
const PB_FA: u32 = 4u;
const PB_FB: u32 = 5u;
const PB_CHAR: u32 = 6u;
const PB_MOIST: u32 = 7u;
// Block 8: how fresh each cell's fire is, 1 when it catches and x
// FRESH_KEEP a fire step while it burns, so the view can draw the
// advancing edge hottest (graphics lead 11-14 21:26Z: "the advancing
// edge should be the brightest line on screen"). The heat itself
// flickers step to step, so its rise is noise, not the front. The view
// reads it; the game does not, and the CPU keeps no copy.
const PB_FRESH: u32 = 8u;
const FRESH_KEEP: f32 = 0.85;
// A cell's chance this fire step, 0-1 (`plants::roll`).
fn froll(i: u32, t: u32) -> f32 {
    var h = (i * 0x9E3779B1u) ^ (t * 0x85EBCA77u);
    h ^= h >> 15u;
    h *= 0x2C1B3C6Du;
    h ^= h >> 12u;
    h *= 0x297A2D39u;
    h ^= h >> 15u;
    return f32(h >> 8u) * (1.0 / 16777216.0);
}
fn pwet(i: u32) -> bool { return world(WETS) && (ground[i] & WET) != 0u; }
fn pcap_of(i: u32, k: u32) -> f32 {
    let dry = select(pf(24u + k), 1.0, pwet(i));
    return pget(PB_CAP, i) * pf(16u + k) * dry;
}

// **Burns heal in stages** (2026-12-12, the owner's card "Burns heal in
// stages", thread "Make flora a living ecosystem"), on each cell's kind
// word, whose low 2 bits are the kind and whose high bits were unused
// (nothing reads them but these passes and the view). A cell that burns
// (`fire`) keeps its kind in bits 8-9 and turns pioneer (bit 10): it grows
// back as meadow, the bright quick grass, and the view draws the young
// flush with flowers. Grass comes back from its roots (words 37-38): once
// its fire is out a burnt-out cell turns meadow (in `fire`, its own word)
// and grows from at least word 37's grass, word 38 quicker while pioneer;
// spread from the rim alone moves about two cells a minute, so a burn
// stayed bare all game without it. Young grass doesn't catch (`fire`), so
// a burn is a firebreak, and holds for about 5 minutes (word 39,
// `PK_AGE`). Then, once dense, it goes back to its old kind with chance
// word 36 a plant step beside an unburnt cell of that kind (so brush and
// jungle creep back in from a burn's rim), a thirtieth as often elsewhere.
// The cell only marks itself here (bit 11); `pcopy`/`pcopyf` apply it, so
// no cell changes a kind that its neighbours read in this pass. Off (all
// 0) the plants run exactly as before, as the CPU twin test needs (no CPU
// twin: the owner's card 11-17 19:21Z).
// Tried and dropped (12-12): the kills' dread (`dread_at`) feeding a
// nutrient that lifted the plants' ceiling and pace where the squad
// fought: on planet 1 at 2:30 and 3:30 the frames were the same with it
// and without, since the ground the slime died on is mostly bare.
const PK_HOME: u32 = 0x300u;
const PK_HOME_SHIFT: u32 = 8u;
const PK_PIONEER: u32 = 0x400u;
const PK_REVERT: u32 = 0x800u;
// A pioneer cell's age (bits 16-23), counted up by chance word 39 a plant
// step (`FLORA_AGE`, 0.057: full in about 5 minutes); it turns back only
// once full. Without it (12-12 film, planet 1 seed 1) the
// burn's rim turned back within a minute, the change ran in from the rim
// and the meadow that came back caught again from the fire's last embers:
// more flame on the burn at 3:00 than with no regrowth at all.
const PK_AGE: u32 = 0xFF0000u;
const PK_AGE_SHIFT: u32 = 16u;
// How dense of its ceiling a pioneer cell grows before it can turn back.
const PK_RIPE: f32 = 0.6;
fn succession_on() -> bool { return pf(36u) > 0.0; }

@compute @workgroup_size(256)
fn plant(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= P.w * P.h) { return; }
    // Off open ground or on a crystal (the capacity block is 0 on both,
    // and on ground where nothing grows: the ground word tells them apart).
    if (agar[i] == 0u || (ground[i] & PILE_BITS) != 0u) { pset(PB_B, i, 0.0); return; }
    var p = pget(PB_A, i);
    if (crater_at(i) > 0.0) { pset(PB_B, i, p * (1.0 - pf(3u))); return; }
    // Ground where nothing grows: only laid fuel (Tinder, `lay`) stands
    // here, and it withers by word 62 a step (the CPU's `Rates::rot`).
    if (pget(PB_CAP, i) <= 0.0) { pset(PB_B, i, max(p - pf(62u), 0.0)); return; }
    let x = i % P.w; let y = i / P.w;
    let w0 = atomicLoad(&news[pblk(PB_KIND, i)]);
    let pioneer = (w0 & PK_PIONEER) != 0u;
    let home = (w0 & PK_HOME) >> PK_HOME_SHIFT;
    // Burnt grass greens again from its roots once the fire is out.
    if (pioneer && p < pf(37u) && pget(PB_FA, i) <= 0.0) { p = pf(37u); }
    var n = 0.0;
    var best = 0.0;
    // Kinds compare on their low 2 bits only (the rest is the flora's).
    var bk = w0 & 3u;
    // Settled neighbours of this pioneer's old kind, dense enough to seed
    // it (a bare neighbour's kind may change in this pass, so is not read).
    var homes = 0u;
    for (var q = 0u; q < 4u; q++) {
        var ok = false; var j = 0u;
        if (q == 0u) { ok = x > 0u; j = i - 1u; }
        if (q == 1u) { ok = x + 1u < P.w; j = i + 1u; }
        if (q == 2u) { ok = y > 0u; j = i - P.w; }
        if (q == 3u) { ok = y + 1u < P.h; j = i + P.w; }
        if (ok) {
            let v = pget(PB_A, j);
            n += v;
            let wj = atomicLoad(&news[pblk(PB_KIND, j)]);
            let kj = wj & 3u;
            if (v > best || (v == best && v > 0.0 && kj < bk)) { best = v; bk = kj; }
            if (pioneer && v > 0.25 && (wj & PK_PIONEER) == 0u && kj == home) { homes += 1u; }
        }
    }
    var k = w0 & 3u;
    if (p <= 0.0) {
        if (n <= 0.0) { pset(PB_B, i, 0.0); return; }
        // Burnt ground greens as grass first, whatever grew there.
        k = select(bk, 0u, pioneer);
    }
    let c = pcap_of(i, k);
    var wn = (w0 & ~3u) | k;
    var age = (w0 & PK_AGE) >> PK_AGE_SHIFT;
    if (pioneer && succession_on() && age < 255u && unit(keyed(P.s_starve, S.t, i ^ 0xA6E00000u)) < pf(39u)) {
        age += 1u;
        wn = (wn & ~PK_AGE) | (age << PK_AGE_SHIFT);
    }
    if (pioneer && succession_on() && age >= 255u && p >= PK_RIPE * c) {
        let chance = select(pf(36u) / 30.0, pf(36u), homes > 0u);
        if (unit(keyed(P.s_starve, S.t, i ^ 0x5ECC0000u)) < chance) { wn |= PK_REVERT; }
    }
    if (wn != w0) { atomicStore(&news[pblk(PB_KIND, i)], wn); }
    if (c <= 0.0) { pset(PB_B, i, 0.0); return; }
    // Laid fuel over the capacity withers back to it, growing nothing.
    if (p > c) { pset(PB_B, i, max(p - pf(62u), c)); return; }
    let pace = pf(20u + k) * select(1.0, pf(2u), pwet(i)) * select(1.0, 1.0 + pf(38u), pioneer);
    let room = 1.0 - p / c;
    pset(PB_B, i, clamp(p + (pf(0u) * p + pf(1u) * (n * 0.25)) * room * pace, 0.0, c));
}

// A pioneer cell marked to turn back (`plant`) takes its old kind, in the
// copy pass, where no thread reads a neighbour's kind.
fn flora_settle(i: u32) {
    if (!succession_on()) { return; }
    let w = atomicLoad(&news[pblk(PB_KIND, i)]);
    if ((w & PK_REVERT) != 0u) {
        atomicStore(&news[pblk(PB_KIND, i)], (w & ~(3u | PK_HOME | PK_PIONEER | PK_REVERT | PK_AGE)) | ((w & PK_HOME) >> PK_HOME_SHIFT));
    }
}

// **Dry slime burns** and **fed slime is fireproof** (`BigParams::
// fire_dry`, `fire_fed`, the plan's C1; the CPU's `slime_fire`): 1 where
// the trail doesn't wet cell i against fire (its 3 x 3 holds walkers whose
// food news is stale and none whose news is fresh, or holds a set walker),
// 2 where it is wet whatever its trail (fresh news, with `fire_fed`), else
// 0. The news is the spread's last block, as the step left it (`nhear`
// reads it; 0 where no walker stood), the set count last tick's
// `setcount`; `S.t` is the tick's last step plus one here, the CPU's
// `steps`. No new state.
fn slime_fire(i: u32) -> u32 {
    let dry_on = (P.fire_dry & 1u) != 0u;
    let fed_on = (P.fire_dry & 2u) != 0u;
    if (!(dry_on || fed_on) || (!fed_on && trail_out[i] < pf(8u))) { return 0u; }
    let c = P.w * P.h;
    let last = select(1u, 2u, ((P.wclock >> 24u) & 1u) == 1u);
    let lag = P.wclock & 0xFFFFu;
    let sets = dry_on && P.set_scar > 0.0;
    let x = i32(i % P.w); let y = i32(i / P.w);
    var fresh = false; var stale = false; var held = false;
    for (var dy = -1; dy <= 1; dy++) {
        for (var dx = -1; dx <= 1; dx++) {
            let nx = x + dx; let ny = y + dy;
            if (nx < 0 || ny < 0 || nx >= i32(P.w) || ny >= i32(P.h)) { continue; }
            let j = u32(ny) * P.w + u32(nx);
            let v = atomicLoad(&news[P.n + last * c + j]);
            if (v > 0u) {
                if (v + lag < S.t) { stale = true; } else { fresh = true; }
            }
            if (sets && atomicLoad(&news[setc_at() + j]) > 0u) { held = true; }
        }
    }
    if (held || (dry_on && stale && !fresh)) { return 1u; }
    if (fed_on && fresh) { return 2u; }
    return 0u;
}

// Cell `i` burns as a fuse (`Settings::wick`, plant word 40 over 0): it
// holds slime, its trail at `fire_damp` (word 8). The trail is the step's,
// read-only in the fire pass, so every thread agrees on its neighbours.
// Fed slime stays fireproof (`fire_fed`, the Trunk's): there a fuse runs
// only through cells `slime_fire` leaves dry, the Trunk's amber (set
// walkers) and cut-off slime, so "Burn the amber first" holds (12-15).
fn wicked(i: u32) -> bool {
    if (pf(40u) <= 0.0 || agar[i] == 0u || trail_out[i] < pf(8u)) { return false; }
    return (P.fire_dry & 2u) == 0u || slime_fire(i) == 1u;
}

// Cell `i`'s plant fire's heat: a fuse's (over 1) is none.
fn plant_heat(i: u32) -> f32 {
    let h = pget(PB_FA, i);
    return select(h, 0.0, h > 1.0);
}

@compute @workgroup_size(256)
fn fire(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= P.w * P.h) { return; }
    let sf = slime_fire(i);
    let wet = pwet(i) || sf == 2u || (trail_out[i] >= pf(8u) && sf != 1u) || agar[i] == 0u;
    let heat = pget(PB_FA, i);
    // The fuel: plants, and the crust at `crust_fuel` (C2), eaten after.
    let pl = pget(PB_B, i);
    // The plants this cell ends the tick with (`pcopy`'s first copy, done
    // here: no fire thread reads the old block).
    var pb = pl;
    var p = pl;
    if (P.crust_fuel > 0.0) { p = pl + P.crust_fuel * crust_of(i); }
    // Moisture and the chance (owner 11-14 19:18Z; `plants::fire_step`).
    let m = pget(PB_MOIST, i);
    let dice = froll(i, pw(45u));
    var to = 0.0;
    var ate = 0.0;
    // **Slime burns as a fuse** (`Settings::wick`, plant words 40-42; Squad
    // and arsenal for the Sprawler's counter, 2026-12-14): with `wick` on,
    // a cell of slime (`wicked`: trail at `fire_damp`, the mark that wets it
    // against plant fire) catches from any burning neighbour at `wick` a
    // neighbour and flares as a fuse, its heat stored as 1 + h (plant fire
    // never tops 1): h starts at 1, so `firekill` takes the walkers on it,
    // and falls by `wick_keep` a fire step, the cell eating no plants, even
    // once its slime is dead and its trail has faded. A fuse cell burns once
    // until its char (1 as it catches) has cooled under `wick_char`
    // (`char_keep` a step: about 20 s), so a lit thread burns out along its
    // length instead of flaring back and forth. Fuse fire lights no plants
    // (the catch below counts only heat up to 1), so a Torch on a thread
    // runs away from the squad along the slime and never comes back over
    // the grass. Why: on planet 2 every fire form tried (Tinder, Torch,
    // wider gaps, Fireproof) burned more of the squad than the Sprawler's
    // strikes bit, because grass fire spreads to the squad whatever lit it
    // (`Reports/sprawler-fire-counter-2026-12-10/`).
    let slimy = wicked(i);
    if (slimy || heat > 1.0) {
        let ch0 = pget(PB_CHAR, i);
        var caught = false;
        if (heat > 1.0) {
            let h = (heat - 1.0) * pf(41u);
            to = select(0.0, 1.0 + h, h >= 0.05);
        } else if (heat > 0.0) {
            // Lit by a Torch or a grass fire beside it last step.
            to = 2.0; caught = true;
        } else if (ch0 < pf(42u)) {
            let x = i % P.w; let y = i / P.w;
            var n = 0.0;
            if (x > 0u && pget(PB_FA, i - 1u) > 0.0) { n += 1.0; }
            if (x + 1u < P.w && pget(PB_FA, i + 1u) > 0.0) { n += 1.0; }
            if (y > 0u && pget(PB_FA, i - P.w) > 0.0) { n += 1.0; }
            if (y + 1u < P.h && pget(PB_FA, i + P.w) > 0.0) { n += 1.0; }
            if (n > 0.0 && dice < pf(40u) * n) { to = 2.0; caught = true; }
        }
        pset(PB_FB, i, to);
        pset(PB_FRESH, i, select(0.0, select(pget(PB_FRESH, i) * FRESH_KEEP, 1.0, caught), to > 0.0));
        pset(PB_CHAR, i, select(ch0 * pf(11u), 1.0, caught));
        if (to > 0.0 && agar[i] != 0u && alarms() && pf(44u) > 0.0) { germ_out[P.w * P.h + i] += pf(44u) * min(to, 1.0); }
        if (to > 0.0 && P.scar_burn != 0u) { atomicStore(&crater[P.w * P.h + i], 0u); }
        pset(PB_A, i, pl);
        return;
    }
    if (wet) {
        to = 0.0;
        pset(PB_FRESH, i, 0.0);
    } else if (heat > 0.0) {
        let slow = 1.0 - pf(14u) * m;
        let eat = min(pf(5u) * heat * slow, p);
        if (eat <= pl) { pb = pl - eat; pset(PB_B, i, pb); }
        else { pb = 0.0; pset(PB_B, i, 0.0); crust_put(i, max(crust_of(i) - (eat - pl) / P.crust_fuel, 0.0)); }
        ate = eat;
        let top = (1.0 - pf(15u) * m) * min(p / pf(48u), 1.0);
        if (p - eat < pf(7u)) { to = heat * pf(47u); }
        else if (dice < pf(13u) * (m * m)) { to = 0.0; }
        else { to = min(heat + pf(4u), top) * (1.0 - pf(46u) * dice); }
        if (to < 0.01) { to = 0.0; }
        pset(PB_FRESH, i, select(0.0, pget(PB_FRESH, i) * FRESH_KEEP, to > 0.0));
    } else {
        let x = i % P.w; let y = i / P.w;
        var n = 0.0;
        // A burning fuse (heat over 1) lights no plants.
        if (x > 0u) { n += plant_heat(i - 1u); }
        if (x + 1u < P.w) { n += plant_heat(i + 1u); }
        if (y > 0u) { n += plant_heat(i - P.w); }
        if (y + 1u < P.h) { n += plant_heat(i + P.w); }
        let kw = atomicLoad(&news[pblk(PB_KIND, i)]);
        // Young green grass on a burn doesn't catch until it has turned
        // back (`plant`'s burns heal in stages): with it catching, a burn
        // never went out, its embers lighting the regrowth as it came
        // (12-11 film, planet 1 seed 1: specks of fire all over the burn
        // at 4:00).
        let green = succession_on() && (kw & PK_PIONEER) != 0u;
        let burn = select(pf(28u + (kw & 3u)), 0.0, green);
        let dry = 1.0 - m;
        if (p >= pf(7u) && dice < pf(6u) * (n * 0.25) * p * burn * dry) { to = pf(4u); }
        pset(PB_FRESH, i, select(0.0, 1.0, to > 0.0));
    }
    pset(PB_FB, i, to);
    let ch = pget(PB_CHAR, i);
    let clear = select(max(pb - pf(7u), 0.0) * pf(12u), 0.0, to > 0.0);
    pset(PB_CHAR, i, max(min(ch * pf(11u) + ate * pf(10u), 1.0) - clear, 0.0));
    // Gas ignites (`gas_burn`, C5; the CPU's `fire_tick`, after the char
    // as there): cloud over it (this tick's, in `germ_out`'s third block)
    // that burned last step flashes, and beside last step's fire catches
    // by chance; its cloud is used up.
    if (gas_hot(i, false)) {
        let x = i % P.w; let y = i / P.w;
        var n = 0u;
        if (x > 0u && pget(PB_FA, i - 1u) > 0.0) { n += 1u; }
        if (x + 1u < P.w && pget(PB_FA, i + 1u) > 0.0) { n += 1u; }
        if (y > 0u && pget(PB_FA, i - P.w) > 0.0) { n += 1u; }
        if (y + 1u < P.h && pget(PB_FA, i + P.w) > 0.0) { n += 1u; }
        // Half a chance for each burning neighbour (the CPU's `GAS_DICE`).
        if (heat > 0.0 || (n > 0u && froll(i, pw(45u) ^ GAS_DICE) < 0.5 * f32(n))) {
            to = 1.0;
            pset(PB_FB, i, 1.0);
            pset(PB_FRESH, i, 1.0);
            germ_out[2u * P.w * P.h + i] = 0.0;
        }
    }
    // Fire lays alarm where it burns (`fire_alarm`, C4; the CPU's
    // `fire_tick`), on this tick's alarm (the trail pass wrote `germ_out`).
    if (to > 0.0 && agar[i] != 0u && alarms() && pf(44u) > 0.0) { germ_out[P.w * P.h + i] += pf(44u) * to; }
    // Fire burns the scar off (`scar_burn`, the Grudge's scar tissue,
    // 2026-11-24): the counter its card names. The alarm it lays above
    // scars the cell again only at the scar's slow gain.
    if (to > 0.0 && P.scar_burn != 0u) { atomicStore(&crater[P.w * P.h + i], 0u); }
    // A cell that burns turns pioneer, keeping its kind to go back to
    // (`plant`'s burns heal in stages); only its own word, which no other
    // fire thread reads.
    if (to > 0.0 && succession_on()) {
        let w = atomicLoad(&news[pblk(PB_KIND, i)]);
        if ((w & PK_PIONEER) == 0u) {
            atomicStore(&news[pblk(PB_KIND, i)], (w & ~(3u | PK_HOME | PK_REVERT | PK_AGE)) | PK_PIONEER | ((w & 3u) << PK_HOME_SHIFT));
        } else if ((w & PK_REVERT) != 0u) {
            atomicStore(&news[pblk(PB_KIND, i)], w & ~PK_REVERT);
        }
    } else if (heat > 0.0 && pb < pf(7u) && succession_on()) {
        // Out, and burnt to below fuel: it comes back as grass.
        let w = atomicLoad(&news[pblk(PB_KIND, i)]);
        if ((w & PK_PIONEER) != 0u && (w & 3u) != 0u) { atomicStore(&news[pblk(PB_KIND, i)], w & ~3u); }
    }
    pset(PB_A, i, pb);
}

// The key on the fire step that rolls a gas flash's catch (the CPU's
// `big::GAS_DICE`).
const GAS_DICE: u32 = 0x6A5u;

// Whether cell `i`'s gas cloud is over `gas_burn` (plant word 43; C5, the
// CPU's `gas_hot`): between ticks (`ignite`) the cloud is `germ_in`'s, in
// a tick's plant passes `germ_out`'s.
fn gas_hot(i: u32, between: bool) -> bool {
    let gb = pf(43u);
    if (gb <= 0.0 || P.gas_keep <= 0.0) { return false; }
    let at = 2u * P.w * P.h + i;
    return select(germ_out[at], germ_in[at], between) > gb;
}

@compute @workgroup_size(256)
fn pcopy(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= P.w * P.h) { return; }
    pset(PB_A, i, pget(PB_B, i));
    pset(PB_FA, i, pget(PB_FB, i));
    flora_settle(i);
}

// With fire on, `fire` copies the plants itself (it never reads block A)
// and this copies only the fire, which `fire` reads round each cell so
// cannot (2026-12-02, the performance thread: `pcopy` was 0.05 ms of a
// 3.3 ms step on planet 11 on the GTX 1070).
@compute @workgroup_size(256)
fn pcopyf(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= P.w * P.h) { return; }
    pset(PB_FA, i, pget(PB_FB, i));
    flora_settle(i);
}

@compute @workgroup_size(256)
fn firekill(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    // Fire steps run, after this step's `fire` read it.
    if (k == 0u) { atomicAdd(&news[plant_base() + 45u], 1u); }
    if (k >= P.n || !lives(k)) { return; }
    let st = state(k);
    if (st == L_SPORE || st == L_DEAD) { return; }
    let wk = walkers[k];
    let c = cell(wk.x, wk.y);
    if (c == NONE || pget(PB_FA, c) < pf(9u)) { return; }
    if (armoured(k)) { return; }
    atomicAdd(&wstat[3], 1u);
    atomicSub(&occ[c], 1u);
    atomicStore(&claim[c], NONE);
    dread_kill(c);
    energy[k] = -1.0;
    if (cycles()) { spec[k] = (spec[k] & 0xFFFF01FFu) | (L_DEAD << 9u); }
}

// **Trees** (2026-12-04, the trees thread's own pass; the owner 06:55Z:
// trees from the planet generator, standing in the game). Block 9 holds a
// word a tree site at the site's first cell (`big::tree_word`): the crown's
// radius, the trunk's place in the site, how far it has burnt (0 standing,
// 1-254 burning, 255 a stump), its form. After `fire`, a thread a cell; a
// cell that holds a standing or burning tree reads the heat round its
// trunk from block FA (last step's, which nothing writes in this pass, so
// two trees a cell apart read the same heat on every GPU), lights at
// `TREE_LIGHT` (plant word 35), and while it burns adds word 34 a step
// and holds its trunk's cell at `TREE_HEAT` (word 33) in block FB: a grove
// burns as a row of torches that light the plants round them, and leaves
// stumps. Only the site's own thread writes its word and its trunk cell.
//
// **The slime eats trees** (the owner's card 12-04 21:25Z, option C, after
// "Slime under the trees looks weird ... slime in high concentrations
// should eat/destroy the trees"): a standing leafy tree with at least
// `TREE_EAT_N` walkers on the 5 x 5 cells round its trunk dies, a chance of
// `TREE_EAT_P` a plant step (15 a game second, so held there about 6 s
// on average), to a stump: its form becomes `STUMP` (13) and its trunk's
// place stays (soldiers still step round it). The view browns its leaves
// while the slime lies thick on it. Memoryless, so no count is kept a
// tree (its word has no bit spare). Until 12-05 it died to a `SNAG`, the
// barrens' dead tree with bare limbs; the owner (12-05 01:53Z) found that
// looked bad and asked for gone or a stump.
const PB_TREE: u32 = 9u;
const TREE_EAT_N: u32 = 7u;
const TREE_EAT_P: f32 = 0.011;
const TREE_SNAG: u32 = 5u;
const TREE_STUMP: u32 = 13u;
@compute @workgroup_size(256)
fn treeburn(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= P.w * P.h) { return; }
    let t = atomicLoad(&news[pblk(PB_TREE, i)]);
    if ((t & 0xFFu) == 0u) { return; }
    var burn = (t >> 16u) & 0xFFu;
    if (burn >= 255u) { return; }
    let site = max(pw(32u), 1u);
    let x = min(i % P.w + (((t >> 8u) & 15u) * site + site / 2u) / 16u, P.w - 1u);
    let y = min(i / P.w + (((t >> 12u) & 15u) * site + site / 2u) / 16u, P.h - 1u);
    let at = y * P.w + x;
    let form = (t >> 24u) & 15u;
    if (burn == 0u && form != TREE_SNAG && form != TREE_STUMP) {
        var n = 0u;
        for (var dy = -2; dy <= 2; dy++) {
            for (var dx = -2; dx <= 2; dx++) {
                let qx = i32(x) + dx; let qy = i32(y) + dy;
                if (qx < 0 || qy < 0 || qx >= i32(P.w) || qy >= i32(P.h)) { continue; }
                n += enemy_occ(u32(qy) * P.w + u32(qx));
            }
        }
        if (n >= TREE_EAT_N && unit(keyed(P.s_starve, S.t, i ^ 0x7EE50000u)) < TREE_EAT_P) {
            atomicStore(&news[pblk(PB_TREE, i)], (t & 0xF0FFFFFFu) | (TREE_STUMP << 24u));
            return;
        }
    }
    if (burn == 0u) {
        var hot = 0.0;
        for (var dy = -1; dy <= 1; dy++) {
            for (var dx = -1; dx <= 1; dx++) {
                let qx = i32(x) + dx; let qy = i32(y) + dy;
                if (qx < 0 || qy < 0 || qx >= i32(P.w) || qy >= i32(P.h)) { continue; }
                hot = max(hot, plant_heat(u32(qy) * P.w + u32(qx)));
            }
        }
        if (hot < pf(35u)) { return; }
        burn = 1u;
    } else {
        burn = min(burn + pw(34u), 255u);
    }
    if (burn < 255u) {
        pset(PB_FB, at, max(pget(PB_FB, at), pf(33u)));
        pset(PB_FRESH, at, 1.0);
    }
    atomicStore(&news[pblk(PB_TREE, i)], (t & 0xFF00FFFFu) | (burn << 16u));
}

// Lights (`Engine::ignite`, the CPU's `BigDish::ignite`): the header's
// word 49 lights (its low byte), each (x, y, r, share) in fine cells from
// word 50; a cell lights when its offset from the light's floored centre
// is within r (the CPU's loop over whole offsets) and it has fuel off the
// wet. With word 49's second byte 1 the same discs lay fuel instead
// (`Engine::lay`, the CPU's `BigDish::lay_fuel`, the gun cards' Tinder,
// 2026-11-17): the fourth word is the fuel, laid on every open cell off
// the wet and off a crystal with fewer plants, a bare one turning scrub.
@compute @workgroup_size(256)
fn ignite(@builtin(global_invocation_id) gid: vec3<u32>) {
    // The discs' rows (`rows_from`, above): every mode reads only cells
    // within a disc's whole-cell square.
    var top = i32(P.h);
    var bottom = 0;
    for (var q = 0u; q < min(pw(49u) & 0xFFu, 3u); q++) {
        let cy = i32(floor(pf(51u + 4u * q)));
        let r = i32(ceil(pf(52u + 4u * q))) + 1;
        top = min(top, cy - r);
        bottom = max(bottom, cy + r + 1);
    }
    let i = rows_from(top) + gid.x;
    if (i >= min(rows_from(bottom), P.w * P.h) || agar[i] == 0u) { return; }
    if ((pw(49u) >> 8u) == 1u) {
        if (pwet(i) || (ground[i] & PILE_BITS) != 0u) { return; }
        let lx = i32(i % P.w); let ly = i32(i / P.w);
        let had = pget(PB_A, i);
        for (var q = 0u; q < min(pw(49u) & 0xFFu, 3u); q++) {
            let cx = pf(50u + 4u * q); let cy = pf(51u + 4u * q); let r = pf(52u + 4u * q); let f = pf(53u + 4u * q);
            let dx = f32(lx - i32(floor(cx))); let dy = f32(ly - i32(floor(cy)));
            // The CPU lays its discs one at a time, so a cell under two
            // takes the most fuel of those over its plants.
            if (abs(dx) <= ceil(r) && abs(dy) <= ceil(r) && dx * dx + dy * dy <= r * r && pget(PB_A, i) < f) {
                if (had <= 0.0) { atomicStore(&news[pblk(PB_KIND, i)], 3u); }
                pset(PB_A, i, f);
            }
        }
        return;
    }
    // Mode 2, trodden ground (`Engine::trample`, the squad thread's
    // firebreak, 11-24): the plants within each disc are cut to its fourth
    // word, their kind kept, so they stay on screen as short plants that
    // fire barely catches in (catching goes with the plants, and a fire's
    // heat tops out at plants over `fire_full`). Burning cells are left
    // alone: treading on fire doesn't put it out, and a soldier who walks
    // or stands in it still burns. GPU only (11-17 rule): the CPU world
    // has no trodden ground.
    if ((pw(49u) >> 8u) == 2u) {
        if (pwet(i) || (ground[i] & PILE_BITS) != 0u || pget(PB_FA, i) > 0.0) { return; }
        let lx = i32(i % P.w); let ly = i32(i / P.w);
        var cap = pget(PB_A, i);
        let had = cap;
        for (var q = 0u; q < min(pw(49u) & 0xFFu, 3u); q++) {
            let cx = pf(50u + 4u * q); let cy = pf(51u + 4u * q); let r = pf(52u + 4u * q);
            let dx = f32(lx - i32(floor(cx))); let dy = f32(ly - i32(floor(cy)));
            if (abs(dx) <= ceil(r) && abs(dy) <= ceil(r) && dx * dx + dy * dy <= r * r) { cap = min(cap, pf(53u + 4u * q)); }
        }
        if (cap < had) { pset(PB_A, i, cap); }
        return;
    }
    var fuel = pget(PB_A, i);
    if (P.crust_fuel > 0.0) { fuel = fuel + P.crust_fuel * crust_of(i); }
    // Gas over `gas_burn` is fuel enough, wet or not, and lights whatever
    // the share (C5).
    let gas = gas_hot(i, true);
    // A fuse cell (`wicked`) lights on slime alone, with no plants under it.
    if (!gas && !wicked(i) && (pwet(i) || fuel < pf(7u))) { return; }
    let x = i32(i % P.w); let y = i32(i / P.w);
    // Lights from word 49: x, y, r and the share of cells lit (by the
    // chance `plants::roll` keyed as `BigDish::ignite` keys it).
    let dice = froll(i, pw(45u) ^ 0x1617u);
    for (var q = 0u; q < min(pw(49u) & 0xFFu, 3u); q++) {
        let cx = pf(50u + 4u * q); let cy = pf(51u + 4u * q); let r = pf(52u + 4u * q);
        let dx = f32(x - i32(floor(cx))); let dy = f32(y - i32(floor(cy)));
        if (abs(dx) <= ceil(r) && abs(dy) <= ceil(r) && dx * dx + dy * dy <= r * r && (gas || dice < pf(53u + 4u * q))) { pset(PB_FA, i, 1.0); pset(PB_FRESH, i, 1.0); return; }
    }
}

// Fire's heat on a unit's cell (`squad::heats`): 0 without plants.
fn unit_heat(x: u32, y: u32) -> f32 {
    if (!world(PLANTS)) { return 0.0; }
    // A fuse's heat is stored as 1 + h (`fire`): a soldier feels h.
    let h = pget(PB_FA, y * P.w + x);
    return select(h, h - 1.0, h > 1.0);
}

// **A Mind status stamped** (`Engine::mind_pass`, the CPU's
// `BigDish::mind`, the gun cards' Mind family, 2026-11-16): every living
// ordinary or dormant walker within the strike row's `kr` of (`kx`, `ky`),
// squared as on the CPU, takes kind `kir` for `kcs` fine steps from the
// step in gas word 0, in place of any it had.
@compute @workgroup_size(256)
fn mindlay(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !lives(k)) { return; }
    let st = (spec[k] >> 9u) & 3u;
    if (st != L_WALKER && st != L_DORMANT) { return; }
    let wk = walkers[k];
    let dx = wk.x - P.kx;
    let dy = wk.y - P.ky;
    if (dx * dx + dy * dy > P.kr * P.kr) { return; }
    // **Statuses wear off** (2026-11-18, Squad and arsenal's change to
    // this pass; `BurstRules::mind_rest`, the gas header's word 7): a
    // walker that has this status, or had it fewer than that many steps
    // ago, is not given it again, so a turret firing Still cannot keep the
    // slime in front of it from ever charging. A word keeps its kind and
    // end after it runs out. 0 is the old rule (each hit restamped it).
    let rest = gas_word(7u);
    if (rest > 0u) {
        let old = atomicLoad(&news[mind_at() + k]);
        if ((old >> 29u) == u32(P.kir) && (gas_word(0u) & MIND_T) < (((old & MIND_T) + rest) & MIND_T)) { return; }
    }
    atomicStore(&news[mind_at() + k], (u32(P.kir) << 29u) | ((gas_word(0u) + u32(P.kcs)) & MIND_T));
}

// **A reader's kill** (`Engine::read_pass`, the CPU's
// `BigDish::read_strike`, the gun cards' readers, 2026-11-16): every
// living ordinary or dormant walker within the strike row's `kr` of (`kx`,
// `ky`), squared as on the CPU, in the state kind `kir` reads (1, Shatter:
// dormant and gassed at the step in gas word 0; 2, Detonate: sick past the
// immune count) takes a blow as `kill`'s (a lump's armoured member is hurt
// and not counted) and, if it dies,
// clears the trail on its cell (each species' too). Kills count on
// `wstat[3]` as a strike's.
const READ_SLEEP: u32 = 1u;
const READ_SICK: u32 = 2u;
@compute @workgroup_size(256)
fn readkill(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !lives(k)) { return; }
    let w = spec[k];
    let st = (w >> 9u) & 3u;
    if (st != L_WALKER && st != L_DORMANT) { return; }
    let wk = walkers[k];
    let dx = wk.x - P.kx;
    let dy = wk.y - P.ky;
    if (dx * dx + dy * dy > P.kr * P.kr) { return; }
    let kind = u32(P.kir);
    let sleeps = kind == READ_SLEEP && st == L_DORMANT && gassed_at(k, gas_word(0u));
    let ill = kind == READ_SICK && ill_of(k);
    if (!sleeps && !ill) { return; }
    if (armoured(k)) { return; }
    atomicAdd(&wstat[3], 1u);
    let i = cell(wk.x, wk.y);
    atomicSub(&occ[i], 1u);
    // As `strike` and `firekill`: a dead walker's cell holds no claim
    // (slime-enemy thread's review of #408, 11-17).
    atomicStore(&claim[i], NONE);
    dread_kill(i);
    let c = P.w * P.h;
    trail_in[i] = 0.0;
    for (var s = 0u; s < P.nsp; s++) { sp_in[s * c + i] = 0.0; }
    spec[k] = (w & 0xFFFF01FFu) | (L_DEAD << 9u);
    if (P.upkeep > 0.0) { energy[k] = -1.0; }
}

// **Set walkers a cell** (E2b, `BigDish::set_cells`): the block after the
// set words in `news`, cleared and counted at the end of a game tick (after
// the plants' passes, as the CPU's `count_set`), only while setting runs.
// The bulwark mask and the set look read it.
fn setc_at() -> u32 { return P.crust_at + P.w * P.h + P.n; }
@compute @workgroup_size(256)
fn setclear(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x < P.w * P.h) { atomicStore(&news[setc_at() + gid.x], 0u); }
}
@compute @workgroup_size(256)
fn setcount(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n || !ordinary(k) || !is_set(k) || lump_of(k) != 0u) { return; }
    let wk = walkers[k];
    if (wk.x < 0.0 || wk.y < 0.0) { return; }
    let cx = u32(wk.x);
    let cy = u32(wk.y);
    if (cx >= P.w || cy >= P.h) { return; }
    atomicAdd(&news[setc_at() + cy * P.w + cx], 1u);
}
