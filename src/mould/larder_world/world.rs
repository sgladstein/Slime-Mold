//! The `World` the game plays on (the CPU `BigDish` or the GPU engine) and
//! the CPU race world. Moved out of `larder_world.rs` unchanged (C9,
//! 2026-11-14).

use super::*;

/// The world under the game: what the rules need of it, and nothing else.
/// The slime's births and deaths, for the play log (`World::slime_life`,
/// 2026-11-30, the log review; the slime behaviour plan asked whether its
/// growth waits on food, room or the ceiling): running totals of the
/// walkers born, starved (or culled by the measuring tool) and withered,
/// and at the last frame the specks out roaming and the parents ready to
/// bud under the ceiling.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SlimeLife {
    pub born: u64,
    pub starved: u64,
    pub withered: u64,
    pub specks: u32,
    pub ready: u32,
}

/// The biting front as the last frame saw it (`World::front_now`,
/// 2026-12-09, `front.rs`): its walkers lunging and the centre of them
/// (dish cells, as `Soldier::x` and the walkers), and those marching to
/// their hold ring or holding there, and their centre (`hold_at`,
/// 2026-12-26: where a lobbed tool finds a front before it charges; a blow
/// there thins the mass it waits on, so the charge comes later and less).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrontNow {
    pub lunging: u32,
    pub at: (f32, f32),
    pub holding: u32,
    pub hold_at: (f32, f32),
}

/// The lunging walkers' centre from the engine's sums of their whole
/// dish cells (`wstat[21..23]`): the mean cell's middle, in dish cells as
/// the soldiers stand. Until 12-09 it was scaled by `scale` again, so on
/// planet 1 (scale 2) a wave's centre read twice as far from the map's
/// corner, off the map: a beaten wave's core fell there, the play log's
/// `front` line and `by=front:` distances were wrong, and the wave's
/// reach for its beating was measured from there.
pub fn front_centre(n: u32, sx: u32, sy: u32) -> (f32, f32) {
    if n == 0 {
        return (0.0, 0.0);
    }
    (sx as f32 / n as f32 + 0.5, sy as f32 / n as f32 + 0.5)
}

/// A world's state taken between steps whose bytes may still be on their
/// way back from the GPU (`World::save_later`; the owner, 2026-11-30:
/// "Autosaving is also good if you can make it work without pausing my
/// game"). `bytes` waits for them, so the window calls it on a thread.
pub trait Pending: Send {
    /// The state's bytes, waiting for the GPU if it has not finished.
    fn bytes(self: Box<Self>) -> Result<Vec<u8>, String>;
}

/// A state already in hand (a CPU world's).
pub struct Done(pub Vec<u8>);

impl Pending for Done {
    fn bytes(self: Box<Self>) -> Result<Vec<u8>, String> {
        Ok(self.0)
    }
}

