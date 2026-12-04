# A moving bubble pushes the slime aside; Film is the default look (2026-12-04)

Scott, 12-04 06:48Z: "A moving squad with a shield up needs to push slime
out of the way. Slime shouldn't be able to cross the shield border once it
is up. change shield to film".

**Why slime got in.** The bubble's outer band (`SH_PLOW`, 2.5 cells) only
turned a walker's heading outward. A walker steps a fraction of a cell, and
the crowd of slime pressing on the skin often blocked that step. So when the
squad walked, its bubble ran over the slime ahead and left it inside, where
it stayed.

**The change** (`engine.wgsl`, the move pass; GPU only): a walker in a held
bubble's band is put down just past the skin along the way out, whatever the
crowd there (`shield_out`, `SH_OUT`). It lands on the first of three places
a cell apart that is open ground outside every bubble, with no built wall or
deep water crossed. If none of the three is open, it is only turned out, as
before. Slime inside the bubble when it was raised, deeper than the band,
still stays (the 12-03 ruling).

**Count** (`SHIELD_COUNT=1`: the walkers on held bubble cells each step,
read from the mould grid). The scene is planet 2, seed 1, greedy, a level 4
bubble raised at 14.2 s, 177 steps to 26 s. "Before" is main's engine
alone, with everything else the same.

| | inside, mean | inside, most | deeper than the band, mean | deeper, most |
|---|---|---|---|---|
| before | 12.0 | 59 | 3.57 | 17 |
| after | 7.0 | 49 | 0.26 | 4 |

The walkers still counted inside after the change are mostly in the band:
the edge has just run over them, and they are set outside on the next step.

**The look**: Film (look 1, soap-bubble colours) is the default; Shift+Space
still tries Lattice, Arc fence and Motes.

Clips (`clips/`, frames every 0.25 game seconds played at 8 a second, so
twice real time): `before-zoom12.mp4` and `after-zoom12.mp4` (the same
fight, 14 to 26 s), and `after-zoom6.mp4`. Command: `larder-world
look=DIR run=1:2 mode=squads hand=greedy set=shield_lv=4 set=shield_at=14.2
set=shield_every=100 at=14,14.25,...,25.75 centre=squad,Z`.
