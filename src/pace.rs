//! Keeps the frame rate up: times the GPU, and renders fewer pixels while a scene is too heavy.

use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender, channel};

/// Milliseconds a frame may take, CPU and GPU together, to be on time sixty times a second with a little to spare.
const LIMIT: f32 = 14.8;
/// What to aim for when there is too much to do.
const AIM: f32 = 13.6;
/// Sharpen the picture again only when there is this much room, or it would go back and forth.
const ROOM: f32 = 12.2;
/// Share of the time that does not depend on the number of pixels.
const FIXED: f32 = 0.25;
/// Width and height shrink in steps of one in this many, down to half.
const STEPS: u32 = 32;
/// Frames of room before the picture gets one step sharper.
const PATIENCE: u32 = 30;
/// Frames to watch before judging a resolution.
const WATCH: u32 = 6;

/// Chooses the resolution.
pub struct Pace {
    step: u32,
    average: f32,
    watched: u32,
    calm: u32,
}

impl Pace {
    pub const fn new() -> Self {
        Self { step: STEPS, average: 0.0, watched: 0, calm: 0 }
    }

    /// Share of the full width and height in use.
    pub fn scale(&self) -> f32 {
        self.step as f32 / STEPS as f32
    }

    /// The part of a picture of `full` size to render. Even, as some passes work at half the resolution.
    pub fn size(&self, full: [u32; 2]) -> [u32; 2] {
        if self.step == STEPS { full } else { full.map(|v| (v * self.step / STEPS) & !1) }
    }

    /// Takes in how long a frame took that was rendered at the present resolution.
    pub fn frame(&mut self, ms: f32) {
        self.watched += 1;
        // Ignore what one odd frame would do to the average.
        let ms = if self.watched > 1 { ms.min(self.average * 2.0) } else { ms };
        let weight = (1.0 / self.watched as f32).max(0.15);
        self.average += (ms - self.average) * weight;
        if self.watched < WATCH {
            return;
        }
        if self.average > LIMIT {
            let fixed = self.average * FIXED;
            let pixels = ((AIM - fixed) / (self.average - fixed)).max(0.25);
            self.change((self.step as f32 * pixels.sqrt()) as u32);
        } else if self.average < ROOM {
            self.calm += 1;
            if self.calm >= PATIENCE {
                self.change(self.step + 1);
            }
        } else {
            self.calm = 0;
        }
    }

    fn change(&mut self, step: u32) {
        let step = step.clamp(STEPS / 2, STEPS);
        if step != self.step {
            (self.step, self.watched) = (step, 0);
        }
        self.calm = 0;
    }
}

/// Times whole frames on the GPU, from the start of the first pass to the end of the last.
pub struct Clock {
    queries: wgpu::QuerySet,
    resolved: wgpu::Buffer,
    slots: Vec<wgpu::Buffer>,
    free: Vec<usize>,
    /// Used by the present frame.
    current: Option<usize>,
    /// Used by the last frames, oldest first. The GPU does not see that reading the times has to wait for
    /// the passes that write them, so that is left to a later frame.
    waiting: VecDeque<usize>,
    /// Read by the present frame.
    ripe: Option<usize>,
    /// Tells which slot can be read, and whether that worked.
    done: Sender<(usize, bool)>,
    read: Receiver<(usize, bool)>,
    /// Size of the frame each slot timed.
    sizes: Vec<[u32; 2]>,
    period: f32,
    last_end: u64,
}

/// Frames that can be under way at once; any more go untimed.
const SLOTS: u32 = 8;
/// Frames between writing the times and reading them.
const RIPENING: usize = 2;
const STAMPS: u64 = 16;

