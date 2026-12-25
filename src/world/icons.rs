//! **Line icons** for the UI: each drawn in a 24 x 24 box as strokes 2
//! units wide with round ends (the look of modern line-icon sets), or
//! filled shapes, then rasterized with `tiny-skia` to coverage at the size
//! asked. Drawn for this game; no icon set's paths are copied.
//!
//! A path is a string of commands: `M x y` move, `L x y` line, `C x1 y1 x2
//! y2 x y` curve, `Q x1 y1 x y` quadratic, `Z` close, `O cx cy r` a circle,
//! `R x y w h` a rectangle. A leading `F` fills the path instead of
//! stroking it.

use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Move,
    Stop,
    Hold,
    Attack,
    Burn,
    Wall,
    Turret,
    Bait,
    Recruit,
    Upgrade,
    Rifle,
    Flamer,
    Grenade,
    Idle,
    Menu,
    Pause,
    Fast,
    Crystal,
    Soldier,
    Mould,
    Alert,
    Heart,
    Clock,
    Shield,
    Eye,
    Close,
    Check,
    Target,
    Spore,
    Group,
    // The gun cards (`mould::rounds`, the loadout panel, 2026-11-14): one
    // glyph a card, drawn for this game after the look of a spell deck.
    Blast,
    Gas,
    Germ,
    Bomb,
    Wide,
    Scatter,
    Quiet,
    Delay,
    Thick,
    Pierce,
    Split,
    // The gun kinds (`mould::guns`, 2026-11-14 16:46Z): the rifle is
    // `Rifle` above.
    Carbine,
    LongGun,
    Scattergun,
    // The bullets (`mould::bullets`, owner 16:46Z, and the roguelike
    // shop's "Guns and bullets should have icons"): a plain bullet, and
    // the three sets that lean its rolls.
    Bullet,
    Slug,
    Needle,
    Buckshot,
    // The carrier cards (`rounds::Card::Trigger`, `Card::Expire`,
    // 2026-11-16): a bullet with another inside it.
    Carry,
    CarryStop,
    // The shove cards (`rounds::Card::Heave`, `Pull`, 2026-11-16; Heave
    // took in Corral on 11-17 and kept this icon).
    Heave,
    Pull,
    // Multicast (`rounds::Card::Multicast`, 2026-11-16): two bullets side
    // by side from one shot.
    Multicast,
    // Seek (`rounds::Card::Seek`, 2026-11-16): a bullet's path that runs
    // straight, then bends onto a blob.
    Seek,
    // The Mind bullets (`rounds::Card::Blind` and on, 2026-11-16): how
    // the slime senses.
    Blind,
    Sour,
    Spin,
    // The readers (`rounds::Card::Shatter`, `Detonate`, 2026-11-16): what
    // they read, broken.
    Shatter,
    Detonate,
    // The route family (`rounds::Card::Flare`, 2026-11-17): a flare
    // burning on its stick.
    Flare,
    // The element family (`rounds::Card::Torch`, 2026-11-17): a flame
    // rising out of the grass, which is what it lights (the burn order's
    // icon is a flame alone).
    Torch,
    // The element family's Tinder (2026-11-17): dry brush laid along a
    // bullet's line, the bullet at its head.
    Tinder,
    // The Mind family's last two (`rounds::Card::Provoke`, `Still`,
    // 2026-11-17). Provoke: a body, its vein broken, and the charge it
    // makes when it believes it is cut off. Still: a rough sea gone flat.
    Provoke,
    Still,
    // A planet's stars on the end card (Look D, 11-20; three small discs
    // until then, which read as loading dots, not a score). Filled for
    // one earned, open for one missed.
    Star,
    StarOpen,
    // The squad's formations (the Formation page, 2026-11-21; two shapes
    // at five spreads since 2026-11-23): each its soldiers as dots; and
    // Hold fire, a crosshair struck through.
    FormBlob1,
    FormBlob2,
    FormBlob3,
    FormBlob4,
    FormBlob5,
    FormRing1,
    FormRing2,
    FormRing3,
    FormRing4,
    FormRing5,
    // The line and the column (back on the page 2026-11-28, owner 07:09Z:
    // "add column to the list"): one tile each, facing up the screen as
    // they face the way they are sent.
    FormLine,
    FormColumn,
    // The arc (owner 2026-12-12): a cup of two staggered ranks, its horns
    // up the screen the way it faces.
    FormArc,
    HoldFire,
    Formation,
    // A door in the Build page (controls review, 11-21: Wall and Door
    // shared the brick glyph): a frame, its slab swung half open, a knob.
    Door,
    // The Tools page (polish review finding 7, 11-24: Mine wore the
    // crosshair, Sleep gas the pause bars, the Lure the bait drop).
    // Mine: a charge buried in the ground, its fuse up. Sleep: a cloud
    // with a z under it. Lure: three streams drawn in to one bait, which
    // is what the Lure does to the slime (four arrows in to a dot read as
    // the pan cross).
    Mine,
    Sleep,
    Lure,
    // Cheaper tools in the shop (finding 7: it shared Turret power's
    // chevron): a price tag.
    Tag,
    // The HUD review (owner 2026-11-30 18:01Z: "wall update and repair
    // have the same symbols. They should be different"): one glyph a
    // meaning. Until then the double chevron (`Upgrade`) stood for Harden,
    // Repair, Render, Loadout and Edit loadout as well as a pump's level;
    // the X for Demolish, Call it off and Back; the crystal for Pump as
    // well as Drain crystal and the food price; the turret for the Build
    // page and Refit; the warning for Siren and Provoke; the shield-and-bar
    // for Outpost and Still; the arrow for Rally point and Lay a road; the
    // grenade for the Tools page and Blast. `Upgrade` keeps the pump's
    // level and the shop's rows.
    // Harden: a wall under a chevron (the same wall, a level stronger).
    Harden,
    // Repair: a wrench.
    Repair,
    // Render: the food hex with a plus (kills near it pay food).
    Render,
    // A turret's loadout: two cards, one behind the other; Edit loadout:
    // a card and a pencil.
    Loadout,
    EditLoadout,
    // Refit: two turning arrows (swap this building's design).
    Refit,
    // Demolish: a wall broken down, its chunks falling.
    Demolish,
    // Call off a ghost: an X in a ring.
    CallOff,
    // Back to the main page: a return arrow.
    Back,
    // The pump: a rig over a drip (it was the crystal's own hexagon).
    Pump,
    // The Tools page: a kit box.
    Tools,
    // The siren: a speaker calling.
    Siren,
    // The outpost: a hut, a second drop-off.
    Outpost,
    // The rally point: a flag; a road: its edges and centre line.
    Rally,
    Road,
    // Fireproof in the shop (the store review, 2026-12-16: it wore the
    // Energy shield's plain shield, two rows apart on the Squad tab): the
    // shield with a flame on it.
    Fireproof,
}

