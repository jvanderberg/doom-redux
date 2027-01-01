//! Finds the materials built for a WAD, or builds them: once, the first time it is played.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::{Context, Result, ensure};
use sha1::{Digest, Sha1};

use crate::assets::{Assets, Material, to_linear};
use crate::engine::{Picture, Sources};
use crate::forge;

const MAGIC: &[u8; 4] = b"DRPK";

/// Where the original's own pictures are replaced, and by what.
#[derive(Clone, Default)]
pub struct Choice {
    /// Show the game's own pixels.
    pub originals: bool,
    /// Pack laid under the built materials, for surfaces there is no recipe for.
    pub extra: Option<PathBuf>,
}

/// Small lit pictures of finished materials, as they come.
pub const TILE: usize = 160;
pub type Tile = Vec<[u8; 3]>;

/// How far loading has come, shared with whoever shows it.
#[derive(Default)]
pub struct Progress {
    /// Materials to build; 0 if they only need to be read.
    pub total: AtomicUsize,
    pub tiles: Mutex<Vec<Tile>>,
}

pub fn load(sources: &Sources, choice: &Choice, progress: &Progress) -> Result<Assets> {
    if choice.originals {
        return Assets::new(sources, None);
    }
    let mut materials = choice.extra.as_deref().map(|path| read(path, None)).transpose()?.unwrap_or_default();
    materials.extend(built(sources, progress)?);
    Assets::new(sources, Some(materials))
}

fn built(sources: &Sources, progress: &Progress) -> Result<HashMap<String, Material>> {
    let path = cache_dir()?.join(format!("{}.pack", fingerprint(sources)));
    if let Ok(materials) = read(&path, Some(forge::VERSION)) {
        return Ok(materials);
    }
    let start = std::time::Instant::now();
    let all = build(sources, |_| true, progress);
    eprintln!("built {} materials in {:.1} s; kept in {}", all.len(), start.elapsed().as_secs_f32(), path.display());
    // Without room for them they are simply built again next time.
    if let Err(e) = write(&path, &all) {
        eprintln!("could not keep the materials: {e:#}");
    }
    Ok(all.into_iter().collect())
}

/// Builds the materials of the pictures that are `wanted`.
pub fn build(sources: &Sources, wanted: impl Fn(&Picture) -> bool, progress: &Progress) -> Vec<(String, Material)> {
    let pictures: Vec<&Picture> = sources.textures.iter().chain(&sources.flats).filter(|p| wanted(p)).collect();
    forge::forge(&pictures, &sources.palette, &mut |total, done| {
        progress.total.store(total, Ordering::Relaxed);
        if let (Some(material), Ok(mut tiles)) = (done, progress.tiles.lock()) {
            tiles.push(preview(material));
        }
    })
}

/// A square piece of a material in raking light.
fn preview(m: &Material) -> Tile {
    let (w, h) = (m.w as usize, m.h as usize);
    let side = w.min(h).min(1024);
    let light = glam::vec3(-0.45, 0.62, 0.64);
    let texel = |i: usize| side * i / TILE;
    (0..TILE * TILE)
        .map(|i| {
            let p = (texel(i / TILE) * w + texel(i % TILE)) * 4;
            let n = glam::vec2(f32::from(m.surface[p]), f32::from(m.surface[p + 1])) / 127.5 - 1.0;
            let n = n.extend((1.0 - n.length_squared()).max(0.05).sqrt());
            let glow = ((f32::from(m.surface[p + 3]) / 255.0 - 0.55) / 0.45).max(0.0);
            let lit = n.dot(light).max(0.0) * 1.7 + 0.2 + glow * 4.0;
            [0, 1, 2].map(|k| ((1.0 - (-1.5 * to_linear(m.color[p + k]) * lit).exp()).powf(1.0 / 2.2) * 255.0) as u8)
        })
        .collect()
}

