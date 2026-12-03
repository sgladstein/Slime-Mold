# Aimed fire's edge and focus heat (2026-12-03)

The owner's card, 2026-12-03 22:09Z, "Edge on trigger + focus heat", from the
review doc https://claude.ai/artifact/Qz32uRx1it5dVnui1PGeYo ("Making manual
aim worth it"). What the review found: the controlled squad's edge
(`LeadRules`: 2x rate, 1.4x strike) applied on auto-fire too, so holding fire
bought nothing and blinded the squad's flanks. In his 12-03 play logs (14
games, planets 1 and 2) he held fire in 16 s of about 1,100 against 880 s on
auto; those 16 s killed 10.3 slime a shot against 5.9 on auto (a small sample
taken when a clump was there).

Built: the edge is for held fire, a quarter of it on auto (`LeadRules::auto`);
a volley held within 8 dish cells of one spot heats to full in 5 s, boring
through up to 2 more slime (`Game::focus_pierce`) and striking up to half as
wide again, then jams the guns 3 s (`Game::jammed`). The bots let go at 80%
heat (`Game::cool`, `BOT_HOT`).

Film (software Vulkan, planet 1 run seed 1, `hand=idle`, squad 4, held 40
dish cells west from 30 s, `card=aim:-40,0`): `held-volley-zoom6.mp4`,
`held-volley-zoom12.mp4`; stills `hot-zoom12.jpg` (59% at 33 s),
`jammed-zoom12.jpg` (37 s).
