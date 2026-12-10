//! **The GPU's own time a window frame** (Look, sound and frames lane,
//! 2026-12-10), for Auto's World detail (`larder-world`'s `autodetail`).
//!
//! Why: the window's frames are held to vsync, so the interval between
//! them is 16.7 ms whether the frame's work took 9 ms or 16. Auto judged
//! its room for a step up by that interval (`ROOM_MS` 16.0), never had
//! room, and sat at its 40% floor for 88% of the owner's planet seconds
//! from 11-28 to 12-10 (2 step-ups against 57 step-downs). A frame's work
//! on the GPU is what the step above adds to, so it is timed here.
//!
//! How: each piece of the frame's GPU work (a share of the step's ticks,
//! `GpuWorld::send`; the view, canvas and blit, the window's own encoder)
//! is a lap between two timestamps written by empty compute passes, which
//! need only `Features::TIMESTAMP_QUERY` (not the inside-encoder stamps a
//! driver may lack). A lap's stamps sit right around its work in one
//! submit, so the GPU's idle time between submits (the CPU's turn, the
//! wait for vsync) is never counted. The frame's laps are resolved into
//! one of `RING` read buffers and mapped; a later frame reads the sum.
//! Nothing ever waits: a frame whose ring slot is still out is not timed.
//!
//! Rejected: one stamp at the frame's start and one at its end (the
//! GPU idles between them while the CPU prepares the next frame and
//! waits for vsync, which is the very time to be left out); the swap
//! chain's wait (vsync's wait and the GPU's look the same from the CPU).

use pixels::wgpu;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Frames in flight: a frame's stamps are read two or three frames later.
const RING: usize = 4;
/// Laps a frame times; a frame with more (a burst of owed steps, already
/// slow) leaves the rest out. 16 laps of two 8-byte stamps fill a slot's
/// 256 bytes, the resolve's alignment (`QUERY_RESOLVE_BUFFER_ALIGNMENT`).
const LAPS: u32 = 16;
const _: () = assert!((LAPS as u64 * 16).is_multiple_of(wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT));

struct Slot {
    read: wgpu::Buffer,
    ready: Arc<AtomicBool>,
    /// Laps written into this slot's stamps, and whether it is out
    /// (resolved and mapped, not yet read).
    laps: u32,
    out: bool,
}

/// The frame's GPU laps. Shared by the window and the game's
/// `GpuWorld::laps` behind a mutex (each touch is a few microseconds).
pub struct Laps {
    qs: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    slots: Vec<Slot>,
    /// The slot this frame writes, or none if it was still out.
    cur: Option<usize>,
    next: usize,
    /// Nanoseconds a tick of the GPU's timestamp counter.
    period: f64,
    /// The last frame read: its GPU ms.
    last: Option<f32>,
}

pub type SharedLaps = Arc<Mutex<Laps>>;

