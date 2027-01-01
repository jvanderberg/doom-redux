//! Turns WAD graphics and the materials built for it into GPU-ready images.

use std::collections::HashMap;

use anyhow::{Result, bail, ensure};
use bytemuck::{Pod, Zeroable};

use crate::engine::{Picture, Sources, SpriteFrame};
use crate::models::Library;

/// One material: colour (sRGB + coverage) and surface (normal xy, roughness, glow).
pub struct Material {
    pub w: u32,
    pub h: u32,
    pub metal: f32,
    pub liquid: bool,
    pub color: Vec<u8>,
    pub surface: Vec<u8>,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct TexInfo {
    pub size: [f32; 2],
    pub metal: f32,
    pub liquid: f32,
    pub average: [f32; 3],
    pub scale: f32,
    /// Light given off, averaged over the whole surface.
    pub glow: [f32; 3],
    /// Above 0 when `lamps` turns this surface into real light sources, 1 when they can light a room by themselves.
    pub listed: f32,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteMeta {
    pub w: f32,
    pub h: f32,
    pub left: f32,
    pub top: f32,
    /// Colour this sprite would cast if it were a lamp.
    pub glow: [f32; 3],
    pub prefix: [u8; 4],
}

pub struct Assets {
    pub originals: Vec<Material>,
    pub enhanced: Option<Vec<Material>>,
    pub info: Vec<TexInfo>,
    pub num_textures: i32,
    pub sprite_base: i32,
    pub sprites: Vec<SpriteMeta>,
    pub frames: Vec<Vec<SpriteFrame>>,
    pub models: Library,
    /// HUD plates and numerals with the faces below them: width, height and every mip level.
    pub hud: (u32, u32, Vec<u8>),
}

pub fn to_linear(c: u8) -> f32 {
    (f32::from(c) / 255.0).powf(2.2)
}

fn is_lamp(r: f32, g: f32, b: f32) -> bool {
    (r > 0.5 && g.max(b) < r * 0.35) || (g > 0.4 && r.max(b) < g * 0.72) || (b > 0.45 && r.max(g) < b * 0.5)
}

fn original(pic: &Picture, palette: &[u8]) -> Material {
    let n = pic.w * pic.h;
    let (mut color, mut surface) = (Vec::with_capacity(n * 4), Vec::with_capacity(n * 4));
    let light_panel = ["LITE", "F:TLITE", "F:FLAT2", "F:FLAT17", "F:FLOOR1_7"].iter().any(|p| pic.name.starts_with(p));
    let liquid = ["F:NUKAGE", "F:FWATER", "F:LAVA", "F:BLOOD", "F:SLIME0"].iter().any(|p| pic.name.starts_with(p));
    for (&i, &a) in pic.index.iter().zip(&pic.alpha) {
        let c = usize::from(i) * 3;
        let rgb = [palette[c], palette[c + 1], palette[c + 2]];
        let [r, g, b] = rgb.map(|v| f32::from(v) / 255.0);
        let high = r.max(g).max(b);
        let glow = if light_panel {
            ((high - 0.55) / 0.3).clamp(0.0, 1.0) * 0.8
        } else if is_lamp(r, g, b) || (liquid && !pic.name.starts_with("F:FWATER")) {
            high * 0.5
        } else {
            0.0
        };
        color.extend([rgb[0], rgb[1], rgb[2], a]);
        surface.extend([128, 128, if liquid { 18 } else { 200 }, (glow * 255.0) as u8]);
    }
    Material { w: pic.w as u32, h: pic.h as u32, metal: 0.0, liquid, color, surface }
}

fn sprite_meta(pic: &Picture, palette: &[u8]) -> SpriteMeta {
    // Weight by brightness and saturation so the flame wins over the torch handle.
    let (mut sum, mut total) = ([0.0f32; 3], 1e-4f32);
    for (&i, &a) in pic.index.iter().zip(&pic.alpha) {
        if a == 0 {
            continue;
        }
        let c = usize::from(i) * 3;
        let rgb = [0, 1, 2].map(|k| to_linear(palette[c + k]));
        let high = rgb[0].max(rgb[1]).max(rgb[2]);
        let low = rgb[0].min(rgb[1]).min(rgb[2]);
        let weight = high * high * (0.15 + high - low);
        for k in 0..3 {
            sum[k] += rgb[k] * weight;
        }
        total += weight;
    }
    let high = (sum[0].max(sum[1]).max(sum[2]) / total).max(1e-3);
    let mut prefix = [0; 4];
    for (dst, src) in prefix.iter_mut().zip(pic.name.bytes().skip(2)) {
        *dst = src;
    }
    SpriteMeta { w: pic.w as f32, h: pic.h as f32, left: pic.left as f32, top: pic.top as f32, glow: sum.map(|s| s / total / high), prefix }
}

/// Average light given off, sampled sparsely. Channel layout as in `split_material` in common.wgsl.
fn glow_of(m: &Material) -> [f32; 3] {
    let (mut sum, mut n) = ([0.0f32; 3], 1e-3f32);
    for y in (0..m.h as usize).step_by(4) {
        for x in (0..m.w as usize).step_by(4) {
            let p = (y * m.w as usize + x) * 4;
            let last = f32::from(m.surface[p + 3]) / 255.0;
            let glow = if m.metal >= 0.0 { last } else { (last - 0.55).max(0.0) / 0.45 };
            for k in 0..3 {
                sum[k] += to_linear(m.color[p + k]) * glow * 8.0;
            }
            n += 1.0;
        }
    }
    sum.map(|s| s / n)
}

impl Assets {
    /// `better` replaces the original pictures of the same names.
    pub fn new(sources: &Sources, better: Option<HashMap<String, Material>>) -> Result<Self> {
        let Sources { textures, flats, sprites, palette, frames } = sources;
        let num_textures = i32::try_from(textures.len())?;
        let sprite_base = i32::try_from(textures.len() + flats.len())?;
        let pictures: Vec<&Picture> = textures.iter().chain(flats).chain(sprites).collect();
        let originals: Vec<Material> = pictures.iter().map(|p| original(p, palette)).collect();
        let enhanced =
            better.map(|mut better| pictures.iter().map(|p| better.remove(&p.name).unwrap_or_else(|| original(p, palette))).collect::<Vec<_>>());
        let info = pictures
            .iter()
            .zip(&originals)
            .enumerate()
            .map(|(i, (pic, mat))| {
                let (mut sum, mut n) = ([0.0f32; 3], 1e-3f32);
                for px in mat.color.as_chunks::<4>().0.iter().filter(|px| px[3] > 0) {
                    for k in 0..3 {
                        sum[k] += to_linear(px[k]);
                    }
                    n += 1.0;
                }
                let best = enhanced.as_ref().map_or(mat, |e| &e[i]);
                let glow = glow_of(best);
                let listed = i < textures.len() + flats.len()
                    && !best.liquid
                    && glow.iter().copied().fold(0.0, f32::max) > if i < textures.len() { 0.8 } else { 0.12 };
                TexInfo {
                    size: [pic.w as f32, pic.h as f32],
                    metal: best.metal,
                    // Waste is drawn as plasma; its texture only names the place.
                    liquid: if pic.name.starts_with("F:NUKAGE") { 2.0 } else { f32::from(u8::from(best.liquid)) },
                    average: sum.map(|s| s / n),
                    scale: best.w as f32 / pic.w as f32,
                    glow,
                    listed: if pic.name.starts_with("DOOR") { 0.5 } else { 1.0 } * f32::from(u8::from(listed)),
                }
            })
            .collect();
        Ok(Self {
            originals,
            enhanced,
            info,
            num_textures,
            sprite_base,
            sprites: sprites.iter().map(|p| sprite_meta(p, palette)).collect(),
            frames: frames.clone(),
            models: Library::load()?,
            hud: hud_art()?,
        })
    }
}

fn read_png(data: &[u8]) -> Result<(usize, usize, Vec<u8>)> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(data)).read_info()?;
    let mut raw = vec![0; reader.output_buffer_size().unwrap_or(0)];
    let info = reader.next_frame(&mut raw)?;
    let rgba = match info.color_type {
        png::ColorType::Rgba => raw,
        png::ColorType::Rgb => raw.as_chunks::<3>().0.iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        other => bail!("unexpected picture format {other:?}"),
    };
    Ok((info.width as usize, info.height as usize, rgba))
}

