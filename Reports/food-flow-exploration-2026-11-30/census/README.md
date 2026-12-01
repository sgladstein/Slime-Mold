# Springs census kit (2026-12-01)

Scott's card, 12-01 02:54Z: "Test springs on every slime type". The same
paired check as batch 7 ([`../gpu-prototype.md`](../gpu-prototype.md)), on
every slime type's planet: today against springs (each crystal's flow shared
by its drinkers, today's pace, the Sprawler's shuttle at 0.3), the slime
alone for 10 game minutes, run seeds 1796057740 to 43.

- [`springs-census.patch`](springs-census.patch): the springs prototype plus
  the `LARDER_BEHAVE` counter, on main `c018d9cc0`. With `spring` 0 it
  changes nothing, so one binary plays both arms.
- [`census.ps1`](census.ps1): the runs, slime type by slime type, and a
  `summary.txt` of each run's ceiling, trips and risk lines at 1, 2, 5 and
  10 minutes.

On Scott's PC (a worktree beside his checkout, which stays untouched):

```
git fetch origin claude/project-thread-du0n6i
git worktree add --detach ..\slime-census FETCH_HEAD
cd ..\slime-census
git apply Reports\food-flow-exploration-2026-11-30\census\springs-census.patch
cargo build --release --locked --bin larder-world
powershell -ExecutionPolicy Bypass -File Reports\food-flow-exploration-2026-11-30\census\census.ps1
```

## The keep census (12-01)

[`keep.ps1`](keep.ps1) checks the fix for the ceiling's collapse (Scott's
yes, 12-01 04:11Z: `Rules::ceiling_keep`, a crystal nobody guards is kept
while 8 of its cells are covered) against the rule before it
(`set=ceiling_keep=0`), on the same slime types with three run seeds each,
then batch 7's six planet 2 maps on the hard pip: 60 games, about an hour
on the 1070.

```
git fetch origin claude/project-thread-du0n6i
git worktree add --detach ..\slime-keep FETCH_HEAD
cd ..\slime-keep
git apply Reports\slime-behaviour-plan-2026-11-30\raw\behave-counter.patch
cargo build --release --locked --bin larder-world
powershell -ExecutionPolicy Bypass -File Reports\food-flow-exploration-2026-11-30\census\keep.ps1
```
