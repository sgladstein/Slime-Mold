# The energy shield as a battery (2026-12-11)

Scott, 22:53Z: "I think it should be not relate to damage at all. It should
be fully timed. In fact it should be more of a battery that recharges so I
can turn it on and off". Built in the thread "Rework the shield as a
battery"; the rule is on the [squad mode page](../../wiki/world/squad-mode.md).

## Clips (planet 2, run seed 1, greedy hand, shield level 1)

`larder-world look=DIR run=1:2 mode=squads hand=greedy set=shield_lv=1
set=shield_auto=3 at=12,12.25,..,26 centre=squad,Z`, software Vulkan, game
seconds 12-26 at 8 frames a second (half speed).

- [battery-z6.mp4](battery-z6.mp4), [battery-z12.mp4](battery-z12.mp4);
  strips one frame in eight: [zoom 6](z6-strip.jpg), [zoom 12](z12-strip.jpg).
- Not filmed: a split (the greedy hand does not split here); the split and
  merge rules are held by the test
  `the_battery_shield_drains_by_time_refills_off_and_splits_and_merges_by_share`.
- What happens (`SHIELD_LOG=1`): on at 13.0 s when 3 walkers touch, charge
  1.00 (the squad is strung out on the move, so for a second the bubble
  is two lobes); off at 20.3 s after 2 s with none touching, charge 0.24; it refills to
  0.30 and goes on again at 23.4 s, then runs dry at 25.6 s.
- [hud-bar.png](hud-bar.png): the gun panel's Shield bar at 13, 17, 20.5
  and 23 s: full, draining while on, refilling while off.

## The bots' 30% rule

The first film let the auto raise go on at `least` (10%): after running dry
at 22.6 s the bot flicked it on for 0.8 s every 4 s with slime pressing all
the time (charge 0.10-0.12 at each raise, 26-42 s). The bots now wait for
30% (`ShieldRules::auto_least`); a player still needs only 10%.

## Bot numbers, steps 1-3

See the difficulty ledger row for this PR (`news/difficulty-ledger.md`).
