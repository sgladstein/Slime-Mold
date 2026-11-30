# Review: the learning plan and how it is measured

Sources: `research/danger-net/train.py`, `strat/think.rs` (danger, obs_row, pwin), `league.rs` (top doc, `play` ~l.480-700), `handoff/engine-and-tools.md`, `Reports/gpu-readout-2026-11-12.md` line in `Reports/README.md`.

## Holes, most severe first

### 1. The "one piece at a time, judged on paired games" loop costs more PC time than exists (severe)
Evidence: 88 pairs gave 54 vs 50 (57% base, p 0.34). Pairs barely help here. One extra GPU read once changed a planet 2 result (think.rs comment on `logging`), so a small behaviour change makes the paired game diverge chaotically, and the two games are close to independent. If that is so, a pair is discordant about p1(1-p2)+p2(1-p1) ≈ 48% of the time near a 55-60% base rate. McNemar sample size, alpha 0.05 one-sided, power 0.8:
- +10 points: about 300 pairs = 600 games, about **17 h** at 35 games/h.
- +5 points: about 1,200 pairs = 2,400 games, about **69 h**.
- At 0.95 one-sided and power 0.8, 88 pairs only detect about +19 points.
With 6-8 pieces plus placement, that is about 120-150 PC-hours for the 10% version and 400-550 h for 5%, before any piece needs a retune. Most single pieces will be worth 2-5 points. So the loop will mostly return "not significant", and pieces will be kept or dropped on noise. The danger net's result is the first case.
Fix: judge pieces at the **decision level** from saved moments (hole 3), which is cheap. Keep whole-game paired runs for bundles only, with a sequential test (SPRT, stop at a boundary) and a stated budget. Choose eval planets where the baseline wins 30-60% (on 90% planets there is no headroom). Use a richer outcome than won/lost: planets survived in a `league=run` on Hard, time to clear, end slime mass, soldiers left. Those carry more information per game.

### 2. "Won from here" is a value of the state under the old policy. It cannot rank actions (severe)
The net has no action input. The posture input was removed because it leaked the outcome (train.py l.57-62), which shows the problem: the policy is a deterministic function of the state. The logs therefore hold no variation in what was done in a given state, and no learner can tell from them which action is better. A V(s) tells you that you are losing, not what to do about it. `think=2` uses it as a trigger on the **trend** (a fall of 0.1 in 30 s, think.rs l.301-308). That is a difference of two noisy, uncalibrated outputs from a net trained with 5-15 epochs at l2 up to 0.1, nearly linear. Nobody measured how often the trigger fires on noise.
Fix: log **exploration**. At each thought, with probability ε (say 0.2), take a random legal posture or a random dial perturbation instead of the rule's choice, and log the choice and its probability. Then an action-conditioned model, Q(s,a), or a propensity-weighted comparison becomes possible. Measure the trigger's false-fire rate on held-out games: the fraction of falls of 0.1 or more in games that were won.

### 3. The spot net trained on "building lifetime" will learn to hide buildings (severe, the owner's hole made worse)
A turret's life is longest where the slime never goes, and there it does nothing. Lifetime is confounded with uselessness, and on-policy logs carry the same confound for every placement target.
Fix: score spots **by counterfactual rollout from saved moments**. From one save, build the same item at each of K candidate spots, play 60-120 s, and measure walkers killed per food spent, pump or home damage prevented, and slime mass change relative to a no-build branch. GPU nondeterminism means a branch is a sample, not a replay, so run 3-4 rollouts per spot and take the mean. Then train the ranker on rollout results (expert iteration: search labels, net imitates). That is the standard way to learn placement when the outcome comes late.

### 4. Credit assignment and effective sample size are overstated (high)
There is one row every 5 s, so a 10-minute game gives about 120 rows with one label. 350 games give about 40k rows but **350 labels**. Those labels are also clustered by planet (step x seed x pip, with seeds 1-8). The planets are the real unit, so the effective N for "which conditions win" is closer to 50-100. Rows are not weighted per game, so long games (slow grinds, late losses) dominate the loss. The features hold **no step, pip or slime kind** (SCALARS, train.py l.30), so the net cannot know how hard a planet is except through slime size. The gate is unstable: held-out seeds scored 0.30-0.41 on the first data, but one inner seed picked a net that scored 0.94 against the base rate's 0.77. The base rate scoring above ln 2 means that held-out seed's win rate is far from the training mean. Most of what the net predicts is planet identity.
Fix: weight each game to 1 (weight 1/rows). Add depth, pip, kind and the starting kit as inputs. Report log loss with a game-bootstrap confidence interval and a calibration plot, not one number. Run an ablation without the 7x7 grid: if the grid adds nothing, the net is a learned fight sum and simpler rules would do the same job. Bootstrapped short targets (hole 6) give each row its own signal.