/// The plates and numerals (tools/hud.py) with the marine's faces (tools/models/portrait.py) below them.
fn hud_art() -> Result<(u32, u32, Vec<u8>)> {
    let (w, h, mut art) = read_png(&include_bytes!("../assets/hud.png")[..])?;
    let (fw, fh, faces) = read_png(&include_bytes!("../assets/faces.png")[..])?;
    ensure!(fw <= w, "the faces are wider than the plates");
    for row in faces.chunks_exact(fw * 4) {
        art.extend_from_slice(row);
        art.resize(art.len() + (w - fw) * 4, 0);
    }
    let (w, h) = (u32::try_from(w)?, u32::try_from(h + fh)?);
    Ok((w, h, hud_mips(w, h, &art)))
}

/// Mips down to where the shorter side is one texel.
fn hud_mips(w: u32, h: u32, art: &[u8]) -> Vec<u8> {
    let mut all = mips(w, h, art, Texels::Plain);
    let size: u32 = (0..=w.min(h).ilog2()).map(|l| (w >> l).max(1) * (h >> l).max(1) * 4).sum();
    all.truncate(size as usize);
    all
}

#[derive(Clone, Copy, PartialEq)]
pub enum Texels {
    /// Averaged in (approximately) linear light.
    Color,
    /// Bump direction, roughness, and metal or glow.
    Surface,
    Plain,
}

