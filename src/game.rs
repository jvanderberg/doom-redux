//! Ties the simulation to the renderer: timing, camera, and screen effects.

use anyhow::Result;
use glam::{Mat4, Vec3, Vec4, vec3};

use crate::Args;
use crate::assets::Assets;
use crate::engine::{Engine, Snapshot, TOUR_ON, TOUR_WANTED};
use crate::gpu::{self, FrameUniform, Gpu, Options, Sizes};
use crate::models::PIXEL_ASPECT;
use crate::scene::{SPR_PLAYER, Scene, View};
use crate::tour::{Stop, Tour};

pub const TIC: f32 = 1.0 / 35.0;
const MAX_PITCH: f32 = 1.2;
const NEAR: f32 = 1.0;

pub struct Game {
    pub engine: Engine,
    pub assets: Assets,
    pub classic: bool,
    pub enhanced_textures: bool,
    /// Sculpted models rather than sprites.
    pub models: bool,
    pub modern_hud: bool,
    /// Health last shown and seconds since it changed, for the HUD's reaction to damage.
    health: (i32, f32),
    /// Face on the HUD monitor, the one before it, and seconds since it changed.
    face: (i32, i32, f32),
    light_only: bool,
    snap: Snapshot,
    scene: Scene,
    accumulator: f32,
    time: f32,
    frame: u32,
    wipe: f32,
    hold: bool,
    screen: i32,
    overlay_dirty: bool,
    pub pitch: f32,
    /// Mouse travel not yet handed to the simulation, in engine units.
    pending_dx: f32,
    applied_turn: f32,
    /// How far the view is thrown back by recoil, and how far it leans into a strafe.
    recoil: f32,
    lean: f32,
    pub buttons: i32,
    pulses: i32,
    prev: Option<(Mat4, Vec3)>,
    reset_history: bool,
    pub camera: Option<[f32; 5]>,
    sight: View,
    pub tour: Option<Tour>,
    /// Seconds at each stop, when the tour is started from the menu.
    tour_stay: f32,
}

impl Game {
    pub fn new(mut engine: Engine, assets: Assets, args: &Args) -> Self {
        engine.wide_view(!args.status_bar && !args.classic);
        let snap = engine.snapshot();
        Self {
            engine,
            assets,
            classic: args.classic,
            enhanced_textures: !args.original_textures,
            models: !args.sprites,
            modern_hud: !args.status_bar,
            health: (100, 9.0),
            face: (0, 0, 9.0),
            light_only: args.light_only,
            screen: snap.frame.gamestate,
            snap,
            scene: Scene::default(),
            accumulator: 0.0,
            time: 0.0,
            frame: 0,
            wipe: 1.0,
            hold: false,
            overlay_dirty: true,
            pitch: 0.0,
            pending_dx: 0.0,
            applied_turn: 0.0,
            recoil: 0.0,
            lean: 0.0,
            buttons: 0,
            pulses: 0,
            prev: None,
            reset_history: true,
            camera: args.view,
            sight: View {
                eye: Vec3::ZERO,
                yaw: 0.0,
                pitch: 0.0,
                roll: 0.0,
                spread: 1.0,
                alpha: 1.0,
                dt: 0.0,
                time: 0.0,
                models: false,
                hands: false,
            },
            tour: args.tour.map(Tour::new),
            tour_stay: args.tour.unwrap_or(crate::tour::STAY),
        }
    }

    pub fn mouse_motion(&mut self, dx: f32, dy: f32) {
        self.pending_dx += dx;
        let speed = (self.engine.mouse_sensitivity() + 5) as f32 / 10.0;
        self.pitch = (self.pitch - dy * speed * 8.0 / 65536.0 * std::f32::consts::TAU).clamp(-MAX_PITCH, MAX_PITCH);
    }

    /// A button that is down for exactly one tic (mouse wheel).
    pub fn pulse(&mut self, button: i32) {
        self.pulses |= button;
    }

