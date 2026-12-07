"""Each replay arm's rules (keys as run; see the report's tables)."""
R = {
 # round 2
 'stick':    dict(pace=True,  bank=2, k=0,  scale=1.0, dread=0, cycle=0),
 'stick_b1': dict(pace=True,  bank=1, k=0,  scale=1.0, dread=0, cycle=0),
 'food_b1':  dict(pace=False, bank=1, k=0,  scale=1.0, dread=0, cycle=0),
 'c8b1':     dict(pace=False, bank=1, k=8,  scale=1.0, dread=0, cycle=0),
 'c10b1':    dict(pace=False, bank=1, k=10, scale=1.0, dread=0, cycle=0),
 'c12b1':    dict(pace=False, bank=1, k=12, scale=1.0, dread=0, cycle=0),
 'both':     dict(pace=False, bank=1, k=8,  scale=1.0, dread=0, cycle=35),
 'dread100': dict(pace=False, bank=1, k=0,  scale=1.0, dread=100, cycle=0),
 'tight03':  dict(pace=False, bank=2, k=0,  scale=0.2, dread=0, cycle=0),
 'tight05':  dict(pace=False, bank=2, k=0,  scale=1/3, dread=0, cycle=0),
 # round 1 (all carry 2): food = caps off; kN = digest mode (food paid to walkers in reach); pN = pay mode; s = + kills stick; k4K = digest k4 at half spring
 'food': dict(pace=False, bank=2, k=0, scale=1.0, dread=0, cycle=0),
 'k3':  dict(pace=False, bank=2, k=3, scale=1.0, dread=0, cycle=0, digest=True),
 'k4':  dict(pace=False, bank=2, k=4, scale=1.0, dread=0, cycle=0, digest=True),
 'k4K': dict(pace=False, bank=2, k=4, scale=0.5, dread=0, cycle=0, digest=True),
 'k6':  dict(pace=False, bank=2, k=6, scale=1.0, dread=0, cycle=0, digest=True),
 'p4':  dict(pace=False, bank=2, k=4, scale=1.0, dread=0, cycle=0),
 'p6':  dict(pace=False, bank=2, k=6, scale=1.0, dread=0, cycle=0),
 'p8':  dict(pace=False, bank=2, k=8, scale=1.0, dread=0, cycle=0),
 'p12': dict(pace=False, bank=2, k=12, scale=1.0, dread=0, cycle=0),
 'p8s': dict(pace=True, bank=2, k=8, scale=1.0, dread=0, cycle=0),
 'p12s': dict(pace=True, bank=2, k=12, scale=1.0, dread=0, cycle=0),
}
# blind test (12-07 evening): predicted before they were run
R.update({
 'stick1pct': dict(pace=True, pace_rate=0.01, bank=2, k=0, scale=1.0, dread=0, cycle=0),
 'c6b1':      dict(pace=False, bank=1, k=6, scale=1.0, dread=0, cycle=0),
 'p16':       dict(pace=False, bank=2, k=16, scale=1.0, dread=0, cycle=0),
 'tight05b1': dict(pace=False, bank=1, k=0, scale=1/3, dread=0, cycle=0),
 'dread20':   dict(pace=False, bank=1, k=0, scale=1.0, dread=20, cycle=0),
 'food075':   dict(pace=False, bank=2, k=0, scale=0.5, dread=0, cycle=0),
})
# births that need food (12-07 evening): kills stick on, less crystal food (spring_auto)
R.update({
 'fs075': dict(pace=True, bank=2, k=0, scale=0.5, dread=0, cycle=0),
 'fs05':  dict(pace=True, bank=2, k=0, scale=1/3, dread=0, cycle=0),
 'fs03':  dict(pace=True, bank=2, k=0, scale=0.2, dread=0, cycle=0),
})
