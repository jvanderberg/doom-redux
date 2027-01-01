//! Sound effect mixer and OPL music output.

use std::sync::{Mutex, MutexGuard, PoisonError};

use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

unsafe extern "C" {
    fn DR_RenderMusic(stream: *mut i16, samples: u32);
}

struct Voice {
    samples: Vec<f32>,
    pos: f64,
    step: f64,
    gain: [f32; 2],
}

struct Mixer {
    voices: [Option<Voice>; 32],
    output_rate: f64,
}

static MIXER: Mutex<Mixer> = Mutex::new(Mixer { voices: [const { None }; 32], output_rate: 48000.0 });

fn mixer() -> MutexGuard<'static, Mixer> {
    MIXER.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Equal-power pan as [left, right]. `sep` runs from 0 (left) to 254 (right), as in the original.
fn gains(vol: i32, sep: i32) -> [f32; 2] {
    let volume = vol as f32 / 127.0;
    let pan = sep as f32 / 254.0;
    [volume * (1.0 - pan).sqrt(), volume * pan.sqrt()]
}

#[unsafe(no_mangle)]
extern "C" fn dr_rs_start_sound(channel: i32, data: *const u8, len: i32, vol: i32, sep: i32) {
    if len <= 8 {
        return;
    }
    let data = unsafe { std::slice::from_raw_parts(data, len as usize) };
    let rate = u16::from_le_bytes([data[2], data[3]]);
    let count = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
    let end = (8 + count).min(data.len());
    // DMX pads each effect with 16 samples at both ends.
    let body = if end > 8 + 32 { &data[24..end - 16] } else { &data[8..end] };
    let samples = body.iter().map(|&s| (f32::from(s) - 128.0) / 128.0).collect();
    let mut mixer = mixer();
    let step = f64::from(rate) / mixer.output_rate;
    if let Some(slot) = mixer.voices.get_mut(channel as usize) {
        *slot = Some(Voice { samples, pos: 0.0, step, gain: gains(vol, sep) });
    }
}

#[unsafe(no_mangle)]
extern "C" fn dr_rs_update_sound(channel: i32, vol: i32, sep: i32) {
    if let Some(Some(voice)) = mixer().voices.get_mut(channel as usize) {
        voice.gain = gains(vol, sep);
    }
}

#[unsafe(no_mangle)]
extern "C" fn dr_rs_stop_sound(channel: i32) {
    if let Some(slot) = mixer().voices.get_mut(channel as usize) {
        *slot = None;
    }
}

#[unsafe(no_mangle)]
extern "C" fn dr_rs_sound_playing(channel: i32) -> i32 {
    i32::from(mixer().voices.get(channel as usize).is_some_and(Option::is_some))
}

fn mix(out: &mut [[f32; 2]], music: &mut Vec<i16>) {
    music.resize(out.len() * 2, 0);
    unsafe { DR_RenderMusic(music.as_mut_ptr(), out.len() as u32) };
    for (frame, m) in out.iter_mut().zip(music.as_chunks::<2>().0) {
        *frame = [f32::from(m[0]) / 32768.0, f32::from(m[1]) / 32768.0];
    }
    let mut mixer = mixer();
    for slot in &mut mixer.voices {
        let Some(voice) = slot else { continue };
        for frame in out.iter_mut() {
            let i = voice.pos as usize;
            let Some(&a) = voice.samples.get(i) else { break };
            let b = voice.samples.get(i + 1).copied().unwrap_or(0.0);
            let s = a + (b - a) * voice.pos.fract() as f32;
            frame[0] += s * voice.gain[0] * 0.6;
            frame[1] += s * voice.gain[1] * 0.6;
            voice.pos += voice.step;
        }
        if voice.pos as usize >= voice.samples.len() {
            *slot = None;
        }
    }
    drop(mixer);
    for frame in out.iter_mut() {
        *frame = frame.map(f32::tanh); // soft limit instead of clipping
    }
}

/// Opens the default output. Returns the live stream and its sample rate.
pub fn open() -> Result<(cpal::Stream, i32)> {
    let device = cpal::default_host().default_output_device().context("no audio output device")?;
    let config = device.default_output_config().context("no audio output format")?;
    let channels = usize::from(config.channels());
    let rate = config.sample_rate();
    mixer().output_rate = f64::from(rate);
    let (mut frames, mut music) = (Vec::new(), Vec::new());
    let stream = device.build_output_stream(
        &config.config(),
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            frames.resize(data.len() / channels, [0.0; 2]);
            mix(&mut frames, &mut music);
            for (out, frame) in data.chunks_exact_mut(channels).zip(&frames) {
                out.fill(0.0);
                if channels == 1 {
                    out[0] = (frame[0] + frame[1]) * 0.5;
                } else {
                    out[..2].copy_from_slice(frame);
                }
            }
        },
        |err| eprintln!("audio: {err}"),
        None,
    )?;
    stream.play()?;
    Ok((stream, i32::try_from(rate)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Engine;

    #[test]
    fn low_separation_is_left() {
        let [left, right] = gains(127, 32);
        assert!(left > right);
        let [left, right] = gains(127, 222);
        assert!(left < right);
    }

    fn rms(samples: &[[f32; 2]]) -> f32 {
        (samples.iter().flatten().map(|s| s * s).sum::<f32>() / samples.len() as f32 / 2.0).sqrt()
    }

    /// Plays E1M1 without an audio device and checks that music and effects both come through.
    #[test]
    fn music_and_effects_are_audible() -> Result<()> {
        const RATE: i32 = 44100;
        const TIC: usize = RATE as usize / 35;
        let wad = concat!(env!("CARGO_MANIFEST_DIR"), "/wads/doom1.wad");
        if !std::path::Path::new(wad).is_file() {
            eprintln!("skipped: no {wad}");
            return Ok(());
        }
        mixer().output_rate = f64::from(RATE);
        let config = std::env::temp_dir().join("doom-redux-test");
        std::fs::create_dir_all(&config)?;
        let argv = ["doom-redux", "-iwad", wad, "-warp", "1", "1"].map(str::to_owned);
        let mut engine = Engine::start(&argv, &format!("{}/", config.display()), RATE)?;
        let (mut music, mut out) = (Vec::new(), vec![[0.0; 2]; TIC]);
        let mut play = |engine: &mut Engine, tics: usize| {
            let mut heard = Vec::new();
            let mut effects = false;
            for _ in 0..tics {
                engine.tic(0.0);
                effects |= mixer().voices.iter().any(Option::is_some);
                mix(&mut out, &mut music);
                heard.extend_from_slice(&out);
            }
            (rms(&heard), effects)
        };
        play(&mut engine, 35);
        let (quiet, before) = play(&mut engine, 70);
        engine.key(true, 0x9d, 0);
        let (loud, after) = play(&mut engine, 35);
        println!("music rms {quiet:.4}, with pistol fire {loud:.4}");
        assert!(!before && quiet > 0.005, "music is silent: {quiet}");
        assert!(after && loud > quiet * 1.2 && loud < 0.5, "pistol fire is missing or too loud: {loud}");
        Ok(())
    }
}