    pub fn set_modern_hud(&mut self, on: bool) {
        self.modern_hud = on;
        self.engine.wide_view(on && !self.classic);
    }

    pub fn toggle_classic(&mut self) {
        self.classic = !self.classic;
        // The original look always comes with its own status bar.
        self.engine.wide_view(self.modern_hud && !self.classic);
        self.overlay_dirty = true;
        self.reset_history = true;
    }

    fn turn_of(&self, dx: i32) -> f32 {
        let units = dx * (self.engine.mouse_sensitivity() + 5) / 10;
        -(units * 8) as f32 / 65536.0 * std::f32::consts::TAU
    }

    /// Whether the keyboard belongs to the menu.
    pub fn in_menu(&self) -> bool {
        self.snap.frame.menu != 0
    }

    /// Skips to the next stop of the tour, or the one before.
    pub fn tour_go(&mut self, forward: bool) {
        if let Some(stop) = self.tour.as_mut().map(|t| t.go(forward)) {
            self.visit(stop);
        }
    }

    fn visit(&mut self, stop: &Stop) {
        // The keys are worth mentioning once, on arrival.
        let hint = self.tour.as_ref().is_some_and(|t| !t.moved_on());
        let message = if hint { format!("{}   (N next, B back)", stop.name) } else { stop.name.to_owned() };
        self.engine.visit(stop.map, stop.at, &message);
        self.pitch = 0.0;
        self.pending_dx = 0.0;
        self.wipe = 0.0;
        self.hold = false;
        self.reset_history = true;
    }

    pub fn tic(&mut self) {
        let dx = self.pending_dx.trunc() as i32;
        self.pending_dx -= dx as f32;
        self.applied_turn = self.turn_of(dx);
        self.engine.mouse(self.buttons | self.pulses, dx);
        self.pulses = 0;
        self.engine.tic(self.pitch.tan() / PIXEL_ASPECT);
        let before = (self.snap.frame.level_serial, self.snap.frame.gamestate);
        self.snap = self.engine.snapshot();
        let f = self.snap.frame;
        if f.tour == TOUR_WANTED {
            let stop = self.tour.insert(Tour::new(self.tour_stay)).go(true);
            self.visit(stop);
        } else if f.tour != TOUR_ON && self.tour.as_ref().is_some_and(Tour::started) {
            self.tour = None;
        }
        if f.level_serial != before.0 {
            self.pitch = 0.0;
            self.reset_history = true;
        }
        if self.snap.player.dead != 0 {
            self.pitch *= 0.9;
        }
        if f.gamestate != self.screen || (f.level_serial != before.0 && self.frame > 0) {
            self.screen = f.gamestate;
            self.wipe = 0.0;
            self.hold = false;
        }
        self.overlay_dirty = true;
    }

    /// Runs whatever tics are due and returns the interpolation factor.
    fn advance(&mut self, dt: f32) -> f32 {
        self.accumulator = (self.accumulator + dt).min(TIC * 4.0);
        while self.accumulator >= TIC {
            self.accumulator -= TIC;
            self.tic();
        }
        self.accumulator / TIC
    }

    pub fn render(&mut self, gpu: &mut Gpu, dt: f32, fixed_alpha: Option<f32>, surface: Option<&wgpu::TextureView>) {
        let waiting = self.snap.frame.menu != 0 || self.snap.frame.paused != 0;
        if let Some(stop) = self.tour.as_mut().filter(|_| !waiting).and_then(|t| t.step(dt)) {
            self.visit(stop);
        }
        let alpha = fixed_alpha.unwrap_or_else(|| self.advance(dt));
        let paused = self.snap.frame.paused != 0 || (self.snap.frame.menu != 0 && self.snap.frame.in_demo == 0);
        let world_dt = if paused { 0.0 } else { dt };
        self.time += world_dt;
        let level = !self.snap.sectors.is_empty() && self.snap.frame.gamestate == 0;
        let world = level && !self.classic;
        if std::mem::take(&mut self.overlay_dirty) {
            gpu.set_overlay(&self.engine.screen(world));
        }
        if level {
            let view = self.view(gpu, alpha, world_dt);
            self.scene.build(&self.snap, &self.assets, &view);
            self.sight = view;
        }
        // Hold the last frame of the old screen for as long as the melt runs.
        let hold_last = self.wipe < 1.0 && self.hold;
        self.hold = self.wipe < 1.0;
        let uniform = self.uniform(gpu, world);
        let options = Options { world, enhanced_textures: self.enhanced_textures, hold_last };
        gpu.render(&uniform, &self.scene, options, surface);
        self.wipe = (self.wipe + dt / 1.1).min(1.0);
        self.frame = self.frame.wrapping_add(1);
        self.reset_history = !world;
    }

