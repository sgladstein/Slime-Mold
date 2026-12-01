//! **The endless game as text another build can read** (2026-12-01, the
//! owner's 15:28Z ask: "Endless mode should save your run when you quit to
//! resume later").
//!
//! The window's `endless.sav` is the whole game (`snap`), and only the
//! build that wrote it can read it: any change to a saved struct or to the
//! engine's buffers reads as garbage, so `snap` refuses another build's.
//! `play.cmd` pulls main on most launches, so a game quit one evening was
//! usually a build behind the next. This is the layer that survives: the
//! board between waves as plain `key=value` and `b ...` lines, words a
//! later build still knows, read onto a fresh landing of the same map
//! (`endless_map::map` by the run's seed).
//!
//! What comes back: the waves sent and held (and with them the slime's
//! ceiling, `Game::endless_growth`, and the shop's depth), the bank, the
//! beacon's health, every standing building at its place, level and
//! health with its own turret loadout and gun, and soldiers up to the
//! number alive. What doesn't: the slime itself (it lands fresh on its
//! nests and the build phase's refill grows it to the wave's ceiling), a
//! wave under way (it starts again as a build phase), walls' holes (each
//! wall stands whole), ghosts (their price goes back to the bank), mines
//! and tools in hand, the squads' split and orders.

use super::endless::Phase;
use super::{Building, Cmd, Game, Kind, World};

/// The board's first line; a new layout bumps the number.
pub const BOARD_HEAD: &str = "plasmodia endless board 1";

impl<W: World> Game<W> {
    /// The endless game's board as text (`BOARD_HEAD`), or None off the
    /// mode or before the beacon stands.
    pub fn endless_board(&self) -> Option<String> {
        let e = self.endless.as_ref()?;
        let beacon = self.buildings.get(e.beacon)?;
        let mut s = format!("{BOARD_HEAD}\n");
        let mut put = |k: &str, v: String| s.push_str(&format!("{k}={v}\n"));
        put("wave", e.wave.to_string());
        put("held", e.held.to_string());
        put("returned", e.returned.to_string());
        put("over", e.over.to_string());
        put("bosses_formed", e.bosses_formed.to_string());
        put("bank", format!("{:.1}", self.bank));
        put("beacon_hp", format!("{:.1}", beacon.hp));
        put("soldiers", self.army().to_string());
        // A ghost's price back to the bank (`unbuild`'s refund).
        let ghosts: f32 = self.buildings.iter().filter(|b| b.alive && b.built < 1.0 && b.kind != Kind::Beacon).map(|b| self.build_price(b.kind, b.at)).sum();
        put("ghosts", format!("{ghosts:.1}"));
        for (k, b) in self.buildings.iter().filter(|b| b.alive && b.built >= 1.0 && b.kind != Kind::Beacon).enumerate() {
            let k = k as u32;
            let to = if let Kind::Wall { to } = b.kind { format!(" {} {}", to.0, to.1) } else { String::new() };
            s.push_str(&format!("b {} {} {}{to} hp={:.1} max={:.1} level={} door={} slot={} on={}\n", b.kind.name(), b.at.0, b.at.1, b.hp, b.max_hp, b.level, b.door as u8, b.slot.map_or("-".into(), |v| v.to_string()), b.on as u8));
            // Its own loadout and gun, as the play log's commands write
            // them, `k` the building's place among the `b` lines.
            if b.deck.is_some() || b.loadout.is_some() {
                s.push_str(&format!("{}\n", Cmd::TurretLoad(k, b.loadout, b.deck).to_line()));
                s.push_str(&format!("{}\n", Cmd::TurretArm(k, b.gun).to_line()));
            }
        }
        Some(s)
    }

