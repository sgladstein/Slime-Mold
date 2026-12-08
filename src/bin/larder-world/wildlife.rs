//! The window's wildlife (Scott's card 2026-12-08 20:42Z: grazers, birds
//! and fish built together): `world::fauna`'s animals made for each map,
//! stepped by game time and fed what the game shows each frame, then
//! drawn as marks (`App::marks`). Nothing the game reads comes from here.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use pixels::wgpu;
use slime_mould::gpu::larder_world::GpuWorld;
use slime_mould::gpu::Engine;
use slime_mould::mould::larder_world::{Game, World};
use slime_mould::world::fauna::{Bullet, Drawn, Fauna, Ground, Now, Shot, SlimeGrid};

/// How often the animals look at the slime again, game seconds.
const SLIME_EVERY: f32 = 0.5;
/// Frames the animals wait for their first look at the slime before
/// they are made without it (it is in within a frame or two).
const WAIT_FRAMES: u32 = 30;
/// Animals made after the game's first moments fade in over this long.
const FADE_IN: f32 = 1.2;

/// Off only for timing it (`LARDER_WILDLIFE=0`, the 1070's A/B); on in play.
/// With it, `LARDER_WILDLIFE_LOG` (counts, cost) and `LARDER_WILDLIFE_DUMP=FILE`
/// (each frame's animals), read once.
struct Env {
    on: bool,
    log: bool,
    dump: Option<String>,
}

fn env() -> &'static Env {
    static ENV: std::sync::OnceLock<Env> = std::sync::OnceLock::new();
    ENV.get_or_init(|| Env {
        on: std::env::var("LARDER_WILDLIFE").map_or(true, |v| v != "0"),
        log: std::env::var("LARDER_WILDLIFE_LOG").is_ok(),
        dump: std::env::var("LARDER_WILDLIFE_DUMP").ok(),
    })
}

/// The animals' own look at the slime: the engine's walkers a fine cell
/// (`Engine::occ`) copied to a buffer of their own and mapped when the GPU
/// gets to it, never waited for. Not `World::mould_grid` (the review,
/// 12-08): the grid the world holds is the square the game's rules last
/// asked for, and in ordinary play none may be asked for at all, so the
/// animals grazed on the slime; and asking for one would change what the
/// rules' next ask reads (a held grid, not a fresh read-back), so a game
/// played with the animals would part from its replay without them.
struct SlimeEye {
    buf: Option<wgpu::Buffer>,
    ready: Arc<AtomicBool>,
    /// A copy is out, and frames since it was asked for.
    out: Option<u32>,
    asked: f32,
}

impl SlimeEye {
    fn new() -> Self {
        SlimeEye { buf: None, ready: Arc::new(AtomicBool::new(false)), out: None, asked: f32::NEG_INFINITY }
    }

    /// A fresh copy asked for, once each `SLIME_EVERY` game seconds.
    fn ask(&mut self, e: &Engine, cells: usize, t: f32) {
        if self.out.is_some() || (t - self.asked < SLIME_EVERY && t >= self.asked) {
            return;
        }
        let bytes = ((cells * 4) as u64).min(e.occ.size()) & !3;
        if bytes == 0 {
            return;
        }
        if self.buf.as_ref().is_none_or(|b| b.size() != bytes) {
            self.buf = Some(e.device.create_buffer(&wgpu::BufferDescriptor { label: Some("wildlife slime"), size: bytes, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }));
        }
        let Some(buf) = self.buf.as_ref() else { return };
        let mut enc = e.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("wildlife slime") });
        enc.copy_buffer_to_buffer(&e.occ, 0, buf, 0, bytes);
        e.queue.submit([enc.finish()]);
        self.ready.store(false, Ordering::Release);
        let ready = Arc::clone(&self.ready);
        buf.map_async(wgpu::MapMode::Read, .., move |r| {
            if r.is_ok() {
                ready.store(true, Ordering::Release);
            }
        });
        self.out = Some(0);
        self.asked = t;
    }

    /// The copy, once in, summed in squares of `bin` fine cells.
    fn take(&mut self, e: &Engine, w: usize, h: usize, bin: usize) -> Option<Vec<u32>> {
        let n = self.out?;
        let _ = e.device.poll(wgpu::PollType::Poll);
        if !self.ready.load(Ordering::Acquire) {
            // One that never comes (a lost device): drop it, ask again.
            self.out = if n > 240 { None } else { Some(n + 1) };
            if self.out.is_none() {
                self.buf = None;
            }
            return None;
        }
        let buf = self.buf.as_ref()?;
        let gw = w.div_ceil(bin);
        let mut grid = vec![0u32; gw * h.div_ceil(bin)];
        {
            let m = buf.get_mapped_range(..);
            for (i, c) in m.chunks_exact(4).take(w * h).enumerate() {
                let n = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
                if n > 0 {
                    grid[(i / w / bin) * gw + (i % w) / bin] += n;
                }
            }
        }
        buf.unmap();
        self.out = None;
        Some(grid)
    }
}

