"""Read fixed-hand headless games (bot_games.sh) into the bot side of the difficulty score.

    python3 research/difficulty/bot_read.py OUT_DIR [--csv OUT.csv] [--upto SECS]

Each game is `larder-world look=DIR run=RUN:STEP [seed=SEED] mode=squads hand=HAND
at=1,10,...,240`; its `  t N s: mould M, soldiers S, ... killed K` lines give, per game,
over the first 240 s or until the squad is wiped:
- lost: soldiers lost over soldiers fielded (drops in the living count; a bought soldier is
  not a loss), 1 when wiped;
- wiped: the second the squad had none left, if it did;
- regrow: kills that grew back, (kills - (landing - slime)) / kills (None under 5% of landing
  killed);
- peak: the slime's most over its landing size; size: the slime at the end over landing;
- cleared: the second the slime was wiped out, if it was.
The file name is COMMIT-RUN-STEP-HAND.out (bot_games.sh writes it so). A game that stopped
before 240 s with neither side gone is left out (a crash or a timeout).
"""
import os, re, sys, csv

LINE = re.compile(r'^  t (\d+) s: mould (\d+), soldiers (\d+), .*? killed (\d+),')


def read(path, upto=240):
    S = {}
    ended = None
    for line in open(path, errors='replace'):
        m = LINE.match(line)
        if m:
            t, mould, sold, killed = map(int, m.groups())
            if t <= upto:
                S[t] = (mould, sold, killed)
            if 'ended:' in line and ended is None:
                ended = t
    if not S:
        return None
    ts = sorted(S)
    if ts[-1] < upto and ended is None and S[ts[-1]][1] > 0 and S[ts[-1]][0] > 0:
        return None
    landed = S[ts[0]][0]
    mould = [S[t][0] for t in ts]
    sold = [S[t][1] for t in ts]
    kills = S[ts[-1]][2]
    shrink = landed - mould[-1]
    drops = sum(max(0, sold[i - 1] - sold[i]) for i in range(1, len(ts)))
    fielded = sold[0] + sum(max(0, sold[i] - sold[i - 1]) for i in range(1, len(ts)))
    wiped = next((t for t, s in zip(ts, sold) if s == 0), None)
    cleared = next((t for t, v in zip(ts, mould) if v == 0), None)
    return dict(landed=landed, lost=1.0 if wiped else drops / max(1, fielded), drops=drops, fielded=fielded,
                wiped=wiped, cleared=cleared, regrow=(kills - shrink) / kills if kills > 0.05 * landed else None,
                peak=max(mould) / landed, size=mould[-1] / landed, kills=kills / landed, upto=ts[-1])


def games(dirs, upto=240):
    rows = []
    for d in dirs:
        for f in sorted(os.listdir(d)):
            if not f.endswith('.out'):
                continue
            commit, run, step, hand = f[:-4].split('-')
            m = read(os.path.join(d, f), upto)
            if m:
                rows.append(dict(commit=commit, run=run, step=int(step), hand=hand, **m))
    return rows


def main(argv):
    out_csv = None
    if '--csv' in argv:
        i = argv.index('--csv'); out_csv = argv[i + 1]; argv = argv[:i] + argv[i + 2:]
    upto = 240
    if '--upto' in argv:
        i = argv.index('--upto'); upto = int(argv[i + 1]); argv = argv[:i] + argv[i + 2:]
    rows = games(argv, upto)
    for r in rows:
        g = lambda k: '-' if r[k] is None else (f'{r[k]:.2f}' if isinstance(r[k], float) else str(r[k]))
        print(f"{r['commit']} {r['run']}:{r['step']} {r['hand']:6s} lost={g('lost')} ({r['drops']}/{r['fielded']}) wiped={g('wiped')} "
              f"cleared={g('cleared')} regrow={g('regrow')} peak={g('peak')} size={g('size')} kills={g('kills')}")
    if out_csv and rows:
        with open(out_csv, 'w', newline='') as fh:
            w = csv.DictWriter(fh, fieldnames=list(rows[0]))
            w.writeheader()
            w.writerows(rows)
    return rows


if __name__ == '__main__':
    main(sys.argv[1:])
