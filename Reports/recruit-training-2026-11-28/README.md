# Recruit training: stills (2026-11-28)

The owner, 17:07Z: "recruiting new soldiers should have a build time. Let's
start with 6 seconds per soldier. Of course you can queue multiple at once."

Planet 1 of run seed 1, squad mode, four soldiers bought at 3 s
(`card=queue4`, the card's Buy four times):

- `buy-button-3-6-10s.png`: the Buy button at 3 s (4 queued, the first just
  started), 6 s (4 queued, half trained) and 10 s (one joined at 9 s, 3
  queued). The dark wipe is the one in training; the blue badge the queue.
- `hud-6s.jpg`: the whole screen at 6 s; the top bar reads "4 +4 training".

Rule: `Rules::recruit_time`, `run::RECRUIT_TIME`; the wiki's
[run page](../../wiki/world/run.md), "Soldiers train before they join".

## Each squad trains its own (11-28, after the owner's 22:10Z ask)

- `squad-tiles-4-7-10s.png`: two squads (`card=buy4/squads2/queue3/command2/queue2`):
  squad 1 queued 3 at 3 s, squad 2 queued 2 at 4 s. Each tile shows "+N" and a
  blue bar for its first recruit's progress, both filling at once; at 10 s
  squad 1's first has joined (5 +2).
