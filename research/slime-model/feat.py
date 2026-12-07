"""Per-second features: income under the arm's rule, reach (shader radius), held flow."""
import math, data
from rules import R as RULES
STEPS = 30; UP = 2e-4
def feats(a, rule, stack=1.2):
    T = a['T']; crys = a['crys']; spring = a['params']['spring']
    out = {}
    for t, d in T.items():
        if 'cat' not in d or 'N' not in d: continue
        I = 0.0; reach = 0.0; held = 0.0; Fall = 0.0
        for i, (cov, cells, on, ring, dr) in d['cat'].items():
            F = spring * d['charge'].get(i, 0.0)  # flow a fine step
            Fall += F
            r_print = crys[i]['r']
            r_sh = math.sqrt(max(cells, 1) / math.pi)
            B = ring * min(1.0, (r_sh / r_print) ** 2)
            reach += B
            if cov > 0:
                held += F
                f = F
                if rule['k'] > 0 and not rule.get('digest'):
                    f = min(F, rule['k'] * UP * B)
                if rule['dread'] > 0:
                    f *= rule['dread'] / (rule['dread'] + dr)
                I += stack * f
            elif rule['k'] > 0 and rule.get('digest') and B > 0:
                pass
            if rule.get('digest') and cov > 0:
                pass
        if rule.get('digest'):
            # digest: crystal pays min(F, k u B) to walkers in reach wherever they stand (covered or not)
            I = 0.0
            for i, (cov, cells, on, ring, dr) in d['cat'].items():
                F = spring * d['charge'].get(i, 0.0)
                B = ring * min(1.0, (math.sqrt(max(cells, 1) / math.pi) / crys[i]['r']) ** 2)
                if B > 0: I += min(F, rule['k'] * UP * B)
        out[t] = dict(N=d['N'], I=I * STEPS, reach=reach, held=held * STEPS, flow=Fall * STEPS)
    return out
