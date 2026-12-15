//! **The gun range's box** (the gun range overhaul, 2026-12-01; the owner,
//! 20:59Z: "The current gun range is a full map with crystals etc. This
//! should be smaller just a box with slime to kill"; his 21:01Z "Agreed to
//! all your recommendations" took the design in the doc "Gun range
//! overhaul: design"): a small walled map made in code, with the squad's
//! firing line at one end and live slime laid out by a target preset.
//!
//! The box plays through the game's ordinary round start (the window's
//! made-map path), so the slime has its type's walk (`Tier::settings`) and
//! what it does to you (`run::does_to_you`). Each preset is a set of the
//! slime's starts (`Items::moulds`) and food: what the slime does next is
//! its own.
//!
//! - **Lump**: one body on its crystal.
//! - **Charge**: slime with its food behind the squad, so it pours through
//!   the line.
//! - **Mesh**: many small starts thrown over the far part (the Sprawler's
//!   shape).
//! - **Cord**: starts strung down the middle toward the line (the Trunk's
//!   shape).
//!
//! **The slime starts at the far end** (the owner, 2026-12-03 04:07Z:
//! "The gun range should be a little bit bigger ... The slime should always
//! start at the far end, we don't need an option"). Before, a Distance row
//! put it 10, 20 or 35 cells from the line, the box was 80 by 48 cells,
//! and a squad of 1, 3 or 6 was picked on the panel. Now the box is 100 by
//! 60, the slime's start is the far end (`FAR`), and the squad walks up
//! to it (`Spec::walk`): a lump parked at the far end was never shot at
//! (a 20 s Trial, rifle, 0 shots), since no gun reaches 78 cells (the long
//! gun reaches 40). The squad's size is the soldiers the player has
//! (`Spec::squad`, carried from box to box by the window), bought with the
//! HUD's Buy soldier as on a planet.
//!
//! Every crystal is food the slime can't run out of (2026-11-21 ruling:
//! only the squad empties a crystal, and the range's squad never drains).

use super::levelgen::Biome;
use super::map::{Crystal, Items, Map, G_ROCK, MAP_SCALE};
use super::plants;
use super::run::Run;
use super::tiers::Tier;

/// The box, dish cells, its rock wall included (80 by 48 until 12-03).
pub const W: f32 = 100.0;
pub const H: f32 = 60.0;
/// The rock wall's thickness, dish cells.
pub const WALL: f32 = 2.0;
/// The firing line's distance from the left wall's inside, dish cells: the
/// squad's landing.
pub const LINE: f32 = 12.0;
/// The far end's slime start from the line, dish cells: the box's whole
/// length less the walls, the line and a margin (the standard rifle
/// reaches 24, the long gun 40). The range's every box starts its slime
/// here; a `box=` number or the shop's hidden fight can set another.
pub const FAR: f32 = W - 2.0 * WALL - LINE - 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Lump,
    Charge,
    Mesh,
    Cord,
}

impl Preset {
    pub const ALL: [Preset; 4] = [Preset::Lump, Preset::Charge, Preset::Mesh, Preset::Cord];