impl Clock {
    /// `None` if the GPU cannot tell the time.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let (done, read) = channel();
        let buffer =
            |size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("frame times"), size, usage, mapped_at_creation: false });
        Some(Self {
            queries: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("frame times"),
                ty: wgpu::QueryType::Timestamp,
                count: SLOTS * 2,
            }),
            resolved: buffer(
                u64::from(SLOTS) * wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT,
                wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            ),
            slots: (0..SLOTS).map(|_| buffer(STAMPS, wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ)).collect(),
            free: (0..SLOTS as usize).collect(),
            current: None,
            waiting: VecDeque::new(),
            ripe: None,
            done,
            read,
            sizes: vec![[0; 2]; SLOTS as usize],
            period: queue.get_timestamp_period(),
            last_end: 0,
        })
    }

    pub fn begin(&mut self, size: [u32; 2]) {
        self.current = self.free.pop();
        if let Some(slot) = self.current {
            self.sizes[slot] = size;
        }
        if self.waiting.len() >= RIPENING {
            self.ripe = self.waiting.pop_front();
        }
    }

    pub fn first_pass(&self) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        self.stamp(true)
    }

    pub fn last_pass(&self) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        self.stamp(false)
    }

    fn stamp(&self, first: bool) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let index = self.current? as u32 * 2;
        Some(wgpu::RenderPassTimestampWrites {
            query_set: &self.queries,
            beginning_of_pass_write_index: first.then_some(index),
            end_of_pass_write_index: (!first).then_some(index + 1),
        })
    }

    /// To be called after the last pass.
    pub fn collect(&self, encoder: &mut wgpu::CommandEncoder) {
        if let Some(slot) = self.ripe {
            let (first, at) = (slot as u32 * 2, slot as u64 * wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT);
            encoder.resolve_query_set(&self.queries, first..first + 2, &self.resolved, at);
            encoder.copy_buffer_to_buffer(&self.resolved, at, &self.slots[slot], 0, STAMPS);
        }
    }

    /// To be called once the frame is submitted.
    pub fn end(&mut self) {
        self.waiting.extend(self.current.take());
        if let Some(slot) = self.ripe.take() {
            let sender = self.done.clone();
            self.slots[slot].slice(..).map_async(wgpu::MapMode::Read, move |r| {
                // Nobody listens any more when the game is over.
                let _ = sender.send((slot, r.is_ok()));
            });
        }
    }

    /// Size and milliseconds of every frame finished since the last call.
    pub fn finished(&mut self, device: &wgpu::Device) -> Vec<([u32; 2], f32)> {
        if device.poll(wgpu::PollType::Poll).is_err() {
            return Vec::new();
        }
        let mut frames = Vec::new();
        while let Ok((slot, mapped)) = self.read.try_recv() {
            self.free.insert(0, slot);
            if !mapped {
                continue;
            }
            let stamps = self.slots[slot].slice(..).get_mapped_range().ok().map(|d| bytemuck::pod_read_unaligned::<[u64; 2]>(&d));
            self.slots[slot].unmap();
            let Some([start, end]) = stamps else { continue };
            // A frame can start while the one before it still keeps the GPU busy.
            let start = start.max(self.last_end);
            if end > start {
                frames.push((self.sizes[slot], (end - start) as f32 * self.period / 1e6));
            }
            self.last_end = end;
        }
        frames
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: [u32; 2] = [1414, 884];

    /// Runs `frames` frames of a scene that takes `ms` at full size.
    /// Returns how often the resolution changed.
    fn play(pace: &mut Pace, ms: f32, frames: u32) -> u32 {
        let mut changes = 0;
        for i in 0..frames {
            let before = pace.scale();
            let wobble = if i % 2 == 0 { 0.4 } else { -0.4 };
            pace.frame(ms * (0.27 + 0.73 * before * before) + wobble);
            changes += u32::from(pace.scale() < before || pace.scale() > before);
        }
        changes
    }

    fn cost(pace: &Pace, ms: f32) -> f32 {
        ms * (0.27 + 0.73 * pace.scale().powi(2))
    }

    #[test]
    fn stays_sharp_while_there_is_time() {
        let mut pace = Pace::new();
        assert_eq!(play(&mut pace, 13.5, 600), 0);
        assert_eq!(pace.size(FULL), FULL);
    }

    #[test]
    fn gives_way_quickly_and_settles() {
        let mut pace = Pace::new();
        play(&mut pace, 20.0, 30);
        assert!(cost(&pace, 20.0) < LIMIT, "still {} ms", cost(&pace, 20.0));
        assert!(pace.scale() > 0.7);
        assert!(play(&mut pace, 20.0, 1200) <= 2);
    }

    #[test]
    fn comes_back() {
        let mut pace = Pace::new();
        play(&mut pace, 24.0, 60);
        play(&mut pace, 11.0, 900);
        assert_eq!(pace.size(FULL), FULL);
    }

    #[test]
    fn one_slow_frame_changes_nothing() {
        let mut pace = Pace::new();
        play(&mut pace, 11.0, 60);
        pace.frame(60.0);
        assert_eq!(play(&mut pace, 11.0, 60), 0);
        assert_eq!(pace.size(FULL), FULL);
    }

    #[test]
    fn sizes_are_even_and_have_a_floor() {
        let mut pace = Pace::new();
        play(&mut pace, 300.0, 300);
        assert_eq!(pace.size(FULL), [706, 442]);
    }
}