pub trait World {
    /// Fine cells across and down.
    fn size(&self) -> (usize, usize);
    /// Fine cells a dish cell.
    fn scale(&self) -> f32;
    /// Ticks run.
    fn ticks(&self) -> u64;
    /// The world's whole state, between steps (save and resume A,
    /// `Game::save`). A world that can't be saved says so, and the window
    /// relands the planet instead.
    fn save_state(&mut self) -> Result<Vec<u8>, String> {
        Err("this world has no save".into())
    }
    /// `save_state` without waiting: the GPU world queues one copy of
    /// every buffer and hands back the copies to be read later, so a save
    /// costs the frame no read-back.
    fn save_later(&mut self) -> Result<Box<dyn Pending>, String> {
        Ok(Box::new(Done(self.save_state()?)))
    }
    /// Reads `save_state`'s bytes into this world, built for the same
    /// planet (`Game::from_save`).
    fn load_state(&mut self, bytes: &[u8]) -> Result<(), String> {
        let _ = bytes;
        Err("this world has no save".into())
    }
    /// One squad frame around `ticks` ticks (`squad::frame`).
    fn frame(&mut self, f: &Frame, ticks: u32) -> FrameOut;
    /// Starts frame `f` as `frame` does, without waiting for its results
    /// where the world can (the GPU world): then None, and `frame_finish`
    /// gives them. The default runs the frame at once.
    fn frame_start(&mut self, f: &Frame, ticks: u32) -> Option<FrameOut> {
        Some(self.frame(f, ticks))
    }
    /// The results of the frame `frame_start` left running, waiting for
    /// them if they are not in. Only called after a `frame_start` that
    /// returned None.
    fn frame_finish(&mut self) -> FrameOut {
        unreachable!("no frame running")
    }
    /// Whether `frame_finish` would return without waiting.
    fn frame_ready(&self) -> bool {
        true
    }
    /// The squads' energy shields (`shields.rs`, 12-03): whether one is
    /// up, the view's header words and the changed cell words (`rows`:
    /// each a run from a cell on). A world without them keeps no shield
    /// (the GPU engine's rule only: the owner's card, 11-17 19:21Z).
    fn set_shield(&mut self, _live: bool, _head: &[u32], _rows: &[(usize, &[u32])]) {}
    /// The walkers that pressed on each shield slot over the last frame.
    fn shield_presses(&self) -> [u32; super::shields::SLOTS] {
        [0; super::shields::SLOTS]
    }
    /// A wall from `a` to `b`, dish cells, `width` dish cells thick.
    fn build_wall(&mut self, a: (f32, f32), b: (f32, f32), width: f32);
    /// `build_wall` with each new cell's health `hp` (the player's walls,
    /// `Game::wall_full`); a world without wall health builds it plain.
    fn build_wall_hp(&mut self, a: (f32, f32), b: (f32, f32), width: f32, hp: f32) {
        let _ = hp;
        self.build_wall(a, b, width);
    }
    /// Harden the standing wall cells of the wall from `a` to `b` (`width`
    /// thick): each gains `add` health (`Game::harden`, a wall's upgrade
    /// since 2026-11-28). Rubble stays rubble. A world without wall health
    /// does nothing.
    fn harden_wall(&mut self, _a: (f32, f32), _b: (f32, f32), _width: f32, _add: f32) {}
    /// The wear on the wall from `a` to `b` (`width` thick) whose cells
    /// hold `full` health whole (repair, 2026-11-28): the health its
    /// standing cells have lost, its cells broken to rubble, and its wall
    /// cells in all (standing and rubble). A world
    /// without wall health has none.
    fn wall_wear_at(&self, _a: (f32, f32), _b: (f32, f32), _width: f32, _full: f32) -> (f32, u32, u32) {
        (0.0, 0, 0)
    }
    /// Mend that wall's standing cells toward `full`, `budget` health in
    /// all at most, the most worn first; the health given. Rubble is built
    /// again by `build_wall_hp`, not here.
    fn mend_wall(&mut self, _a: (f32, f32), _b: (f32, f32), _width: f32, _full: f32, _budget: f32) -> f32 {
        0.0
    }
    /// Walkers alive (not counting the dead).
    fn living(&self) -> usize;
    /// The mould's mass for the goals (the run's whole-game review, 11-15
    /// W30): `living` here, the enemy's living on the GPU world. Until
    /// 11-17 a condensed or thickened walker counted twice (`BigDish::mass`,
    /// deleted with condensing).
    fn mass(&self) -> usize {
        self.living()
    }
    /// The player's own mould's living walkers (`own_mould`'s garden, on
    /// either engine); 0 where the player has none. The campaign's
    /// `goal outgrow` reads it (mission 8).
    fn own_living(&self) -> usize {
        0
    }
    /// Soldier `k`'s gardener's task (`own_mould::Task`) where the player
    /// has a mould of their own; elsewhere nothing. The campaign's own-mould
    /// plans give it (`plans::sow`).
    fn set_task(&mut self, _k: usize, _t: crate::mould::own_mould::Task) {}
    /// Each tree's trunk and crown radius, fine cells (`BigDish::trunks`;
    /// the trees thread, 2026-12-04): fixed for the game, as a charred
    /// snag's trunk still stands. None where the world has no trees.
    fn trees(&self) -> Vec<((f32, f32), f32)> {
        Vec::new()
    }
    /// Which of `trees` have lost their leaves (burning or burnt), in the
    /// same order; empty when none has. A canopy hides only while leafy
    /// (`Game::under_canopy`).
    fn trees_bare(&self) -> Vec<bool> {
        Vec::new()
    }
    /// Clear the trees a building stands over (`BigDish::clear_trees`;
    /// fine cells, as `trees`): how many went. None where the world has no trees.
    fn clear_trees(&mut self, _a: (f32, f32), _b: (f32, f32), _reach: f32) -> usize {
        0
    }
    /// Each crystal's centre (fine cells) and charge left.
    fn crystals(&self) -> Vec<((f32, f32), f32)>;
    /// Crystal `c`'s radius, fine cells.
    fn crystal_r(&self, c: usize) -> f32;
    /// Where the squad lands, fine cells, if the world places it (a map,
    /// `BigDish::with_map`); else the game puts the larder on the crystal
    /// farthest from the mould's home (`far_crystal`).
    fn landing(&self) -> Option<(f32, f32)> {
        None
    }
    /// The land's height a fine cell (`BigDish::elev`: 0-65535 for 0 to
    /// `look::ELEV_FULL` fine cells), row by row; empty on level ground
    /// (designed maps, the range box), which `hills.rs` reads as flat.
    fn elev(&self) -> &[u16] {
        &[]
    }
    /// A scarp's face a fine cell (`BigDish::face`), row by row; empty with
    /// none. A line of fire goes down one (`squad::falls`).
    fn faces(&self) -> &[bool] {
        &[]
    }
    /// Open ground a soldier can stand on (agar: not rock, wall or rim, and
    /// not deep water, `big::SOIL_DEEP`). Buildings go only here too.
    fn open(&self, x: f32, y: f32) -> bool;
    /// `open` at every cell's middle, row by row: the grid a walking map
    /// is built on (`Game::standable_cells`). A world that holds its cells
    /// reads them straight (7.6 ms through `open` at 6x a planet's area,
    /// 2026-11-14).
    fn open_cells(&self) -> Vec<bool> {
        let (w, h) = self.size();
        (0..w * h).map(|i| self.open((i % w) as f32 + 0.5, (i / w) as f32 + 0.5)).collect()
    }
    /// Ground a shot flies over: open ground and deep water (shots fly over
    /// water; only rock, a wall or the rim stops them). The default is
    /// `open`, for a world with no deep water.
    fn clear(&self, x: f32, y: f32) -> bool {
        self.open(x, y)
    }
    /// Cell `i` (row by row) is a built wall's, standing or worn to rubble
    /// (`BigDish::wall`), not rock: what a door's footprint marks
    /// (`Game::mark_doors`). No default, so a world that wraps another
    /// can't forget to pass it on and leave its doors shut.
    fn wall_cell(&self, i: usize) -> bool;
    /// **The walls' wear so far** (2026-11-28, for the sound of a wall
    /// being eaten): the bites the slime has taken out of built walls and
    /// the wall cells worn to rubble, both running totals since the world
    /// was made. A world without walls reads (0, 0).
    fn wall_wear(&self) -> (u64, usize) {
        (0, 0)
    }
    /// The mould's core is taken: no more births.
    fn stop_births(&mut self);
    /// The mould's upkeep a fine step (`BigParams::upkeep`; 0 with growth
    /// off), and setting it: the broken mould (`Rules::broken`) starves its
    /// stragglers by raising it, and gives it back when the mould recovers.
    fn upkeep(&self) -> f32;
    fn set_upkeep(&mut self, up: f32);
    /// How far a scared walker sees a unit to charge (`BigParams::panic_r`,
    /// dish cells): the game keeps it past the gun's range
    /// (`Rules::panic_margin`). A world with no panic ignores it.
    fn set_panic_r(&mut self, _r: f32) {}
    /// How much faster than its pace a surge lunges
    /// (`BigParams::surge_haste`), and setting it: a cornered slime
    /// lunges harder (`Rules::late_haste`). A world with no surge reads 0
    /// and ignores the set.
    fn surge_haste(&self) -> f32 {
        0.0
    }
    fn set_surge_haste(&mut self, _h: f32) {}
    /// The surges' switch and longest wait, fine steps
    /// (`BigParams::surge_every`; 0 off, or a world with no surge).
    fn surge_every(&self) -> u32 {
        0
    }
    /// The step the game's last surge began on (`BigParams::surge_at`):
    /// the game times the surges by what the slime eats (`Rules::surge_food`).
    /// A world with no surge ignores it.
    fn set_surge_at(&mut self, _at: u32) {}
    /// A raid (`BigParams::raid_at`): from step `at` the walkers within
    /// `r` dish cells of `to` (fine cells) whose draw is under `share` run
    /// for it; `at` 0 is none. A world with no raids ignores it.
    /// `field` is its walking distance (`big::raid_field_for` on
    /// `raid_ground`), empty to steer straight.
    fn set_raid(&mut self, _at: u32, _to: (f32, f32), _r: f32, _share: f32, _field: Vec<u32>) {}
    /// Every sleeping walker wakes (the last stand's, 2026-11-24: a
    /// dormant walker neither senses nor moves, so a last stand on the
    /// Dozer's sleeping body sent only its waking part), bar any the
    /// squad's gas holds. GPU only (new slime rules are built on the GPU
    /// engine alone); a world without it leaves its sleepers asleep.
    fn rouse(&mut self) {}
    /// The units' walking distance (`big::BigDish::units_field`, S1;
    /// `big::units_field_for` on `raid_ground`), which charging walkers
    /// descend from the next step; empty to steer straight. A world with
    /// no slime of this kind ignores it.
    fn set_units_field(&mut self, _field: Vec<u32>) {}
    /// **The far smell** (`BigParams::far_smell`, the simulation-use
    /// plan's S2, 2026-11-17): whether the slime reads one, so the game
    /// builds its field (`Game::time_food_paths`).
    fn far_smell(&self) -> bool {
        false
    }
    /// The far smell's sources: the untouched crystals' centres (fine
    /// cells, x | y << 16; `BigDish::fresh_crystals`).
    fn fresh_crystals(&self) -> Vec<u32> {
        Vec::new()
    }
    /// Sets the far smell's field (`BigDish::food_field`): each block's
    /// walking distance to the nearest untouched crystal.
    fn set_food_field(&mut self, _field: Vec<u32>) {}
    /// Sets the far smell's field with each block's source: the crystal
    /// its distance runs to + 1, 0 for a source that is no crystal (a
    /// pump, a soldier) or none (2026-12-04, `Game::time_food_paths`), so
    /// the GPU leans each walker by that crystal's gain (`set_far_gain`).
    /// A world without the gain sets the field alone.
    fn set_far_field(&mut self, field: Vec<u32>, _src: Vec<u8>) {
        self.set_food_field(field)
    }
    /// **The lure's field** (`gpu::Settings::lure_pull`, 2026-11-18, the
    /// Enemy lane): whether the slime reads one, so the game builds it
    /// (`Game::time_lure_paths`). A rule of the GPU engine only (the
    /// owner's card, 11-17 19:21Z: no new CPU twin), so the CPU world
    /// keeps these defaults and a lure there is its scent alone.
    fn lure_pull(&self) -> bool {
        false
    }
    /// Sets the lure's field: each block's walking distance to the
    /// nearest lure within its reach (`u32::MAX` past it), or empty for
    /// none.
    fn set_lure_field(&mut self, _field: Vec<u32>) {}
    /// **The hunt** (2026-11-26, the Lab; `Game::time_hunt`): whether the
    /// slime follows the squad's trail, so the game builds one. A rule of
    /// the GPU engine only, as the lure's field is.
    fn hunt_pull(&self) -> bool {
        false
    }
    /// Sets the hunt's trail: each block's walking distance to the squad's
    /// recent places, each place's age added (`u32::MAX` past its reach),
    /// or empty for none.
    fn set_hunt_field(&mut self, _field: Vec<u32>) {}
    /// **The fort** (2026-11-18, the Enemy lane): whether the slime sets
    /// on a mask the game gives it, so the game builds one
    /// (`Game::time_fort`). A rule of the GPU engine only, as the lure's
    /// field is, so the CPU world keeps these defaults.
    fn forts(&self) -> bool {
        false
    }
    /// Sets the fort's mask: a word a `big::RAID_BLOCK` block, row by row,
    /// not 0 where a walker sets with no scar; empty for none.
    fn set_fort(&mut self, _mask: Vec<u32>) {}
    /// **Lumps** (held bodies, `BigParams::lumps`, the mini-boss thread
    /// 2026-11-16): forms lump `b` of the ordinary walkers within `r` dish
    /// cells of `at` (fine cells), or releases it (None). A world with no
    /// lumps ignores it.
    fn form_lump(&mut self, _b: usize, _at: Option<((f32, f32), f32)>) {}
    /// Lump `b` takes in the slime round (`c`, `r`) in no lump, its own
    /// members kept as they are (`big::BigDish::grow_lump`).
    fn grow_lump(&mut self, _b: usize, _at: ((f32, f32), f32)) {}
    /// `grow_lump`, taking in at most `room` walkers (which ones, where
    /// more than that stand in reach, is the engine's order). GPU only:
    /// a world without it grows as `grow_lump` does.
    fn grow_lump_most(&mut self, b: usize, at: ((f32, f32), f32), _room: u32) {
        self.grow_lump(b, at)
    }
    /// Lump `b`'s steering (`big::Lump`) from the next step.
    fn set_lump(&mut self, _b: usize, _l: crate::mould::big::Lump) {}
    /// Each lump's centre (fine cells) and members as the last step began
    /// (None for none; always None in a world with no lumps).
    fn lumps(&self) -> [Option<(f32, f32, u32)>; crate::mould::big::LUMPS] {
        [None; crate::mould::big::LUMPS]
    }
    /// **Sowing** (2026-11-20, `fruit.rs`): every walker within `r` dish
    /// cells of `at` (fine cells) leaves as a spore thrown straight out for
    /// `steps` steps, which homes on food and lands as living slime
    /// (`gpu::Engine::sow_pass`). A world that cannot (`can_sow` false: the
    /// CPU engine, which takes no new slime rules) ignores it.
    fn sow(&mut self, _at: (f32, f32), _r: f32, _steps: u16) {}
    /// How far a sown spore flies a step (fine cells; 0 where `sow` does
    /// nothing), so a burst can be held short of the squad.
    fn spore_flight(&self) -> f32 {
        0.0
    }
    /// **A nest buds** (Endless, 2026-12-01, the Endless thread's ask: a
    /// sealed nest the slime has left grows new slime on its own): up to
    /// `n` empty walker slots wake as ordinary walkers in cells within `r`
    /// dish cells of `at` (fine cells) where a child could land, on half
    /// `birth_at`. Fewer land where the cells are full. The pace (how many,
    /// how often, only while a nest is bare) is the caller's. A world that
    /// cannot (the CPU engine, which takes no new slime rules) ignores it.
    fn spawn_at(&mut self, _at: (f32, f32), _r: f32, _n: u32) {}
    /// The charge the slime has eaten in all without emptying a crystal
    /// (the GPU's `crystal_keep`, 2026-11-21); 0 where eating empties
    /// crystals, as the charge they lose says what was eaten.
    fn slime_ate(&self) -> f64 {
        0.0
    }
    /// Crystal cells with charge left and a walker on them (the slime's
    /// birth ceiling, `Game::time_ceiling`); 0 where not counted.
    fn crystal_covered(&self) -> usize {
        self.crystal_covered_each().iter().sum()
    }
    /// The same, crystal by crystal (empty where not counted).
    fn crystal_covered_each(&self) -> Vec<usize> {
        Vec::new()
    }
    /// Each crystal's cells, full or not (empty where not counted).
    fn crystal_cells_each(&self) -> Vec<usize> {
        Vec::new()
    }
    /// The slots the slime can fill (0 unknown).
    fn slots(&self) -> usize {
        0
    }
    /// No walker is born while the slime holds `n` or more (0 none); a
    /// world without it ignores it.
    fn set_ceiling(&mut self, _n: u32) {}
    /// Kills stick (2026-12-06, `Rules::kills_stick`): at most `n` more
    /// walkers born until it is set again, a game second on, whatever dies
    /// meanwhile (`None` off: births stop only at the ceiling). A world
    /// without it ignores it.
    fn set_birth_allowance(&mut self, _n: Option<u32>) {}
    /// The budding allowance (2026-12-08, `Rules::bud_allowance`): each
    /// walker earns `rate` births a second where it stands, which fade in
    /// `life` seconds unless spent; a parent buds only where some is left
    /// (0 off). A world without it ignores it.
    fn set_allowance(&mut self, _rate: f32, _life: f32) {}
    /// The biting front (2026-12-09, `Rules::front`): the muster's time
    /// constant in seconds (0 off). Whether this world can play it: one
    /// that cannot (the CPU engine) keeps the raid timer.
    fn set_front(&mut self, _tau: f32) {}
    /// The holders' go line as a share of the tier's own
    /// (`Settings::mass_go`), for the cornered slime
    /// (`Rules::front_corner_mass`).
    fn set_front_mass(&mut self, _share: f32) {}
    fn can_front(&self) -> bool {
        false
    }
    /// The front's walkers at the last frame (`FrontNow`); None where the
    /// world has none.
    fn front_now(&self) -> Option<FrontNow> {
        None
    }
    /// Self-adjusting food springs (12-01, `Settings::spring_auto`): the
    /// factor K (0 off, the counted ceiling), and setting the spring and the
    /// least `crystal_eat` the game works out at landing; a world without
    /// springs (the CPU engine) ignores them and keeps the counted ceiling.
    fn spring_auto(&self) -> f32 {
        0.0
    }
    fn set_spring(&mut self, _spring: f32, _eat: f32) {}
    /// The slime stops eating (the origin's die-back, `origin.rs`); a
    /// world without it ignores it.
    fn set_starve(&mut self, _on: bool) {}
    /// A planet twist (`twist.rs`): the slime's step times `step`, and
    /// every step pushed `wind` (x, y) times its own step. GPU only: a
    /// world without it ignores it.
    fn set_twist(&mut self, _step: f32, _wind: (f32, f32)) {}
    /// The slime's levels (`levels.rs`): crystal c's level `levels[c]`.
    /// GPU only: a world without them ignores it.
    fn set_levels(&mut self, _levels: &[u32]) {}
    /// Which crystals the slime holds (`Ceiling::holding`, each second):
    /// a crystal it does not hold lays its full scent and draws specks,
    /// one it holds is faint (2026-12-01, the behaviour plan's part two). GPU only: a
    /// world without it keeps its `reached` latch.
    fn set_held(&mut self, _held: &[bool]) {}
    /// Each crystal's far smell gain, 0 to 1 (`ceiling::far_gain`, each
    /// second, 2026-12-04): one the slime lost lately leans no walker and
    /// draws no specks while it is 0, then pulls more as it ramps up. GPU
    /// only (no new CPU twin): a world without it smells every crystal in
    /// full.
    fn set_far_gain(&mut self, _gain: &[f32]) {}
    /// **Dread** (2026-12-05; GPU only): what the squad's kills leave on
    /// the ground fades over `life` seconds (0 off), and no child is born
    /// where it is over `salt` (0 off). `Settings::dread`, `dread_salt`.
    fn set_dread(&mut self, _life: f32, _salt: f32) {}
    /// Burns heal in stages (`Rules::flora_regrow`; `Engine::set_flora`);
    /// a world without plants on the GPU does nothing.
    fn set_flora(&mut self, _regrow: f32) {}
    /// The dread on each crystal's cells, the dead the squad left there
    /// and fading (`Pile::dread`); empty where the world has none.
    fn crystal_dread_each(&self) -> Vec<f32> {
        Vec::new()
    }
    /// Empties crystal `c` at once, as a squad that drained it (a film's
    /// tool, headless `LARDER_DRAIN=T`, 11-21); a world without it does
    /// nothing.
    fn empty_crystal(&mut self, _c: usize) {}
    /// Whether `sow` does anything, so a world that cannot never fruits.
    fn can_sow(&self) -> bool {
        false
    }
    /// **The wave's field** (2026-11-20, `Game::time_waves`): each block's
    /// walking distance to the nearest of the wave's points (`u32::MAX`
    /// past its reach), or empty for none, and the pull a calm walker
    /// leans down it with (`gpu::Engine::write_wave_field`). A rule of the
    /// GPU engine only, as the lure's field is.
    fn set_wave_field(&mut self, _field: Vec<u32>, _pull: f32) {}
    /// Whether `set_wave_field` does anything, so a world that cannot
    /// never sends a wave.
    fn can_wave(&self) -> bool {
        false
    }
    /// **The heartbeat** (2026-11-20, `Game::time_heart`): where it beats
    /// from (fine cells; None off), a calm walker's lean, the steps a beat
    /// and its wavelength in fine cells (`gpu::Engine::heart`). A rule of
    /// the GPU engine only.
    fn set_heart(&mut self, _at: Option<(f32, f32)>, _lean: f32, _period: u32, _len: u32) {}
    /// **Condensed strikers** (2026-11-20, `Game::time_strikers`): a
    /// condensed walker's haste as it charges (None off; `gpu::Engine::
    /// strikers`). A rule of the GPU engine only.
    fn set_strikers(&mut self, _haste: Option<f32>) {}
    /// Condenses the edge facing the squad at once (engine.wgsl's
    /// `condense`): each ordinary walker within `reach` (fine cells) of a
    /// soldier tries with chance `share`, and the first in each block takes
    /// in up to `most` of the rest. The condensed walkers living before it
    /// ran, what they held, the walkers taken in, and the walkers in the
    /// band (within reach and able to try); None for a world that cannot
    /// (the CPU engine), or with the strikers off.
    fn condense(&mut self, _reach: f32, _share: f32, _most: u32) -> Option<(u32, u32, u32, u32)> {
        None
    }
    /// The ground a raid walks (the slime's agar, `w` x `h` fine cells),
    /// copied so the game can build the raid's way round walls off the
    /// frame; None for a world with no raids.
    fn raid_ground(&self) -> Option<(Vec<bool>, usize, usize)> {
        None
    }
    /// A full pile's scent a step, which a soldier's smell is a share of.
    fn food_deposit(&self) -> f32;
    /// Fine steps a tick (`BigParams::substeps`), for rules timed in
    /// fine-step fields (`Rules::crater`).
    fn fine_steps(&self) -> u32;
    /// A walker's step in fine cells a fine step (`BigParams::step`): a
    /// flung or pushed walker flies `fling_speed` of them a fine step, so a
    /// push that must stop short (`Card::Pull`) sets its length by it.
    fn walker_step(&self) -> f32 {
        1.0
    }
    fn hash(&self) -> u64;
    /// Set walkers a fine cell (`BigDish::set_cells`, E2b), row by row;
    /// None while setting is off.
    fn set_cells(&self) -> Option<Vec<u32>> {
        None
    }
    /// Walkers on each `bin` x `bin` square of fine cells, row by row (the
    /// tube a player sees on screen, coarsened), for the player AI's eyes
    /// (`larder_world_ai::View`). None where the world can't give it
    /// cheaply: the GPU world needs an occupancy read-back first.
    fn mould_grid(&self, _bin: usize) -> Option<Vec<u32>> {
        None
    }
    /// `mould_grid`, but only from what the world already holds: the play
    /// log's coarse slime map every 10 s (2026-11-30). A world whose grid
    /// is a CPU sum gives it; the GPU world gives the grid its frame
    /// readout last summed, coarsened, and None rather than read back
    /// (Engine, 11-30: a stall costs most at the owner's 4K).
    fn mould_grid_held(&self, bin: usize) -> Option<Vec<u32>> {
        self.mould_grid(bin)
    }
    /// The slime's births and deaths so far and its specks out and parents
    /// ready now (`SlimeLife`), for the play log (2026-11-30). None where
    /// the world doesn't count them (the CPU world).
    fn slime_life(&self) -> Option<SlimeLife> {
        None
    }
    /// Whether the germ has been loose on this planet (a burst carried it),
    /// so the slime's hunger may be the squad's doing (`check_broken`).
    /// False where the world has no germ count (the CPU world).
    fn germ_loose(&self) -> bool {
        false
    }
    /// Whether the slime has ever reached each crystal (laid tube on it,
    /// which turns its smell down to `fed_scent`), for the play log
    /// (2026-11-30); empty where the world doesn't say.
    fn crystals_reached(&self) -> Vec<bool> {
        Vec::new()
    }
    /// For each point (fine cells), the gassed sleeping walkers within `r`
    /// (`BigDish::gassed_near`), which don't bite; 0 where the world has
    /// no sleep gas (the GPU world, so far).
    fn calm(&self, at: &[(f32, f32)], _r: f32) -> Vec<u32> {
        vec![0; at.len()]
    }
    /// The sleep gas cloud at each point of the last `calm`, in levels that
    /// put the slime to sleep (1 is `gas_sleep`); empty where the world
    /// reads none (2026-11-18, `Rules::doze`; GPU only).
    fn clouds(&self) -> Vec<f32> {
        Vec::new()
    }
    /// The player's own mould (`own_mould::Garden`): the soldiers' tasks,
    /// once a frame before the frame's `ticks`, with the bank they may
    /// spend; returns the food spent. Worlds with no player mould do
    /// nothing.
    fn tend(&mut self, _soldiers: &[Soldier], _bank: f32, _ticks: u32) -> f32 {
        0.0
    }
    /// A squad toolkit burst (`squad::Burst`), now, between frames: the
    /// kill, clear, alarm and crater on every world; gas and germ only
    /// where `has_gas` and `has_germ` say so (a world without them leaves
    /// those parts out, and the toolkit doesn't sell them there).
    fn burst(&mut self, b: &squad::Burst, k: &squad::BurstRules) -> squad::BurstOut;
    /// Several bursts in their order, each as `burst`, with their counts
    /// (2026-11-16, the gun-card plan's read-back batching): the GPU world
    /// waits on one read-back for the whole batch where `burst` waited on
    /// up to three a burst (the kill, the fling and the gas counts), so a
    /// volley of payloads stalls the frame once.
    fn bursts(&mut self, list: &[(squad::Burst, squad::BurstRules)]) -> Vec<squad::BurstOut> {
        list.iter().map(|(b, k)| self.burst(b, k)).collect()
    }
    /// Walkers fire killed since the last call that no `burst` counted:
    /// the plants' fire on every world, and on a GPU world the
    /// `Burst::burn` bursts too (counted here in one read-back; a CPU world
    /// counts a burn in its `burst`). `Game::finish_step` asks once a
    /// frame, so the plants' kills count in every game (bug check 11-15).
    fn burned(&mut self) -> u32 {
        0
    }
    /// Treads the plants in each `(x, y, r, to)` disc (dish cells) down to
    /// `to`, keeping their kind: the firebreak still soldiers make
    /// (`Game::trample`, 11-24). A world without it (the CPU's: new slime
    /// and plant rules are GPU only, 11-17) does nothing.
    fn trample(&mut self, _discs: &[(f32, f32, f32, f32)]) {}
    /// The discs (`x, y, r`, dish cells) of the blasts, burns and craters
    /// laid since the last call (`Burst::kill`, `burn`, `crater`), for a
    /// buried mini-boss shaken up by them (`Game::shaken`, 12-25). A world
    /// that doesn't keep them (the CPU's: new slime rules are GPU only)
    /// gives none.
    fn take_hits(&mut self) -> Vec<(f32, f32, f32)> {
        Vec::new()
    }
    /// Whether `burst`'s gas and germ parts work on this world.
    fn has_gas(&self) -> bool {
        false
    }
    fn has_germ(&self) -> bool {
        false
    }
    /// Walkers holding a cell within `r` fine cells of `at` (fine cells),
    /// for a mine's trigger. The default sums the mould grid's squares of
    /// one dish cell whose centre is in reach (the GPU world's, from the
    /// frame's readout); 0 with no grid.
    fn walkers_in(&self, at: (f32, f32), r: f32) -> u32 {
        let bin = (self.scale() as usize).max(1);
        let Some(g) = self.mould_grid_ref(bin) else { return 0 };
        let (w, _) = self.size();
        let gw = w.div_ceil(bin);
        if gw == 0 {
            return 0;
        }
        let b = bin as f32;
        let hit = |i: usize| ((((i % gw) as f32 + 0.5) * b - at.0).hypot((((i / gw) as f32 + 0.5) * b) - at.1)) <= r;
        // Only the squares round the disc are tested (2026-11-30, the
        // bot's speed: it cloned and tested the whole grid, 0.7-1.9 ms a
        // call). A square a whole `bin` past the disc's box is out by far
        // more than rounding, so the sum is the full scan's.
        let rows = g.len().div_ceil(gw);
        let span = |c: f32, n: usize| -> (usize, usize) {
            if !(c.is_finite() && r.is_finite()) {
                return (0, n);
            }
            let (lo, hi) = ((f64::from(c) - f64::from(r)) / f64::from(b) - 1.5, (f64::from(c) + f64::from(r)) / f64::from(b) + 1.5);
            (lo.floor().clamp(0.0, n as f64) as usize, (hi.ceil() + 1.0).clamp(0.0, n as f64) as usize)
        };
        let ((x0, x1), (y0, y1)) = (span(at.0, gw), span(at.1, rows));
        let mut sum = 0u32;
        for y in y0..y1 {
            for i in (y * gw + x0)..(y * gw + x1).min(g.len()) {
                if hit(i) {
                    sum += g[i];
                }
            }
        }
        sum
    }
    /// `mould_grid`, borrowed where the world holds it already of `bin`
    /// (`walkers_in` reads it in place); the default is `mould_grid`'s copy.
    fn mould_grid_ref(&self, bin: usize) -> Option<std::borrow::Cow<'_, [u32]>> {
        self.mould_grid(bin).map(std::borrow::Cow::Owned)
    }
}

