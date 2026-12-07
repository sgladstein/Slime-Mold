"""The owner's own words on how hard a sitting felt, as time windows over his play logs.

Each window is a sitting (UTC, play-log `when=`) he judged in words; the quote and where it
is recorded are beside it. `planets` limits a window to the planets he spoke of. Rounds
outside every window have no label and are left out of the checks.
Sources: wiki/decisions-game.md and the project's review notes (Reports/difficulty-score-2026-12-07).
"""

# (label, start, end, planets or None, his words, where)
WINDOWS = [
    ('easy', '2026-11-18T22:05', '2026-11-18T22:30', (3, 4), 'planet 3 too easy (likely the sleep gun); Mist on his planet 4 turrets stopped everything', 'decisions-game 11-18 22:33'),
    ('hard', '2026-11-20T23:00', '2026-11-21T07:00', None, '"holy ... did it get harder"; 11-22: last night "so much easier" than this one', 'fun report E2; decisions-game 11-22 04:20'),
    ('easy', '2026-11-22T03:50', '2026-11-22T04:50', None, '"so much easier" than 11-20 night; wants it in between', 'decisions-game 11-22 04:20'),
    ('easy', '2026-11-22T07:10', '2026-11-22T08:35', None, '"I just beat the whole game. Still too easy"', 'decisions-game 11-22 08:33'),
    ('easy', '2026-11-22T20:45', '2026-11-22T21:25', None, '"still too easy"', 'review notes 11-22 21:23'),
    ('easy?', '2026-11-25T23:40', '2026-11-27T05:20', None, 'no words on the sitting itself; 11-26 21:51 "you can increase the difficulty early", 11-28 "I keep saying this every time I play"', 'decisions-game 11-26 21:51; 11-28 06:02'),
    ('easy', '2026-11-28T03:35', '2026-11-28T06:05', None, '"difficulty needs to be kicked up another notch (I keep saying this every time I play)"', 'review notes 11-28 06:02'),
    ('hard', '2026-12-03T04:15', '2026-12-03T04:35', (2,), '"Planet 2 was so hard" (ten lost tries on Yavor)', 'review notes 12-03 04:35'),
    ('hard', '2026-12-04T05:00', '2026-12-04T06:50', None, '"way harder and less fun"', 'decisions-game 12-04 06:43; review notes 12-04 05:47'),
    ('grind', '2026-12-06T05:45', '2026-12-06T06:10', (1,), 'gave up at 17:09: every crystal he cleared refilled; "most of the game" clean-up', 'review notes 12-06 06:12'),
]


def label_of(date, step):
    """The label of a round that began at `date` (YYYY-MM-DDTHH:MM) on planet `step`, or None."""
    for lab, a, b, planets, _, _ in WINDOWS:
        if a <= date < b and (planets is None or step in planets):
            return lab
    return None


# The builds he played in those sittings, for the bot side (bot_games.sh, score.py). 5bb39d4 is
# the 12-06 planet 1 build (a grind, not a difficulty call); 9409c4f is main on 12-07, unplayed.
BUILDS = {
    'ff87786': 'hard', '2ebd441': 'hard', 'ced0641': 'hard', 'fd9d0ff': 'hard',
    '7d77925': 'easy', 'a54867a': 'easy', '0509374': 'easy', '863cd27': 'easy',
    '161d5bd': 'easy?', '5bb39d4': 'grind', '9409c4f': 'unplayed',
}
