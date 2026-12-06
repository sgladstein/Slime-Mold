"""Per-round fight metrics from the owner's play logs (Reports/fun-metrics-2026-12-06).

metrics(R) gives the effect, breathe and choose numbers for one planet round; extra(R, m)
adds first fight, slime at 60 s and swings. Only `map=planet:` rounds of 20 s or more count.
"""
import sys, os, math, json, statistics as st
sys.path.insert(0, os.path.dirname(__file__))
from parse import parse, num

def series(R, key):
    ts = sorted(R['sec'])
    return ts, [num(R['sec'][t].get(key), None) for t in ts]

def metrics(R):
    h = R.get('head', {})
    mp = h.get('map', '')
    if not mp.startswith('planet:') or 'planet' not in h:
        return None
    ts = sorted(R['sec'])
    if len(ts) < 20:
        return None
    S = R['sec']
    mould = [num(S[t]['mould'], 0) for t in ts]
    sold = [num(S[t]['soldiers'], 0) for t in ts]
    killed = [num(S[t]['killed'], 0) for t in ts]
    shots = [num(S[t]['shots'], 0) for t in ts]
    landed = num(S[ts[0]].get('landed'), None) or mould[0]
    T = ts[-1]
    end = R['end'] or ''
    outcome = 'won' if 'Goal met' in end else ('lost' if 'last soldier fell' in end else 'quit')
    m = dict(file=R['file'], date=h.get('when', '')[:16], build=int(h.get('build', '0:').split(':')[0] or 0),
             step=int(h.get('planet', 0)), tier=h.get('tier', '?'), dur=T, outcome=outcome,
             switches=h.get('switches', 'none'), landed=landed, map=mp, seed=h.get('seed'))
    # Slime trajectory
    m['peak_ratio'] = max(mould) / landed if landed else None
    kills_total = killed[-1]
    m['kill_mult'] = kills_total / landed if landed else None
    net_drop = landed - mould[-1]
    m['regrow_share'] = (kills_total - net_drop) / kills_total if kills_total > 0 else None
    # time to clear 50% / 90% of landing
    def first(cond):
        for t, v in zip(ts, mould):
            if cond(v):
                return t
        return None
    m['t50'] = first(lambda v: v <= 0.5 * landed)
    m['t10'] = first(lambda v: v <= 0.1 * landed)
    m['tail'] = (T - m['t10']) if (m['t10'] is not None and outcome == 'won') else None
    # Treadmill: 30 s windows where kills >= 10% of landing but net mould fell < 2% of landing
    W = 30
    tread = busy = 0
    for i in range(0, len(ts) - W, 5):
        k = killed[i + W] - killed[i]
        d = mould[i] - mould[i + W]
        if k >= 0.10 * landed:
            busy += 1
            if d < 0.02 * landed:
                tread += 1
    m['busy_windows'] = busy
    m['treadmill'] = tread / busy if busy else None
    # Deaths from drops in the living count
    deaths = [0] + [max(0, sold[i - 1] - sold[i]) for i in range(1, len(ts))]
    m['deaths'] = sum(deaths)
    m['deaths_pm'] = sum(deaths) / (T / 60) if T else None
    m['first_death'] = next((t for t, d in zip(ts, deaths) if d > 0), None)
    # burstiness: deaths inside 5 s windows with >=3 deaths
    burst = 0
    big = 0
    for i in range(len(ts)):
        w = sum(deaths[i:i + 5])
        big = max(big, w)
    flagged = [False] * len(ts)
    for i in range(len(ts)):
        if sum(deaths[i:i + 5]) >= 3:
            for j in range(i, min(i + 5, len(ts))):
                if deaths[j]:
                    flagged[j] = True
    m['burst_share'] = sum(d for d, f in zip(deaths, flagged) if f) / sum(deaths) if sum(deaths) else None
    m['max5'] = big
    m['peak_soldiers'] = max(sold)
    # Engagement / lulls: a second is 'hot' if kills that second >= 0.1% of landing or a soldier died
    kps = [0] + [killed[i] - killed[i - 1] for i in range(1, len(ts))]
    hot = [(k >= 0.001 * landed) or d > 0 for k, d in zip(kps, deaths)]
    m['hot_share'] = sum(hot) / len(hot)
    lulls = []
    run = 0
    for x in hot:
        if not x:
            run += 1
        else:
            if run:
                lulls.append(run)
            run = 0
    if run:
        lulls.append(run)
    m['lulls_15'] = sum(1 for l in lulls if l >= 15) / (T / 60) if T else None   # breathers per minute
    m['longest_lull'] = max(lulls) if lulls else 0
    # Intensity (Left 4 Dead style): +1 per soldier death, + kills share; decays with tau 8 s
    I = 0
    Is = []
    for k, d in zip(kps, deaths):
        I = I * math.exp(-1 / 8) + 3 * d + 100 * k / landed
        Is.append(I)
    m['intensity_mean'] = st.mean(Is)
    # relax share: seconds with intensity under 20% of its 90th pct
    srt = sorted(Is)
    p90 = srt[int(0.9 * (len(srt) - 1))]
    m['relax_share'] = sum(1 for x in Is if x < 0.2 * p90) / len(Is) if p90 > 0 else None
    # Commands
    macro = {'sorder', 'buy', 'build', 'wall', 'stance', 'active', 'split', 'merge', 'queue', 'squeue', 'spread', 'formface', 'heal',
             'shield', 'load', 'arm', 'door', 'porder', 'formation', 'harden', 'repair', 'link', 'guard'}
    cm = [c for c in R['cmds'] if c[1] in macro]
    m['macro_pm'] = len(cm) / (T / 60) if T else None
    m['cmds_pm'] = len(R['cmds']) / (T / 60) if T else None
    # 'Dead air': 20 s windows with no macro command and no hot second
    hotset = set(t for t, x in zip(ts, hot) if x)
    cmdt = sorted(c[0] for c in cm)
    dead = 0
    nwin = 0
    for a in range(0, T - 20, 10):
        nwin += 1
        if not any(a <= t < a + 20 for t in hotset) and not any(a <= t < a + 20 for t in cmdt):
            dead += 1
    m['dead_air'] = dead / nwin if nwin else None
    # kill efficiency
    m['kills_per_shot'] = kills_total / shots[-1] if shots[-1] else None
    m['shots_pm'] = shots[-1] / (T / 60)
    m['kills_pm_landed'] = kills_total / landed / (T / 60)
    m['ever_wiped_to'] = min(sold)
    # Near-line metrics (12-03+)
    if R['near']:
        contact_t = None
        exp_sec = 0
        warn = []
        hp_series = {}
        for t in sorted(R['near']):
            tot = 0
            for d in R['near'][t]:
                g = d.get('g')
                if not g:
                    continue
                vals = [int(x) for x in g.split(',')]
                if len(vals) != 49:
                    continue
                # cells within radius 2 squares (= one gun range) of the centre (3,3)
                inrange = sum(vals[r * 7 + c] for r in range(7) for c in range(7) if (r - 3) ** 2 + (c - 3) ** 2 <= 4)
                tot += inrange
            if tot > 20:
                exp_sec += 1
                if contact_t is None:
                    contact_t = t
        m['first_contact'] = contact_t
        m['contact_share'] = exp_sec / max(1, len(R['near']))
        # warning time before each death second: seconds of continuous in-range slime before it
        intime = {}
        for t in sorted(R['near']):
            tot = 0
            for d in R['near'][t]:
                g = d.get('g')
                if g:
                    vals = [int(x) for x in g.split(',')]
                    if len(vals) == 49:
                        tot += sum(vals[r * 7 + c] for r in range(7) for c in range(7) if (r - 3) ** 2 + (c - 3) ** 2 <= 4)
            intime[t] = tot
        ws = []
        for t, d in zip(ts, deaths):
            if d:
                k = 0
                while intime.get(t - k - 1, 0) > 20 and k < 120:
                    k += 1
                ws.extend([k] * int(d))
        m['warn_median'] = st.median(ws) if ws else None
        m['warn_under3'] = sum(1 for w in ws if w < 3) / len(ws) if ws else None
    return m