impl Laps {
    /// None where the device has no timestamps.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<SharedLaps> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let n = RING as u32 * LAPS * 2;
        let qs = device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("laps"), ty: wgpu::QueryType::Timestamp, count: n });
        let size = (LAPS * 2) as u64 * 8;
        let resolve = device.create_buffer(&wgpu::BufferDescriptor { label: Some("laps resolve"), size: size * RING as u64, usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        let slots = (0..RING)
            .map(|_| Slot { read: device.create_buffer(&wgpu::BufferDescriptor { label: Some("laps read"), size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }), ready: Arc::new(AtomicBool::new(false)), laps: 0, out: false })
            .collect();
        let mut l = Laps { qs, resolve, slots, cur: None, next: 0, period: queue.get_timestamp_period() as f64, last: None };
        l.begin();
        Some(Arc::new(Mutex::new(l)))
    }

    /// A new frame's slot, if the one in turn has been read.
    fn begin(&mut self) {
        let i = self.next;
        self.cur = (!self.slots[i].out).then(|| {
            self.slots[i].laps = 0;
            i
        });
    }

    /// The stamps of this frame's next lap, if it has one left.
    fn take(&mut self) -> Option<u32> {
        let i = self.cur?;
        let s = &mut self.slots[i];
        (s.laps < LAPS).then(|| {
            s.laps += 1;
            (i as u32 * LAPS + s.laps - 1) * 2
        })
    }

    /// An empty compute pass that writes stamp `at`.
    fn mark(&self, enc: &mut wgpu::CommandEncoder, at: u32) {
        let w = wgpu::ComputePassTimestampWrites { query_set: &self.qs, beginning_of_pass_write_index: Some(at), end_of_pass_write_index: None };
        drop(enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("lap"), timestamp_writes: Some(w) }));
    }

    /// `cb` as one lap: submitted between its two stamps.
    pub fn submit(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, cb: wgpu::CommandBuffer) -> wgpu::SubmissionIndex {
        let Some(at) = self.take() else { return queue.submit([cb]) };
        let mut a = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("lap start") });
        self.mark(&mut a, at);
        let mut b = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("lap end") });
        self.mark(&mut b, at + 1);
        queue.submit([a.finish(), cb, b.finish()])
    }

    /// A lap inside an encoder the caller fills: its start here, its end
    /// at `end` with the stamp this returns.
    pub fn start(&mut self, enc: &mut wgpu::CommandEncoder) -> Option<u32> {
        let at = self.take()?;
        self.mark(enc, at);
        Some(at + 1)
    }

    pub fn end(&self, enc: &mut wgpu::CommandEncoder, at: Option<u32>) {
        if let Some(at) = at {
            self.mark(enc, at);
        }
    }

    /// The frame is drawn: its laps resolved and asked for, and the next
    /// frame's slot taken. Then the GPU ms of the latest frame read, if
    /// a new one is in (never waits).
    pub fn frame_done(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> Option<f32> {
        if let Some(i) = self.cur.filter(|&i| self.slots[i].laps > 0) {
            let n = self.slots[i].laps * 2;
            let first = i as u32 * LAPS * 2;
            let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("laps resolve") });
            enc.resolve_query_set(&self.qs, first..first + n, &self.resolve, first as u64 * 8);
            enc.copy_buffer_to_buffer(&self.resolve, first as u64 * 8, &self.slots[i].read, 0, n as u64 * 8);
            queue.submit([enc.finish()]);
            let ready = Arc::clone(&self.slots[i].ready);
            self.slots[i].read.map_async(wgpu::MapMode::Read, .., move |r| {
                if r.is_ok() {
                    ready.store(true, Ordering::Release);
                }
            });
            self.slots[i].out = true;
        }
        self.next = (self.next + 1) % RING;
        let _ = device.poll(wgpu::PollType::Poll);
        // The oldest slot first, so `last` is the latest frame.
        let mut got = None;
        for k in 1..=RING {
            let i = (self.next + k) % RING;
            let s = &mut self.slots[i];
            if s.out && s.ready.load(Ordering::Acquire) {
                let t: Vec<u64> = s.read.get_mapped_range(..(s.laps as u64 * 16)).chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
                s.read.unmap();
                s.ready.store(false, Ordering::Release);
                s.out = false;
                let ns: f64 = t.chunks_exact(2).map(|p| p[1].saturating_sub(p[0]) as f64).sum();
                got = Some((ns * self.period / 1e6) as f32);
            }
        }
        self.begin();
        if got.is_some() {
            self.last = got;
        }
        got
    }

    /// The last frame read: its GPU ms.
    pub fn last(&self) -> Option<f32> {
        self.last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On the software GPU (CI's `MOULDGPU_TEST_GPU=1`): laps of real work
    /// read back as a positive time, and stamps nobody wrote are never
    /// resolved (a frame with no laps sends nothing).
    #[test]
    fn laps_time_the_work_between_their_stamps() {
        let required = std::env::var("MOULDGPU_TEST_GPU").is_ok_and(|v| v == "1");
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let Ok(adapter) = crate::gpu::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())) else {
            assert!(!required, "no GPU adapter");
            return;
        };
        if !adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            eprintln!("no timestamps: skipped");
            return;
        }
        let desc = wgpu::DeviceDescriptor { label: Some("laps"), required_features: wgpu::Features::TIMESTAMP_QUERY, required_limits: adapter.limits(), ..Default::default() };
        let (device, queue) = crate::gpu::block_on(adapter.request_device(&desc)).expect("device");
        let laps = Laps::new(&device, &queue).expect("timestamps");
        let big = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 64 << 20, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        let other = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 64 << 20, usage: wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut seen = Vec::new();
        for f in 0..12 {
            let mut l = laps.lock().unwrap();
            if f % 3 != 2 {
                let mut enc = device.create_command_encoder(&Default::default());
                enc.clear_buffer(&big, 0, None);
                enc.copy_buffer_to_buffer(&big, 0, &other, 0, 64 << 20);
                l.submit(&device, &queue, enc.finish());
                let mut enc = device.create_command_encoder(&Default::default());
                let at = l.start(&mut enc);
                enc.copy_buffer_to_buffer(&big, 0, &other, 0, 64 << 20);
                l.end(&mut enc, at);
                queue.submit([enc.finish()]);
            }
            let _ = device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
            if let Some(ms) = l.frame_done(&device, &queue) {
                seen.push(ms);
            }
        }
        let _ = device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
        if let Some(ms) = laps.lock().unwrap().frame_done(&device, &queue) {
            seen.push(ms);
        }
        assert!(seen.len() >= 4, "{seen:?}");
        assert!(seen.iter().all(|&ms| ms.is_finite() && ms >= 0.0), "{seen:?}");
        assert!(seen.iter().any(|&ms| ms > 0.0), "{seen:?}");
    }
}