impl World for BigDish {
    fn save_state(&mut self) -> Result<Vec<u8>, String> {
        bincode::serialize(self).map_err(|e| format!("save: {e}"))
    }

    fn load_state(&mut self, bytes: &[u8]) -> Result<(), String> {
        *self = bincode::deserialize(bytes).map_err(|e| format!("load: {e}"))?;
        Ok(())
    }

    fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }

    fn scale(&self) -> f32 {
        self.p.scale as f32
    }

    fn ticks(&self) -> u64 {
        self.ticks
    }

    fn frame(&mut self, f: &Frame, ticks: u32) -> FrameOut {
        squad::frame(self, f, ticks)
    }

    fn build_wall(&mut self, a: (f32, f32), b: (f32, f32), width: f32) {
        BigDish::build_wall(self, a.0, a.1, b.0, b.1, width);
    }

    fn build_wall_hp(&mut self, a: (f32, f32), b: (f32, f32), width: f32, hp: f32) {
        BigDish::build_wall_hp(self, a.0, a.1, b.0, b.1, width, hp);
    }

    fn harden_wall(&mut self, a: (f32, f32), b: (f32, f32), width: f32, add: f32) {
        BigDish::harden_wall(self, a.0, a.1, b.0, b.1, width, add);
    }

    fn wall_wear_at(&self, a: (f32, f32), b: (f32, f32), width: f32, full: f32) -> (f32, u32, u32) {
        if self.wall_health.is_empty() {
            return (0.0, 0, 0);
        }
        let cells = wall_footprint(self.p.scale as f32, (self.w, self.h), a, b, width);
        wear_of(&cells, |i| self.wall[i], |i| self.agar[i], |i| self.wall_health[i], full)
    }

    fn mend_wall(&mut self, a: (f32, f32), b: (f32, f32), width: f32, full: f32, budget: f32) -> f32 {
        if self.wall_health.is_empty() {
            return 0.0;
        }
        let cells = wall_footprint(self.p.scale as f32, (self.w, self.h), a, b, width);
        let (wall, agar) = (&self.wall, &self.agar);
        mend_cells(&cells, |i| wall[i] && !agar[i], &mut self.wall_health, |i| i, full, budget)
    }

    fn living(&self) -> usize {
        let c = self.life_counts();
        c.iter().sum::<usize>() - c[LIFE_DEAD as usize]
    }

    fn trees(&self) -> Vec<((f32, f32), f32)> {
        self.trunks()
    }

    fn clear_trees(&mut self, a: (f32, f32), b: (f32, f32), reach: f32) -> usize {
        BigDish::clear_trees(self, a, b, reach).len()
    }

    /// The CPU never burns a tree nor lets the slime eat one (the GPU's
    /// `treeburn` alone), so this is the start's: the planet's snags.
    fn trees_bare(&self) -> Vec<bool> {
        let cells = self.tree_cells();
        let bare: Vec<bool> = cells.iter().map(|&i| crate::mould::big::tree_bare(self.tree[i as usize])).collect();
        if bare.iter().any(|&b| b) {
            bare
        } else {
            Vec::new()
        }
    }

    fn crystals(&self) -> Vec<((f32, f32), f32)> {
        let s = self.p.scale as f32;
        self.piles.iter().enumerate().map(|(p, &(x, y))| ((x * s, y * s), self.pile_charge.get(p).copied().unwrap_or(0.0))).collect()
    }

    fn crystal_r(&self, c: usize) -> f32 {
        self.pile_rs[c] * self.p.scale as f32
    }

    fn landing(&self) -> Option<(f32, f32)> {
        let s = self.p.scale as f32;
        self.landing.map(|(x, y)| (x * s, y * s))
    }

    fn elev(&self) -> &[u16] {
        &self.elev
    }

    fn faces(&self) -> &[bool] {
        &self.face
    }

    fn open(&self, x: f32, y: f32) -> bool {
        self.cell_at(x, y).is_some_and(|i| self.agar[i] && !self.deep(i))
    }

    fn open_cells(&self) -> Vec<bool> {
        (0..self.w * self.h).map(|i| self.agar[i] && !self.deep(i)).collect()
    }

    fn clear(&self, x: f32, y: f32) -> bool {
        self.cell_at(x, y).is_some_and(|i| self.agar[i])
    }

    fn wall_cell(&self, i: usize) -> bool {
        self.wall.get(i).copied().unwrap_or(false)
    }

    fn wall_wear(&self) -> (u64, usize) {
        (self.wall_hits, self.broken)
    }

    fn stop_births(&mut self) {
        self.p.birth_energy = f32::INFINITY;
    }

    /// Walkers the plants' fire killed since the last call (a burst's own
    /// kills are counted in `burst`).
    fn burned(&mut self) -> u32 {
        let n = self.fire_killed - self.fire_told;
        self.fire_told = self.fire_killed;
        n as u32
    }

    fn upkeep(&self) -> f32 {
        self.p.upkeep
    }

    fn set_upkeep(&mut self, up: f32) {
        self.p.upkeep = up;
    }

    fn set_panic_r(&mut self, r: f32) {
        self.p.panic_r = r;
    }

    fn surge_haste(&self) -> f32 {
        self.p.surge_haste
    }

    fn set_surge_haste(&mut self, h: f32) {
        self.p.surge_haste = h;
    }

    fn surge_every(&self) -> u32 {
        self.p.surge_every
    }

    fn set_surge_at(&mut self, at: u32) {
        self.p.surge_at = at;
    }

    fn set_raid(&mut self, at: u32, to: (f32, f32), r: f32, share: f32, field: Vec<u32>) {
        self.p.raid_at = at;
        self.p.raid_to = raid_cell(to, (self.w, self.h));
        self.p.raid_r = r;
        self.p.raid_share = share;
        self.raid_field = field;
    }

    fn raid_ground(&self) -> Option<(Vec<bool>, usize, usize)> {
        Some((self.agar.clone(), self.w, self.h))
    }

    fn set_units_field(&mut self, field: Vec<u32>) {
        self.units_field = field;
    }

    fn far_smell(&self) -> bool {
        self.p.far_smell > 0.0
    }

    fn fresh_crystals(&self) -> Vec<u32> {
        BigDish::fresh_crystals(self)
    }

    fn set_food_field(&mut self, field: Vec<u32>) {
        self.food_field = field;
    }

    fn form_lump(&mut self, b: usize, at: Option<((f32, f32), f32)>) {
        let sc = self.p.scale as f32;
        BigDish::form_lump(self, b, at.map(|(c, r)| lump_reach(c, r * sc, (self.w, self.h))));
    }

    fn grow_lump(&mut self, b: usize, (c, r): ((f32, f32), f32)) {
        let sc = self.p.scale as f32;
        BigDish::grow_lump(self, b, lump_reach(c, r * sc, (self.w, self.h)));
    }

    fn set_lump(&mut self, b: usize, l: crate::mould::big::Lump) {
        self.p.lumps[b] = l;
    }

    fn lumps(&self) -> [Option<(f32, f32, u32)>; crate::mould::big::LUMPS] {
        std::array::from_fn(|b| self.lump_centre(b))
    }

    fn food_deposit(&self) -> f32 {
        self.p.food_deposit
    }

    fn fine_steps(&self) -> u32 {
        self.p.substeps as u32
    }

    fn walker_step(&self) -> f32 {
        self.p.step
    }

    fn set_cells(&self) -> Option<Vec<u32>> {
        (self.p.set_scar > 0.0 && !self.set_cells.is_empty() && !self.scar.is_empty()).then(|| self.set_cells.clone())
    }

    fn hash(&self) -> u64 {
        BigDish::hash(self)
    }

    fn calm(&self, at: &[(f32, f32)], r: f32) -> Vec<u32> {
        self.gassed_near(at, r)
    }

    fn burst(&mut self, b: &squad::Burst, k: &squad::BurstRules) -> squad::BurstOut {
        squad::burst(self, b, k)
    }

    fn has_gas(&self) -> bool {
        true
    }

    fn has_germ(&self) -> bool {
        true
    }

    /// Exact: the cells within `r` (the mine count `Kit::frame` used
    /// before the toolkit ran on both worlds).
    fn walkers_in(&self, at: (f32, f32), r: f32) -> u32 {
        let occ = self.occupancy();
        let n = r.ceil() as i64;
        let mut c = 0u32;
        for dy in -n..=n {
            for dx in -n..=n {
                if ((dx * dx + dy * dy) as f32) > r * r {
                    continue;
                }
                let (cx, cy) = (at.0 as i64 + dx, at.1 as i64 + dy);
                if cx < 0 || cy < 0 || cx as usize >= self.w || cy as usize >= self.h {
                    continue;
                }
                c += occ[cy as usize * self.w + cx as usize] as u32;
            }
        }
        c
    }

    fn mould_grid(&self, bin: usize) -> Option<Vec<u32>> {
        let (gw, gh) = (self.w.div_ceil(bin), self.h.div_ceil(bin));
        let mut out = vec![0u32; gw * gh];
        for (i, &n) in self.occupancy().iter().enumerate() {
            if n > 0 {
                out[(i / self.w / bin) * gw + (i % self.w) / bin] += n as u32;
            }
        }
        Some(out)
    }
}