    pub fn name(self) -> &'static str {
        match self {
            Preset::Lump => "Lump",
            Preset::Charge => "Charge",
            Preset::Mesh => "Mesh",
            Preset::Cord => "Cord",
        }
    }

    /// What it tests, in a line.
    pub fn about(self) -> &'static str {
        match self {
            Preset::Lump => "One body on its food: raw damage.",
            Preset::Charge => "It pours at the squad: control and health lost.",
            Preset::Mesh => "A thin net over the far half: spread and seekers.",
            Preset::Cord => "A long cord away from the line: pierce and carriers.",
        }
    }

    /// Walkers at the start.
    pub fn walkers(self) -> usize {
        match self {
            Preset::Lump => 1200,
            Preset::Charge => 1600,
            Preset::Mesh => 1000,
            Preset::Cord => 1200,
        }
    }

    /// The share of the slime the Charge's raid sends (`RaidRules::size`).
    pub fn raid_share(self) -> f32 {
        0.8
    }

    /// Seconds the slime grows alone before the squad lands
    /// (`larder_world::head_start`), so a lump is a body and a mesh a net.
    pub fn grow(self) -> f32 {
        match self {
            Preset::Lump => 6.0,
            Preset::Charge => 2.0,
            Preset::Mesh => 0.0,
            Preset::Cord => 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    /// Grass everywhere at the planets' moisture: fire runs.
    Meadow,
    /// Bare soil, no plants: only what a card brings burns.
    Barren,
    /// Reeds on damp ground: fire struggles.
    Wet,
}

impl Ground {
    pub const ALL: [Ground; 3] = [Ground::Meadow, Ground::Barren, Ground::Wet];

    pub fn name(self) -> &'static str {
        match self {
            Ground::Meadow => "Meadow",
            Ground::Barren => "Barren",
            Ground::Wet => "Wet",
        }
    }

    /// The box's ground nearest a planet's biome: the barren and rocky
    /// worlds bare, the watery ones wet, the rest grass.
    pub fn of(biome: Biome) -> Ground {
        match biome {
            Biome::Barrens | Biome::Highlands | Biome::Caves => Ground::Barren,
            Biome::Fen | Biome::Valley | Biome::Jungle => Ground::Wet,
            Biome::Meadow | Biome::Core => Ground::Meadow,
        }
    }
}

/// Soldiers a box lands when no one has bought any yet.
pub const SQUAD: u32 = 3;

/// One box: everything a Trial repeats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    pub tier: Tier,
    pub preset: Preset,
    /// The slime's start from the line, dish cells: `FAR` in the range.
    pub dist: f32,
    pub ground: Ground,
    /// Soldiers on the line: the window carries the soldiers the player
    /// has into the next box (bought with the HUD's Buy soldier).
    pub squad: u32,
    /// The squad attack-moves to the slime's start as the box begins
    /// (`Order::Fight`: it stops where its guns reach and fires, and walks
    /// on when the slime in reach thins). The range's boxes walk; the
    /// shop's hidden fight stands (its numbers were fitted standing).
    pub walk: bool,
    /// The slime sits still and never bites, for pure damage readings.
    pub dummy: bool,
    /// The planet whose toughness the slime has (`run::enemy_keys`, its
    /// blows a walker): the run's curve, 1 to 8. The main menu's range
    /// plays planet 1's; from a run's shop, the next planet's.
    pub curve: f32,
    pub seed: u64,
}

impl Default for Spec {
    fn default() -> Spec {
        Spec { tier: Tier::Drifter, preset: Preset::Lump, dist: FAR, ground: Ground::Meadow, squad: SQUAD, walk: true, dummy: false, curve: 1.0, seed: 1 }
    }
}

impl Spec {
    /// The box for run `r`'s planet ahead, as its shop sees it (the gun
    /// range opened from a run's shop): that planet's slime, toughness
    /// (`Level::curve`) and ground; the rest as the default box.
    pub fn ahead(r: &Run) -> Spec {
        let l = r.level();
        Spec { tier: l.tier, curve: l.curve, ground: Ground::of(r.planet().biome), seed: l.seed, ..Spec::default() }
    }

