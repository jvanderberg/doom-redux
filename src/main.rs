//! doom-redux: the original game logic, lit by a ray-traced renderer.

mod actors;
mod assets;
mod audio;
mod engine;
mod forge;
mod game;
mod gpu;
mod lamps;
mod library;
mod loading;
mod models;
mod pace;
mod scene;
mod tour;
mod wads;
mod window;

use std::path::PathBuf;

use anyhow::{Context, Result, bail};

use crate::game::Game;

const USAGE: &str = "\
doom-redux [options] [-- engine arguments]

  --iwad FILE        game data (default: first known WAD in ./wads, $DOOMWADDIR or
                     ~/Library/Application Support/doom-redux)
  --file FILE        add-on WAD
  --warp E M | --warp MM   start directly in a level
  --skill N          1-5 (default 3)
  --tour             visit the first episode without monsters, a new place every minute
                     (N next place, B the one before)
  --tour-stay N      seconds at each place (default 60)
  --scale S          fixed internal resolution relative to the window (default: lower only while a scene is heavy)
  --pixels           show the game's own textures instead of the materials built from them
  --pack FILE        material pack for surfaces that there is no recipe for
  --no-sound
  --forge FILE       build the materials, or only those named with --only A,B,C, write them to a file and exit

Headless rendering:
  --shot FILE.png    render one image and exit
  --tics N           game tics to run first (default 10)
  --keys \"w35 d10 f5\" keys to hold, with durations in tics (f fire, e use, < > turn,
                     + - up and down arrows,
                     . Space, ^ Escape, | Tab, ~ Enter, _ wait, 'x types the letter x)
  --settle N         still frames to accumulate first; 0 shows motion as played (default 64)
  --view X,Y,Z,YAW,PITCH   override the camera (degrees)
  --at X,Y,ANGLE     put the player here after the first tics
  --size WxH         image size (default 1600x1000)
  --classic | --original-textures | --light-only | --sprites | --status-bar
  --film N           play the keys at 60 frames a second and also save the last N frames as shown
  --bench            print GPU frame time";

#[derive(Default)]
pub struct Args {
    iwad: Option<PathBuf>,
    file: Option<String>,
    warp: Vec<String>,
    skill: Option<String>,
    /// Seconds at each stop of the tour, if there is one.
    pub tour: Option<f32>,
    pub scale: Option<f32>,
    materials: library::Choice,
    no_sound: bool,
    forge: Option<PathBuf>,
    only: Vec<String>,
    pub shot: Option<PathBuf>,
    pub tics: u32,
    pub settle: u32,
    pub keys: String,
    pub view: Option<[f32; 5]>,
    pub at: Option<[f32; 3]>,
    pub size: [u32; 2],
    pub classic: bool,
    pub original_textures: bool,
    pub light_only: bool,
    pub sprites: bool,
    pub status_bar: bool,
    pub bench: bool,
    pub film: u32,
    extra: Vec<String>,
}

fn parse_args() -> Result<Args> {
    let mut args = Args { tics: 10, settle: 64, size: [1600, 1000], ..Args::default() };
    let mut it = std::env::args().skip(1).peekable();
    while let Some(arg) = it.next() {
        let mut value = || it.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--iwad" => args.iwad = Some(value()?.into()),
            "--file" => args.file = Some(value()?),
            "--skill" => args.skill = Some(value()?),
            "--tour" => args.tour = args.tour.or(Some(tour::STAY)),
            "--tour-stay" => args.tour = Some(value()?.parse()?),
            "--scale" => args.scale = Some(value()?.parse()?),
            "--pack" => args.materials.extra = Some(value()?.into()),
            "--pixels" => args.materials.originals = true,
            "--no-sound" => args.no_sound = true,
            "--forge" => args.forge = Some(value()?.into()),
            "--only" => args.only = value()?.split(',').map(str::to_owned).collect(),
            "--shot" => args.shot = Some(value()?.into()),
            "--tics" => args.tics = value()?.parse()?,
            "--settle" => args.settle = value()?.parse()?,
            "--keys" => args.keys = value()?,
            "--view" => {
                let parts: Vec<f32> = value()?.split(',').map(str::parse).collect::<Result<_, _>>()?;
                args.view = Some(parts.try_into().ok().context("--view needs five numbers")?);
            }
            "--at" => {
                let parts: Vec<f32> = value()?.split(',').map(str::parse).collect::<Result<_, _>>()?;
                args.at = Some(parts.try_into().ok().context("--at needs three numbers")?);
            }
            "--size" => {
                let text = value()?;
                let (w, h) = text.split_once('x').context("--size needs WxH")?;
                args.size = [w.parse()?, h.parse()?];
            }
            "--classic" => args.classic = true,
            "--original-textures" => args.original_textures = true,
            "--light-only" => args.light_only = true,
            "--sprites" => args.sprites = true,
            "--status-bar" => args.status_bar = true,
            "--bench" => args.bench = true,
            "--film" => args.film = value()?.parse()?,
            "--warp" => {
                args.warp.push(value()?);
                if it.peek().is_some_and(|v| v.parse::<u32>().is_ok()) {
                    args.warp.extend(it.next());
                }
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            "--" => args.extra.extend(it.by_ref()),
            _ => bail!("unknown option {arg}\n\n{USAGE}"),
        }
    }
    Ok(args)
}

fn main() -> Result<()> {
    let args = parse_args()?;
    let headless = args.shot.is_some() || args.bench || args.forge.is_some();
    let iwad = args
        .iwad
        .clone()
        .or_else(wads::find)
        .context("no game data found. Put a WAD such as doom1.wad or doom2.wad in ./wads, or pass --iwad FILE")?;
    let audio = if headless || args.no_sound { None } else { audio::open().inspect_err(|e| eprintln!("continuing without sound: {e}")).ok() };
    let mut argv = vec!["doom-redux".to_owned(), "-iwad".into(), iwad.to_string_lossy().into_owned()];
    if audio.is_none() {
        argv.extend(["-nosound".to_owned(), "-nomusic".into()]);
    }
    if let Some(file) = &args.file {
        argv.extend(["-file".to_owned(), file.clone()]);
    }
    if let Some(skill) = &args.skill {
        argv.extend(["-skill".to_owned(), skill.clone()]);
    }
    if args.tour.is_some() {
        argv.extend(["-nomonsters", "-warp", "1", "1"].map(str::to_owned));
    } else if !args.warp.is_empty() {
        argv.push("-warp".into());
        argv.extend(args.warp.iter().cloned());
    }
    argv.extend(args.extra.iter().cloned());
    let config = if headless {
        std::env::temp_dir().join("doom-redux-headless")
    } else {
        let home = std::env::var_os("HOME").context("HOME is not set")?;
        PathBuf::from(home).join(".config/doom-redux")
    };
    std::fs::create_dir_all(&config)?;
    let config = format!("{}/", config.display());
    let rate = audio.as_ref().map_or(44100, |a| a.1);
    let engine = engine::Engine::start(&argv, &config, rate)?;
    let sources = engine.sources();
    if let Some(path) = &args.forge {
        let start = std::time::Instant::now();
        let built = library::build(&sources, |p| args.only.is_empty() || args.only.contains(&p.name), &library::Progress::default());
        library::write(path, &built)?;
        println!("built {} materials in {:.1} s", built.len(), start.elapsed().as_secs_f32());
        return Ok(());
    }
    if headless {
        let assets = library::load(&sources, &args.materials, &library::Progress::default())?;
        return game::headless(Game::new(engine, assets, &args), &args);
    }
    window::run(engine, sources, args)
}