/// **The race world** on the CPU (owner, 14:54Z: the mould starts in one
/// spot and must expand, with food for a long game; an idle player should
/// lose to a strengthening mould): the W1b world's rect, 23 crystals that
/// run dry at charge 512 a cell, rock and wet ground, and W0's growth from a
/// blob of `walkers` on the home crystal, with room for ten times as many.
/// `scale` 2 is the 512 x 320 world, 1 a 256 x 160 one for tests.
pub fn race_world(seed: u64, scale: usize, walkers: usize) -> BigDish {
    BigDish::new(race_params(seed, scale, walkers))
}

/// The mould's turn from fresh gunfire, an opt-in (`flee=W` in the census
/// and the hole test), not the race world's default. With the alarm field on
/// (`alarm_keep` 0.98, the Swarmer's) and read at weight -1, the alarm each
/// hit lays (`squad::SHOT_ALARM`, out to twice the strike's radius) is
/// ground the mould backs away from while it is fresh. It answers the
/// owner's 04:39Z bar ("A group of soldiers shooting the slime should start
/// carving out a bigger and bigger hole that doesn't refill while being
/// shot at") in the hole test (`examples/larderhole.rs`, 16 seeds): 102
/// dish cells after 20 s of four soldiers' fire against 29 without it. It
/// was the default for a few hours on 2026-11-12 and failed the census gate
/// (race seeds 5-20, free shots): random wiped the mould on 12 of 16 seeds
/// (2 without it) and beat farm, wall and rush 13-3, because random's
/// Attack orders hold the core once the mould no longer overruns soldiers
/// there, and a mould without births starves; the first touch on a squad
/// came later too (farm +36 s median). `Reports/dead-ends.md` has the
/// condition: a flee that holds the core (or the mould's own crystals)
/// could pass.
pub const FLEE_KEEP: f32 = 0.98;
pub const FLEE_WEIGHT: f32 = -1.0;