pub(super) struct Wildlife {
    /// The animals, once the first look at the slime is in.
    fauna: Option<Fauna>,
    /// The map it was made for (size, trees, landing).
    key: u64,
    eye: SlimeEye,
    /// Frames drawn while waiting for the first look.
    waited: u32,
    last_t: f32,
    /// The game's own time at the last frame: a new step's shots are fed
    /// once (the game keeps a step's shots for every frame drawn after it).
    last_game: f32,
    bare_t: f32,
    walls: u32,
    pub(super) ground: Vec<Drawn>,
    pub(super) air: Vec<Drawn>,
    /// Shots and bullets as `Now` takes them (kept to save allocating).
    shots: Vec<Shot>,
    bullets: Vec<Bullet>,
    soldiers: Vec<(f32, f32, bool)>,
    /// Its cost (the log): ms summed, the most, frames; and making it.
    ms: (f64, f64, u64),
    made_ms: f64,
    /// When they were made, and how much of them shows now.
    made_t: f32,
    pub(super) fade: f32,
}

fn map_key(g: &Game<GpuWorld>) -> u64 {
    let d = &g.world.e.dish;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    mix(d.w as u64);
    mix(d.h as u64);
    for &((x, y), r) in d.trunks().iter().take(64) {
        mix(x.to_bits() as u64);
        mix(y.to_bits() as u64);
        mix(r.to_bits() as u64);
    }
    if let Some((x, y)) = d.landing {
        mix(x.to_bits() as u64);
        mix(y.to_bits() as u64);
    }
    for &(x, y) in d.piles.iter().take(16) {
        mix(x.to_bits() as u64);
        mix(y.to_bits() as u64);
    }
    h
}

/// The animals made for `g`'s map, with the slime as `grid` shows it
/// (squares of `bin` fine cells), if in.
fn make(g: &Game<GpuWorld>, depth: &[u8], t: f32, key: u64, grid: Option<&[u32]>, bin: usize) -> Fauna {
    let d = &g.world.e.dish;
    let scale = g.world.scale().max(1.0);
    let trees = d.trunks();
    // the slime's starts are dish cells
    let nests: Vec<(f32, f32)> = d.homes.iter().map(|&(x, y)| (x * scale, y * scale)).collect();
    // (`crystals()` holds each one's charge; its radius is `crystal_r`.)
    let crystals: Vec<((f32, f32), f32)> = g.world.crystals().iter().enumerate().map(|(i, c)| (c.0, g.world.crystal_r(i))).collect();
    let flow: Vec<u8> = (0..d.w * d.h).map(|i| if d.wet.get(i).copied().unwrap_or(false) { depth.get(i).copied().unwrap_or(0) } else { 0 }).collect();
    let ground = Ground {
        w: d.w,
        h: d.h,
        u: (scale * g.rules.touch / 3.0).max(0.25),
        wet: &d.wet,
        rock: &d.rock,
        wall: &d.wall,
        plant: &d.plant,
        flow: &flow,
        crystals: &crystals,
        trees: &trees,
        landing: g.world.landing(),
        nests: &nests,
        flora: d.flora_of,
        seed: key,
    };
    let soldiers: Vec<(f32, f32, bool)> = g.soldiers.iter().map(|s| (s.x, s.y, s.alive)).collect();
    let bare = g.world.trees_bare();
    let gw = d.w.div_ceil(bin);
    let slime = grid.filter(|v| !v.is_empty() && gw > 0).map(|v| SlimeGrid { counts: v, gw, bin: bin as f32 });
    let seen = slime.is_some();
    let now = Now { t, soldiers: &soldiers, stepped: true, shots: &[], bullets: &[], bare: (!bare.is_empty()).then_some(bare.as_slice()), slime, wall: None };
    let made = std::time::Instant::now();
    let f = Fauna::new(&ground, &now);
    if env().log {
        let made = made.elapsed().as_secs_f64() * 1e3;
        let (gz, bd, fi) = f.counts();
        println!("wildlife: {gz} grazers, {bd} birds, {fi} fish (u {:.2}, map {}x{}, made at t {t:.2} in {made:.1} ms, slime seen {seen})\n{}\n{}", ground.u, d.w, d.h, f.survey(), f.where_());
    }
    f
}

