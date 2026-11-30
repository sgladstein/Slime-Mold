# Independent adversarial review of the plan (2026-11-30)

Scott 2026-11-30 19:36Z: "After the detailed plan is finished, run an
independent adversarial review agent on the plan". A separate agent, given
[`plan.md`](plan.md), [`README.md`](README.md), the raw logs and the code but
not the plan's author's conclusions, wrote the report below (read-only; about
13 minutes). Its tags: **[V]** verified in code or logs, **[A]** its arithmetic
on verified inputs, **[J]** judgment.

The plan's author then checked its main claims again before acting on them:

- Finding 1: the slime was under its ceiling every second of the 10-minute
  run (closest 3,899 walkers short, at 10:00: 46,219 against 50,118).
- Finding 2: `child_of` (`engine.wgsl` ~2459) is `k ^ (draw & bmask)`, and the
  mask is `n.next_power_of_two() - 1` (`gpu/mod.rs` ~2720): 131,071 for
  72,217 slots.
- Finding 3: a speck's `panic_to` returns its aim (`engine.wgsl` ~1241), so it
  is `scared` and the tether test at ~2098 applies to it; `tether` 2 is in
  `run.rs`'s planet keys.
- Finding 4: 36,340 of 46,219 walkers at 0.9 of birth energy or more at 10:00.
- Finding 6: the landing held crystals 0, 1, 9 and 10 (ceiling 63,456); 5 was
  taken at 0:22; the held set changed at 0:12, 0:20, 0:22, 1:06, 1:15, 2:29,
  3:15, 3:42 and never after; up to 3,564 specks.
- Finding 7: crystal 0 needs 97 covered cells (971 x 10%) to be taken back;
  the unguarded share (29k x 0.5% = 145) is larger, so it does not help.

Found after the review: the counter's distance from a speck to its aim
was wrong (it divided the crystal's place by the scale), so the medians
both the plan and finding 6 quote are dropped ([README](README.md),
finding 2).

What changed in the plan because of it: [`plan.md`](plan.md), *After the
review*.

---

## Ranked findings

**1. Births, not crystals, held growth back in the measured run. Phase A can't
deliver "max size", and the fix (B4) is parked last. (Blocker)**

- **Evidence [V]:** in `alone-10min.txt` the slime was under its ceiling every
  second. The smallest gap was 3,899 walkers, at 10:00 (46,219 walkers against
  a ceiling of 50,118). Losing crystal 0 never cut a single birth. Births were
  37-80 a second against the 123-237 the pace allowed. Explorers were only
  278 of 46k at 10:00. The plan calls explorers and edge growth "the only
  outward push left", and both scale with births. The 11-29 regrowth page
  (`after.html`) puts an untouched slime at 90% of its 3x roof only after
  11:20 to 29:54. The owner's planets take about 8-12 minutes.
- **Problem:** the plan's short answer ("So yes, it limited growth")
  contradicts its own data for the first 10 minutes. Crystals would only start
  to limit it from about 11 minutes, when the slime reaches the 50k ceiling
  that two crystals give.
- **Change:** correct the short answer. Move birth throughput to the front.
  Ask the owner now, quoting the 11-29 numbers, instead of after phases A and
  B.

**2. A birth has to pass two independent tests, not one. "Packed pads"
explains only one. (Major)**

- **Evidence [V]:** `engine.wgsl` `child_of` (~2459) gives a parent's child
  the slot k XOR a random mask. The mask spans 2^17 = 131,072 slots
  (`gpu/mod.rs:2720`), but there are only 72,217 slots. `breed` gives up when
  that slot is past the end or already alive.
- **Size [A]:** the chance the child's slot is free is about (72,217 - walkers
  alive) / 131,072: 37% at landing, 20% at 10:00, about 5% at 65k walkers.
  From the 150-second log, each parent the lottery picks succeeds only
  1.2-2.0% of the time per step, so the free-cell test passes roughly 4% of
  the time and the slot test 20-37%. The 11-29 lottery (chance = room / ready
  parents) lets about "room" parents try each step, as if all would succeed.
  Because slots equal the 3x roof on this planet, births fall toward zero as
  the slime nears full size.
- **Problem:** B4, as written (room to bud), fixes only the free-cell test.
- **Change:** count failures for each test before designing B4. The cheapest
  fix: each second, the CPU scales the lottery chance by last second's success
  rate; or let a parent try several slots or neighbouring cells. Measure "time
  to 90% of roof", not "time to roof".

