#!/usr/bin/env python3
"""What the owner's guns carried when each run planet from 2 on began.

Usage: python3 loadouts.py LOGDIR   (the play logs, from the `play-logs` branch)

One row a run and planet: the last landing on it (a retry replaces the one
before). A log names the gun's cards at the landing, not the cards left in
the bag.
"""
import collections
import glob
import re
import sys

BULLETS = "torch provoke blind sour still dart blast plain gas bomb germ spin shatter detonate flare".split()

land = {}
aim = collections.Counter()
for f in sorted(glob.glob(sys.argv[1] + "/*.txt")):
    planet = False
    for line in open(f, errors="ignore"):
        if line.startswith("log map="):
            planet = line.startswith("log map=planet")
            m = dict(w.split("=", 1) for w in line.split()[1:] if "=" in w)
            if planet and "gun" in m and int(m.get("planet", 0)) >= 2:
                gun = [] if m["gun"] == "none" else [re.sub(r"/[\d/]+$", "", c) for c in m["gun"].split("+")]
                land[(m["run"], int(m["planet"]))] = (m["when"][:10], gun)
        elif planet and line.startswith("near "):
            by = re.search(r" aimby=(\w+)", line)
            if by:
                aim[by.group(1)] += 1

runs = {r for r, _ in land}
by_run = collections.defaultdict(set)
for (r, _), (_, gun) in land.items():
    for c in gun:
        by_run[c.split("/")[1] + " bullet" if c.startswith("ammo/") else c].add(r)
count = collections.Counter(sum(c.startswith("ammo/") or c in BULLETS for c in gun) for _, gun in land.values())
print(f"{len(runs)} runs, {len(land)} landings; bullet cards a gun: {dict(sorted(count.items()))}")
for c, rs in sorted(by_run.items(), key=lambda x: -len(x[1])):
    print(f"  {c}: {len(rs)} runs")
print(f"seconds with an aim on run planets: {dict(aim)}")
for (r, p), (when, gun) in sorted(land.items(), key=lambda x: (x[0][0], x[0][1])):
    print(r, p, when, "+".join(gun) or "none")