/// The animals to game time `t` (the game's time and the share of a step
/// drawn between steps), made anew for a new map.
pub(super) fn frame(w: &mut Option<Wildlife>, g: &Game<GpuWorld>, depth: &[u8], t: f32) {
    let d = &g.world.e.dish;
    // The caves and the core keep none (`world::fauna`): skip the reads too.
    if !env().on || matches!(d.flora_of, Some(6) | Some(7)) {
        *w = None;
        return;
    }
    let t0 = std::time::Instant::now();
    let key = map_key(g);
    if w.as_ref().is_some_and(|x| x.key != key || t + 0.5 < x.last_t) {
        *w = None;
    }
    let x = w.get_or_insert_with(|| Wildlife {
        fauna: None,
        key,
        eye: SlimeEye::new(),
        waited: 0,
        last_t: t,
        last_game: g.time(),
        bare_t: t,
        walls: g.walls,
        ground: Vec::new(),
        air: Vec::new(),
        shots: Vec::new(),
        bullets: Vec::new(),
        soldiers: Vec::new(),
        ms: (0.0, 0.0, 0),
        made_ms: 0.0,
        made_t: t,
        fade: 1.0,
    });
    let bin = (g.world.scale().max(1.0) as usize).max(1);
    let e = &g.world.e;
    let grid = x.eye.take(e, d.w, d.h, bin);
    x.eye.ask(e, d.w * d.h, t);
    let Some(fauna) = x.fauna.as_mut() else {
        // Made once the slime is seen, so none is put down on it.
        if grid.is_none() && x.waited < WAIT_FRAMES {
            x.waited += 1;
            return;
        }
        x.fauna = Some(make(g, depth, t, key, grid.as_deref(), bin));
        x.made_t = t;
        x.made_ms = t0.elapsed().as_secs_f64() * 1e3;
        x.last_t = t;
        x.last_game = g.time();
        x.bare_t = t;
        x.walls = g.walls;
        draw(x, t, t0);
        return;
    };
    let stepped = g.time() > x.last_game;
    x.shots.clear();
    x.bullets.clear();
    if stepped {
        for s in &g.last_shots {
            let by = match (s.by, s.turret) {
                (Some(k), _) => k as u32,
                (None, Some(k)) => 100_000 + k as u32,
                _ => 200_000,
            };
            x.shots.push((s.from, s.to, s.fired, by));
        }
        for b in &g.bullets {
            x.bullets.push((b.at, b.dir, b.left));
        }
    }
    x.soldiers.clear();
    x.soldiers.extend(g.soldiers.iter().map(|s| (s.x, s.y, s.alive)));
    let bare = (t - x.bare_t >= 1.0).then(|| g.world.trees_bare()).filter(|b| !b.is_empty());
    if bare.is_some() {
        x.bare_t = t;
    }
    let walls = (g.walls != x.walls).then_some(d.wall.as_slice());
    let gw = d.w.div_ceil(bin);
    let slime = grid.as_ref().filter(|v| !v.is_empty() && gw > 0).map(|v| SlimeGrid { counts: v, gw, bin: bin as f32 });
    let now = Now { t, soldiers: &x.soldiers, stepped, shots: &x.shots, bullets: &x.bullets, bare: bare.as_deref(), slime, wall: walls };
    fauna.step(&now);
    x.walls = g.walls;
    x.last_t = t;
    x.last_game = g.time();
    draw(x, t, t0);
}

/// This frame's animals to draw, and the log's lines.
fn draw(x: &mut Wildlife, t: f32, t0: std::time::Instant) {
    let Some(fauna) = x.fauna.as_ref() else { return };
    x.fade = if x.made_t < 0.3 { 1.0 } else { ((t - x.made_t) / FADE_IN).clamp(0.0, 1.0) };
    x.ground.clear();
    x.air.clear();
    fauna.drawn(&mut x.ground, &mut x.air);
    // Each frame's animals as drawn, one line a frame (`LARDER_WILDLIFE_DUMP=FILE`:
    // for checking a film; kind x y heading size p0..p3, world cells).
    if let Some(path) = &env().dump {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let mut line = format!("t {t:.4}");
            for a in x.ground.iter().chain(x.air.iter()) {
                line += &format!(" | {} {:.2} {:.2} {:.3} {:.2} {:.2} {:.2} {:.2} {:.2}", a.kind, a.at.0, a.at.1, a.heading, a.size, a.p[0], a.p[1], a.p[2], a.p[3]);
            }
            let _ = writeln!(f, "{line}");
        }
    }
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    x.ms.0 += ms;
    x.ms.1 = x.ms.1.max(ms);
    x.ms.2 += 1;
    if x.ms.2.is_multiple_of(300) && env().log {
        let (gz, bd, fi) = fauna.counts();
        println!("wildlife t {t:.1}: {:.3} ms a frame mean, {:.2} most (the first, making them: {:.1} ms); {gz} grazers, {bd} birds, {fi} fish; drawn {} + {}", x.ms.0 / x.ms.2 as f64, x.ms.1, x.made_ms, x.ground.len(), x.air.len());
        x.ms = (0.0, 0.0, 0);
    }
}