**3. Specks are held to the body, so A4's "beads in straight lines" cannot
happen. (Major)**

- **Evidence [V]:** `tether` is 2 on every run planet (`run.rs:675`,
  `enemy_keys`). In `engine.wgsl` (~2098) it applies to specks: they are
  "scared", not charging a soldier, and not raiding. A speck can only step
  into a cell that touches at least 2 other walkers, so a lone speck gets at
  most about one cell past the body's edge. The owner's 11-18 16:51 ruling
  ("i like it") keeps breaking-away slime tight with this tether. The plan
  never mentions it; it probably explains much of "stuck" alongside steering
  toward the nearest crystal. Specks that pick the same crystal leave
  together but are scattered through the body, not side by side [J].
- **Change:** decide this first: exempt specks from the tether (and say which
  ruling that bends); send each group out from one edge spot as a band that
  holds itself together; or drop A4 and spread the slime through the far
  smell instead.

**4. Most of the Sprawler's body is pushed away from crystal smell, and A2
makes that push stronger. (Major)**

- **Evidence [V]:** the Sprawler's `thread_shuttle` 3 and `thread_fed` 0.9
  (`run.rs:968`). In `sense`, a walker at 0.9 of birth energy or more reads
  crystal smell times -3. The fed share was 42% at 0:30 and 79% at 10:00
  (36,340 of 46,219); energy piles up because births are throttled.
- **Problem [J]:** A2 makes lost crystals smell stronger, so the fed majority
  is pushed away from them harder.
- **Counter-evidence [V]:** the engine comment says threads on or off held the
  same crystals up to 150 s, a window that ends before the fed share climbs.
- **Change:** run a `set=thread_shuttle=0` control to 10:00 before A2.
  Consider turning the shuttle off near crystals the slime does not hold.

**5. The stance, as defined, contradicts the owner's third answer. (Major)**

- **Evidence:** "settled = near its ceiling" means it pulls in. The 3x roof
  is reached with 3 of 14 crystals ([V]: 1.37M of charge x 0.0575 gives 78.7k,
  clamped to 72,217). So phase B would pull a slime in while 11 crystals are
  free. Also [J]: a four-way, map-wide switch is a cliff, against principle 6;
  a slime cut into pieces gets one shared stance.
- **Change:** make "free reachable crystals exist" the drive to spread,
  whatever the ceiling; use continuous colony-wide numbers instead of a
  four-word stance; or make every crystal add size (the ceiling's density set
  so the roof needs most of the map's charge: one function in `ceiling.rs`,
  keeps the landing floor and the 3x roof).

**6. Several findings are misquoted or over-claimed. (Major, because the
owner's answer rests on them)**

- **Evidence [V]:** it landed holding crystals 0, 1, 9 and 10 (ceiling
  63,456), not 0, 1 and 5, and took 5 at 0:22. After crystal 0 was lost it
  held crystal 10 again from 3:15 to 3:41. 11 of 14 crystals were already
  touched at 0:01, so "13 of 14 touched" is not exploration and A2's "never
  touched" group is almost empty. The 10-minute run reaches 3,564 specks, not
  "1,100 to 2,000"; the median distance to aim ranges 130-207, not 167-207.
  Births and deaths after 2:30 were not counted (`alone-10min.txt` has no
  "born" or "risk" lines). The held-crystal count changed 8 times, none after
  3:41; crystal 1 stayed held throughout; it is the cover that swings. The
  squad lived until about 1:30, and crystal 0's cover fell from 830 to 71 in
  that window, so the squad, the hunt or the shuttle may explain its loss
  better than the hold rule [J]. The short answer says specks "land on the
  nearest one"; the findings say they get stuck.
- **Method:** a snapshot of specks in flight over-counts long trips; count
  how each trip ends instead. One seed, no control runs.

**7. A1 shifts balance against the player. (Major, [J] on verified rules)**

- A fixed 40 cells to hold, let go at 20, would also apply to crystals the
  squad guards: the squad would have to clear a 1,000-cell crystal to under
  2% (5% today). 15-second smoothing and a 2%-a-second fall make a captured
  crystal show 2-3x slower, against "cuts stick" and "every tool must deliver
  something you can see".
- The measured problem was narrower [V]: crystal 0 was unguarded with 34-55
  cells covered and needed 97 to retake it. The unguarded relief never
  applied, because 0.5% of 29k walkers is 145, more than 97.
- **Change:** cap the unguarded requirement at a fixed count (about 40). Leave
  the guarded rule and the fall rate alone.

**8. Interactions missing from the risk table. (Major, [V] rules + [J])**

- A heart forms on any crystal packed at 0.85 walkers a cell or more for
  120 s, one at a time (`origin.rs`). The slime rings each crystal it holds
  with a fort wall. A slime that holds all 14 crystals, dug in, gives a queue
  of hearts and up to 14 walled bases. This bears on Milestone 2's test 1 (the
  bot wins every step, no soft lock) and test 3 (the difficulty curve).
