from sweep import run
for mode, opts in [('today', None), ('today', {'u_today': 0.02}), ('organism', None), ('organism', {'u': 0.006}),
                   ('organism', {'yield_': 0.9}), ('organism', {'mh_frac': 0.05}), ('organism', {'tau': 100.0})]:
    print(mode, opts, '->', run(mode, 90, 20, opts))