impl Icon {
    /// The formation tile for shape `shape` (0 blob, 1 ring, 2 line, 3
    /// column, 4 arc) at spread step `step` (0 the tightest); a line, a
    /// column and an arc have one tile.
    pub fn form(shape: u8, step: u8) -> Icon {
        const BLOB: [Icon; 5] = [Icon::FormBlob1, Icon::FormBlob2, Icon::FormBlob3, Icon::FormBlob4, Icon::FormBlob5];
        const RING: [Icon; 5] = [Icon::FormRing1, Icon::FormRing2, Icon::FormRing3, Icon::FormRing4, Icon::FormRing5];
        match shape {
            1 => RING[(step as usize).min(4)],
            2 => Icon::FormLine,
            3 => Icon::FormColumn,
            4 => Icon::FormArc,
            _ => BLOB[(step as usize).min(4)],
        }
    }

    fn paths(self) -> &'static [&'static str] {
        match self {
            Icon::Move => &["M5 19 L19 5", "M10 5 L19 5 L19 14"],
            Icon::Stop => &["M6 6 L18 6 L18 18 L6 18 Z"],
            Icon::Hold => &["M12 3 L19 6 L19 11 C19 16 16 19.5 12 21 C8 19.5 5 16 5 11 L5 6 Z", "M12 8 L12 15"],
            Icon::Attack => &["O12 12 7", "M12 2 L12 7", "M12 17 L12 22", "M2 12 L7 12", "M17 12 L22 12"],
            Icon::Burn => &["M12 21 C8 21 5.5 18.5 5.5 15 C5.5 11 9 9.5 9 5 C12 7 14 9 13.5 12 C15 11.5 16 10 16 8.5 C18 10.5 18.5 13 18.5 15 C18.5 18.5 16 21 12 21 Z"],
            Icon::Door => &["M5 21 L5 3 L19 3 L19 21", "M2.5 21 L21.5 21", "M5 3 L13 5.5 L13 21", "FO11 13 1.2"],
            Icon::Mine => &["M2.5 17.5 L21.5 17.5", "M5 17.5 C5 13 8 10.5 12 10.5 C16 10.5 19 13 19 17.5", "M12 10.5 L12 6.5", "FO12 5.2 1.8"],
            Icon::Sleep => &["M5.5 13 C2.5 13 2 8.5 5.5 8 C5.5 4 10.5 3 12 6 C13.5 3.5 18.5 4.5 18 8.5 C21 9 20.5 13 17.5 13 Z", "M9 16.5 L14.5 16.5 L9 21.5 L14.5 21.5"],
            Icon::Tag => &["M3.5 12.5 L11.5 4.5 L19.5 4.5 L19.5 12.5 L11.5 20.5 Z", "FO15.5 8.5 1.6"],
            Icon::Lure => &["FO17.5 12 3.2", "M2.5 5 C8 5 9.5 12 13 12", "M2.5 12 L13 12", "M2.5 19 C8 19 9.5 12 13 12"],
            Icon::Wall => &["M3 6 L21 6 L21 18 L3 18 Z", "M3 12 L21 12", "M9 6 L9 12", "M15 6 L15 12", "M6 12 L6 18", "M12 12 L12 18", "M18 12 L18 18"],
            Icon::Turret => &["M7 21 L17 21", "M8.5 21 L9.5 11 L14.5 11 L15.5 21", "M12 11 L12 7", "M12 7 L20 4"],
            Icon::Bait => &["M12 3 C12 3 6 10 6 14.5 C6 18 8.7 21 12 21 C15.3 21 18 18 18 14.5 C18 10 12 3 12 3 Z"],
            Icon::Recruit => &["O9 8 3.5", "M2.5 20 C2.5 15.5 5.5 13.5 9 13.5 C12.5 13.5 15.5 15.5 15.5 20", "M19 8 L19 14", "M16 11 L22 11"],
            Icon::Upgrade => &["M6 13 L12 7 L18 13", "M6 19 L12 13 L18 19"],
            Icon::Rifle => &["M2 14 L5 10 L22 10", "M5 10 L5 13 L11 13 L12.5 17 L15 17 L14.5 13 L19 13 L19 10"],
            // A nozzle and its flame (a box and a flame read as a camera).
            Icon::Flamer => &["M2 13 L8 13", "M8 10.5 L12 11.5 L12 14.5 L8 15.5 Z", "M13 13 C15 9 17 11 18 6 C21 9 22.5 12.5 20.5 15.5 C19 18 15.5 17.5 13 13 Z"],
            Icon::Grenade => &["O12 14 6.5", "M10 7.5 L10 5 L14 5 L14 7.5", "M14 5 L17 3"],
            // A soldier and a "z" (a crescent read as night).
            Icon::Idle => &["O9 9 3.5", "M2.5 21 C2.5 16.5 5.5 14.5 9 14.5 C12.5 14.5 15.5 16.5 15.5 21", "M15.5 3 L21 3 L15.5 9 L21 9"],
            Icon::Menu => &["M4 6 L20 6", "M4 12 L20 12", "M4 18 L20 18"],
            Icon::Pause => &["M8 5 L8 19", "M16 5 L16 19"],
            Icon::Fast => &["FM4 6 L12 12 L4 18 Z", "FM12 6 L20 12 L12 18 Z"],
            Icon::Crystal => &["M12 2 L20.5 7 L20.5 17 L12 22 L3.5 17 L3.5 7 Z", "M12 2 L12 22", "M3.5 7 L20.5 17", "M20.5 7 L3.5 17"],
            Icon::Soldier => &["O12 7 4", "M4 21 C4 16 7.5 13.5 12 13.5 C16.5 13.5 20 16 20 21"],
            Icon::Mould => &["M5 15 C3 12 5 8 8 8.5 C9 5 14 4 15.5 7.5 C19 7 21 11 19 14 C21 17 17 20.5 14 18.5 C12 21 7 20.5 7 17.5 C5.5 17.5 4.5 16.5 5 15 Z", "O10.5 12.5 1", "O14.5 11.5 1"],
            Icon::Alert => &["M12 3 L22 20 L2 20 Z", "M12 9.5 L12 14", "M12 17 L12 17.2"],
            Icon::Heart => &["FM12 20.5 C12 20.5 3 15 3 9 C3 6.2 5.2 4 7.8 4 C9.6 4 11.2 5 12 6.5 C12.8 5 14.4 4 16.2 4 C18.8 4 21 6.2 21 9 C21 15 12 20.5 12 20.5 Z"],
            Icon::Clock => &["O12 12 9", "M12 7 L12 12 L15.5 14"],
            Icon::Shield => &["M12 3 L19 6 L19 11 C19 16 16 19.5 12 21 C8 19.5 5 16 5 11 L5 6 Z"],
            Icon::Fireproof => &["M12 3 L19 6 L19 11 C19 16 16 19.5 12 21 C8 19.5 5 16 5 11 L5 6 Z", "FM12 17.5 C10 17.5 8.8 16.2 8.8 14.5 C8.8 12.5 10.5 11.6 10.5 9 C12 10 13 11.2 12.8 12.8 C13.6 12.5 14.1 11.8 14.1 11 C15.1 12 15.3 13.3 15.3 14.4 C15.3 16.2 14 17.5 12 17.5 Z"],
            Icon::Eye => &["M2 12 C4.5 7 8 5 12 5 C16 5 19.5 7 22 12 C19.5 17 16 19 12 19 C8 19 4.5 17 2 12 Z", "O12 12 3"],
            Icon::Close => &["M6 6 L18 18", "M18 6 L6 18"],
            Icon::Check => &["M5 12.5 L10 17.5 L19 7"],
            Icon::Target => &["O12 12 8", "O12 12 3"],
            Icon::Spore => &["O12 12 3", "O5 6 1.6", "O19 6 1.6", "O5 18 1.6", "O19 18 1.6", "O12 3 1.2", "O12 21 1.2"],
            Icon::Group => &["O8.5 8 3", "O16 9 2.5", "M2.5 19.5 C2.5 15.5 5 13.5 8.5 13.5 C12 13.5 14.5 15.5 14.5 19.5", "M15 13.5 C18.5 13.5 21.5 15 21.5 19"],
            // A burst with a hot core.
            Icon::Blast => &["M12 2 L14 8.5 L20.5 6 L16.5 11.5 L22 15 L15 15.5 L14.5 22 L11 16.5 L5.5 20.5 L7.5 14 L2 11.5 L8.5 9.5 L6.5 3.5 Z", "FO12 12.5 2.2"],
            // A cloud and the wisps it trails.
            Icon::Gas => &["M6.5 15 C3.5 15 3 10.5 6.5 10 C6.5 6 11.5 5 13 8 C14.5 5.5 19.5 6.5 19 10.5 C22 11 21.5 15 18.5 15 Z", "M5 18.5 L13 18.5", "M9 21.5 L19 21.5"],
            // A cell with its spikes.
            // A core and the mould it throws: dots flying straight out.
            Icon::Bomb => &["FO12 12 3.5", "O12 12 6", "M12 1.5 L12 4", "M12 20 L12 22.5", "M1.5 12 L4 12", "M20 12 L22.5 12", "FO5 5 1.3", "FO19 5 1.3", "FO5 19 1.3", "FO19 19 1.3"],
            Icon::Germ => &["O12 12 5", "FO10.5 11 1.2", "FO13.5 13.5 1", "M12 2.5 L12 7", "M12 17 L12 21.5", "M2.5 12 L7 12", "M17 12 L21.5 12", "M5.3 5.3 L8.5 8.5", "M15.5 15.5 L18.7 18.7", "M18.7 5.3 L15.5 8.5", "M8.5 15.5 L5.3 18.7"],
            // Two arrows pushing out from a centre.
            Icon::Wide => &["FO12 12 2.4", "M2.5 12 L8 12", "M5 9 L2.5 12 L5 15", "M21.5 12 L16 12", "M19 9 L21.5 12 L19 15", "M12 2.5 L12 6", "M12 18 L12 21.5"],
            Icon::Scatter => &["FO12 12 2.3", "FO5 5.5 2", "FO19 6.5 2", "FO5.5 18.5 2", "FO18.5 18 2", "FO12 3 1.3", "FO21 12.5 1.3", "FO3 12 1.3"],
            // A speaker, struck through: no alarm.
            Icon::Quiet => &["M3.5 9 L7.5 9 L12.5 4.5 L12.5 19.5 L7.5 15 L3.5 15 Z", "M16 9 L21 15", "M21 9 L16 15"],
            Icon::Delay => &["M6 3 L18 3", "M6 21 L18 21", "M7.5 3 C7.5 8.5 12 9.5 12 12 C12 14.5 7.5 15.5 7.5 21", "M16.5 3 C16.5 8.5 12 9.5 12 12 C12 14.5 16.5 15.5 16.5 21", "FM9.5 19.5 L12 16.5 L14.5 19.5 Z"],
            // Feet on a plate: it waits for the mould to crowd it.
            Icon::Thick => &["M2.5 19 L21.5 19", "M5.5 19 L5.5 15.5 L18.5 15.5 L18.5 19", "M12 3 L12 11", "M8.5 7.5 L12 11 L15.5 7.5", "FO5 5 1.4", "FO19 5 1.4"],
            // A shot through a wall and on.
            Icon::Pierce => &["M2 12 L21.5 12", "M17 7.5 L21.5 12 L17 16.5", "M9 4 L9 9", "M9 15 L9 20"],
            // A shot that forks.
            Icon::Split => &["M2 12 L10 12", "M10 12 L20.5 5", "M10 12 L21.5 12", "M10 12 L20.5 19", "M17 4 L20.5 5 L19 8.5", "M19 16 L20.5 19 L17 20"],
            // A short gun and two lines off its muzzle: fast and short.
            Icon::Carbine => &["M3 13 L5 9.5 L16 9.5", "M5 9.5 L5 12.5 L9.5 12.5 L10.5 16.5 L12.5 16.5 L12 12.5 L16 12.5 L16 9.5", "M18.5 9.5 L22 9.5", "M18.5 12.5 L21 12.5"],
            // A long barrel under a scope: slow and far.
            Icon::LongGun => &["M1.5 15.5 L3.5 12 L22.5 12", "M3.5 12 L3.5 15 L9 15 L10 18.5 L12 18.5 L11.5 15 L15 15 L15 12", "M7 7.5 L13.5 7.5 L13.5 9.5 L7 9.5 Z", "M10 9.5 L10 12"],
            // A wide muzzle and the fan of shot leaving it.
            // A round-nosed bullet on its case.
            Icon::Bullet => &["M4 9 L13 9 C17.5 9 20.5 10.5 21 12 C20.5 13.5 17.5 15 13 15 L4 15 Z", "M8.5 9 L8.5 15"],
            // A short, fat, flat-nosed slug: heavy.
            Icon::Slug => &["M5 6.5 L14 6.5 C17.5 6.5 19.5 8 19.5 10 L19.5 14 C19.5 16 17.5 17.5 14 17.5 L5 17.5 Z", "M9.5 6.5 L9.5 17.5"],
            // A long dart with fins: light, fast and far.
            Icon::Needle => &["M5 12 L22 12", "M17 10.5 L22 12 L17 13.5", "M2 9 L6 12 L2 15"],
            // A spray of pellets.
            Icon::Buckshot => &["FO6.5 12 2", "FO12 7 2", "FO12.5 17 2", "FO18 10.5 2", "FO18.5 15.5 1.6"],
            // A bullet with a payload inside, letting it out of its nose.
            Icon::Carry => &["M2 8 L10 8 C13.5 8 15.5 10 16 12 C15.5 14 13.5 16 10 16 L2 16 Z", "FO8 12 2", "M18.5 9 L21.5 6", "M19 12 L22.5 12", "M18.5 15 L21.5 18"],
            // The same, stopped at a wall: it lets it out where it stops.
            Icon::CarryStop => &["M2 8 L10 8 C13.5 8 15.5 10 16 12 C15.5 14 13.5 16 10 16 L2 16 Z", "FO8 12 2", "M20 4 L20 20", "M22.5 4 L22.5 20"],
            // A shove: a push line and two heads, the second further on.
            Icon::Heave => &["M2 12 L14 12", "M10 7 L15 12 L10 17", "M16 7 L21 12 L16 17"],
            // A hook drawing slime back toward the gun.
            Icon::Pull => &["M21 12 L5 12", "M9 7.5 L4.5 12 L9 16.5", "M21 7 C17 7 15.5 9 15.5 12 C15.5 15 17 17 21 17"],
            // Two bullets fanning out of one muzzle.
            Icon::Seek => &["M2 18 L9 18", "M9 18 C13 18 15 15 16 11", "M13.5 12 L16 11 L17.2 13.6", "M15 5 C17 3 21 4 21 7 C21 10 18 10 17 9 C15 8 14 7 15 5 Z"],
            // An eye struck through: it senses nothing.
            Icon::Blind => &["M2 12 C5 7.5 8.5 5.5 12 5.5 C15.5 5.5 19 7.5 22 12 C19 16.5 15.5 18.5 12 18.5 C8.5 18.5 5 16.5 2 12 Z", "O12 12 2.8", "M4 20.5 L20 3.5"],
            // A U-turn: it turns from its own trail.
            Icon::Sour => &["M17 21 L17 10 C17 6.5 14.8 4 12 4 C9.2 4 7 6.5 7 10 L7 15", "M3.8 11.8 L7 15 L10.2 11.8"],
            // A circling arrow round a knot: it turns in tight rings.
            Icon::Spin => &["M12 4 C16.4 4 20 7.6 20 12 C20 16.4 16.4 20 12 20 C7.6 20 4 16.4 4 12 C4 9.6 5 7.5 6.7 6", "M6.6 2.6 L6.7 6 L10 6.7", "FO12 12 2.2"],
            // A sleeper's crescent moon split by a crack.
            Icon::Shatter => &["M15 3 C9.8 3.6 6 7.9 6 13 C6 18 10 22 15 22 C17.6 22 20 20.8 21.4 18.6 C16 18.8 11.8 14.8 11.8 9.6 C11.8 7.2 13 4.7 15 3 Z", "M4 3.5 L9 9 L6.5 12 L11.5 17 L9.5 21"],
            // The germ's two spots inside a blast.
            Icon::Detonate => &["M12 2 L14 8.5 L20.5 6 L16.5 11.5 L22 15 L15 15.5 L14.5 22 L11 16.5 L5.5 20.5 L7.5 14 L2 11.5 L8.5 9.5 L6.5 3.5 Z", "FO10.7 11.2 1.3", "FO13.6 13.8 1.1"],
            Icon::Flare => &["M12 3 C14.5 6 16 8.2 16 10.6 C16 13 14.2 14.6 12 14.6 C9.8 14.6 8 13 8 10.6 C8 8.6 9.2 7 10.4 5.8 C10.6 7.4 11.2 8.4 12.2 8.8 C12.4 6.8 12.2 4.8 12 3 Z", "M12 14.6 L12 21", "M4 7 L6 8", "M20 7 L18 8", "M3.5 13 L5.7 12.6", "M20.5 13 L18.3 12.6"],
            Icon::Torch => &["M12 2.5 C15 6 16.5 8.6 16.5 11 C16.5 13.6 14.5 15.5 12 15.5 C9.5 15.5 7.5 13.6 7.5 11 C7.5 9 8.8 7.3 10 6.1 C10.3 7.7 11 8.7 12 9.1 C12.3 6.9 12.2 4.7 12 2.5 Z", "M3 21 L21 21", "M4.5 21 C4.8 18.4 5.8 16.4 7.4 15", "M8 21 C8 19.2 8.6 17.9 9.6 17", "M19.5 21 C19.2 18.4 18.2 16.4 16.6 15", "M16 21 C16 19.2 15.4 17.9 14.4 17"],
            Icon::Provoke => &["O5.5 12 3", "M8.5 12 L10 12", "M12.5 12 L21 12", "M17.5 8.5 L21 12 L17.5 15.5", "M10.6 9 L11.9 15"],
            Icon::Still => &["M3 7.5 C5.8 4.5 8.2 10.5 12 7.5 C15.8 4.5 18.2 10.5 21 7.5", "M3 13 L21 13", "M3 18 L21 18"],
            Icon::Star => &["FM12.0 2.8 L14.5 9.4 L21.5 9.7 L16.0 14.1 L17.9 20.9 L12.0 17.0 L6.1 20.9 L8.0 14.1 L2.5 9.7 L9.5 9.4 Z"],
            Icon::StarOpen => &["M12.0 2.8 L14.5 9.4 L21.5 9.7 L16.0 14.1 L17.9 20.9 L12.0 17.0 L6.1 20.9 L8.0 14.1 L2.5 9.7 L9.5 9.4 Z"],
            // The formation tiles (owner's review, 2026-11-23): each shape
            // at each spread step, the dots further apart a step as
            // `larder_world::SPREADS` are, eased so the tight ones stay
            // apart and the wide ones in the box; a blob as seven in a hex
            // (its sunflower read as noise at this size), a ring as eight.
            Icon::FormBlob1 => &["FO12.00 12.00 2.0", "FO15.72 14.15 2.0", "FO12.00 16.30 2.0", "FO8.28 14.15 2.0", "FO8.28 9.85 2.0", "FO12.00 7.70 2.0", "FO15.72 9.85 2.0"],
            Icon::FormBlob2 => &["FO12.00 12.00 2.0", "FO16.68 14.70 2.0", "FO12.00 17.40 2.0", "FO7.32 14.70 2.0", "FO7.32 9.30 2.0", "FO12.00 6.60 2.0", "FO16.68 9.30 2.0"],
            Icon::FormBlob3 => &["FO12.00 12.00 2.0", "FO17.63 15.25 2.0", "FO12.00 18.50 2.0", "FO6.37 15.25 2.0", "FO6.37 8.75 2.0", "FO12.00 5.50 2.0", "FO17.63 8.75 2.0"],
            Icon::FormBlob4 => &["FO12.00 12.00 2.0", "FO18.58 15.80 2.0", "FO12.00 19.60 2.0", "FO5.42 15.80 2.0", "FO5.42 8.20 2.0", "FO12.00 4.40 2.0", "FO18.58 8.20 2.0"],
            Icon::FormBlob5 => &["FO12.00 12.00 2.0", "FO19.71 16.45 2.0", "FO12.00 20.90 2.0", "FO4.29 16.45 2.0", "FO4.29 7.55 2.0", "FO12.00 3.10 2.0", "FO19.71 7.55 2.0"],
            Icon::FormRing1 => &["FO12.00 6.40 1.7", "FO15.96 8.04 1.7", "FO17.60 12.00 1.7", "FO15.96 15.96 1.7", "FO12.00 17.60 1.7", "FO8.04 15.96 1.7", "FO6.40 12.00 1.7", "FO8.04 8.04 1.7"],
            Icon::FormRing2 => &["FO12.00 5.40 1.7", "FO16.67 7.33 1.7", "FO18.60 12.00 1.7", "FO16.67 16.67 1.7", "FO12.00 18.60 1.7", "FO7.33 16.67 1.7", "FO5.40 12.00 1.7", "FO7.33 7.33 1.7"],
            Icon::FormRing3 => &["FO12.00 4.40 1.7", "FO17.37 6.63 1.7", "FO19.60 12.00 1.7", "FO17.37 17.37 1.7", "FO12.00 19.60 1.7", "FO6.63 17.37 1.7", "FO4.40 12.00 1.7", "FO6.63 6.63 1.7"],
            Icon::FormRing4 => &["FO12.00 3.40 1.7", "FO18.08 5.92 1.7", "FO20.60 12.00 1.7", "FO18.08 18.08 1.7", "FO12.00 20.60 1.7", "FO5.92 18.08 1.7", "FO3.40 12.00 1.7", "FO5.92 5.92 1.7"],
            Icon::FormRing5 => &["FO12.00 2.20 1.7", "FO18.93 5.07 1.7", "FO21.80 12.00 1.7", "FO18.93 18.93 1.7", "FO12.00 21.80 1.7", "FO5.07 18.93 1.7", "FO2.20 12.00 1.7", "FO5.07 5.07 1.7"],
            Icon::FormLine => &["FO3.60 9.50 1.7", "FO7.80 9.50 1.7", "FO12.00 9.50 1.7", "FO16.20 9.50 1.7", "FO20.40 9.50 1.7", "FO7.80 14.50 1.7", "FO12.00 14.50 1.7", "FO16.20 14.50 1.7"],
            Icon::FormArc => &["FO2.86 8.07 1.7", "FO5.05 11.19 1.7", "FO8.25 13.27 1.7", "FO12.00 14.00 1.7", "FO15.75 13.27 1.7", "FO18.95 11.19 1.7", "FO21.14 8.07 1.7", "FO5.19 17.37 1.7", "FO9.65 18.81 1.7", "FO14.35 18.81 1.7", "FO18.81 17.37 1.7"],
            Icon::FormColumn => &["FO9.50 3.00 1.7", "FO14.50 3.00 1.7", "FO9.50 8.80 1.7", "FO14.50 8.80 1.7", "FO9.50 14.60 1.7", "FO14.50 14.60 1.7", "FO9.50 20.40 1.7", "FO14.50 20.40 1.7"],
            Icon::HoldFire => &["O12 12 7", "M12 2 L12 6", "M12 18 L12 22", "M2 12 L6 12", "M18 12 L22 12", "M4.5 19.5 L19.5 4.5"],
            // The Formation button: a small wedge and a line behind it.
            Icon::Formation => &["FO19.0 12.0 1.7", "FO14.0 8.0 1.7", "FO14.0 16.0 1.7", "FO9.0 4.5 1.7", "FO9.0 19.5 1.7", "M4 4 L4 20"],
            Icon::Tinder => &["M2 20 L19 20", "M3.5 20 L5.5 14", "M6.5 20 L7 15", "M9 20 L11 13.5", "M12 20 L12.5 15.5", "M14.5 20 L16.5 14", "M3 20 L1.8 16.5", "M8 20 L7.2 16.8", "M13.5 20 L13 17", "FO20.5 8 2", "M18.5 10 L16.5 12"],
            Icon::Multicast => &["M2 12 L6 12", "M6 12 L13 7.5", "M6 12 L13 16.5", "M13 5 L19 5 C21 5 22 6 22 7.5 C22 9 21 10 19 10 L13 10 Z", "M13 14 L19 14 C21 14 22 15 22 16.5 C22 18 21 19 19 19 L13 19 Z"],
            Icon::Scattergun => &["M2 14 L4 10.5 L13 10.5 L14.5 9.5 L14.5 15 L13 14 L11 14", "M4 10.5 L4 14 L8 14 L9 17.5 L11 17.5 L11 14", "FO18.5 7.5 1.3", "FO21 12.2 1.3", "FO18.5 17 1.3"],
            Icon::Harden => &["M2.5 12 L21.5 12 L21.5 21.5 L2.5 21.5 Z", "M2.5 16.75 L21.5 16.75", "M9 12 L9 16.75", "M15 12 L15 16.75", "M5.8 16.75 L5.8 21.5", "M12 16.75 L12 21.5", "M18.2 16.75 L18.2 21.5", "M7 7.5 L12 2.5 L17 7.5"],
            Icon::Repair => &["M14.6 3.4 C12.2 3.4 10.4 5.6 11 8 L3.9 15.1 C3.1 15.9 3.1 17.2 3.9 18 L6 20.1 C6.8 20.9 8.1 20.9 8.9 20.1 L16 13 C18.4 13.6 20.6 11.8 20.6 9.4 L17.8 12.2 L14.6 11.4 L13.8 8.2 L16.6 5.4 C16 3.8 15.3 3.4 14.6 3.4 Z"],
            Icon::Render => &["M12 2.5 L20 7.2 L20 16.8 L12 21.5 L4 16.8 L4 7.2 Z", "M12 8 L12 16", "M8 12 L16 12"],
            Icon::Loadout => &["M4 7.5 L14.5 7.5 L14.5 21 L4 21 Z", "M8 7.5 L8 3.5 L19 3.5 L19 17 L14.5 17"],
            Icon::EditLoadout => &["M3.5 7 L13 7 L13 20.5 L3.5 20.5 Z", "M7 7 L7 3.5 L16 3.5 L16 6.5", "M13.5 20.5 L14.3 16.8 L19.8 11.3 L22 13.5 L16.5 19 Z"],
            Icon::Refit => &["M5 10 C6 6.5 9 4.5 12.5 4.5 C15.5 4.5 18 6 19.5 8.5", "M19.5 4 L19.5 8.5 L15 8.5", "M19 14 C18 17.5 15 19.5 11.5 19.5 C8.5 19.5 6 18 4.5 15.5", "M4.5 20 L4.5 15.5 L9 15.5"],
            Icon::Demolish => &["M3 21 L3 11 L9 11 L11 14 L13.5 12.5 L15.5 16 L21 16 L21 21 Z", "M3 16 L15.5 16", "M8 11 L8 16", "M12 16 L12 21", "M6 16 L6 21", "M18 16 L18 21", "FM14 4.5 L17 3.5 L17.6 6.5 L14.6 7.5 Z", "FM18.5 8 L21 7.6 L21 10.2 L18.6 10.6 Z"],
            Icon::CallOff => &["O12 12 9", "M8.8 8.8 L15.2 15.2", "M15.2 8.8 L8.8 15.2"],
            Icon::Back => &["M9.5 6 L4 11.5 L9.5 17", "M4 11.5 L14 11.5 C17.5 11.5 20 14 20 17.5 L20 19"],
            Icon::Pump => &["M12 3 L6.5 20.5", "M12 3 L17.5 20.5", "M8.6 14 L15.4 14", "M10 9 L14 9", "M3.5 20.5 L20.5 20.5", "FO12 17.6 1.5"],
            Icon::Tools => &["M3 9 L21 9 L21 20 L3 20 Z", "M9 9 L9 5.5 L15 5.5 L15 9", "M3 13.5 L21 13.5", "M10.5 12 L13.5 12 L13.5 15 L10.5 15 Z"],
            Icon::Siren => &["M3.5 9 L7.5 9 L12.5 4.5 L12.5 19.5 L7.5 15 L3.5 15 Z", "M16 8.8 C17.4 10.4 17.4 13.6 16 15.2", "M19 6 C21.6 9 21.6 15 19 18"],
            Icon::Outpost => &["M3.5 11 L12 4 L20.5 11", "M6 9.3 L6 20.5 L18 20.5 L18 9.3", "M10 20.5 L10 15 L14 15 L14 20.5"],
            Icon::Rally => &["M6 21 L6 3", "M6 4 L18.5 4 L15.5 8 L18.5 12 L6 12", "M3 21 L10 21"],
            Icon::Road => &["M8.5 3 L5 21", "M15.5 3 L19 21", "M12 4 L12 7", "M12 10.5 L12 13.5", "M12 17 L12 20"],
        }
    }
}