- Phase D's "the Trunk holds few" contradicts the owner's third answer.

**9. Frame cost. (Minor to major, [J])**

- B2 extends far-smell reads (4 buffer reads per walker per step) from the
  hungry few to every calm walker; routine 3x slimes add live walkers on deep
  planets; test 5 had 0.3 ms of headroom (P8, p95 16.4 ms). Time B2, C4 and
  an at-roof planet 8 on the 1070.

**10. Smaller gaps. (Minor, [V])**

- A2: any passing tube re-latches a crystal, so the GPU latch must be
  replaced. A CPU-written "held" bit in the scent pass is simpler and merges
  "lost" with "never touched".
- A3: unheld sources should exclude crystals the squad has drained.
- All three allowed off-by-default switches are in use (`switches.rs`), so
  nothing in the plan can land off.
- B4 via the stream switch bends the owner's 11-28 "experimental" ruling.
- B4's dead-end history is not cited: 11-22 room (births blocked in the crowd
  cut the slime), 11-22 lanes ("its packing, not its ceiling, had been what
  held planet 2's slime down"; 18k became 27k and the idle squad was lost at
  2:34), 11-24 growth and shrink (thinned the body by killing crowded walkers
  and starved it).
- "Lower the hunt's pull while hungry" cuts against Enemy's top job, the
  hunting slime (card 11-28).

## Would phase A take every crystal on planet 2?

[J] No. It would likely keep or retake the crystals beside the body (0,
perhaps 3 and 10). In the way: the 3x roof leaves no growth reason past three
crystals; births run at about a third of the pace and fall further near the
roof; 79% of the body is fed and pushed away from crystal smell; the far
smell reaches only hungry walkers; specks are held to the body. Confirmed in
the plan: the latch is never cleared, the far smell's sources are all
crystals, specks pick and steer toward the nearest crystal, and there are 20
separate timers in `turn.rs`.

## A simpler design that gets most of the result

1. Make births reach the pace already ruled (lottery feedback).
2. Make the far smell's sources the crystals it does not hold that still have
   charge, read by every calm walker, weighted by the share of reachable
   charge it does not hold. When none is left, the sources become the
   squad's pumps and soldiers: "never idle" in one existing field, with no
   stance.
3. Make every crystal add size.

Then measure whether specks and a stance are still needed.

## Test plan

- Counters first: births failing each test; how each speck trip ends (landed
  on its target, elsewhere, or gave up); fed share, explorers, per-crystal
  held/lost state.
- Phase A's deciding measure: share of the map's crystal charge held at 5 and
  10 minutes, and births achieved / the ruled pace, on about 8 paired seeds,
  planets 1-3, idle and greedy, sign test. "Seconds with the ceiling below its
  size" was 0 at baseline and "minutes to roof" was never reached; "specks
  that reach their aim" cannot be counted with the current patch.
- The owner's third answer: long alone runs (30-40 game minutes) for each
  tier: time to hold every reachable crystal and to 90% of the roof.
- "Never idle": a working definition, e.g. no new crystal, no front advance of
  N cells and no attack for 60 s.
- The run bot's difficulty curve and frame timing on the 1070. Name runner
  time first: over an hour needs the owner's OK.

## Verdict

Not ready to build as written. The mechanisms behind findings 2-4 and 8 are
confirmed in code, but the plan misses the main limiter (birth throughput,
with two tests to pass), ignores the tether that sinks A4, and defines a
stance that would pull a slime in at three crystals, against the owner's
third answer. Its short answer says the hold limited growth, which its own
logs contradict. Before starting: correct the documents; add the counters;
run three cheap control runs on 2-3 seeds (`thread_shuttle=0`; far-smell
sources limited to crystals it does not hold; births scaled to hit the pace);
reorder (birth throughput asked now, far smell read by every walker, the
unguarded hold threshold first); settle the tether question; redefine the
stance as continuous numbers that depend on free crystals, not the ceiling.