/// Changes with anything the materials are made from, whatever files it came out of.
fn fingerprint(sources: &Sources) -> String {
    let mut hash = Sha1::new();
    hash.update(&sources.palette);
    for p in sources.textures.iter().chain(&sources.flats) {
        hash.update(format!("{} {}x{};", p.name, p.w, p.h));
        hash.update(&p.index);
    }
    hash.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn cache_dir() -> Result<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if let Some(dir) = var("DOOM_REDUX_CACHE") {
        dir
    } else if cfg!(target_os = "windows") {
        var("LOCALAPPDATA").context("LOCALAPPDATA is not set")?.join("doom-redux")
    } else if cfg!(target_os = "macos") {
        var("HOME").context("HOME is not set")?.join("Library/Caches/doom-redux")
    } else {
        var("XDG_CACHE_HOME").or_else(|| var("HOME").map(|h| h.join(".cache"))).context("HOME is not set")?.join("doom-redux")
    };
    std::fs::create_dir_all(&base).with_context(|| format!("cannot create {}", base.display()))?;
    Ok(base)
}

/// Packs start with their version and number of entries. Each entry has a name, a size, two properties and two pictures.
pub fn read(path: &Path, version: Option<u32>) -> Result<HashMap<String, Material>> {
    let data = std::fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
    ensure!(data.len() >= 12 && &data[..4] == MAGIC, "{} is not a material pack", path.display());
    let u32_at = |p: usize| u32::from_le_bytes([data[p], data[p + 1], data[p + 2], data[p + 3]]);
    ensure!(version.is_none_or(|v| v == u32_at(4)), "{} was made by a different version", path.display());
    let mut out = HashMap::new();
    let mut p = 12;
    for _ in 0..u32_at(8) {
        ensure!(p + 22 <= data.len(), "{} is cut short", path.display());
        let end = data[p..p + 10].iter().position(|&c| c == 0).unwrap_or(10);
        let name = String::from_utf8_lossy(&data[p..p + end]).into_owned();
        let w = u32::from(u16::from_le_bytes([data[p + 10], data[p + 11]]));
        let h = u32::from(u16::from_le_bytes([data[p + 12], data[p + 13]]));
        let (metal, liquid) = (f32::from_bits(u32_at(p + 14)), u32_at(p + 18) != 0);
        p += 22;
        let n = (w * h * 4) as usize;
        ensure!(p + 2 * n <= data.len(), "{} is cut short", path.display());
        let (color, surface) = (data[p..p + n].to_vec(), data[p + n..p + 2 * n].to_vec());
        p += 2 * n;
        out.insert(name, Material { w, h, metal, liquid, color, surface });
    }
    Ok(out)
}

/// Written beside its place and then moved there, so that a pack is either whole or missing.
pub fn write(path: &Path, materials: &[(String, Material)]) -> Result<()> {
    let partial = path.with_extension("part");
    let file = File::options().write(true).create(true).truncate(false).open(&partial)?;
    file.try_lock().context("another doom-redux is writing them")?;
    file.set_len(0)?;
    let result = write_to(&file, materials).and_then(|()| Ok(std::fs::rename(&partial, path)?));
    if result.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    result
}

fn write_to(file: &File, materials: &[(String, Material)]) -> Result<()> {
    let mut out = BufWriter::new(file);
    out.write_all(MAGIC)?;
    out.write_all(&forge::VERSION.to_le_bytes())?;
    out.write_all(&u32::try_from(materials.len())?.to_le_bytes())?;
    for (name, m) in materials {
        let mut padded = [0u8; 10];
        padded[..name.len()].copy_from_slice(name.as_bytes());
        out.write_all(&padded)?;
        out.write_all(&u16::try_from(m.w)?.to_le_bytes())?;
        out.write_all(&u16::try_from(m.h)?.to_le_bytes())?;
        out.write_all(&m.metal.to_le_bytes())?;
        out.write_all(&u32::from(m.liquid).to_le_bytes())?;
        out.write_all(&m.color)?;
        out.write_all(&m.surface)?;
    }
    Ok(out.flush()?)
}