pub fn race_params(seed: u64, scale: usize, walkers: usize) -> BigParams {
    BigParams {
        scale,
        substeps: scale,
        walkers,
        capacity: walkers * 10,
        scent_offset: 18.0 * scale as f32,
        scent_coarse: false,
        piles: 23,
        rect: true,
        crystal_charge: 512.0,
        crystal_eat: 0.005,
        terrain_rock: 0.2,
        terrain_wet: 0.2,
        upkeep: 0.001,
        // The shot's crater as a cone (the owner's pick of three blind
        // looks, 2026-11-12 14:41Z, "I think 3 is best"): a hit bites
        // fully at its middle and less toward its rim (`scorch_cone`,
        // `scorch_full` 150), and the bite holds no trail (`scorch_keep`
        // 0), so the hole has a soft shadow where the flat disc drew a dark
        // rim. On the 8-seed hole test it played as the flat disc did (hole
        // 54 dish cells at 20 s against 60, 2 larger, 5 smaller, p 0.45).
        // The toolkit's blasts keep their flat disc but share keep and
        // full.
        scorch_cone: true,
        scorch_full: 150,
        // Each start an organic outline, not a disc (`BigParams::start_shape`).
        start_shape: true,
        scorch_keep: 0.0,
        // The game ticks 15 times a game second (`Rules::tps`), an eighth
        // of the dish's 120, so the plants step every tick: 15 plant steps
        // a second either way (their rates are a plant step's).
        plant_every: 1,
        seed,
        ..BigParams::today()
    }
}

