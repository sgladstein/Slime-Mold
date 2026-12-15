//! **Save and resume A** (Milestone 2, Direction 2026-11-24): the GPU
//! world written out mid-planet and read back into a fresh world built for
//! the same planet, so a quit keeps the planet as it was, not only the run
//! (step C relanded it fresh).
//!
//! The engine's buffers are read back whole and written again with
//! `write_buffer`; its CPU-side fields go through serde one by one, in a
//! fixed order (`snap_fields!`). The macro destructures the struct with no
//! `..`, so a field added to `Engine` or `GpuWorld` does not compile until
//! it is listed as a buffer, a handle (rebuilt with the world, not saved)
//! or a value.
//!
//! A save is only read by the build that wrote it (`Game::save`'s header
//! carries the build's commit): bincode has no field names, so any change
//! to a saved struct reads as garbage, and a save from another build falls
//! back to step C's reland.

use super::super::Engine;
use super::GpuWorld;
use pixels::wgpu;
use serde::{de::DeserializeOwned, Serialize};

/// One value, appended.
pub fn put<T: Serialize + ?Sized>(out: &mut Vec<u8>, v: &T) -> Result<(), String> {
    bincode::serialize_into(out, v).map_err(|e| format!("save: {e}"))
}

/// The next value, read off the front of `r`.
pub fn get<T: DeserializeOwned>(r: &mut &[u8]) -> Result<T, String> {
    bincode::deserialize_from(r).map_err(|e| format!("load: {e}"))
}

/// A save being written: the values in `out`, and each buffer's copy
/// queued on the GPU with the place in `out` where its bytes go. All the
/// copies go in one submission, so a save waits for the GPU once, and
/// only when the bytes are wanted (`Copies::bytes`, on the window's
/// writer thread for F9 and the autosave). Until 2026-11-30 every buffer
/// was read back on its own, each a wait: 7.7 MB took ~50 ms on the 1070
/// (#757), too long a hitch for a save taken in play.
struct Sink {
    out: Vec<u8>,
    holes: Vec<(usize, wgpu::Buffer)>,
    enc: wgpu::CommandEncoder,
}

impl Sink {
    fn new(device: &wgpu::Device) -> Self {
        Sink { out: Vec::new(), holes: Vec::new(), enc: device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("save") }) }
    }

    /// A buffer, as bincode writes `Option<Vec<u8>>`: None for one the GPU
    /// can't copy out (a uniform with no COPY_SRC, refilled every frame
    /// anyway), else Some, its length and (later) its bytes.
    fn buffer(&mut self, device: &wgpu::Device, b: &wgpu::Buffer) -> Result<(), String> {
        if !b.usage().contains(wgpu::BufferUsages::COPY_SRC) {
            return put(&mut self.out, &None::<Vec<u8>>);
        }
        let size = b.size();
        put(&mut self.out, &1u8)?;
        put(&mut self.out, &size)?;
        let staging = device.create_buffer(&wgpu::BufferDescriptor { label: Some("save copy"), size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        self.enc.copy_buffer_to_buffer(b, 0, &staging, 0, size);
        self.holes.push((self.out.len(), staging));
        Ok(())
    }
}

/// A GPU world's state with its buffers' copies on their way
/// (`GpuWorld::save_later`).
pub struct Copies {
    out: Vec<u8>,
    holes: Vec<(usize, wgpu::Buffer)>,
    device: wgpu::Device,
}

impl crate::mould::larder_world::Pending for Copies {
    fn bytes(self: Box<Self>) -> Result<Vec<u8>, String> {
        let Copies { out, holes, device } = *self;
        for (_, b) in &holes {
            b.map_async(wgpu::MapMode::Read, .., |r| r.expect("map"));
        }
        device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("save: {e}"))?;
        let total = out.len() + holes.iter().map(|(_, b)| b.size() as usize).sum::<usize>();
        let mut all = Vec::with_capacity(total);
        let mut at = 0;
        for (hole, b) in &holes {
            all.extend_from_slice(&out[at..*hole]);
            all.extend_from_slice(&b.get_mapped_range(..));
            b.unmap();
            at = *hole;
        }
        all.extend_from_slice(&out[at..]);
        Ok(all)
    }
}

