# Mini-boss looks (2026-12-02)

Scott, 12-02 00:21Z: in his play the mini-bosses differ only by colour; he
asked for a thread on improving their look, beside the behaviour thread
("Make mini-bosses behave differently").

Page: https://claude.ai/artifact/176fBdTWVxP9C7jM564ZJy (copy `index.html`).

**Why they look alike.** All six kinds are one drawing in `view.wgsl`
(`lump_here`, `lump_mat`): a skin over the lump's member walkers by their
share, a dome where they pack, a core light. A kind changes only
`lump_skin` and `lump_core`; the pinwheel alone has a shape (engine arms).
The behaviour thread found in his logs since 11-26 that none of 90 bosses
bit a soldier and they crawl at 1-3 world units/s, so the body takes the
shape of the slime it formed in and reads as a stain.

**Mock-up** (`mockup.diff`, not merged; `film2.sh` films it): a beating
nucleus at the lump centre, a skin pattern per look (plates, spiral ribs,
rolling rings, veins, a pulse ring, a vent) as height and seam darkening,
and a tell (2.5 s of every 8: albedo x0.45, membrane rim lit hot). Game
time reaches the shader in `view_spare2`. Run 1795106014:2, greedy,
`set=boss_kind=1 set=boss_first=15`, `boss_look=` each colour, zoom 10,
0:30-0:37 every 0.5 s.

Findings:
- The tell reads at once at zoom 10. Faults to fix before it lands: its
  rim shows cell steps on one side (rule 4), and stray members light as
  small white rings.
- Skins barely read: on a spread, packed body the core light washes them;
  plates and veins show from zoom 12. A skin can't carry a kind alone.
- What tells kinds apart at zoom 3 is silhouette and motion, which come
  from the behaviour; the view shades that shape and lights the tell.

Plan: 1 the tell (view only, on Enemy's phase bits), 2 a silhouette per
kind with the behaviour thread (flight shadow for pouncer and shells,
burrower under the gold, siphon tube with beads, herald's ring through the
sheet, mortar vent), 3 skins at zoom 10+ last (bends rule 1, tied to the
body's own clocks).

Built: the Burrower (12-02). `burrow-look-z6.mp4`, `burrow-look-z12.mp4`
(run 1795106014:2 greedy, `boss_kind=3 boss_burrow=3`, frames 21-35 s at
uneven steps, 2 a second) and `burrow-look-strip.jpg` (21 s walking, 22.75 s
buried, 32.5 s rising, 33 s up). Buried: a rust stain under a gold film,
raised; rising: its colour floods back, no tell rim.

Built: the Roller and the Mortar (12-02). `roller-look-z6.mp4`,
`roller-look-z12.mp4` (run 1795106014:2 greedy, `boss_kind=6
boss_roll_every=8`, 33-40 s: wind-up 34-36 s, roll 36-39 s) and
`roller-mortar-strip.jpg` (roller at 34, 35.5 and 36.5 s; mortar on run
1795119328:2 at 21.5 s in its tell and 22.25 s throwing, its shells now in
its green).

Built: the Herald's surge in its colour (12-02). `herald-look-strip.jpg`
(run 1795106014:2, `boss_kind=2 boss_herald_every=6`: 22.5 s its tell,
23.5 s the surge forming grey round it, 24 s streaming). The surge's
members barely closed on the squad (median 157 to 126 units from it over
3 s), so at the squad the slime stays the sheet's orange.

Built: skins (12-02). `skins-z12.jpg` (left to right: hunter plates,
burrower rings, siphon veins, herald rings, mortar vent and pocks, roller
spiral; run 1795106014:2, each `boss_kind`, 26 s, zoom 12) and
`skins-z6-hunter.jpg` (the hunter at zoom 6: no skin). Static, no clock:
the mock-up's beating and turning patterns moved on their own.


Leap shadow, round two (12-02, after Scott's 15:43Z note that the disc
"isn't even close"): the body's own shape cast on the ground, following
it through the air. `leap-shadow.jpg` (left: crouched at 31.6 s; right:
mid-leap at 32.8 s, the shadow down and right of the body),
`leap-shadow-z6.mp4` (zoom 6, 31.8 to 34 s) and `leap-shadow-z11.mp4`
(zoom 11, 32 to 34.4 s); run 1795038793:1 with the guide's planet-4 keys,
`boss_kind=1`, fixed camera, every game step. The leap is still a slow
glide in this build; the behaviour thread's tight ball in the air comes
next.

Whole-body burrow and the Wrecker (12-02, on the behaviour thread's #1114,
run 1795038793:1, greedy, `boss_first=15 boss_first_sd=0 boss_every=30
boss_grade_lo=0.6 boss_front=30 boss_front_crowd=0.5`, every step): with
the whole body down, the rust stain under a gold film read on open ground
as the boss in a dirty skin. Now it is a mound of dark earth, matte,
split by cracks lit in its ember colour close in: `burrow-earth-z4.mp4`
(`boss_kind=3 boss_burrow=3`, fixed 212,165 zoom 4, 22 to 33 s) and
`burrow-earth-z9.mp4` (following, zoom 9, 23 to 30 s). The Wrecker
(`boss_kind=7`, run 1795106014:1, `hand=pumps boss_first=40
boss_every=25`): `wrecker-look.jpg` (zoom 12 at 46 s gathering, zoom 12
and 6 at 52 s on its way to a pump). The Roller's arms do not show at
zoom 9 in its roll (29.5 to 35.5 s): its body breaks into dapples, no
spokes; sent to the behaviour thread.

Gone under (12-02, Scott 21:39Z: still "just changes appearance", it
"take[s] up its own space", it "should disappear"): the buried body is
not drawn at all; only a low heave of the ground and churned soil where
no other slime covers it. `burrow-gone-z4.mp4` (fixed 212,165 zoom 4, 22
to 34 s) and `burrow-gone-z9.mp4` (following, zoom 9, 23 to 31 s), same
rig as above on main after #1122. The hole it leaves on diving (23-24 s)
is the game's: its members still hold their cells until the behaviour
thread takes buried members out of occupancy.
