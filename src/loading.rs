//! What the window shows until the game can start: the materials as they are made, and how many are left.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread::JoinHandle;

use anyhow::{Result, anyhow};
use wgpu::util::TextureBlitter;

use crate::assets::Assets;
use crate::engine::Sources;
use crate::forge::lettering::Art;
use crate::gpu::{Gpu, OUTPUT};
use crate::library::{self, Choice, Progress, TILE, Tile};

type Loaded = (Assets, Gpu);

/// Background and the colour of what has been done, as on the consoles in the game.
const DARK: [f32; 3] = [9.0, 10.0, 11.0];
const AMBER: [f32; 3] = [255.0, 150.0, 48.0];
const PALE: [f32; 3] = [214.0, 218.0, 220.0];

pub struct Loading {
    worker: JoinHandle<Result<Loaded>>,
    progress: Arc<Progress>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    blitter: TextureBlitter,
    /// The picture last drawn, its size, and how many tiles it shows.
    shown: Option<(wgpu::TextureView, [u32; 2], usize)>,
}

impl Loading {
    pub fn start(sources: Sources, choice: Choice, (device, queue): (wgpu::Device, wgpu::Queue), out: [u32; 2], size: [u32; 2]) -> Self {
        let progress = Arc::new(Progress::default());
        let (shared, gpu) = (progress.clone(), (device.clone(), queue.clone()));
        let worker = std::thread::spawn(move || {
            let assets = library::load(&sources, &choice, &shared)?;
            let gpu = Gpu::new(gpu.0, gpu.1, &assets, out, size)?;
            Ok((assets, gpu))
        });
        let blitter = TextureBlitter::new(&device, OUTPUT);
        Self { worker, progress, device, queue, blitter, shown: None }
    }

    pub fn is_done(&self) -> bool {
        self.worker.is_finished()
    }

    pub fn finish(self) -> Result<Loaded> {
        self.worker.join().map_err(|_| anyhow!("loading failed"))?
    }

    pub fn draw(&mut self, target: &wgpu::TextureView, size: [u32; 2]) {
        let tiles = self.progress.tiles.lock().map(|t| t.clone()).unwrap_or_default();
        if self.shown.as_ref().is_none_or(|(_, s, n)| (*s, *n) != (size, tiles.len())) {
            let picture = picture(size.map(|s| s as usize), &tiles, self.progress.total.load(Ordering::Relaxed));
            self.shown = Some((self.upload(&picture, size), size, tiles.len()));
        }
        let Some((picture, ..)) = &self.shown else { return };
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        self.blitter.copy(&self.device, &mut encoder, picture, target);
        self.queue.submit([encoder.finish()]);
    }

    fn upload(&self, picture: &[u8], [width, height]: [u32; 2]) -> wgpu::TextureView {
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("loading"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: OUTPUT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: None };
        self.queue.write_texture(texture.as_image_copy(), picture, layout, size);
        texture.create_view(&wgpu::TextureViewDescriptor::default())
    }
}

struct Canvas {
    w: usize,
    h: usize,
    v: Vec<[f32; 3]>,
}

impl Canvas {
    fn mix(&mut self, x: usize, y: usize, color: [f32; 3], much: f32) {
        if x < self.w && y < self.h {
            for (old, new) in self.v[y * self.w + x].iter_mut().zip(color) {
                *old += (new - *old) * much;
            }
        }
    }

    fn block(&mut self, [x, y, w, h]: [usize; 4], color: [f32; 3], much: f32) {
        for j in y..y + h {
            for i in x..x + w {
                self.mix(i, j, color, much);
            }
        }
    }

    /// Spaced capitals, `size` texels high, starting at `x` and centred on `y`.
    fn words(&mut self, text: &str, [x, y]: [usize; 2], size: f32, color: [f32; 3]) {
        let spread = 0.82;
        let wide = text.chars().count() as f32 * spread + 1.0;
        let mut art = Art::sized(wide, 1.4, size);
        for (i, c) in text.chars().enumerate() {
            art.word(&c.to_string(), [(i as f32 + 0.5) * spread, 0.7], 1.0, 0.012);
        }
        let mask = art.coverage();
        for (i, &much) in mask.v.iter().enumerate() {
            self.mix(x + i % mask.w, (y + i / mask.w).saturating_sub(mask.h / 2), color, much);
        }
    }
}

/// Bytes in the order of `OUTPUT`.
fn picture([w, h]: [usize; 2], tiles: &[Tile], total: usize) -> Vec<u8> {
    let mut canvas = Canvas { w, h, v: vec![DARK; w * h] };
    let unit = (w.min(h * 8 / 5) as f32 / 100.0).max(4.0);
    let margin = (unit * 4.0) as usize;
    let foot = (unit * 11.0) as usize;
    if total > 0 {
        mosaic(&mut canvas, [margin, margin, w.saturating_sub(2 * margin), h.saturating_sub(margin + foot)], tiles, total);
    }
    let bar = [margin, h.saturating_sub((unit * 4.0) as usize), w.saturating_sub(2 * margin), ((unit * 0.35) as usize).max(2)];
    let line = bar[1].saturating_sub((unit * 2.4) as usize);
    if total > 0 {
        canvas.words("BUILDING MATERIALS", [margin, line], unit * 1.9, PALE);
        let note = if tiles.len() < total { format!("FIRST START ONLY   {} / {total}", tiles.len()) } else { "STARTING".to_owned() };
        let long = note.chars().count() as f32 * 0.82 * unit * 1.1;
        canvas.words(&note, [(w - margin).saturating_sub(long as usize), line], unit * 1.1, AMBER);
        canvas.block(bar, PALE, 0.12);
        canvas.block([bar[0], bar[1], bar[2] * tiles.len() / total, bar[3]], AMBER, 1.0);
    } else {
        canvas.words("LOADING", [margin, line], unit * 1.9, PALE);
    }
    canvas.v.iter().flat_map(|c| [c[2] as u8, c[1] as u8, c[0] as u8, 255]).collect()
}

/// A slot for every material, filled as they are finished.
fn mosaic(canvas: &mut Canvas, [x0, y0, w, h]: [usize; 4], tiles: &[Tile], total: usize) {
    // The most columns whose rows still fit.
    let columns = (1..=total).find(|c| total.div_ceil(*c) * (w / c) <= h).unwrap_or(total);
    let step = w / columns;
    let side = (step * 15 / 16).max(1);
    let x0 = x0 + (w - step * columns + step - side) / 2;
    for i in 0..total {
        let (x, y) = (x0 + i % columns * step, y0 + i / columns * step);
        let Some(tile) = tiles.get(i) else {
            canvas.block([x, y, side, side], PALE, 0.035);
            continue;
        };
        for p in 0..side * side {
            let texel = tile[p / side * TILE / side * TILE + p % side * TILE / side];
            canvas.mix(x + p % side, y + p / side, texel.map(f32::from), 1.0);
        }
    }
}