    /// Where the player looks from this frame, including everything that jolts the head.
    fn view(&mut self, gpu: &Gpu, alpha: f32, dt: f32) -> View {
        let p = self.snap.player;
        let f = self.snap.frame;
        let (spread_x, spread_y) = Self::field(gpu.sizes().out.map(|v| v as f32));
        let mut eye = Vec3::from(p.old).lerp(Vec3::from(p.pos), alpha);
        let turn = (p.angle - p.old_angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let (mut yaw, mut pitch, mut roll) = (p.old_angle + turn * alpha, self.pitch, 0.0);
        if p.dead == 0 && f.in_demo == 0 {
            // Mouse turns are applied immediately rather than interpolated, so aiming has no lag.
            yaw += self.applied_turn * (1.0 - alpha) + self.turn_of(self.pending_dx.trunc() as i32);
        }
        // A shot snaps the view up fast and lets it settle slowly.
        self.recoil = (self.recoil + std::mem::take(&mut self.scene.actors.recoil)).min(1.6) * (-dt * 9.0).exp();
        let strafe = ((p.pos[0] - p.old[0]) * yaw.sin() - (p.pos[1] - p.old[1]) * yaw.cos()) / 14.0;
        self.lean += (strafe.clamp(-1.0, 1.0) - self.lean) * (1.0 - (-dt * 8.0).exp());
        if self.camera.is_none() && p.dead == 0 && self.models {
            let hurt = (p.damage as f32 / 60.0).min(1.0) * 0.5;
            let shake = (self.scene.actors.shake.powi(2) + hurt * hurt) * 0.05;
            let t = self.time;
            pitch += self.recoil * 0.030 + shake * (t * 61.0).sin() + shake * 0.6 * (t * 37.0 + 1.0).sin();
            yaw += shake * (t * 53.0 + 2.0).sin() + shake * 0.5 * (t * 29.0).sin();
            roll = self.lean * 0.014 + shake * 1.4 * (t * 47.0 + 4.0).sin();
        }
        if let Some([x, y, z, a, b]) = self.camera {
            (eye, yaw, pitch) = (vec3(x, y, z), a.to_radians(), b.to_radians());
        }
        View {
            eye,
            yaw,
            pitch,
            roll,
            spread: spread_x.hypot(spread_y),
            alpha,
            dt,
            time: self.time,
            models: self.models,
            hands: self.models && self.camera.is_none(),
        }
    }

    /// Tangents of half the horizontal and vertical field of view.
    fn field(out: [f32; 2]) -> (f32, f32) {
        let canvas_h = (out[1] * 4.0 / 3.0).min(out[0]) * 0.75;
        let y = 0.75 * out[1] / canvas_h;
        (y * out[0] / out[1], y)
    }

    fn uniform(&mut self, gpu: &Gpu, world: bool) -> FrameUniform {
        let Sizes { out, size, full, prev } = gpu.sizes();
        let (out, size) = (out.map(|v| v as f32), size.map(|v| v as f32));
        let p = self.snap.player;
        let f = self.snap.frame;

        let canvas_w = (out[1] * 4.0 / 3.0).min(out[0]);
        let canvas_h = canvas_w * 0.75;
        let overlay = [(out[0] - canvas_w) * 0.5, (out[1] - canvas_h) * 0.5, canvas_w, canvas_h];

        let View { eye, yaw, pitch, .. } = self.sight;
        // Work in a space where z is stretched by the pixel aspect; rotations are rigid there.
        let basis = self.sight.basis();
        let eye_s = eye * vec3(1.0, 1.0, PIXEL_ASPECT);
        let view = Mat4::look_to_rh(eye_s, basis.x_axis, basis.z_axis) * Mat4::from_scale(vec3(1.0, 1.0, PIXEL_ASPECT));
        let (tan_x, tan_y) = Self::field(out);
        // With the status bar up, the view centre sits at row 84 of 200 instead of 100.
        let lift = (1.0 - f.view_height.max(100) as f32 / 200.0) * canvas_h / out[1];
        let proj = Mat4::from_cols(
            Vec4::new(1.0 / tan_x, 0.0, 0.0, 0.0),
            Vec4::new(0.0, 1.0 / tan_y, 0.0, 0.0),
            Vec4::new(0.0, -lift, 0.0, -1.0),
            Vec4::new(0.0, 0.0, NEAR, 0.0),
        );
        let view_proj = proj * view;
        let (prev_view_proj, prev_eye) = self.prev.unwrap_or((view_proj, eye));
        self.prev = Some((view_proj, eye));

        // Halton jitter; more phases when upsampling from a lower resolution.
        let phases = (8.0 * (out[0] / size[0]).powi(2)).ceil().clamp(8.0, 32.0) as u32;
        let halton = |mut i: u32, base: u32| {
            let (mut r, mut k) = (0.0, 1.0);
            while i > 0 {
                k /= base as f32;
                r += k * (i % base) as f32;
                i /= base;
            }
            r
        };
        let i = self.frame % phases + 1;
        let jitter = [(halton(i, 2) - 0.5) * 2.0 / size[0], (halton(i, 3) - 0.5) * 2.0 / size[1]];

        let sky = self.assets.info.get(f.sky_texture as usize).copied().unwrap_or_default();
        let sky_level = (sky.average[0] + sky.average[1] + sky.average[2]) / 3.0;
        let outdoors = self.scene.sectors.iter().any(|s| s.sky & 1 != 0);
        let strength = if outdoors { 0.35 + sky_level.min(0.3) * 1.7 } else { 0.0 };
        let warm = [1.0, 0.86, 0.7];
        let sun_color = [0, 1, 2].map(|k| strength * warm[k] * (0.6 + 0.4 * sky.average[k] / sky_level.max(1e-3)));

        // Screen tints follow ST_doPaletteStuff.
        let damage = p.damage.max(if p.strength > 0 { 12 - (p.strength >> 6) } else { 0 });
        let blink = |tics: i32| tics > 128 || tics & 8 != 0;
        let tint = if damage > 0 {
            [0.75, 0.0, 0.0, (damage as f32 / 64.0 + 0.1).min(0.8)]
        } else if p.bonus > 0 {
            [0.85, 0.72, 0.25, (p.bonus as f32 / 64.0).min(0.35)]
        } else if p.ironfeet > 0 && blink(p.ironfeet) {
            [0.0, 0.8, 0.1, 0.2]
        } else {
            [0.0; 4]
        };
        let on = |b: bool| f32::from(u8::from(b));
        self.health = if self.health.0 == p.health { (p.health, self.health.1 + self.sight.dt) } else { (p.health, 0.0) };
        self.face = if self.face.0 == p.face { (p.face, self.face.1, self.face.2 + self.sight.dt) } else { (p.face, self.face.0, 0.0) };
        let show_hud = self.modern_hud && world && f.view_height >= 200 && f.automap == 0;
        // No crosshair for fists.
        let spread = if p.dead != 0 || p.ammo < 0 { -1.0 } else { self.recoil };
        let dim = if f.automap != 0 {
            0.3
        } else if f.menu != 0 {
            0.55
        } else {
            1.0
        };
        FrameUniform {
            view_proj: view_proj.to_cols_array_2d(),
            inv_view_proj: view_proj.inverse().to_cols_array_2d(),
            prev_view_proj: prev_view_proj.to_cols_array_2d(),
            eye: eye.into(),
            time: self.time,
            prev_eye: prev_eye.into(),
            index: self.frame,
            forward: self.sight.forward().into(),
            pitch,
            right: (-basis.y_axis).into(),
            yaw,
            size,
            out_size: out,
            jitter,
            grid_origin: self.scene.grid_origin.into(),
            grid_size: self.scene.grid_size,
            sky_tex: f.sky_texture.max(0) as u32,
            flags: u32::from(self.light_only),
            sun_dir: crate::scene::SUN.normalize().into(),
            ambient: 0.034,
            sun_color,
            exposure: 0.98 * (1.0 + 0.22 * self.engine.gamma() as f32),
            sky_color: sky.average,
            p0: 0.0,
            hud: [p.health.max(0) as f32, p.armor as f32, p.ammo as f32, p.keys as f32],
            hud_more: [p.max_ammo as f32, on(show_hud), self.health.1, spread],
            hud_face: [self.face.0 as f32, self.face.1 as f32, self.face.2, (p.weapon + p.weapons * 16) as f32],
            hud_stock: p.stock.map(|v| v as f32),
            hud_limit: p.limit.map(|v| v as f32),
            overlay,
            tint,
            effect: [on(p.fixedcolormap == 32), on(p.fixedcolormap == 1), self.wipe, dim],
            player_sprite: self.scene.sprites.iter().position(|s| s.flags & SPR_PLAYER != 0).unwrap_or(usize::MAX) as u32,
            classic: u32::from(!world),
            first_frame: u32::from(self.reset_history),
            p1: 0,
            full_size: full.map(|v| v as f32),
            prev_size: prev.map(|v| v as f32),
        }
    }
}

/// Internal resolution: explicit scale, or whatever keeps ray counts reasonable.
pub fn internal_size(out: [u32; 2], scale: Option<f32>) -> [u32; 2] {
    let pixels = (out[0] * out[1]) as f32;
    let s = scale.unwrap_or_else(|| (1_250_000.0 / pixels).sqrt()).clamp(0.25, 1.0);
    out.map(|v| ((v as f32 * s).round() as u32).max(64))
}

/// Key script such as "w35 d10 f5": hold each key for that many tics, one after another.
fn script(text: &str) -> Vec<(u8, u32)> {
    text.split_whitespace()
        .filter_map(|word| {
            if let Some(&typed) = word.as_bytes().get(1).filter(|_| word.starts_with('\'')) {
                return Some((typed, 1));
            }
            let key = match word.as_bytes().first()? {
                b'f' => 0x9d, // Ctrl
                b'<' => 0xac,
                b'>' => 0xae,
                b'_' => 0,
                b'^' => 27,   // Escape
                b'|' => 9,    // Tab
                b'~' => 13,   // Enter
                b'+' => 0xad, // Up arrow
                b'-' => 0xaf, // Down arrow
                b'.' => b' ', // Space
                &c => c,
            };
            Some((key, word[1..].parse().ok()?))
        })
        .collect()
}

fn save(gpu: &Gpu, path: &std::path::Path) -> Result<()> {
    let (w, h, rgb) = gpu.read_output()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), w, h);
    encoder.set_color(png::ColorType::Rgb);
    encoder.write_header()?.write_image_data(&rgb)?;
    Ok(())
}

