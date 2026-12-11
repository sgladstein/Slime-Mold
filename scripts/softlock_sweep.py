#!/usr/bin/env python3
"""The twelve-step soft-lock sweep's reader (.github/workflows/softlock-sweep.yml).

Reads a folder of `sN-PIP-SEED.out` (the league line, `wall=`) and
`sN-PIP-SEED.err` (the strategy bot's STRAT_DBG lines) and writes a
Markdown table, a row a planet: how it ended, its game seconds, the squad
left, the longest economy trap, and the wall time.

The economy trap (a candidate soft lock, the bot thread's 12-09 films of
Hard steps 5 and 6): soldiers standing, no pump, the bank under 400 and
not rising. It is the longest run of the bot's 10-second STRAT lines in
that state, in game seconds.

`--check` fails on a soft lock: no verdict by the clock and a minute
(`how=open`), a game over in under a minute, a game that errs (no league
line), and lists the traps of 120 s or more without failing (a candidate,
not yet a ruling).
"""

import os
import re
import sys

TRAP_BANK = 400.0
TRAP_FAIL = 120.0
STRAT = re.compile(r"STRAT t (\d+) \w+ mould \d+ soldiers (\d+) hp [\d.]+ bank (-?[\d.]+) killed \d+ turret \d+ pumps (\d+)")


def league(path):
    kv = {}
    wall = None
    exit_line = None
    for line in open(path, errors="replace"):
        if line.startswith("wall="):
            wall = int(line.split("=", 1)[1])
        elif line.startswith("skip="):
            kv["skip"] = line.strip()[5:]
        elif line.startswith("exit "):
            exit_line = line.strip()
        elif "how=" in line and "depth=" in line:
            kv = dict(w.split("=", 1) for w in line.split() if "=" in w)
    return kv, wall, exit_line


def trap(path):
    """The longest trap stretch, game seconds, and when it began."""
    best, start, run_from, last_bank, last_t = 0.0, None, None, None, None
    if not os.path.exists(path):
        return 0.0, None
    for line in open(path, errors="replace"):
        m = STRAT.search(line)
        if not m:
            continue
        t, soldiers, bank, pumps = int(m[1]), int(m[2]), float(m[3]), int(m[4])
        trapped = soldiers > 0 and pumps == 0 and bank < TRAP_BANK and (last_bank is None or bank <= last_bank + 1.0)
        if trapped:
            if run_from is None:
                run_from = t
            if t - run_from > best:
                best, start = t - run_from, run_from
        else:
            run_from = None
        last_bank, last_t = bank, t
    return float(best), start


def rows(folder):
    out = []
    for f in sorted(os.listdir(folder)):
        m = re.fullmatch(r"s(\d+)-(\w+)-(\d+)\.out", f)
        if not m:
            continue
        step, pip, seed = int(m[1]), m[2], int(m[3])
        kv, wall, err = league(os.path.join(folder, f))
        tr, tr_at = trap(os.path.join(folder, f[:-4] + ".err"))
        out.append(dict(step=step, pip=pip, seed=seed, kv=kv, wall=wall, err=err, trap=tr, trap_at=tr_at))
    order = {"safe": 0, "fair": 1, "hard": 2}
    out.sort(key=lambda r: (r["step"], order.get(r["pip"], 9), r["seed"]))
    return out


def problems(r):
    kv = r["kv"]
    if kv.get("skip"):
        return []
    if not kv:
        return [f"no league line ({r['err'] or 'the game did not finish'})"]
    bad = []
    if kv.get("how") == "open":
        bad.append("no verdict by the clock and a minute (a soft lock)")
    secs = float(kv.get("secs", "0"))
    if secs < 60.0 and kv.get("how") != "open":
        bad.append(f"over in {secs:.0f} s, under a minute")
    return bad


def table(rs):
    lines = ["## Soft-lock sweep", "", "| step | pip | seed | how | ended | game s | alive | bank | pumps | trap s (from) | wall s | |", "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for r in rs:
        kv = r["kv"]
        trap_cell = f"{r['trap']:.0f}" + (f" ({r['trap_at']})" if r["trap_at"] is not None and r["trap"] > 0 else "")
        flag = "skip: no planet of that pip" if kv.get("skip") else "; ".join(problems(r)) or ("trap" if r["trap"] >= TRAP_FAIL else "")
        lines.append(
            f"| {r['step']} | {r['pip']} | {r['seed']} | {kv.get('how', '-')} | {kv.get('ended', '-')} | {kv.get('secs', '-')} | {kv.get('alive', '-')} | {kv.get('bank', '-')} | {kv.get('pumps', '-')} | {trap_cell} | {r['wall'] if r['wall'] is not None else '-'} | {flag} |"
        )
    skipped = [r for r in rs if r["kv"].get("skip")]
    rs = [r for r in rs if not r["kv"].get("skip")]
    n = len(rs)
    locks = [r for r in rs if problems(r)]
    traps = [r for r in rs if r["trap"] >= TRAP_FAIL]
    won = sum(1 for r in rs if r["kv"].get("how") in ("won", "decided") and r["kv"].get("won", "1") == "1")
    lost = sum(1 for r in rs if r["kv"].get("how") == "lost")
    alive = sum(int(r["kv"].get("alive", "0")) for r in rs if r["kv"])
    lines += ["", f"Won {won}, lost {lost}, of {n}; soldiers alive at the end {alive} (the difficulty ledger's bot column: won/played and alive, before -> after)."]
    lines += ["", f"{n} planets ({len(skipped)} skipped: no planet of that pip at that step); {len(locks)} soft lock(s) or errors; {len(traps)} with an economy trap of {TRAP_FAIL:.0f} s or more (bank under {TRAP_BANK:.0f}, no pump, bank not rising, soldiers standing)."]
    return "\n".join(lines)


def main():
    args = sys.argv[1:]
    check = "--check" in args
    args = [a for a in args if a != "--check"]
    rs = rows(args[0] if args else ".")
    if not check:
        print(table(rs))
        return 0
    bad = [(r, p) for r in rs for p in problems(r)]
    for r, p in bad:
        print(f"step {r['step']} {r['pip']} seed {r['seed']}: {p}")
    for r in rs:
        if r["trap"] >= TRAP_FAIL:
            print(f"step {r['step']} {r['pip']} seed {r['seed']}: economy trap {r['trap']:.0f} s from {r['trap_at']} s (a candidate, not failing)")
    if not rs:
        print("no planets read")
        return 1
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
