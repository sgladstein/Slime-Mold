import fit, numpy as np, sys, json
A = fit.load_all(sys.argv[1] if len(sys.argv) > 1 else 'old')
fams = sorted(set(fit.FAM.values()))
res = {}
for fam in fams:
    tr = [k for k in A if fit.FAM[k] != fam and k != 'both']
    P = fit.fit(A, tr)
    for k in [k for k in A if fit.FAM[k] == fam]:
        T = A[k]['T']; p = dict(zip(fit.KEYS, P))
        out = fit.sim.run(p, A[k], mode='A')
        land = T[1]['N']
        row = {}
        for (a, b) in ((60, 120), (120, 180), (180, 240)):
            if a in out and b in out and b in T:
                K = T[b]['killed'] - T[a]['killed']
                act = (T[b]['N'] - T[a]['N'] + K) / K
                pr = (out[b] - out[a] + K) / K
                row[f'{a//60}-{b//60}'] = (round(act, 2), round(pr, 2))
        row['N3'] = (round(T[180]['N'] / land, 2), round(out.get(180, 0) / land, 2)) if 180 in T else None
        res[k] = row
        print(f"{fam:6} {k:9}", row, flush=True)
json.dump(res, open(f'holdout_{sys.argv[1] if len(sys.argv) > 1 else "old"}.json', 'w'))