/// Times whole frames, then every pass on its own. The machine is rarely idle, so the quickest of several tries counts.
fn bench(game: &mut Game, gpu: &mut Gpu) -> Result<()> {
    const BLOCKS: u32 = 24;
    const FRAMES: u32 = 8;
    let (mut best, mut total, mut cpu) = (f32::MAX, 0.0, 0.0);
    for _ in 0..BLOCKS {
        // Waiting after every frame would leave the GPU idle long enough to clock itself down,
        // so keep a queue of work and measure throughput.
        let start = std::time::Instant::now();
        for i in 0..FRAMES {
            let begin = std::time::Instant::now();
            game.render(gpu, 0.0, Some(1.0), None);
            cpu += begin.elapsed().as_secs_f32();
            if i % 4 == 3 {
                gpu.wait()?;
            }
        }
        let took = start.elapsed().as_secs_f32();
        (best, total) = (best.min(took), total + took);
    }
    let Sizes { out, size, .. } = gpu.sizes();
    let ms = |seconds: f32, frames: u32| seconds * 1000.0 / frames as f32;
    println!(
        "{:.2} ms per frame ({:.2} ms of it CPU), {:.2} on average, at {size:?} -> {out:?}",
        ms(best, FRAMES),
        ms(cpu, FRAMES * BLOCKS),
        ms(total, FRAMES * BLOCKS)
    );
    let mut quickest: Vec<(&str, f32)> = Vec::new();
    for _ in 0..24 {
        gpu.wait()?;
        gpu.start_profile();
        game.render(gpu, 0.0, Some(1.0), None);
        // Passes of the same name within one frame add up.
        let mut frame: Vec<(&str, f32)> = Vec::new();
        for (name, ms) in gpu.take_timings() {
            match frame.iter_mut().find(|t| t.0 == name) {
                Some(t) => t.1 += ms,
                None => frame.push((name, ms)),
            }
        }
        for (name, ms) in frame {
            match quickest.iter_mut().find(|t| t.0 == name) {
                Some(t) => t.1 = t.1.min(ms),
                None => quickest.push((name, ms)),
            }
        }
    }
    for (name, ms) in quickest {
        println!("{ms:6.2} ms  {name}");
    }
    Ok(())
}