/// A raid's target as the engines hold it (`BigParams::raid_to`): the
/// whole fine cell, x | y << 16, inside the world.
pub fn raid_cell(to: (f32, f32), (w, h): (usize, usize)) -> u32 {
    let cx = (to.0.floor().max(0.0) as u32).min(w.saturating_sub(1) as u32).min(0xFFFF);
    let cy = (to.1.floor().max(0.0) as u32).min(h.saturating_sub(1) as u32).min(0xFFFF);
    cx | cy << 16
}

/// A lump's forming as both engines take it (`BigDish::form_lump`,
/// `Engine::form_lump`): its centre as a fine cell (`raid_cell`) and its
/// reach `r` (fine cells) squared in whole cells.
pub fn lump_reach(at: (f32, f32), r: f32, size: (usize, usize)) -> (u32, u32) {
    let r = r.clamp(0.0, 60_000.0);
    (raid_cell(at, size), (r * r).floor() as u32)
}

/// The cells of the wall from `a` to `b` (dish cells), `width` thick, by
/// `BigDish::build_wall`'s own test (a cell's middle within half the width
/// of the line), in a world `scale` fine cells a dish cell and `size`
/// fine cells across: their indices, row by row.
pub fn wall_footprint(scale: f32, size: (usize, usize), a: (f32, f32), b: (f32, f32), width: f32) -> Vec<usize> {
    let (w, h) = size;
    let (ax, ay, bx, by, r) = (a.0 * scale, a.1 * scale, b.0 * scale, b.1 * scale, (width * scale / 2.0).max(0.5));
    let (dx, dy) = (bx - ax, by - ay);
    let len2 = (dx * dx + dy * dy).max(1e-6);
    let (x0, x1) = ((ax.min(bx) - r).floor().max(0.0) as usize, ((ax.max(bx) + r).ceil().max(0.0) as usize).min(w.saturating_sub(1)));
    let (y0, y1) = ((ay.min(by) - r).floor().max(0.0) as usize, ((ay.max(by) + r).ceil().max(0.0) as usize).min(h.saturating_sub(1)));
    let mut out = Vec::new();
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let t = (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0);
            if (px - ax - t * dx).hypot(py - ay - t * dy) <= r {
                out.push(y * w + x);
            }
        }
    }
    out
}

