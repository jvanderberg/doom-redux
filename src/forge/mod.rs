//! Builds the game's wall, floor and ceiling materials from recipes and the player's own WAD.
//!
//! Every surface is carved from nothing: shape first, then paint, wear, rust and dirt, so that its edges are as
//! sharp as a real one's. The original lends walls only their colours, and every surface its average brightness.

mod base;
mod consoles;
mod dice;
mod doors;
mod episode;
mod field;
mod idol;
pub mod lettering;
mod recipes;
mod sky;
mod slab;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;

use crate::assets::{Material, to_linear};
use crate::engine::Picture;
use slab::{Pixels, Slab};

/// Goes up whenever a recipe changes, so that materials built by an older version are built again.
pub const VERSION: u32 = 3;

/// Laid out by hand in every detail, or nothing but light: no stains to fetch from the original.
const AS_BUILT: [&str; 14] =
    ["F:", "LITE", "COMPTILE", "COMPSPAN", "DOOR", "COMPSTA", "PLANET", "EXITSIGN", "EXITDOOR", "SLADRIP", "REDWALL", "SHAWN", "BIGDOOR", "PLAT1"];

fn as_built(name: &str) -> bool {
    !matches!(name, "DOORSTOP" | "DOORTRAK") && AS_BUILT.iter().any(|p| name.starts_with(p))
}

/// Both states of a switch and all frames of an animation must share their wear.
fn seed(name: &str) -> u32 {
    let kin = match name {
        _ if name.starts_with("SW2") => name.replacen("SW2", "SW1", 1),
        _ if name.starts_with("F:NUKAGE") || name.starts_with("SLADRIP") => name.trim_end_matches(|c: char| c.is_ascii_digit()).to_owned(),
        _ => name.to_owned(),
    };
    kin.bytes().rev().fold(0u32, |sum, c| sum.wrapping_mul(31).wrapping_add(u32::from(c))) & 0x7fff_ffff
}

/// Whether this is the first episode's sky. Other episodes, games and add-ons use its name for skies of their own.
fn is_valley(pic: &Picture) -> bool {
    let sum = pic.index.iter().fold(0u32, |sum, &i| sum.wrapping_mul(31).wrapping_add(u32::from(i)));
    pic.name == "SKY1" && (pic.w, pic.h, sum) == (256, 128, 1_661_207_705)
}

fn build(pic: &Picture, palette: &[u8]) -> Option<Material> {
    if is_valley(pic) {
        return Some(sky::panorama());
    }
    let (w, h, recipe) = recipes::find(&pic.name)?;
    let mut slab = Slab::new(w, h, seed(&pic.name));
    let built = as_built(&pic.name);
    let rgb = |i: u8| [0, 1, 2].map(|c| palette[usize::from(i) * 3 + c]);
    if !built {
        slab.original = Some(Pixels { w, h, v: pic.index.iter().map(|&i| rgb(i).map(|c| f32::from(c) / 255.0)).collect() });
    }
    recipe(&mut slab);
    let (mut color, surface) = slab.finish();
    let mut wanted = [0.0; 3];
    for &i in &pic.index {
        for (sum, c) in wanted.iter_mut().zip(rgb(i)) {
            *sum += to_linear(c) / pic.index.len() as f32;
        }
    }
    level(&mut color, &surface, wanted, built && pic.name != "COMPTILE");
    let scale = slab::RES as u32;
    Some(Material { w: w as u32 * scale, h: h as u32 * scale, metal: -1.0, liquid: pic.name.starts_with("F:NUKAGE"), color, surface })
}

/// Most of the way to the brightness the original has, and to its colour if `tone`, so that rooms keep the mood
/// they were designed with. Mostly luminous surfaces are left alone.
fn level(color: &mut [u8], surface: &[u8], wanted: [f32; 3], tone: bool) {
    const LIT: u8 = 140;
    let luma = |c: [f32; 3]| 0.21 * c[0] + 0.72 * c[1] + 0.07 * c[2];
    let texels = || surface.as_chunks::<4>().0.iter();
    if texels().filter(|s| s[3] > LIT).count() as f32 / texels().len() as f32 > 0.06 {
        return;
    }
    let (mut now, mut n) = ([0.0; 3], 0.0);
    for (c, _) in color.as_chunks::<4>().0.iter().zip(texels()).filter(|(c, s)| s[3] <= LIT && c[3] > 127).step_by(7) {
        for k in 0..3 {
            now[k] += to_linear(c[k]);
        }
        n += 1.0;
    }
    let now = now.map(|c| c / n);
    let light = luma(wanted) / luma(now);
    let gain = [0, 1, 2].map(|k| {
        let hue = if tone { ((wanted[k] + 0.002) / (now[k] + 0.002) / light).clamp(0.5, 2.0).powf(0.75) } else { 1.0 };
        (light.powf(0.85).clamp(0.75, 1.8) * hue).powf(1.0 / 2.2)
    });
    for (c, s) in color.as_chunks_mut::<4>().0.iter_mut().zip(surface.as_chunks::<4>().0) {
        if s[3] <= LIT {
            for k in 0..3 {
                c[k] = (f32::from(c[k]) * gain[k]).min(255.0) as u8;
            }
        }
    }
}

/// Pictures there is a recipe for, the largest first so that the work ends evenly. Those of another size than the
/// recipe's are an add-on's, which has put something else in their place.
fn orders<'a>(pictures: &[&'a Picture]) -> Vec<&'a Picture> {
    let fits = |p: &&Picture| recipes::find(&p.name).is_some_and(|(w, h, _)| (w, h) == (p.w, p.h)) || is_valley(p);
    let mut all: Vec<&Picture> = pictures.iter().copied().filter(fits).collect();
    all.sort_by_key(|p| std::cmp::Reverse((is_valley(p), p.w * p.h)));
    all
}

/// Builds every material there is a recipe for. `progress` hears how many there are, and sees each as it is done.
pub fn forge(pictures: &[&Picture], palette: &[u8], progress: &mut dyn FnMut(usize, Option<&Material>)) -> Vec<(String, Material)> {
    let orders = orders(pictures);
    let next = AtomicUsize::new(0);
    // Each worker needs some hundred megabytes, so there is a limit to how many are useful.
    let workers = std::thread::available_parallelism().map_or(4, usize::from).min(10);
    let (done, results) = mpsc::channel();
    std::thread::scope(|scope| {
        for _ in 0..workers {
            let done = done.clone();
            scope.spawn(|| {
                let done = done;
                while let Some(pic) = orders.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if done.send(build(pic, palette).map(|m| (pic.name.clone(), m))).is_err() {
                        break;
                    }
                }
            });
        }
        drop(done);
        progress(orders.len(), None);
        let mut built = Vec::new();
        for (name, material) in results.iter().flatten() {
            progress(orders.len(), Some(&material));
            built.push((name, material));
        }
        built
    })
}