    /// `box=` words, comma-joined, in any order: a preset, a slime, a
    /// ground (`lump`, `sporer`, `wet`), a distance (`20`; the far end
    /// unnamed), `squadN`, `dummy`, `stand` (the squad does not walk up),
    /// `planetN` (its toughness), `seedN`. Unnamed parts keep their defaults.
    pub fn parse(s: &str) -> Result<Spec, String> {
        let mut spec = Spec::default();
        for w in s.split([',', ':', '+']).map(str::trim).filter(|w| !w.is_empty()) {
            let lw = w.to_ascii_lowercase();
            if let Some(p) = Preset::ALL.into_iter().find(|p| p.name().eq_ignore_ascii_case(w)) {
                spec.preset = p;
            } else if let Some(g) = Ground::ALL.into_iter().find(|g| g.name().eq_ignore_ascii_case(w)) {
                spec.ground = g;
            } else if let Some(t) = Tier::from_name(&lw) {
                spec.tier = t;
            } else if lw == "dummy" {
                spec.dummy = true;
            } else if lw == "stand" {
                spec.walk = false;
            } else if let Some(n) = lw.strip_prefix("squad") {
                spec.squad = n.parse().map_err(|_| format!("box={s}: squadN, N soldiers"))?;
            } else if let Some(n) = lw.strip_prefix("planet") {
                spec.curve = n.parse::<f32>().map_err(|_| format!("box={s}: planetN, 1 to 8"))?.clamp(1.0, 8.0);
            } else if let Some(n) = lw.strip_prefix("seed") {
                spec.seed = n.parse().map_err(|_| format!("box={s}: seedN"))?;
            } else if let Ok(d) = w.parse::<f32>() {
                spec.dist = d.clamp(4.0, FAR);
            } else {
                return Err(format!("box={s}: {w} is no preset (lump, charge, mesh, cord), slime, ground (meadow, barren, wet), distance, squadN, dummy, stand, planetN or seedN"));
            }
        }
        Ok(spec)
    }

    /// The words `parse` reads back.
    pub fn words(&self) -> String {
        format!("{},{},{},{:.0},squad{}{}{},planet{},seed{}", self.preset.name().to_ascii_lowercase(), self.tier.name(), self.ground.name().to_ascii_lowercase(), self.dist, self.squad, if self.dummy { ",dummy" } else { "" }, if self.walk { "" } else { ",stand" }, self.curve, self.seed)
    }

    /// The squad's landing, dish cells.
    pub fn landing(&self) -> (f32, f32) {
        (WALL + LINE, H / 2.0)
    }

    /// Where the slime starts, dish cells: the point the squad walks to.
    pub fn target(&self) -> (f32, f32) {
        let (lx, ly) = self.landing();
        ((lx + self.dist).min(far()), ly)
    }

    /// The same box but for the seed and the soldiers: what a Trial
    /// repeats, and what a measure made in it is good for.
    pub fn same_box(&self, other: &Spec) -> bool {
        Spec { seed: other.seed, squad: other.squad, ..*self } == *other
    }
}

/// The last x a start or crystal takes, dish cells: a margin off the far
/// wall.
fn far() -> f32 {
    W - WALL - 6.0
}

/// A Cord's least length, dish cells.
const CORD: f32 = 30.0;

/// A tiny hash for the box's scatter (the same box from the same seed).
fn hash(a: u64, b: u64) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

