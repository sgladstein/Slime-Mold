//! **The slime eats your dead** (2026-11-28, Enemy; the owner, 22:10Z:
//! "Slime should consume my dead soldiers").
//!
//! A fallen soldier is meat. From the moment it falls its body smells of
//! food, as Starfall's ore does (a unit with a smell and no gun, so the
//! slime's own scent field carries it: no new engine rule), and the calm
//! slime near it streams onto it. Every walker touching the body eats
//! `eat` a second (times the slime's mass, as the ore's eating), so a
//! thick body strips one in a few seconds and a stray walker nibbles. The
//! body shrinks and its pool fades as it goes (the window's fallen mark,
//! `Game::body_left`), and when it is gone nothing is left on the ground.
//! What the slime eats feeds its surge meter (`Game::surge_meter`), as a
//! crystal's food does: a body worth `worth` brings the next surge on by
//! `worth` / `Rules::charge` of a surge's food, so the dead you leave in
//! the slime bring its next attack sooner.
//!
//! A body is a unit to the frame (`Who::Body`), after every other kind, so
//! a full frame (`squad::UNITS_MAX`) drops bodies first; the charge's
//! paths leave it out (the slime eats it, it does not charge it).

use crate::mould::squad::{self, UnitIn};

use super::buildings::Who;
use super::{Game, World};

/// The dead as meat. On in a run (`run::ENEMY_RULES`), off here.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct BodyRules {
    pub on: bool,
    /// Food in a body, in crystal charge (`Rules::charge` a surge's unit).
    pub worth: f32,
    /// Food a second each walker on it eats, times the slime's mass.
    pub eat: f32,
    /// Its smell, times a soldier's (`Rules::smell`), and its reach in
    /// dish cells: the ore's.
    pub smell: f32,
    pub smell_r: f32,
    /// The body's touch radius, in soldier touch radii (`Rules::touch`):
    /// a little wider than the living's, as it lies flat.
    pub touch: f32,
}

impl Default for BodyRules {
    fn default() -> Self {
        BodyRules { on: false, worth: 60.0, eat: 4.0, smell: 3.0, smell_r: 8.0, touch: 2.0 }
    }
}

/// Each soldier's body: food left (None while it stands, or with the rule
/// off when it fell).
#[derive(Clone, Debug, Default)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Fallen {
    pub left: Vec<Option<f32>>,
    /// Food eaten off bodies this planet, and bodies eaten to nothing.
    pub eaten: f32,
    pub gone: u32,
}

impl<W: World> Game<W> {
    /// The units the frame sends for the dead: each smells and reads the
    /// walkers on it. A soldier fallen since the last frame becomes a body
    /// worth `worth` here.
    pub(super) fn body_units(&mut self, units: &mut Vec<UnitIn>, who: &mut Vec<Who>, from: &mut Vec<Option<usize>>) {
        let r = self.rules.bodies;
        if !r.on {
            return;
        }
        let n = self.soldiers.len();
        self.fallen.left.resize(n, None);
        let sc = self.world.scale();
        for k in 0..n {
            let s = self.soldiers[k];
            if s.alive {
                self.fallen.left[k] = None;
                continue;
            }
            let left = *self.fallen.left[k].get_or_insert(r.worth);
            if left <= 0.0 || units.len() >= squad::UNITS_MAX {
                continue;
            }
            units.push(UnitIn {
                x: s.x,
                y: s.y,
                touch: r.touch * self.rules.touch * sc,
                smell_r: r.smell_r * sc,
                smell: self.world.food_deposit() * self.rules.smell * r.smell * self.rules.frame_ticks as f32,
                ..UnitIn::default()
            });
            who.push(Who::Body(k));
            from.push(None);
        }
    }

    /// Body `k` this frame: the `touching` walkers on it eat it, and what
    /// they eat feeds the surge.
    pub(super) fn body_out(&mut self, k: usize, touching: u32, dt: f32) {
        let r = self.rules.bodies;
        let Some(Some(left)) = self.fallen.left.get(k).copied() else { return };
        let ate = (touching as f32 * r.eat * self.rules.mass * dt).min(left);
        if ate <= 0.0 {
            return;
        }
        let now = left - ate;
        self.fallen.left[k] = Some(now);
        self.fallen.eaten += ate;
        if now <= 0.0 {
            self.fallen.gone += 1;
        }
        self.surge_meter += ate / self.rules.charge.max(1e-6);
    }

    /// How much of soldier `k`'s body is left, 0 to 1: 1 while it stands
    /// or with the rule off, 0 once the slime has eaten it.
    pub fn body_left(&self, k: usize) -> f32 {
        let r = self.rules.bodies;
        match self.fallen.left.get(k).copied().flatten() {
            Some(left) if r.on && r.worth > 0.0 => (left / r.worth).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    /// Food eaten off bodies this planet and bodies eaten to nothing.
    pub fn bodies_eaten(&self) -> (f32, u32) {
        (self.fallen.eaten, self.fallen.gone)
    }
}
