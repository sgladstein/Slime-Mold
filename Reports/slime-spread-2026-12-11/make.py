#!/usr/bin/env python3
"""The slime's spread page (12-11, Slime fights lane): writes index.html from
the batch numbers below. Rows: arm, what it is, any slime on a crystal at
0:10 / 0:30 / 1:00 (of 201 crystals on 16 maps), 20+ cells at 1:00,
soldiers fell, maps lost / won, the slime at 2:00 against today's (paired
maps, summed)."""
import html, json, sys

N = 201
ROWS = [
    # arm, batch, what, c10, c30, c60, c20, fell, lost, won, s120
    ("now", "", "Today's slime", 109, 117, 109, 72, 123, 0, 5, 1.00),
    ("f15", "1", "Slow front on fresh ground (0.15 of the pace)", 68, 85, 80, 54, 19, 0, 5, 0.94),
    ("f05", "1", "Slow front (0.05 of the pace)", 61, 78, 75, 52, 21, 0, 8, 0.87),
    ("f05n100", "2", "Slow front, full pace within 100 cells of a soldier", 63, 92, 86, 58, 41, 0, 6, 1.01),
    ("f05n200", "2", "The same within 200 cells", 90, 104, 100, 62, 32, 2, 3, 0.97),
    ("f15n100", "2", "0.15 of the pace, full within 100 cells", 73, 96, 93, 57, 51, 0, 5, 0.94),
    ("s4", "3", "Smaller start (40% of the walkers)", 74, 76, 84, 32, 28, 0, 6, 0.50),
    ("s4f", "3", "Smaller start and the slow front", 28, 45, 43, 23, 25, 0, 9, 0.31),
    ("fk25", "3", "Slow front, full pace within 100 cells, more food a crystal", 69, 93, 95, 61, 83, 1, 6, 0.96),
    ("now", "4", "Today's slime, again on batch 4's build", 109, 114, 108, 72, 128, 1, 5, 1.00),
    ("b6", "4", "fk25 with a harder bite (6 against 4); planet 2's slow front at the Sprawler's own pace", 71, 90, 95, 62, 142, 4, 6, 0.96, 187),
    ("b8", "4", "The same with bite 8", 71, 90, 91, 61, 153, 5, 4, 0.96, 180),
    ("k35", "4", "Slow front, full pace near the squad, even more food a crystal (3.5 against 1.5)", 63, 87, 93, 63, 102, 3, 4, 1.04),
]
B4 = []
ROWS += [tuple(r) for r in B4]


def pct(x):
    return f"{round(100 * x / N)}%"


def row(r):
    arm, b, what, c10, c30, c60, c20, fell, lost, won, s120 = r[:11]
    den = r[11] if len(r) > 11 else N
    base = 128 if b == "4" else 123
    cls = ' class="best"' if arm in HIGHLIGHT else ""
    fx = fell / base
    return (f"<tr{cls}><td>{html.escape(what)}<small>{arm}{' · batch ' + b if b else ''}</small></td>"
            f"<td class=n>{c10}</td><td class=n>{c30}</td><td class=n><b>{c60}</b>{'' if den == N else ' of ' + str(den)} <small>{round(100 * c60 / den)}%</small></td>"
            f"<td class=n>{c20}</td><td class=n><b>{fell}</b> <small>{fx:.2f}x</small></td>"
            f"<td class=n>{lost} / {won}</td><td class=n>{s120:.2f}x</td></tr>")


HIGHLIGHT = set(sys.argv[2].split(",")) if len(sys.argv) > 2 else {"k35"}
TABLE = "\n".join(row(r) for r in ROWS)
open("index.html", "w").write(open("page.html").read().replace("<!--ROWS-->", TABLE))
print("rows", len(ROWS))
