# Split a squad from the squad panel (2026-11-30)

Squad and arsenal. The owner, 17:45Z: "I should be able to do it from the
HUD" (an uneven split was only Y held with the wheel). Built first as a row
of five sizes over Split (#995). At 19:48Z: "clicking split should
automatically split in half. if click and hold that is when the options
show up. debate the new set up with multiple buttons versus a slider", and
"show me a mock up (or a couple) before finalizing". Three mock-ups from the
game (`page/index.html`, published at
https://claude.ai/artifact/MMGf2NJe8Ec4DmZKPvYJSF): A the row of sizes, B a
plain slider, C a slider with stops. A was recommended; he picked B at
20:12Z: "Plain slider, no extra click needed. You hold and move your mouse
and release at the split. Make sure slider more streamlined and short ...
It should just be a slider and then \"x in squad 1 and y in squad 2\" to
the right".

Built: a click on Split splits the front half; held 0.3 s, a slim slider
opens over the panel with the half under the cursor; moving the mouse moves
the split a soldier a step, the soldiers that would go are ringed, and
letting go splits. Esc or a right click calls it off.

Stills from `film_split_slider` (squad of 16, 1280x720, zoom 7):

- `split-slider-8.jpg`: just opened, the half (8 and 8) ringed.
- `split-slider-close.jpg`: the panel and the slider at 14 and 2, 3x.
- `split-row-2.jpg`, `split-row-5.jpg`, `split-row-close.jpg`: the first
  build's row of sizes (#995), replaced.

`FILM=DIR FILM_N=16 cargo test --release --bin larder-world film_split_slider -- --ignored --nocapture`

Shift (owner 20:49Z, "Shift on release splits off the most wounded"):
`split-hurt-shift.jpg`, three soldiers at a third of their health and Shift
held: the slider reads "2 most hurt in Squad 2" and the two worst are
ringed (`FILM_HURT=3`).