/// Box-filtered mip chain.
pub fn mips(mut w: u32, mut h: u32, level0: &[u8], texels: Texels) -> Vec<u8> {
    let mut out = level0.to_vec();
    let mut src = level0.to_vec();
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut dst = Vec::with_capacity((nw * nh * 4) as usize);
        for y in 0..nh {
            for x in 0..nw {
                let (x1, y1) = ((x * 2 + 1).min(w - 1), (y * 2 + 1).min(h - 1));
                let at = |x: u32, y: u32| ((y * w + x) * 4) as usize;
                let taps = [at(x * 2, y * 2), at(x1, y * 2), at(x * 2, y1), at(x1, y1)];
                for k in 0..4 {
                    let value = if texels == Texels::Color && k < 3 {
                        let sum: f32 = taps.iter().map(|&t| f32::from(src[t + k]).powi(2)).sum();
                        (sum / 4.0).sqrt()
                    } else {
                        taps.iter().map(|&t| f32::from(src[t + k])).sum::<f32>() / 4.0
                    };
                    dst.push((value + 0.5) as u8);
                }
                if texels == Texels::Surface {
                    // Bumps that vanish into one texel still scatter light: without this, distant floors glitter.
                    let mut lean = glam::Vec3::ZERO;
                    for t in taps {
                        let xy = glam::vec2(f32::from(src[t]), f32::from(src[t + 1])) / 127.5 - 1.0;
                        lean += xy.extend((1.0 - xy.length_squared()).max(0.05).sqrt()).normalize() / 4.0;
                    }
                    let rough = dst.len() - 2;
                    let sharp = (f32::from(dst[rough]) / 255.0).powi(4) + 1.5 * (1.0 - lean.length());
                    dst[rough] = (sharp.min(1.0).powf(0.25) * 255.0 + 0.5) as u8;
                }
            }
        }
        out.extend_from_slice(&dst);
        (w, h, src) = (nw, nh, dst);
    }
    out
}