/// The box `spec` lays out, in map cells (`MAP_SCALE` a dish cell).
pub fn map(spec: &Spec) -> Map {
    let s = MAP_SCALE;
    let (w, h) = ((W * s) as usize, (H * s) as usize);
    let wall = WALL * s;
    let ground: Vec<u8> = (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as f32, (i / w) as f32);
            if x < wall || y < wall || x >= w as f32 - wall || y >= h as f32 - wall {
                G_ROCK
            } else {
                0
            }
        })
        .collect();
    let plants: Vec<u8> = match spec.ground {
        Ground::Barren => Vec::new(),
        Ground::Meadow | Ground::Wet => {
            let kind = if spec.ground == Ground::Wet { plants::REEDS } else { plants::MEADOW };
            ground
                .iter()
                .enumerate()
                .map(|(i, &g)| {
                    if g & G_ROCK != 0 {
                        return 0;
                    }
                    // Patchy, as a planet's grass is: mostly thick, a few
                    // thin spots.
                    let n = hash(spec.seed ^ 0x5EED, i as u64);
                    plants::pack(kind, 0.55 + 0.45 * n)
                })
                .collect()
        }
    };
    let (lx, ly) = spec.landing();
    let mid = H / 2.0;
    let far = far();
    let at = |x: f32, y: f32| (x * s, y * s);
    let crystal = |x: f32, y: f32, r: f32, charge: f32| Crystal { x: x * s, y: y * s, r: r * s, charge };
    let mut items = Items { landing: Some(at(lx, ly)), flora: Some(match spec.ground {
        Ground::Meadow => 0,
        Ground::Barren => 1,
        Ground::Wet => 2,
    }), ..Items::default() };
    if spec.ground == Ground::Wet {
        items.moisture = Some((0.7, 0.1));
    }
    let tx = (lx + spec.dist).min(far);
    match spec.preset {
        Preset::Lump => {
            items.crystals.push(crystal(tx, mid, 3.5, 256.0));
            items.moulds.push(at(tx, mid));
        }
        Preset::Charge => {
            // Its start's food first (the world puts the crystal nearest
            // the first start first, `BigDish::map_piles`), then the bait
            // behind the line, bigger and richer. Home sits 8 cells past
            // the distance. The first build's far wall took the raid 9 s to
            // come in range, half a Trial; from 12-03 the box starts it at
            // the far end again and the squad walks out to meet it.
            let home = (tx + 8.0).min(far);
            items.crystals.push(crystal(home, mid, 3.0, 128.0));
            items.crystals.push(crystal(WALL + 4.0, mid, 3.5, 512.0));
            for k in 0..3 {
                items.moulds.push(at(home, mid + (k as f32 - 1.0) * 8.0));
            }
        }
        Preset::Mesh => {
            let x0 = (lx + spec.dist * 0.6).min(far - 10.0);
            items.crystals.push(crystal((x0 + far) / 2.0, mid, 3.0, 192.0));
            for k in 0..14u64 {
                let x = x0 + (far - x0) * hash(spec.seed, 2 * k);
                let y = WALL + 4.0 + (H - 2.0 * WALL - 8.0) * hash(spec.seed, 2 * k + 1);
                items.moulds.push(at(x, y));
            }
        }
        Preset::Cord => {
            // At least `CORD` cells long: from the far end, a cord down the
            // box toward the line (one start, not a cord, before 12-03).
            items.crystals.push(crystal(far, mid, 3.5, 256.0));
            let mut x = tx.min(far - CORD);
            while x <= far {
                items.moulds.push(at(x, mid));
                x += 3.0;
            }
        }
    }
    Map { w, h, ground, plants, height: Vec::new(), crag: Vec::new(), scarp: Vec::new(), damp: Vec::new(), scree: Vec::new(), items }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mould::map::standable;

    #[test]
    fn every_box_has_food_a_slime_start_and_a_landing_inside_its_wall() {
        for preset in Preset::ALL {
            for ground in Ground::ALL {
                for dist in [10.0, 20.0, FAR] {
                    let spec = Spec { preset, ground, dist, ..Spec::default() };
                    let m = map(&spec);
                    assert_eq!((m.w % 4, m.h % 4), (0, 0), "whole dish cells");
                    assert!(!m.items.crystals.is_empty() && !m.items.moulds.is_empty(), "{spec:?}");
                    let ok = |(x, y): (f32, f32)| standable(m.ground[y as usize * m.w + x as usize]);
                    assert!(ok(m.items.landing.unwrap()), "{spec:?}: landing on rock");
                    for &p in &m.items.moulds {
                        assert!(ok(p), "{spec:?}: a start on rock at {p:?}");
                    }
                    for c in &m.items.crystals {
                        assert!(ok((c.x, c.y)), "{spec:?}: food on rock");
                    }
                    assert_eq!(m.plants.is_empty(), ground == Ground::Barren);
                }
            }
        }
    }

    #[test]
    fn a_spec_reads_back_from_its_words() {
        let spec = Spec { tier: Tier::Sporer, preset: Preset::Cord, dist: 35.0, ground: Ground::Wet, squad: 6, walk: false, dummy: true, curve: 3.0, seed: 9 };
        assert_eq!(Spec::parse(&spec.words()), Ok(spec));
        assert_eq!(Spec::parse(&Spec::default().words()), Ok(Spec::default()));
        assert_eq!(Spec::parse("charge"), Ok(Spec { preset: Preset::Charge, ..Spec::default() }));
        assert!(Spec::parse("lumpy").is_err());
    }
}