fn write_back(queue: &wgpu::Queue, b: &wgpu::Buffer, bytes: Option<Vec<u8>>, name: &str) -> Result<(), String> {
    let Some(bytes) = bytes else { return Ok(()) };
    if bytes.len() as u64 != b.size() {
        return Err(format!("load: buffer {name} is {} bytes, the save has {}", b.size(), bytes.len()));
    }
    if !b.usage().contains(wgpu::BufferUsages::COPY_DST) {
        return Err(format!("load: buffer {name} can't be written"));
    }
    queue.write_buffer(b, 0, &bytes);
    Ok(())
}

/// `save` and `load` for a struct: `buffers` read back, `pairs` the
/// ping-pong pairs (`[wgpu::Buffer; 2]`), `skip` not saved, `values`
/// through serde. Every field must be named once.
macro_rules! snap_fields {
    ($ty:ident { buffers: [$($b:ident),* $(,)?], pairs: [$($p:ident),* $(,)?], skip: [$($h:ident),* $(,)?], values: [$($v:ident),* $(,)?] $(,)? }) => {
        impl $ty {
            #[allow(clippy::redundant_locals)]
            fn snap_save(&self, device: &wgpu::Device, sink: &mut Sink) -> Result<(), String> {
                let _ = device;
                let $ty { $($b,)* $($p,)* $($h: _,)* $($v,)* } = self;
                $( sink.buffer(device, $b)?; )*
                $( for b in $p.iter() { sink.buffer(device, b)?; } )*
                $( put(&mut sink.out, $v)?; )*
                Ok(())
            }
            fn snap_load(&mut self, queue: &wgpu::Queue, r: &mut &[u8]) -> Result<(), String> {
                let _ = queue;
                let $ty { $($b,)* $($p,)* $($h: _,)* $($v,)* } = self;
                $( write_back(queue, $b, get(r)?, stringify!($b))?; )*
                $( for b in $p.iter() { write_back(queue, b, get(r)?, stringify!($p))?; } )*
                $( *$v = get(r)?; )*
                Ok(())
            }
        }
    };
}

snap_fields!(Engine {
    buffers: [
        params, walkers, state, occ, agar, lay, pile, reached, frame, hud, sick, age, grass, spec, energy, share, body, news, crater, ground, charge,
        health, bites, pcell, piles, wstat, wb, sq, kills, hits, look,
    ],
    pairs: [trail, scent, germ, species],
    // The crystals' levels are in `piles`; the game sets them again.
    // Whether frames draw is the process's (`gpu::set_no_draw`).
    // The far smell's sources are in `news` already; the game sets them
    // again within 2 s (`World::set_far_field`).
    // The flora's words are in `news`; the game sets them again each turn
    // (`World::set_flora`), so the save's format is unchanged.
    // Thrown slime's slide is the Larder world's (`GpuWorld::of` turns
    // it on), and a burst's sight lasts its own passes (12-12), so the
    // save's format is unchanged. Whether the front's walkers condense is
    // the settings' (`front_no_cond`), set again with them.
    skip: [device, queue, groups, sorter, pile_levels, draws, food_src, flora, fling_slide, sight, front_no_cond],
    values: [
        grows, energy_flows, gas_at, gas_until, gas_immune, mind_rest, clouds, minds, mind_until, lured, hunted, waved, wave_w, heart, strikers, striker_held,
        forted, clouded, cloud_until, cloud_top, cloud_at, withers, reach, specks, lumps_on, lunge_bites, plant_no_clear, dense_at, plant_at, crust_at, shield_at, shield_live, plants,
        fire_on, trees, setting, plant_every, plant_sub, crater_steps, scorched, garden, ceiling_on, tends, ntend, npc, npiles, walled, ground_world, flows,
        squad, shot_sink, spray, squad_due, squad_one, squad_on, grid, n_hits, converts, boxes, outside, nsp, kinds, exploring, seeded, dish,
        dropped, n, cells, done, crowd_ok, jumps, crowd, per, cycles, alarmed,
    ],
});

