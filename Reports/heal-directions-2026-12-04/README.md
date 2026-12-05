# Healing directions (2026-12-04)

Scott 12-04 22:56Z, on [the redo](../heal-looks-redo-2026-12-04/README.md)
(streams Draw, Beam, Flow; sparkles Twinkle, Pluses, Confetti, all merged
in #1189): "All still bad. I don't know lets explore different directions.
start over. check other games or art for inspiration".

**The lesson from other games**: none sends a particle stream from every
unit at once. Thirty soldiers each with a stream or a swarm is noise, and
the eye reads lines as tentacles and dots as bugs. Games show healing as a
beat (a flash on the unit), a shape on the ground (a ring or circle under
it) or a number; the League of Legends VFX style guide: short, pop early
then fade, few stacked shapes.

**Five directions**, none with a line from the crystal or anything flying
round a soldier (`HealRules::fx`, `set=heal_fx=N`, branch only;
`heal_ground` in `draw.rs` draws the ground parts under the figures and the
figure light, the block after the bars Gather's ring and the numbers). A
tick is every other mote, 4 health:

1. **Pulse**: the figure flashes (`Marks::heal_since`, e-fold 0.12 s) and a
   ring pops off its feet each tick (Dead Cells, Hades, Overwatch).
2. **Gather**: a ring closes in over `GATHER` 0.3 s, then the flash
   (Hollow Knight's Focus, pickups drawn in).
3. **Heartbeat**: a held crystal beats every `BEAT` 0.9 s, a ripple running
   out over `BEAT_RUN` 0.7 s past its farthest healer, each soldier lit as
   it passes; away, a small beat at the feet (League's heal, Lúcio's aura,
   Warcraft III fountains).
4. **Healing ground**: a breathing circle and a pool of light under each
   healing soldier (healing circles in WoW, Diablo, RTS buffs).
5. **Numbers**: the health gained, "+7", every `POP_EVERY` 0.7 s, rising
   over `POP_LIFE` 1 s (RPGs, Stardew Valley, Risk of Rain 2).

First pass, changed before the page: Gather's ring began 2.3 body radii
out and the squad turned into bubbles (now 1.7); Healing ground's six arcs
read as white dashes (now a solid ring with a soft glow); Heartbeat's crest
was too faint (3 px and brighter); numbers at scale 1 were small.

Filmed as [the redo](../heal-looks-redo-2026-12-04/README.md) with
`set=heal_fx=N`. Page: `index.html`
([Artifact](https://claude.ai/artifact/CzKmn23KGKm814ir7Bixhj)).
