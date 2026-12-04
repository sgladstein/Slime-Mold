# Why the slime comes back to a cleared crystal (2026-12-04, WIP branch)

Scratch branch for Scott's 12-04 ask ("smell decreased or ramp back up"). Not for main as is.
The write-up is the Claude Doc https://claude.ai/artifact/V8aRcedGoEupC8uY6NXmft.

- `LARDER_CLEAR=T:IDX:HOLD:ARM` (headless.rs, scratch): clears crystal IDX (-1 most covered, -2 second)
  by kill bursts every frame for HOLD s from T, prints its cover each second for 150 s after.
  ARM: `nofar` (crystal left out of the far smell's sources), `fakeheld` (told to the GPU as held: dim scent,
  no scouts), both, or `base`. Arms act from T. `late` in ARM applies them only after HOLD.
- Runs: `raw/arms.sh s1|s2` (planet 1 of run 1796400273, hand=idle, wipe_ends=0; s2 culls to 5% at 100 s first).
- Result: remnant (s2) first 30 cells back at 5 s with the far smell, 18-53 s without; full slime (s1) 100 cells
  back in 10-16 s whatever the smell (births at the body's edge).
