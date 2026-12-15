# The arc formation (2026-12-12)

Scott, 2026-12-12 05:43Z: "we need to develop an arc formation. Need to
think deep about how to control". The design doc, with four control
schemes, mock-ups from a prototype and the geometry, is
https://claude.ai/artifact/QkXWpF8dtpBXFBJhnszwjP (a Claude Doc; its text
is summed up here). His card at 06:12Z picked **"Draw it"** over "Cup what
you aim at" (recommended), "Auto-face the slime" and "Hold C to shape it".

## What an arc is for

Ranks bent round a point, the **focus**. Bent toward the slime it is a
**cup**: every gun on its front rank stands the same distance from the
focus, so all of them reach a clump, a mini-boss or a gap's mouth at once.
Bent away it is a **guard**, a slice of a ring round a crystal or pump
when the slime comes from one side. A line is the flat front between.

Why it earns its keep today is reach. A point 19 cells ahead of the front
rank (0.8 of the rifle's 24), soldiers a tight gap (2.52 cells) apart, the
cup in at most 3 ranks wrapping at most three quarters round:

| Soldiers | Blob in reach | Line in reach | Cup in reach |
|---|---|---|---|
| 12 | 83% | 100% | 100% |
| 40 | 30% | 50% | 100% |
| 100 | 14% | 20% | 68% |
| 200 | 8% | 10% | 15% |

Geometry only, not a fight. Today's rules do not reward it much: the slime
bites by touch and shots pass through friends, so the 12-03 measure found
the tight blob best from one side
([report](../formations-in-a-fight-2026-12-03/README.md)). The arc gains
most once line of fire lands (Squad lane, Scott's 12-10 card), when a
blob's inner soldiers are blocked and a cup's ranks are not.

A first look on the gun range (planet 3's charge, 40 soldiers, one seed,
the prototype's shape, nobody died in any): walkers killed by 40 s, blob
1,349, cup 1,206, line 1,126. The charge comes in broad, the cup's weak
case. Not a measure, and not a reason to tune anything.

![Blob, line, cup and guard of 40 at 28 s of planet 3's charge (prototype)](four-shapes-28s.jpg)

## What is built

- **The shape** (`Formation::Arc`, `squads.rs`). `Lay` carries a line's
  or an arc's count abreast and an arc's bend (gaps from its front rank to
  its focus, more than 0 a cup, less a guard) into the shape's places
  (`offset_facing_per`, `half_width_per`, `rest_pick`), from `Game::lay`.
  Each rank stands a gap apart along its own curve; every second rank holds
  one fewer, in the gaps of the rank ahead. A guard's inner ranks hold only
  what fits its front rank's angle, and a guard too tight for its squad
  bends wider (`arc_fit`). Picked (not drawn), it is a cup round a point
  `ARC_REACH` 0.8 of its gun's reach ahead, at any spread, in at most
  `ARC_RANKS` 3 ranks wrapping at most `ARC_WRAP` three quarters round; past
  that its bend grows (`arc_lay`: 40 stand on 7.6 gaps, 200 on about 14,
  400 on about 28, a crescent about 150 cells across).
- **Draw it** (`squadmode.rs`). With a line or an arc picked, the move
  button dragged along the front rank keeps its stroke
  (`MoveDrag::stroke`). Bowed by 8% of its length or a gap
  (`BOW_SHARE`, `BOW_LEAST`), the rank bends on the circle through the
  drag's ends and the furthest it bowed (`bow_bend`); its length along the
  curve sets how many stand abreast. It faces to the right of the drag's
  way, as the line's drag has since 11-30: bowed away from that it is a
  cup, toward it a guard, drawn straight a line again. Linked squads share
  the curve, each its stretch, each facing the focus from there. The ghost
  ticks the front rank toward the focus (a cup) or away (a guard), rings a
  cup's focus, and the label says Cup or Guard. Sent as `Cmd::Bend` (replay
  `bend`; Shift-queued `Cmd::QueueBend`, `qbend`) with the frontage.
- **Picking it**: C goes blob, line, arc, ring (Shift + C back); the
  Formation page has an Arc button (V, `F_ARC`); film step `arc`.
- **Rock**: a place in rock takes a spare spot on the arc's own curves, its
  ranks run on past its horns, a rank ahead and one behind. The prototype's
  ghost of 200 against a ridge put them on the blob's rows, a clump:

![The prototype's 200-soldier ghost against a ridge, places in rock on the blob's rows](ghost-200-rock.jpg)

- **Split** (Y) takes a horn, the left side, not the front; a drawn arc's
  count abreast is shared by size, and halves with nothing to do stand on
  their part of the curve facing the old focus (`Game::arc_focus`).
- **Merge** keeps the commanded squad's arc and bend; the newcomers add
  ranks.
- **Steered**, it faces the cursor as a line does (Steered formation
  faces: aim, 240 degrees a second).

Films: `cup-z6.mp4`, `cup-z12.mp4` (a cup drawn round planet 3's charge)
and `guard-z6.mp4`, `guard-z12.mp4` (a guard drawn round the box's
crystal), 40 soldiers, from `film.sh`.

## Not done

- The squeeze cutting an arc's wrap before its spread on narrow ground (it
  squeezes the spread as any shape does, then files).
- The bot's two plays from the doc (guard a held crystal when slime masses
  on one side; cup a clump with a squad over 40), each judged on its own
  short outcome. `strat.rs` is Engine and measurement's.
- Line of fire (Squad lane) should read a squad's places through
  `Game::lay`, so arcs come with it.

## Tests

`an_arc_bends_its_ranks_round_its_focus`,
`a_bowed_drag_is_an_arc_and_a_straight_one_a_line` (`tests.rs`),
`a_drawn_bend_makes_a_line_an_arc_and_back`,
`a_cup_stands_round_its_focus_in_reach` (`move_tests.rs`), and the
window's `a_bowed_front_drag_draws_an_arc`.