fn parse(d: &str) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    let toks: Vec<String> = {
        let mut v = Vec::new();
        let mut cur = String::new();
        for ch in d.chars() {
            if ch.is_ascii_alphabetic() {
                if !cur.trim().is_empty() {
                    v.push(cur.trim().to_string());
                }
                v.push(ch.to_string());
                cur.clear();
            } else if ch == ' ' || ch == ',' {
                if !cur.trim().is_empty() {
                    v.push(cur.trim().to_string());
                }
                cur.clear();
            } else {
                cur.push(ch);
            }
        }
        if !cur.trim().is_empty() {
            v.push(cur.trim().to_string());
        }
        v
    };
    let mut i = 0;
    let num = |i: &mut usize| -> f32 {
        let v = toks.get(*i).and_then(|t| t.parse::<f32>().ok()).unwrap_or(0.0);
        *i += 1;
        v
    };
    while i < toks.len() {
        let c = toks[i].clone();
        i += 1;
        match c.as_str() {
            "M" => {
                let (x, y) = (num(&mut i), num(&mut i));
                pb.move_to(x, y);
            }
            "L" => {
                let (x, y) = (num(&mut i), num(&mut i));
                pb.line_to(x, y);
            }
            "C" => {
                let v: Vec<f32> = (0..6).map(|_| num(&mut i)).collect();
                pb.cubic_to(v[0], v[1], v[2], v[3], v[4], v[5]);
            }
            "Q" => {
                let v: Vec<f32> = (0..4).map(|_| num(&mut i)).collect();
                pb.quad_to(v[0], v[1], v[2], v[3]);
            }
            "Z" => pb.close(),
            "O" => {
                let (x, y, r) = (num(&mut i), num(&mut i), num(&mut i));
                pb.push_circle(x, y, r);
            }
            "R" => {
                let v: Vec<f32> = (0..4).map(|_| num(&mut i)).collect();
                if let Some(r) = tiny_skia::Rect::from_xywh(v[0], v[1], v[2], v[3]) {
                    pb.push_rect(r);
                }
            }
            _ => {}
        }
    }
    pb.finish()
}