def extra(R, m):
    ts = sorted(R['sec']); S = R['sec']
    killed = [num(S[t]['killed'], 0) for t in ts]
    mould = [num(S[t]['mould'], 0) for t in ts]
    sold = [num(S[t]['soldiers'], 0) for t in ts]
    landed = m['landed']
    m['first_kill'] = next((t for t, k in zip(ts, killed) if k > 0), None)
    # first second kills in the last 5 s exceed 0.5% of landing (a real fight, not a stray)
    fk = None
    for i in range(5, len(ts)):
        if killed[i] - killed[i - 5] >= 0.005 * landed:
            fk = ts[i]; break
    m['first_fight'] = fk
    i60 = min(len(ts) - 1, 60)
    m['kills60'] = killed[i60] / landed
    m['mould60'] = mould[i60] / landed
    deaths = [0] + [max(0, sold[i - 1] - sold[i]) for i in range(1, len(ts))]
    m['deaths60'] = sum(deaths[:61])
    # Balance of power swings (suspense proxy): log(soldiers*1000/mould) changes of sign of trend over 30 s
    import math
    bp = [math.log(max(1, s) * 1000 / max(1, mo)) for s, mo in zip(sold, mould)]
    swings = 0
    prev = 0
    for i in range(30, len(bp), 10):
        d = bp[i] - bp[i - 30]
        sgn = 1 if d > 0.15 else (-1 if d < -0.15 else 0)
        if sgn and prev and sgn != prev:
            swings += 1
        if sgn:
            prev = sgn
    m['swings_pm'] = swings / (ts[-1] / 60)
    return m
