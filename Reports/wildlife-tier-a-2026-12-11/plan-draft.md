# Build plan: wildlife tier A (all four ideas), 2026-12-11

Owner (Scott) 21:42Z: "All tier A ideas. Write a detailed plan. run an adversarial review and then implement".
Animals stay a picture: no game rule, bot or replay reads them. Files: src/world/fauna.rs, src/bin/larder-world/wildlife.rs (Look lane's), wing sound in src/sound/.

## Groundwork
1. Two more async GPU copies beside the walker copy (SlimeEye in wildlife.rs): the front's four fields (germ buffer blocks 6-9: muster, call, mass, go; germ[(e.done % 2)]) twice a game second; plant density, fire heat, burnt ground (news buffer, plant blocks 2, 4, 6 at plant_at + 4*PLANT_HEAD) every 2 game seconds. Mapped when ready, summed on worker threads into coarse squares (as Fauna::look since 12-09).
2. Height: Makings clones BigDish::elev (u16, 0-65535 for 0..ELEV_FULL=64 fine cells); Land gets elev + slope in animal cells.

## 1. Animals sense the wave
Front fields summed into squares of 8 animal cells. A square stirs:
- marching or lunging (call or go > 0.05): strength 1
- holding at its ring (mass > 0.05): 0.8
- ripening (muster > 0.6 and rising since last look): 0.3-0.6 with the rise. Rising, not level: the Drifter's muster sits over its whole home for about a minute.
64 strongest squares become fright points:
- roosts/ground flocks: marching/holding within 70 cells flushes them away from it; ripening within 40 makes them restless (some hop/shift crowns away), no flush. Landing crowns within 60 of any stir refused.
- herds: ripening within 50 lifts heads, face it, graze away; marching/holding within 60 bolts them away.
- fish: marching within 25 -> dart deeper.
- sound: a flock taking off makes a wing clatter, louder for more birds, placed where it rose; for every flush.

## 2. Hills and rivers
- grazer top speed / (1 + 2 x rise) uphill (as soldiers, hills.rs).
- fleeing slime or wave: uphill lines score higher (slime runs downhill since 12-04); from soldiers neutral. Cliff faces already rock.
- drinking: per-herd thirst clock 90-180 game s; when due and calm, grazing drifts to nearest bank within 80 cells; heads down at water's edge 8-15 s; back to grass. No water within 80: no drinking.
- fords: a herd on its way may cross water <= 4 cells wide where current slow, half pace; a grazer in water frightens fish like a wading soldier.
- roosts weigh higher crowns a little better.
- fish: shoal homes chosen in slack water (current < half the strongest near).

## 3. What the squad makes
- birds perch on walls and built turrets: no soldier within 30, no shot within 45 for 10 s -> 2-5 birds from a nearby flock land along a wall / on a turret; shot within 45 flushes (as today).
- herds trail the squad: calm herd 45-90 cells from a moving squad drifts after it keeping 50 off; closes in over its path once gone.
- live plants: grazing reads live plant density, so herds leave trodden/burnt ground for regrown grass.
- fire: burning ground within 12 cells bolts herds, flushes birds from crowns over it, away from the heat.

## 4. Birds circle over hidden slime
Roost flushed by slime under its own crown circles the crown 2-3 laps of 12-20 cells radius before picking a far crown. Only when the crown hides the slime; never within 15 cells of a soldier.

## Checks
Unit tests per behaviour; films before/after zoom 6 and 12 on Drifter (planet 1), Sprawler (planet 2) first waves, a river valley; CPU cost per frame from log; 1070 timing by Engine lane; what's-new line, handoff, report.
