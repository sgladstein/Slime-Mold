# Difficulty ledger

One line for every merged change that moves difficulty, newest at the
bottom (Scott's card, 2026-12-10 21:32Z, "Land as they pass, with numbers").
Kept by Direction and run; each lane adds its own line in the PR that makes
the change. A jump shows here before he plays it. Engine's lint check (from about
12-11) fails a PR that touches the difficulty files without a row here or
a `No-difficulty: <why>` commit trailer.

What moves difficulty: a slime rule or tier key, a step's or pip's tuning
number, an economy price or payout, a gun, card or turret's damage, and a
change to what the bot or the player can do in a fight. A look, a sound or a
fix that changes no outcome does not.

Columns:

- `date`: the merge date (UTC).
- `pr`: `#N`.
- `lane`: `direction`, `slime`, `squad`, `look`, `engine`.
- `change`: what he will feel, in one plain clause.
- `steps`: the steps and pips it touches (`1-12`, `2 Hard`, ...).
- `bot 1-3 before -> after`: the run bot on steps 1-3 at Fair, seeds 1-3
  (nine planets, each on its own, about 20 minutes on GitHub), once on main
  and once on the PR's branch:

      gh api -X POST repos/sgladstein/Slime-Mold/actions/workflows/softlock-sweep.yml/dispatches -f ref=BRANCH -f 'inputs[steps]=[1,2,3]' -f 'inputs[pips]=["fair"]' -f 'inputs[seeds]=[1,2,3]'

  Its summary ends "Won W, lost L, of 9; soldiers alive at the end A". Write
  `W/9 aA -> W/9 aA`, for example `6/9 a212 -> 4/9 a150`. Each step is
  played alone (earlier planets taken as won), so a change to step 3 shows
  even if step 1 moved too. Until the workflow is on main (Engine, from
  12-10), say so in `note` and give what you measured instead.
- `note`: optional; a link to the census or the play log behind it.

| date | pr | lane | change | steps | bot 1-3 before -> after | note |
|---|---|---|---|---|---|---|
| 2026-12-11 | #1274 | squad | When broke (bank under a soldier's price, no other income), kills pay 0.1 food a walker up to the next soldier; a soldier's own auto Torch lights no fire within 3 cells of the squad | 1-12 | 13 -> 14 planets won (see note) | Whole runs to planet 3, Fair, run seeds 1-8, both changes off vs on, before Engine's sweep was on main; Hard 5-6 pairs queued on the PC (scav1). Reports/sprawler-fire-counter-2026-12-10/ |
