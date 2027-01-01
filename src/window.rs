//! Window, input and presentation.

use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};
use winit::window::{CursorGrabMode, Fullscreen, Window, WindowId};

use crate::Args;
use crate::engine::{Engine, Sources};
use crate::game::{Game, internal_size};
use crate::gpu::{self, Gpu, OUTPUT};
use crate::loading::Loading;
use crate::pace::Pace;
use crate::tour::Tour;

struct Display {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl Display {
    fn size(&self) -> [u32; 2] {
        [self.config.width, self.config.height]
    }
}

/// What the window is busy with.
enum Stage {
    /// Waiting for the window to open.
    Ready(Box<(Engine, Sources)>),
    Loading(Box<Engine>, Loading),
    Playing(Box<Game>, Box<Gpu>),
    Over,
}

struct App {
    args: Args,
    stage: Stage,
    display: Option<Display>,
    error: Option<anyhow::Error>,
    last: Instant,
    grabbed: bool,
    focused: bool,
    modifiers: ModifiersState,
    /// Engine keys currently down, so they can be let go when the window loses focus.
    held: Vec<u8>,
    fps: (u32, Instant),
    pace: Pace,
}

pub fn run(engine: Engine, sources: Sources, args: Args) -> Result<()> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let now = Instant::now();
    let mut app = App {
        args,
        stage: Stage::Ready(Box::new((engine, sources))),
        display: None,
        error: None,
        last: now,
        grabbed: false,
        focused: true,
        modifiers: ModifiersState::empty(),
        held: Vec::new(),
        fps: (0, now),
        pace: Pace::new(),
    };
    event_loop.run_app(&mut app)?;
    app.error.map_or(Ok(()), Err)
}

/// Engine key code and the character it types.
fn translate(code: KeyCode, shift: bool) -> Option<(u8, u8)> {
    use KeyCode as K;
    let special = |key: u8| Some((key, 0));
    let (plain, shifted) = match code {
        K::ArrowRight => return special(0xae),
        K::ArrowLeft => return special(0xac),
        K::ArrowUp => return special(0xad),
        K::ArrowDown => return special(0xaf),
        K::Escape => return Some((27, 27)),
        K::Enter | K::NumpadEnter => return Some((13, 13)),
        K::Tab => return Some((9, 9)),
        K::Backspace => return Some((0x7f, 0x7f)),
        K::ShiftLeft | K::ShiftRight => return special(0xb6),
        K::ControlLeft | K::ControlRight => return special(0x9d),
        K::AltLeft | K::AltRight => return special(0xb8),
        K::Pause => return special(0xff),
        K::F1 => return special(0xbb),
        K::F2 => return special(0xbc),
        K::F3 => return special(0xbd),
        K::F4 => return special(0xbe),
        K::F5 => return special(0xbf),
        K::F6 => return special(0xc0),
        K::F7 => return special(0xc1),
        K::F8 => return special(0xc2),
        K::F9 => return special(0xc3),
        K::F10 => return special(0xc4),
        K::F11 => return special(0xd7),
        K::F12 => return special(0xd8),
        K::Space => (b' ', b' '),
        K::Minus => (b'-', b'_'),
        K::Equal => (b'=', b'+'),
        K::Comma => (b',', b'<'),
        K::Period => (b'.', b'>'),
        K::Slash => (b'/', b'?'),
        K::Semicolon => (b';', b':'),
        K::Quote => (b'\'', b'"'),
        K::BracketLeft => (b'[', b'{'),
        K::BracketRight => (b']', b'}'),
        K::Digit0 => (b'0', b')'),
        K::Digit1 => (b'1', b'!'),
        K::Digit2 => (b'2', b'@'),
        K::Digit3 => (b'3', b'#'),
        K::Digit4 => (b'4', b'$'),
        K::Digit5 => (b'5', b'%'),
        K::Digit6 => (b'6', b'^'),
        K::Digit7 => (b'7', b'&'),
        K::Digit8 => (b'8', b'*'),
        K::Digit9 => (b'9', b'('),
        other => {
            // KeyA..KeyZ debug-print as "KeyA".."KeyZ".
            let name = format!("{other:?}");
            let letter = name.strip_prefix("Key").filter(|l| l.len() == 1)?.as_bytes()[0];
            (letter.to_ascii_lowercase(), letter)
        }
    };
    Some((plain, if shift { shifted } else { plain }))
}

