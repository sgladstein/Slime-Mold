"""10 s windows per arm: births, kills, mean N, income, reach (shader), s_free."""
import data, feat, statistics as st
from rules import R as RULES
U = feat.UP * 30
def windows(names=None, w=10):
    out = []
    for rnd in (1,):
        for k, a in data.arms(names or data.ROUND1 + data.ROUND2).items():
            T = a['T']; F = feat.feats(a, RULES[k]); n = 46744
            for t0 in range(1, 240 - w + 1, w):
                t1 = t0 + w
                if t1 not in T or 'N' not in T[t1] or t0 not in T: continue
                K = (T[t1]['killed'] - T[t0]['killed']) / w
                if 'born' in T[t1]:
                    B = (T[t1]['born'] - T[t0]['born']) / w
                    D = (T[t1]['starved'] + T[t1]['withered'] - T[t0]['starved'] - T[t0]['withered']) / w
                else:
                    B = None; D = None
                Bnet = (T[t1]['N'] - T[t0]['N']) / w + K   # births - other deaths
                ws = [t for t in range(t0, t1) if t in F]
                if not ws: continue
                N = st.mean(T[t]['N'] for t in range(t0, t1))
                out.append(dict(arm=k, rnd=rnd, t0=t0, B=B, D=D, Bnet=Bnet, K=K, N=N,
                                I=st.mean(F[t]['I'] for t in ws), reach=st.mean(F[t]['reach'] for t in ws),
                                held=st.mean(F[t]['held'] for t in ws), s=(n - N) / 65536, rule=RULES[k]))
    return out