snap_fields!(GpuWorld {
    buffers: [],
    pairs: [],
    // `e` is saved on its own (it holds the device). The readout, the
    // cell staging, the wall gather, the burst snaps and the command
    // buffers held back are a frame's machinery: idle between frames
    // (`GpuWorld::save_state` flushes first) and built again as needed.
    // The wall cells are found again from the dish (`walls_new`, set
    // by the load). The wait counters are the window's timing, not the
    // game's. The grid's id is new with every load (`grid_id`). The
    // front's counts are the next frame's readout (`front`).
    skip: [e, shared, ro, setc, walls, walls_new, tree_read, stamps, laps, profile, later, snaps, waits, wait_ms, grid_id, shield_press, front],
    values: [
        s, go_base, sub, crystals, living, ate, ate_mark, covered, dread, cells, garden, sort, own, asleep, step_base, scarred, shrug, lumps, broken, want, grid, spread, struck,
        fire_new, burn_dirty, bites_mark, bites, life_mark, life, specks, ready, reached, walls_owed, tree_bare, tree_got, tree_sec,
    ],
});

impl GpuWorld {
    /// Every share of the running step sent, and an error if a frame's
    /// results are still out (a save is taken between frames).
    fn settle(&self) -> Result<(), String> {
        self.flush();
        if self.ro.busy || self.setc.due.get() {
            return Err("save: a frame is still running".into());
        }
        Ok(())
    }

    /// The world's whole state, between frames.
    pub fn save_bytes(&mut self) -> Result<Vec<u8>, String> {
        use crate::mould::larder_world::Pending;
        Box::new(self.save_copies()?).bytes()
    }

    /// The world's state with its buffers' copies queued on the GPU and
    /// not yet waited for (`World::save_later`).
    pub fn save_copies(&mut self) -> Result<Copies, String> {
        self.settle()?;
        // A wall read still out (`keep` starts it after a frame and takes
        // it at the next) is owed again by the loaded world, which builds
        // its wall cells afresh: its mirror catches up a step after it.
        if self.walls.as_ref().is_some_and(|w| w.1.pending()) {
            self.walls_owed = true;
        }
        // A tree read still out is taken now (waited for), and the loaded
        // world puts it in at the readout this one would (`keep_trees`).
        if let Some(g) = self.tree_read.as_ref().filter(|g| g.pending()) {
            if let Some((words, _)) = g.read_taken(&self.e.device) {
                self.tree_got = Some(words.chunks_exact(4).map(|b| (u32::from_le_bytes(b.try_into().unwrap()) >> 16) & 0xFF != 0).collect());
            }
        }
        let (device, queue) = (self.e.device.clone(), self.e.queue.clone());
        let mut sink = Sink::new(&device);
        self.e.snap_save(&device, &mut sink)?;
        self.snap_save(&device, &mut sink)?;
        let Sink { out, holes, enc } = sink;
        queue.submit([enc.finish()]);
        Ok(Copies { out, holes, device })
    }

    /// Reads `save_bytes`' output into this world, which must be built for
    /// the same planet (the buffers' sizes are checked).
    pub fn load_bytes(&mut self, mut r: &[u8]) -> Result<(), String> {
        self.settle()?;
        let queue = self.e.queue.clone();
        self.e.snap_load(&queue, &mut r)?;
        self.snap_load(&queue, &mut r)?;
        // The wall gather is built again from the loaded dish.
        self.walls = None;
        self.walls_new = true;
        self.grid_id = super::next_grid_id();
        queue.submit([]);
        if !r.is_empty() {
            return Err(format!("load: {} bytes left over", r.len()));
        }
        Ok(())
    }
}
