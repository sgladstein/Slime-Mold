# Split's row of sizes on the squad panel (2026-11-30)

Squad and arsenal, the owner's ask 2026-11-30 17:45Z ("I should be able to
do it from the HUD", of the uneven split that only Y held with the wheel
did). The squad panel's Split opens a row of the held Y's sizes; the cursor
on one rings the front soldiers it takes, a click splits them off.

Stills from `film_split_row` (squad of ten, 1280x720, zoom 8):

- `split-row-2.jpg`: the cursor on 2, two soldiers ringed blue.
- `split-row-5.jpg`: the cursor on ½, five ringed.
- `split-row-close.jpg`: the panel and the row, 3x.

`FILM=DIR cargo test --release --bin larder-world film_split_row -- --ignored --nocapture`