pub fn headless(mut game: Game, args: &Args) -> Result<()> {
    let instance = wgpu::Instance::default();
    let (_, device, queue) = gpu::open_device(&instance, None)?;
    let mut gpu = Gpu::new(device, queue, &game.assets, args.size, internal_size(args.size, args.scale))?;
    for _ in 0..args.tics {
        game.tic();
    }
    if let Some([x, y, angle]) = args.at {
        game.engine.teleport(x, y, angle);
    }
    let mut filming = script(&args.keys).into_iter().peekable();
    while let Some((key, tics)) = filming.next() {
        if key != 0 {
            game.engine.key(true, key, key);
        }
        if args.film > 0 {
            for _ in 0..tics * 60 / 35 {
                game.render(&mut gpu, 1.0 / 60.0, None, None);
            }
        } else {
            for _ in 0..tics {
                game.tic();
                game.render(&mut gpu, TIC, Some(1.0), None);
            }
        }
        if let (Some(path), true) = (&args.shot, filming.peek().is_none()) {
            for i in 0..args.film {
                game.render(&mut gpu, 1.0 / 60.0, None, None);
                save(&gpu, &path.with_extension(format!("{i:02}.png")))?;
            }
        }
        if key != 0 {
            game.engine.key(false, key, 0);
        }
    }
    game.wipe = 1.0;
    // Let temporal accumulation settle on the frozen moment.
    for _ in 0..args.settle {
        game.render(&mut gpu, 0.0, (args.film == 0).then_some(1.0), None);
    }
    gpu.wait()?;
    let p = game.snap.player;
    println!(
        "player {:.0},{:.0},{:.0} yaw {:.0}  sprites {}  lights {}  lines {}",
        p.pos[0],
        p.pos[1],
        p.pos[2],
        p.angle.to_degrees(),
        game.scene.sprites.len(),
        game.scene.lights.len(),
        game.scene.lines.len()
    );
    let corners: u32 = game.scene.actors.draws.iter().map(|d| d.level.indices).sum();
    println!("models drawn {}, triangles {}", game.scene.actors.draws.len(), corners / 3);
    if args.bench {
        bench(&mut game, &mut gpu)?;
    }
    if let Some(path) = &args.shot {
        save(&gpu, path)?;
        println!("wrote {}", path.display());
    }
    Ok(())
}
