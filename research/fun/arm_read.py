"""Compare replays of one play log under different rules (Reports/fun-metrics-2026-12-06).

    LARDER_REPLAY=LOG larder-world run=SEED:PLANET seed=SEED mode=squads [ARM KEYS] > ARM.out
    python3 research/fun/arm_read.py LOG ARM.out...

Prints, for the logged game and each replay, the slime at 1:00-4:00 over its landing size,
kills over landing, regrowth share, soldier losses and treadmill share, all over the first
240 s: replays follow the log closely for about 4 minutes and drift after. Soldier losses
in a replay are not reliable (the same-rules replay of 12-06 lost 8 where he lost 1).
"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse import parse, num


def read_out(path):
    """The headless replay's `sec t= mould= soldiers= killed=` lines."""
    S = {}
    for line in open(path):
        if line.startswith('sec t='):
            d = dict(w.split('=', 1) for w in line.split()[1:] if '=' in w)
            S[int(d['t'])] = {k: num(v, 0) for k, v in d.items() if k in ('mould', 'soldiers', 'killed')}
    return S


def summ(S, landed, upto=240):
    ts = sorted(t for t in S if t <= upto)
    if not ts:
        return None
    mould = [S[t]['mould'] for t in ts]
    killed = [S[t]['killed'] for t in ts]
    sold = [S[t]['soldiers'] for t in ts]
    at = lambda t: S.get(t, S[ts[-1]])
    deaths = sum(max(0, sold[i - 1] - sold[i]) for i in range(1, len(ts)))
    kills = killed[-1]
    drop = landed - mould[-1]
    W = 30
    busy = tread = 0
    for i in range(0, len(ts) - W, 5):
        if killed[i + W] - killed[i] >= 0.10 * landed:
            busy += 1
            if mould[i] - mould[i + W] < 0.02 * landed:
                tread += 1
    return dict(m60=at(60)['mould'] / landed, m120=at(120)['mould'] / landed, m180=at(180)['mould'] / landed,
                m240=at(min(240, ts[-1]))['mould'] / landed, kills=kills / landed,
                regrow=(kills - drop) / kills if kills else None, deaths=deaths, tread=tread / busy if busy else None,
                upto=ts[-1])


def show(name, s):
    print(f'{name:16s}', ' '.join(f'{k}={v:.2f}' if isinstance(v, float) else f'{k}={v}' for k, v in s.items()))


if __name__ == '__main__':
    log, outs = sys.argv[1], sys.argv[2:]
    R = parse(log)
    S = {t: {k: num(R['sec'][t][k], 0) for k in ('mould', 'soldiers', 'killed')} for t in R['sec']}
    landed = num(R['sec'][min(R['sec'])].get('landed')) or S[min(S)]['mould']
    show('logged game', summ(S, landed))
    for o in outs:
        So = read_out(o)
        if So:
            show(os.path.basename(o).rsplit('.', 1)[0], summ(So, landed))