/// The icon's coverage, `side` x `side`, 0-255.
pub fn rasterize(icon: Icon, side: u32) -> Vec<u8> {
    let mut pm = Pixmap::new(side, side).expect("icon size");
    let s = side as f32 / 24.0;
    let t = Transform::from_scale(s, s);
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    paint.anti_alias = true;
    // Strokes a little heavier at small sizes, so a 16-pixel icon still
    // reads (2 units is 1.3 pixels there).
    let width = if side < 20 { 2.3 } else { 2.0 };
    let stroke = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
    for d in icon.paths() {
        let (fill, d) = match d.strip_prefix('F') {
            Some(rest) => (true, rest),
            None => (false, *d),
        };
        if let Some(path) = parse(d) {
            if fill {
                pm.fill_path(&path, &paint, FillRule::Winding, t, None);
            } else {
                pm.stroke_path(&path, &paint, &stroke, t, None);
            }
        }
    }
    pm.pixels().iter().map(|p| p.alpha()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_draws_something() {
        use Icon::*;
        for i in [Move, Stop, Hold, Attack, Burn, Wall, Turret, Bait, Recruit, Upgrade, Rifle, Flamer, Grenade, Idle, Menu, Pause, Fast, Crystal, Soldier, Mould, Alert, Heart, Clock, Shield, Eye, Close, Check, Target, Spore, Group, Blast, Gas, Germ, Bomb, Wide, Scatter, Quiet, Delay, Thick, Pierce, Split, Carbine, LongGun, Scattergun, Bullet, Slug, Needle, Buckshot, Carry, CarryStop, Heave, Pull, Multicast, Seek, Flare, Torch, Tinder, Provoke, Still, Door, Mine, Sleep, Lure, Tag, Harden, Repair, Render, Loadout, EditLoadout, Refit, Demolish, CallOff, Back, Pump, Tools, Siren, Outpost, Rally, Road, Fireproof] {
            let c = rasterize(i, 24);
            let on = c.iter().filter(|&&a| a > 128).count();
            assert!(on > 15 && on < 24 * 24 / 2 + 150, "{i:?}: {on} pixels on");
        }
    }
}