impl App {
    fn open(event_loop: &ActiveEventLoop) -> Result<Display> {
        let attributes = Window::default_attributes().with_title("doom-redux").with_inner_size(LogicalSize::new(1280.0, 800.0));
        let window = Arc::new(event_loop.create_window(attributes)?);
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window.clone())?;
        let (adapter, device, queue) = gpu::open_device(&instance, Some(&surface))?;
        let size = window.inner_size();
        let out = [size.width.max(64), size.height.max(64)];
        let mut config = surface.get_default_config(&adapter, out[0], out[1]).context("surface is not supported")?;
        config.format = OUTPUT;
        config.present_mode = wgpu::PresentMode::AutoVsync;
        config.desired_maximum_frame_latency = 1;
        surface.configure(&device, &config);
        Ok(Display { window, surface, config, device, queue })
    }

    fn game(&mut self) -> Option<&mut Game> {
        if let Stage::Playing(game, _) = &mut self.stage { Some(game) } else { None }
    }

    /// Goes on to the next stage once the present one is through.
    fn advance(&mut self) -> Result<()> {
        let Some(display) = &self.display else { return Ok(()) };
        let (out, size) = (display.size(), internal_size(display.size(), self.args.scale));
        self.stage = match std::mem::replace(&mut self.stage, Stage::Over) {
            Stage::Ready(parts) => {
                let (engine, sources) = *parts;
                let gpu = (display.device.clone(), display.queue.clone());
                Stage::Loading(Box::new(engine), Loading::start(sources, self.args.materials.clone(), gpu, out, size))
            }
            Stage::Loading(engine, loading) if loading.is_done() => {
                let (assets, mut gpu) = loading.finish()?;
                gpu.resize(out, size);
                self.last = Instant::now();
                self.fps = (0, self.last);
                Stage::Playing(Box::new(Game::new(*engine, assets, &self.args)), Box::new(gpu))
            }
            stage => stage,
        };
        Ok(())
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: anyhow::Error) {
        self.error = Some(error);
        event_loop.exit();
    }

    fn update_grab(&mut self) {
        let (Some(display), Stage::Playing(game, _)) = (&self.display, &mut self.stage) else { return };
        let want = self.focused && game.engine.wants_mouse();
        if want == self.grabbed {
            return;
        }
        let mode = if want { CursorGrabMode::Locked } else { CursorGrabMode::None };
        if display.window.set_cursor_grab(mode).is_ok() {
            display.window.set_cursor_visible(!want);
            self.grabbed = want;
        }
        if !want {
            game.buttons = 0;
        }
    }

    fn draw(&mut self) {
        self.update_grab();
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(0.1);
        self.last = now;
        let Some(display) = &mut self.display else { return };
        let frame = match display.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                display.surface.configure(&display.device, &display.config);
                return;
            }
            _ => {
                // Hidden or timed out. Nothing paces us without a display, so do not spin.
                std::thread::sleep(std::time::Duration::from_millis(10));
                return;
            }
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let game = match &mut self.stage {
            Stage::Playing(game, gpu) => {
                let began = Instant::now();
                if self.args.scale.is_none() {
                    gpu.set_size(self.pace.size(gpu.sizes().full));
                }
                game.render(gpu, dt, None, Some(&view));
                display.queue.present(frame);
                let cpu = began.elapsed().as_secs_f32() * 1000.0;
                for (size, ms) in gpu.frame_times() {
                    // Frames from before the last change say nothing about the resolution in use now.
                    if size == self.pace.size(gpu.sizes().full) {
                        self.pace.frame(ms + cpu);
                    }
                }
                game
            }
            Stage::Loading(_, loading) => {
                loading.draw(&view, display.size());
                display.queue.present(frame);
                return;
            }
            Stage::Ready(_) | Stage::Over => return,
        };
        self.fps.0 += 1;
        let elapsed = self.fps.1.elapsed().as_secs_f32();
        if elapsed >= 1.0 {
            let place = game.tour.as_ref().map(Tour::title).unwrap_or_default();
            let scale = self.args.scale.map_or_else(|| self.pace.scale(), |_| 1.0);
            let lowered = if scale < 1.0 { format!(", {:.0} % resolution", scale * 100.0) } else { String::new() };
            display.window.set_title(&format!("doom-redux  {:.0} fps{lowered}{place}", self.fps.0 as f32 / elapsed));
            self.fps = (0, now);
        }
    }

    fn key(&mut self, event: &KeyEvent) {
        let PhysicalKey::Code(code) = event.physical_key else { return };
        let down = event.state == ElementState::Pressed;
        if down && !event.repeat {
            let chord = self.modifiers.super_key() && code == KeyCode::KeyF;
            if let Some(display) = self.display.as_ref().filter(|_| chord) {
                let full = display.window.fullscreen().is_some();
                display.window.set_fullscreen((!full).then_some(Fullscreen::Borderless(None)));
                return;
            }
        }
        let Stage::Playing(game, _) = &mut self.stage else { return };
        if down && !event.repeat {
            if let (true, KeyCode::KeyN | KeyCode::KeyB) = (game.tour.is_some() && !game.in_menu(), code) {
                return game.tour_go(code == KeyCode::KeyN);
            }
            match code {
                KeyCode::Backquote => return game.toggle_classic(),
                KeyCode::Backslash => {
                    game.enhanced_textures = !game.enhanced_textures;
                    return;
                }
                KeyCode::BracketLeft => {
                    let on = !game.modern_hud;
                    return game.set_modern_hud(on);
                }
                KeyCode::BracketRight => {
                    game.models = !game.models;
                    return;
                }
                _ => {}
            }
        }
        if self.modifiers.super_key() && down {
            return;
        }
        if let Some((key, typed)) = translate(code, self.modifiers.shift_key()) {
            self.held.retain(|&k| k != key);
            if down {
                self.held.push(key);
            }
            game.engine.key(down, key, typed);
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.display.is_none() {
            match Self::open(event_loop) {
                Ok(display) => self.display = Some(display),
                Err(e) => self.fail(event_loop, e),
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => match self.game() {
                Some(game) => game.engine.quit(),
                None => event_loop.exit(),
            },
            WindowEvent::RedrawRequested => match self.advance() {
                Ok(()) => self.draw(),
                Err(e) => self.fail(event_loop, e),
            },
            WindowEvent::Focused(focused) => {
                self.focused = focused;
                if let (false, Stage::Playing(game, _)) = (focused, &mut self.stage) {
                    for key in self.held.drain(..) {
                        game.engine.key(false, key, 0);
                    }
                }
            }
            WindowEvent::ModifiersChanged(m) => self.modifiers = m.state(),
            WindowEvent::Resized(size) => {
                if let Some(d) = self.display.as_mut().filter(|_| size.width > 0 && size.height > 0) {
                    (d.config.width, d.config.height) = (size.width, size.height);
                    d.surface.configure(&d.device, &d.config);
                    if let Stage::Playing(_, gpu) = &mut self.stage {
                        gpu.resize(d.size(), internal_size(d.size(), self.args.scale));
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => self.key(&event),
            WindowEvent::MouseInput { state, button, .. } if self.grabbed => {
                let bit = match button {
                    MouseButton::Left => 1,
                    MouseButton::Right => 2,
                    MouseButton::Middle => 4,
                    _ => 0,
                };
                let Some(game) = self.game() else { return };
                if state == ElementState::Pressed {
                    game.buttons |= bit;
                } else {
                    game.buttons &= !bit;
                }
            }
            WindowEvent::MouseWheel { delta, .. } if self.grabbed => {
                let y = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32,
                };
                if let (true, Some(game)) = (y.abs() > 0.5, self.game()) {
                    game.pulse(if y > 0.0 { 8 } else { 16 });
                }
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let (DeviceEvent::MouseMotion { delta }, true, Some(game)) = (event, self.grabbed, self.game()) {
            game.mouse_motion(delta.0 as f32, delta.1 as f32);
        }
    }

    /// Cmd+Q ends the process without going through the engine's own Quit.
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(game) = self.game() {
            game.engine.save_settings();
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(display) = &self.display {
            display.window.request_redraw();
        }
    }
}