### 5. Distribution shift and the self-play ceiling (high)
The net was trained on `think=1` play and deployed in `think=2`, which attacks less. The states think=2 reaches (longer harvests, later attacks) are under-represented in the data. Each new net or rule moves the data again. And a net that predicts the bot's own outcomes can at best learn "what the bot does when it wins", never moves it never tries.
Fix: run DAgger-style rounds. Collect with the deployed policy, add to the data, retrain, and keep data tagged by policy version. Exploration (hole 2) and rollout search (hole 3) are the only ways past the ceiling. Self-play alone is not.

### 6. The target is too long-horizon for the decisions it should steer (high)
Placement, spending and aim pay off or fail within 30-120 s. A 10-minute won/lost label, spread over about 120 rows, gives each decision almost no signal.
Fix: train several heads on the same rows. Slime mass change over 30 s and 60 s, soldiers lost over the next 30 s, pumps or buildings lost over the next 60 s, and food banked over 60 s. Then a bootstrapped value: V(s) = short reward + V(s at +60 s), with the won label only at the end (TD(λ)). These are dense, low-variance targets, and the decision-level evaluation in hole 1 can test them directly.

### 7. League starts do not match a real run (medium)
`league=DEPTH:SEED` treats every earlier planet as **won with two stars**, with points spent by the plan's own shop (league.rs l.6-12). A real run arrives with losses, fewer stars, the owner's cards and other route picks. Without PIP, the route is always Fair. A net trained on league depth-N starts sees a richer, cleaner kit than real runs bring.
Fix: train and evaluate on `league=run:SEED:TO:SECS:PIP` chains with mixed pips. Add a kit-variation start (random 0-3 stars per earlier planet, random shop noise). Log the kit in the row.

### 8. GPU nondeterminism and mixed hardware (medium)
The 1070 differs from lavapipe in fused multiply-add, sin and cos (91% of results differ) and had races that lavapipe hid (gpu-readout report). Data from PC and CI runs come from slightly different worlds, and a saved-moment "replay" will drift after a few seconds.
Fix: tag each row with its device. Train on PC rows, or check that the device adds nothing as a feature. Treat branches from a save as stochastic and always use K of 3 or more rollouts. The noise then works as free variance rather than a broken replay.

### 9. Owner play logs cannot be imitated yet (medium)
There are 83 rounds of per-second totals with no slime picture and no obs-row grid. That is too few rounds and too little state to clone from.
Fix: make the window write the same `obs_row` (grid included) and command stream in his play now, so data piles up while other work goes on. Use it first as an **evaluation** ("how often does the bot's posture or spot choice match his in the same state"), not as training data.

## Alternatives, judged
- **Rollouts from saved moments (best value).** The road map already has it as step 3. Make it the backbone, not a later step: it gives action-conditioned labels, placement scores, cheap decision-level tests and a teacher for nets.
- **Hand rules with automatic autopsies (cheap, high yield).** For each lost game, find the 30 s window where V fell most, save there, and branch over 4-6 rule alternatives. A table of "which alternative recovers most often" shows the rule to change. A thread can read this, and it fits the rules-first bot.
- **Evolving dials per slime kind (CMA-ES).** 58 dials is far too many for noisy fitness. Restricted to 4-6 dials per kind, with fitness scored by short rollouts from a fixed set of saves rather than whole games, it is affordable.
- **Claude as an offline planner.** Good for proposing candidate wall shapes and spots from a map picture plus the slime's approach paths. Rollouts then rank the candidates. Do not use it as the judge.
- **Live look-ahead.** Not affordable on the GPU during play. Offline only.
- **Imitation from the owner.** Only after hole 9's logging, and only as a prior or a test.

## Recommended revised method
1. **Log better now.** One change set: ε-exploration with logged propensity, short-horizon outcome columns, depth, pip, kind and kit in the row, a device tag, games weighted to 1, and the same rows written in the owner's play.
2. **Save-and-branch harness** with K=4 rollouts per branch and 60-120 s horizons. Wall-clock estimate: a full game takes about 100 s wall at 35 games/h, so a 90 s rollout takes roughly 15 s. That gives about 240 rollouts/h, so about 60 four-way decisions an hour on the PC.
3. **Learn from the branches.** One short-horizon value or Q net covering posture and spending as one action set (the owner's point), and one spot ranker per building kind trained on rollout scores. Search labels, nets imitate.
4. **Judge each piece at the decision level.** Over 200 held-out saves, does the piece's choice beat the rule's on 60-120 s rollout outcome? Use a paired sign test, about 1-3 PC-hours per piece. Only pieces that pass go into a bundle.
5. **Whole-game gate per bundle, not per piece.** Run `league=run` chains on Hard and Fair across mixed seeds, scored on planets survived, with an SPRT stopping at +10 points or a 20 h cap. Two or three bundle gates per milestone, about 40-60 PC-hours in all, instead of 120-550 h.
6. **Every round, retrain on data from the deployed policy** (DAgger). Keep the old data tagged by version.
