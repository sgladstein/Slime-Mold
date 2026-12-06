import math, random
def mwu_p(a, b, iters=20000, seed=1):
    """Two-sided permutation test on the difference of medians (no scipy here)."""
    import statistics as st
    rnd = random.Random(seed)
    obs = abs(st.median(a) - st.median(b))
    pool = a + b; n = len(a); hits = 0
    for _ in range(iters):
        rnd.shuffle(pool)
        if abs(st.median(pool[:n]) - st.median(pool[n:])) >= obs - 1e-12:
            hits += 1
    return (hits + 1) / (iters + 1)
def fisher(a, b, c, d):
    """Two-sided Fisher exact for [[a,b],[c,d]]."""
    from math import comb
    n = a + b + c + d; r1 = a + b; c1 = a + c
    def p(x): return comb(r1, x) * comb(n - r1, c1 - x) / comb(n, c1)
    p0 = p(a); lo = max(0, c1 - (n - r1)); hi = min(r1, c1)
    return sum(p(x) for x in range(lo, hi + 1) if p(x) <= p0 + 1e-12)