    /// The board (`endless_board`'s text) read onto this game, an endless
    /// game freshly landed on the same map whose beacon stands (its first
    /// second played). The game goes on in a build phase of
    /// `EndlessRules::first` seconds before the next wave. What is left
    /// out is in the module's note.
    pub fn restore_board(&mut self, text: &str) -> Result<(), String> {
        let mut lines = text.lines();
        if lines.next().map(str::trim) != Some(BOARD_HEAD) {
            return Err(format!("not an endless board (its first line is not \"{BOARD_HEAD}\")"));
        }
        let lines: Vec<&str> = lines.map(str::trim).collect();
        let get = |k: &str| lines.iter().rev().filter_map(|l| l.split_once('=')).find(|(n, _)| *n == k).map(|(_, v)| v.trim());
        let num = |k: &str| get(k).and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
        let food = |k: &str| get(k).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(0.0);
        let t = self.time();
        let first = self.rules.endless.first;
        let e = self.endless.as_mut().ok_or("load: the beacon does not stand yet")?;
        e.wave = num("wave");
        e.held = num("held").min(e.wave);
        e.returned = num("returned");
        e.back = e.wave;
        e.over = num("over");
        e.bosses_formed = num("bosses_formed");
        e.phase = Phase::Build;
        e.until = t + first;
        let beacon = e.beacon;
        if let Some(b) = self.buildings.get_mut(beacon) {
            b.hp = food("beacon_hp").clamp(1.0, b.max_hp);
        }
        self.bank = food("bank") + food("ghosts");
        let mut placed: Vec<usize> = Vec::new();
        for l in &lines {
            if let Some(rest) = l.strip_prefix("b ") {
                if let Some(k) = self.board_building(rest) {
                    placed.push(k);
                }
                continue;
            }
            // A turret's own loadout and gun, by its place among the `b`
            // lines (one that didn't place is skipped).
            match Cmd::parse(l) {
                Some(Cmd::TurretLoad(k, loadout, deck)) => {
                    if let Some(b) = placed.get(k as usize).and_then(|&i| self.buildings.get_mut(i)) {
                        (b.loadout, b.deck) = (loadout, deck);
                    }
                }
                Some(Cmd::TurretArm(k, gun)) => {
                    if let Some(b) = placed.get(k as usize).and_then(|&i| self.buildings.get_mut(i)) {
                        b.gun = gun;
                    }
                }
                _ => {}
            }
        }
        // Soldiers up to the number alive (the landing's squad at least).
        let more = (num("soldiers") as usize).saturating_sub(self.army());
        self.land_at_beacon(more);
        Ok(())
    }

    /// One `b` line's building, standing (a wall writes its cells), or None
    /// for a line this build doesn't read.
    fn board_building(&mut self, line: &str) -> Option<usize> {
        let w: Vec<&str> = line.split_whitespace().collect();
        let f = |i: usize| w.get(i).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite());
        let at = (f(1)?, f(2)?);
        let kind = match *w.first()? {
            "turret" => Kind::Turret,
            "mortar" => Kind::Mortar,
            "sprayer" => Kind::Sprayer,
            "hunter" => Kind::Hunter,
            "lure" => Kind::Lure,
            "pump" => Kind::Pump,
            "outpost" => Kind::Outpost,
            "siren" => Kind::Siren,
            "wall" => Kind::Wall { to: (f(3)?, f(4)?) },
            _ => return None,
        };
        let kv = |k: &str| w.iter().filter_map(|x| x.split_once('=')).find(|(n, _)| *n == k).map(|(_, v)| v);
        let val = |k: &str| kv(k).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite() && *v > 0.0);
        let level = kv("level").and_then(|v| v.parse::<u8>().ok()).unwrap_or(1).max(1);
        let max_hp = val("max")?;
        let crystal = if kind == Kind::Pump { Some(self.pump_crystal(at)?) } else { None };
        let home = if let Kind::Wall { to } = kind { self.wall_home(at, to) } else { (0.0, 0.0) };
        let slot = kv("slot").and_then(|v| v.parse::<u8>().ok());
        let door = kv("door") == Some("1");
        let on = kv("on") != Some("0");
        self.buildings.push(Building { kind, at, hp: 0.0, max_hp, built: 0.0, alive: true, on, working: false, crystal, ready: 0, touching: 0, aim: None, dense: 0, drew: 0.0, level, home, door, next: 0, deck: None, loadout: None, gun: None, slot });
        let k = self.buildings.len() - 1;
        self.raise(k, 1.0);
        self.buildings[k].hp = val("hp").unwrap_or(max_hp).min(max_hp);
        Some(k)
    }
}
