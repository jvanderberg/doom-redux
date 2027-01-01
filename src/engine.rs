//! Safe wrapper around the vendored C game engine.

use std::ffi::{CString, c_char, c_int, c_uchar};

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Sector {
    pub floor: f32,
    pub ceil: f32,
    pub old_floor: f32,
    pub old_ceil: f32,
    pub floor_pic: i32,
    pub ceil_pic: i32,
    pub light: i32,
    pub special: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Side {
    pub xoff: f32,
    pub yoff: f32,
    pub top: i32,
    pub bottom: i32,
    pub mid: i32,
    pub sector: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Line {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub flags: i32,
    pub side: [i32; 2],
    pub special: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Mobj {
    pub pos: [f32; 3],
    pub old: [f32; 3],
    pub angle: f32,
    pub radius: f32,
    pub height: f32,
    pub floorz: f32,
    pub id: i32,
    pub kind: i32,
    pub sprite: i32,
    pub frame: i32,
    pub flags: i32,
    pub health: i32,
    pub tics: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Psprite {
    pub active: i32,
    pub sprite: i32,
    pub frame: i32,
    pub sx: f32,
    pub sy: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Player {
    pub pos: [f32; 3],
    pub old: [f32; 3],
    pub angle: f32,
    pub old_angle: f32,
    pub mobj_id: i32,
    pub health: i32,
    pub damage: i32,
    pub bonus: i32,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub invuln: i32,
    pub invis: i32,
    pub ironfeet: i32,
    pub infrared: i32,
    pub strength: i32,
    pub sector: i32,
    pub dead: i32,
    pub psprites: [Psprite; 2],
    pub armor: i32,
    /// Negative when the weapon uses none.
    pub ammo: i32,
    pub max_ammo: i32,
    /// Blue, yellow, red.
    pub keys: i32,
    /// Which of the status bar's faces is showing.
    pub face: i32,
    pub weapon: i32,
    /// One bit per weapon owned.
    pub weapons: i32,
    /// Bullets, shells, cells, rockets.
    pub stock: [i32; 4],
    pub limit: [i32; 4],
}

/// The menu asked for the tour.
pub const TOUR_WANTED: i32 = 1;
/// The tour is going on; a new or loaded game ends it.
pub const TOUR_ON: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Frame {
    pub gamestate: i32,
    pub menu: i32,
    pub paused: i32,
    pub automap: i32,
    pub in_demo: i32,
    pub episode: i32,
    pub map: i32,
    pub level_serial: i32,
    pub leveltime: i32,
    pub view_height: i32,
    pub sky_texture: i32,
    pub sky_flat: i32,
    pub num_sectors: i32,
    pub num_sides: i32,
    pub num_lines: i32,
    pub num_mobjs: i32,
    /// See [`TOUR_WANTED`] and [`TOUR_ON`].
    pub tour: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct SpriteFrame {
    pub lump: [i32; 8],
    pub flip: [i32; 8],
    pub rotate: i32,
}

unsafe extern "C" {
    fn dr_init(argc: c_int, argv: *mut *mut c_char, dir: *const c_char, rate: c_int);
    fn dr_tic(aim_slope: f32);
    fn dr_wide_view(on: c_int);
    fn dr_teleport(x: f32, y: f32, angle: f32);
    fn dr_visit(map: c_int, x: f32, y: f32, angle: f32, message: *const c_char);
    fn dr_key(down: c_int, key: c_int, typed: c_int);
    fn dr_mouse(buttons: c_int, dx: c_int);
    fn dr_want_mouse() -> c_int;
    fn dr_mouse_sensitivity() -> c_int;
    fn dr_gamma() -> c_int;
    fn dr_quit();
    fn dr_save_settings();
    fn dr_frame(out: *mut Frame);
    fn dr_world(sectors: *mut Sector, sides: *mut Side, lines: *mut Line);
    fn dr_mobjs(out: *mut Mobj, max: c_int) -> c_int;
    fn dr_player(out: *mut Player);
    fn dr_screen() -> *const c_uchar;
    fn dr_mask() -> *const c_uchar;
    fn dr_palette() -> *const c_uchar;
    fn dr_base_palette() -> *const c_uchar;
    fn dr_num_textures() -> c_int;
    fn dr_num_flats() -> c_int;
    fn dr_num_sprites() -> c_int;
    fn dr_num_sprite_defs() -> c_int;
    fn dr_texture_info(i: c_int, name: *mut u8, w: *mut c_int, h: *mut c_int);
    fn dr_texture_pixels(i: c_int, px: *mut u8, alpha: *mut u8);
    fn dr_flat(i: c_int, name: *mut u8, px: *mut u8);
    fn dr_sprite_info(i: c_int, name: *mut u8, w: *mut c_int, h: *mut c_int, l: *mut c_int, t: *mut c_int);
    fn dr_sprite_pixels(i: c_int, px: *mut u8, alpha: *mut u8);
    fn dr_sprite_frame(sprite: c_int, frame: c_int, out: *mut SpriteFrame) -> c_int;
}

/// One picture straight out of the WAD, palette indexed.
pub struct Picture {
    pub name: String,
    pub w: usize,
    pub h: usize,
    pub left: i32,
    pub top: i32,
    pub index: Vec<u8>,
    pub alpha: Vec<u8>,
}

/// Every picture of the game, out of the engine's hands.
pub struct Sources {
    pub textures: Vec<Picture>,
    pub flats: Vec<Picture>,
    pub sprites: Vec<Picture>,
    pub palette: Vec<u8>,
    pub frames: Vec<Vec<SpriteFrame>>,
}

/// World state copied out of the engine after a tic.
#[derive(Default, Clone)]
pub struct Snapshot {
    pub frame: Frame,
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub mobjs: Vec<Mobj>,
    pub player: Player,
}

/// The engine keeps its state in C globals, so only one may exist. It must stay on one thread.
pub struct Engine {
    _not_send: std::marker::PhantomData<*const ()>,
}

fn name_of(raw: [u8; 8]) -> String {
    let end = raw.iter().position(|&c| c == 0).unwrap_or(8);
    String::from_utf8_lossy(&raw[..end]).to_uppercase()
}

impl Engine {
    pub fn start(args: &[String], config_dir: &str, sample_rate: i32) -> anyhow::Result<Self> {
        let mut argv = Vec::new();
        for arg in args {
            argv.push(CString::new(arg.as_str())?.into_raw());
        }
        let argc = c_int::try_from(argv.len())?;
        argv.push(std::ptr::null_mut());
        let dir = CString::new(config_dir)?;
        // The engine keeps argv for its whole lifetime, so it is intentionally leaked.
        let argv = Box::leak(argv.into_boxed_slice());
        unsafe { dr_init(argc, argv.as_mut_ptr(), dir.as_ptr(), sample_rate) };
        Ok(Self { _not_send: std::marker::PhantomData })
    }

    pub fn tic(&mut self, aim_slope: f32) {
        unsafe { dr_tic(aim_slope) }
    }

    /// Hides the original status bar and lets the view fill the screen.
    pub fn wide_view(&mut self, on: bool) {
        unsafe { dr_wide_view(c_int::from(on)) }
    }

    /// Testing aid: moves the player, if there is room, to face `angle` degrees.
    pub fn teleport(&mut self, x: f32, y: f32, angle: f32) {
        unsafe { dr_teleport(x, y, angle) }
    }

    /// Goes to a place in some level of episode one, emptied of monsters, and says where that is.
    pub fn visit(&mut self, map: i32, [x, y, angle]: [f32; 3], message: &str) {
        let message = CString::new(message).unwrap_or_default();
        unsafe { dr_visit(map, x, y, angle, message.as_ptr()) }
    }

    pub fn key(&mut self, down: bool, key: u8, typed: u8) {
        unsafe { dr_key(c_int::from(down), c_int::from(key), c_int::from(typed)) }
    }

    pub fn mouse(&mut self, buttons: i32, dx: i32) {
        unsafe { dr_mouse(buttons, dx) }
    }

    pub fn wants_mouse(&self) -> bool {
        unsafe { dr_want_mouse() != 0 }
    }

    /// Mouse speed from the options menu, 0..=9.
    pub fn mouse_sensitivity(&self) -> i32 {
        unsafe { dr_mouse_sensitivity() }
    }

    /// Gamma step chosen with F11, 0..=4.
    pub fn gamma(&self) -> i32 {
        unsafe { dr_gamma() }
    }

    /// Saves settings and ends the process, like choosing Quit in the menu.
    pub fn quit(&mut self) {
        unsafe { dr_quit() }
    }

    pub fn save_settings(&mut self) {
        unsafe { dr_save_settings() }
    }

    pub fn snapshot(&self) -> Snapshot {
        let mut snap = Snapshot::default();
        unsafe { dr_frame(&mut snap.frame) };
        let f = snap.frame;
        if f.num_sectors > 0 {
            snap.sectors.resize(f.num_sectors as usize, Sector::default());
            snap.sides.resize(f.num_sides as usize, Side::default());
            snap.lines.resize(f.num_lines as usize, Line::default());
            snap.mobjs.resize(f.num_mobjs as usize, Mobj::default());
            unsafe {
                dr_world(snap.sectors.as_mut_ptr(), snap.sides.as_mut_ptr(), snap.lines.as_mut_ptr());
                let n = dr_mobjs(snap.mobjs.as_mut_ptr(), f.num_mobjs);
                snap.mobjs.truncate(n as usize);
                dr_player(&mut snap.player);
            }
        }
        snap
    }

    /// The engine's own 320x200 frame as RGBA. With `overlay`, only 2D graphics are opaque.
    pub fn screen(&self, overlay: bool) -> Vec<u8> {
        // Pain/pickup tints live in the palette; the GPU path applies those itself.
        let (px, mask, pal) = unsafe {
            (
                std::slice::from_raw_parts(dr_screen(), 64000),
                std::slice::from_raw_parts(dr_mask(), 64000),
                std::slice::from_raw_parts(if overlay { dr_base_palette() } else { dr_palette() }, 768),
            )
        };
        px.iter()
            .zip(mask)
            .flat_map(|(&p, &m)| {
                let c = usize::from(p) * 3;
                let a = if overlay && m == 0 { 0 } else { 255 };
                [pal[c], pal[c + 1], pal[c + 2], a]
            })
            .collect()
    }

    /// The palette currently in effect (title screens fade through it).
    pub fn sources(&self) -> Sources {
        Sources {
            textures: self.textures(),
            flats: self.flats(),
            sprites: self.sprites(),
            palette: self.base_palette(),
            frames: self.sprite_frames(),
        }
    }

    fn base_palette(&self) -> Vec<u8> {
        unsafe { std::slice::from_raw_parts(dr_base_palette(), 768) }.to_vec()
    }

    fn textures(&self) -> Vec<Picture> {
        (0..unsafe { dr_num_textures() })
            .map(|i| {
                let (mut raw, mut w, mut h) = ([0u8; 8], 0, 0);
                unsafe { dr_texture_info(i, raw.as_mut_ptr(), &mut w, &mut h) };
                let n = (w * h) as usize;
                let (mut index, mut alpha) = (vec![0; n], vec![0; n]);
                unsafe { dr_texture_pixels(i, index.as_mut_ptr(), alpha.as_mut_ptr()) };
                Picture { name: name_of(raw), w: w as usize, h: h as usize, left: 0, top: 0, index, alpha }
            })
            .collect()
    }

    fn flats(&self) -> Vec<Picture> {
        (0..unsafe { dr_num_flats() })
            .map(|i| {
                let mut raw = [0u8; 8];
                let mut index = vec![0; 4096];
                unsafe { dr_flat(i, raw.as_mut_ptr(), index.as_mut_ptr()) };
                let name = format!("F:{}", name_of(raw));
                Picture { name, w: 64, h: 64, left: 0, top: 0, index, alpha: vec![255; 4096] }
            })
            .collect()
    }

    fn sprites(&self) -> Vec<Picture> {
        (0..unsafe { dr_num_sprites() })
            .map(|i| {
                let (mut raw, mut w, mut h, mut left, mut top) = ([0u8; 8], 0, 0, 0, 0);
                unsafe { dr_sprite_info(i, raw.as_mut_ptr(), &mut w, &mut h, &mut left, &mut top) };
                let n = (w * h) as usize;
                let (mut index, mut alpha) = (vec![0; n], vec![0; n]);
                unsafe { dr_sprite_pixels(i, index.as_mut_ptr(), alpha.as_mut_ptr()) };
                let name = format!("S:{}", name_of(raw));
                Picture { name, w: w as usize, h: h as usize, left, top, index, alpha }
            })
            .collect()
    }

    /// Frames of every sprite definition, indexed `[sprite][frame]`.
    fn sprite_frames(&self) -> Vec<Vec<SpriteFrame>> {
        (0..unsafe { dr_num_sprite_defs() })
            .map(|s| {
                (0..)
                    .map_while(|f| {
                        let mut out = SpriteFrame::default();
                        (unsafe { dr_sprite_frame(s, f, &mut out) } != 0).then_some(out)
                    })
                    .collect()
            })
            .collect()
    }
}