/// A wall's wear over its `cells`: health lost by its standing cells (a
/// wall cell, `wall`, still closed, `open` false, with finite health under
/// `full`), its cells broken to rubble (a wall cell now open), and its
/// wall cells in all.
pub fn wear_of(cells: &[usize], wall: impl Fn(usize) -> bool, open: impl Fn(usize) -> bool, hp: impl Fn(usize) -> f32, full: f32) -> (f32, u32, u32) {
    let (mut lost, mut broken, mut n) = (0.0, 0, 0);
    for &i in cells {
        if !wall(i) {
            continue;
        }
        n += 1;
        if open(i) {
            broken += 1;
        } else {
            let v = hp(i);
            if v.is_finite() && v > 0.0 && v < full {
                lost += full - v;
            }
        }
    }
    (lost, broken, n)
}

/// Mends the standing `cells` (`standing`) whose health sits in `hp` at
/// `at(i)`, the most worn first, toward `full`, `budget` in all at most;
/// the health given.
pub fn mend_cells(cells: &[usize], standing: impl Fn(usize) -> bool, hp: &mut [f32], at: impl Fn(usize) -> usize, full: f32, budget: f32) -> f32 {
    let mut worn: Vec<usize> = cells.iter().copied().filter(|&i| standing(i) && hp[at(i)].is_finite() && hp[at(i)] > 0.0 && hp[at(i)] < full).collect();
    worn.sort_by(|&p, &q| hp[at(p)].total_cmp(&hp[at(q)]));
    let mut left = budget;
    for i in worn {
        if left <= 0.0 {
            break;
        }
        let add = (full - hp[at(i)]).min(left);
        hp[at(i)] += add;
        left -= add;
    }
    budget - left.max(0.0)
}
