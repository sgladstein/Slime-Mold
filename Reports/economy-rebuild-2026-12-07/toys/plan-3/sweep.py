import sys
from planet import play, metrics
def run(mode, kmax, per_pump, opts=None, pumps=True, seeds=range(1, 13)):
    res = []
    for seed in seeds:
        s, land, hist, killed, first40, tend = play(mode, seed, opts=opts, pumps=pumps, kmax=kmax, per_pump=per_pump, T=1500)
        rg, tr, tail = metrics(land, hist, killed, first40, tend)
        won = hist[-1][1] < 1
        at4 = next(h[1] for h in hist if h[0] >= 240)/land if hist[-1][0] >= 240 else 0.0
        res.append((rg, tr, tail, tend if won else None, killed/land, at4))
    mid = lambda v: sorted(v)[len(v)//2] if v else None
    ends = [r[3] for r in res if r[3] is not None]; tails = [r[2] for r in res if r[2] is not None]
    return (f"regrowth {mid([r[0] for r in res]):.2f}, treadmill {mid([r[1] for r in res]):.2f}, at 4:00 {mid([r[5] for r in res]):.2f}, "
            f"kills/landing {mid([r[4] for r in res]):.2f}, won {len(ends)}/12, win {mid(ends)}, tail {mid(tails)}")
if __name__ == '__main__':
    for kmax, pp in [(150, 30), (200, 40)]:
        for mode, opts, pumps in [('today', None, True), ('organism', None, True), ('organism', None, False), ('organism', {'tau': 200.0}, True)]:
            print(kmax, pp, mode, opts, 'stock-pumps' if pumps and mode=='organism' else '', '->', run(mode, kmax, pp, opts, pumps))
