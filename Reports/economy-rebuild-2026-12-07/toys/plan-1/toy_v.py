"""Toy model of the 'nurseries and army' slime economy (plan-player.md).

Not spatial. One second a step. Crystals are nodes; the slime's body is
split into nursery (walkers drinking on a crystal), muster (fed walkers
crowded at the rim, waiting), waves (musters that left for the squad) and
the roaming army (everything else: tubes, explorers, specks).

The squad is scripted: it fights every wave that reaches it, and in a lull
it pushes the nearest slime crystal, clears it, pumps it and moves on.

Prints the fun metrics the play-log script uses, roughly:
regrowth share, treadmill share, clean-up tail, longest lull, planet time.
"""
import math, random, sys

def run(seed=1, r=0.03, life=150.0, quorum=0.6, cap_total=2400, n_cryst=11,
        k0=180.0, k_per=12.0, travel=14.0, push_travel=18.0, seed_rate=0.0004,
        seed_n=20, wither_half=35.0, explore_share=0.3, hunt=0.6, idle=False, today=False, verbose=False,
        T=1800):
    rnd = random.Random(seed)
    w = [rnd.lognormvariate(0, 0.6) for _ in range(n_cryst)]
    s = sum(w)
    cap = [cap_total * x / s for x in w]
    owner = ['slime'] * n_cryst          # slime / player
    n = cap[:]                           # nursery full at landing
    m = [rnd.uniform(0, quorum) * c for c in cap]  # muster part full
    # landing army: emission x life
    B0 = r * cap_total
    R = B0 * life
    landing = sum(n) + sum(m) + R
    waves = []                           # [arrive_t, size]
    engaged = 0.0
    kills = births = 0.0
    series = []                          # (t, total, kills_so_far)
    lull = 0; longest_lull = 0
    target = None; target_eta = 0.0; holding = 0
    t = 0
    end_t = None
    while t < T:
        # ---- slime births (nursery only) ----
        for c in range(n_cryst):
            if n[c] <= 0: continue
            b = r * n[c]
            births += b
            room = max(cap[c] - n[c], 0.0)
            to_n = min(b, room)
            n[c] += to_n
            over = b - to_n
            R += explore_share * over
            m[c] += (1 - explore_share) * over
            if m[c] >= quorum * cap[c]:
                # a wave: the muster leaves; part hunts the squad, the rest
                # joins the roaming army (pumps, free crystals, the map)
                if rnd.random() < hunt:
                    waves.append([t + travel + rnd.uniform(-4, 4), m[c]])
                else:
                    R += m[c]
                m[c] = 0.0
        # ---- army: fuel / withering ----
        held = sum(1 for c in range(n_cryst) if n[c] > 1)
        if held == 0:
            R *= 0.5 ** (1 / wither_half)    # no news of food: withers
            for wv in waves: wv[1] *= 0.5 ** (1 / wither_half)
        else:
            R -= R / life
        # army re-seeds crystals the player is not standing on
        for c in range(n_cryst):
            if owner[c] == 'player' and c != target and n[c] < 1:
                if rnd.random() < seed_rate * R / 100:
                    n[c] = seed_n; R -= seed_n
        # ---- squad ----
        K = k0 + k_per * sum(1 for c in range(n_cryst) if owner[c] == 'player' and n[c] < 1) + 0.05 * t
        budget = K
        arrived = [wv for wv in waves if wv[0] <= t]
        waves = [wv for wv in waves if wv[0] > t]
        engaged += sum(wv[1] for wv in arrived)
        k = min(budget, engaged); engaged -= k; budget -= k; kills += k
        fighting = k > 1
        if not idle and budget > 1 and engaged < 1:
            # push: pick a slime crystal when the coast is clear
            if target is None:
                live = [c for c in range(n_cryst) if n[c] > 1]
                if live:
                    target = min(live, key=lambda c: cap[c] * (1 + rnd.random()))
                    target_eta = t + push_travel
            if target is not None and t >= target_eta:
                c = target
                # its muster defends first, then the nursery (which keeps budding)
                k = min(budget, m[c]); m[c] -= k; budget -= k; kills += k
                k = min(budget, n[c]); n[c] -= k; budget -= k; kills += k
                # the army near it (a slice) also comes in
                k = min(budget, R * 0.002); R -= k; kills += k
                fighting = fighting or k > 1
                if n[c] <= 1 and m[c] <= 1:
                    n[c] = 0; m[c] = 0; owner[c] = 'player'
                    holding += 1
                    target = None
        total = sum(n) + sum(m) + R + engaged + sum(wv[1] for wv in waves)
        series.append((t, total, kills))
        if verbose and t % 60 == 0: print(t, round(total), 'slime crystals', sum(1 for c in range(n_cryst) if n[c] > 1), 'R', round(R), 'K', round(K), 'births/s', round(sum(r*x for x in n)), 'kills', round(kills))
        lull = 0 if fighting else lull + 1
        longest_lull = max(longest_lull, lull)
        if total < 1:
            end_t = t; break
        t += 1
    # metrics
    end = end_t if end_t is not None else T
    final = series[-1][1]
    regrowth = (kills - (landing - final)) / kills if kills else float('nan')
    # treadmill: 30 s windows, step 5: killed >= 10% landing, shrank < 2%
    tw = tot = 0
    for i in range(0, len(series) - 30, 5):
        a, b = series[i], series[i + 30]
        tot += 1
        if b[2] - a[2] >= 0.1 * landing and a[1] - b[1] < 0.02 * landing:
            tw += 1
    tail_start = next((tt for tt, tot_, _ in series if tot_ < 0.4 * landing), None)
    tail = (end - tail_start) if tail_start is not None else None
    return dict(landing=round(landing), end=end_t, regrowth=round(regrowth, 2),
                treadmill=round(tw / max(tot, 1), 2), tail=tail,
                longest_lull=longest_lull, births=round(births), kills=round(kills),
                B0=round(B0, 1), size_at=[round(series[min(x, len(series)-1)][1] / landing, 2) for x in (60, 120, 180, 300)])

if __name__ == '__main__':
    for kw in [dict(), dict(r=0.02), dict(r=0.04), dict(life=100), dict(life=220, r=0.02),
               dict(k0=120), dict(k0=250), dict(quorum=0.3), dict(quorum=1.0), dict(seed_rate=0.002)]:
        res = [run(seed=s, **kw) for s in range(1, 9)]
        def med(key):
            v = sorted(x[key] for x in res if x[key] is not None)
            return v[len(v)//2] if v else None
        print(kw or 'base', 'landing', med('landing'), 'end', med('end'), 'regrowth', med('regrowth'),
              'treadmill', med('treadmill'), 'tail', med('tail'), 'lull', med('longest_lull'),
              'B0', med('B0'), 'size', res[0]['size_at'])
    print('idle', run(idle=True, T=900))
