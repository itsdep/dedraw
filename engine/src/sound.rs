//! Music and noises for a film, made from nothing: strings that are really plucked, felt piano, bowed strings, brushes, a room around them.
//! Stereo, 44.1 kHz, times in seconds. Start with `band` (accompaniment from chords) and `tune` (a melody), then add the noises of the picture.
use crate::geom::{hash, lerp, smooth};
use std::f32::consts::PI;

pub const RATE: f32 = 44100.0;
const TAU: f32 = 2.0 * PI;

pub struct Sound {
    /// left and right, dry
    pub wave: [Vec<f32>; 2],
    /// what goes into the room
    room: [Vec<f32>; 2],
    count: i32,
    /// the end runs into the beginning
    pub(crate) ring: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Voice {
    Guitar,
    /// short plucks of a string section: sneaking, running, jokes
    Pizz,
    Bass,
    /// soft, close, with felt on the hammers
    Piano,
    /// an electric piano, warm and round
    Rhodes,
    /// bowed, swells in
    Strings,
    Flute,
    Clarinet,
    MusicBox,
    /// an old game console: a thin square tone
    Chip,
    /// its bass
    ChipBass,
    /// three saws and a filter: neon, night, machines
    Synth,
    /// the deep bass of a lazy beat, falls onto its note
    Sub,
    /// an upright piano that nobody has tuned for years
    Honky,
    Brass,
    /// many people on one "ah"
    Choir,
}
/// How the accompaniment plays. Every chord is one bar of four beats.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Feel {
    /// picked guitar, double bass, brushes: a walk, a good day. 90..115
    Stroll,
    /// plucked strings, running bass, drums: a chase. 130..160
    Chase,
    /// electric piano, lazy drums: rain, night, work. 70..85
    Lofi,
    /// slow piano and bowed strings: tenderness, memory. 60..80
    Calm,
    /// music box over strings: a dream, small things. 70..95
    Dream,
    /// an old game console: games, pixels, small heroes in a hurry. 130..170
    Chip,
    /// saws, a hall drum: neon, night, machines, the eighties. 90..115
    Synth,
    /// deep bass, claps, a hat that stumbles: somebody very cool, or who thinks so. 75..95
    Beat,
    /// a piano out of tune: silent films, silly chases, a bar fight. 150..190
    Saloon,
    /// a hum, a clock, a heart: horror, waiting. 60..85
    Tension,
    /// kettledrums, brass, a choir: battle, a huge entrance. 110..140
    Epic,
}

/// "A4" -> 440, "Bb3", "F#5"
pub fn hz(n: &str) -> f32 {
    440.0 * 2f32.powf((midi(n) - 69) as f32 / 12.0)
}
fn step(b: u8) -> Option<i32> {
    Some(match b {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return None,
    })
}
pub(crate) fn midi(n: &str) -> i32 {
    let b = n.as_bytes();
    let bad = || -> ! { panic!("a note like A4, F#5 or Bb3, not {n}") };
    let Some(base) = b.first().and_then(|b| step(*b)) else { bad() };
    let (shift, rest) = match b.get(1) {
        Some(b'#') => (1, &n[2..]),
        Some(b'b') => (-1, &n[2..]),
        _ => (0, &n[1..]),
    };
    let Ok(oct) = rest.parse::<i32>() else { bad() };
    base + shift + (oct + 1) * 12
}
pub(crate) fn of_midi(m: i32) -> f32 {
    440.0 * 2f32.powf((m - 69) as f32 / 12.0)
}

/// "Em7", "Cmaj7", "D/F#", "Bbadd9": bass and tones as steps from C.
pub(crate) struct Chord {
    bass: i32,
    root: i32,
    tones: Vec<i32>,
}
fn chord(name: &str) -> Chord {
    let (body, low) = name.split_once('/').map_or((name, None), |(a, b)| (a, Some(b)));
    let read = |s: &str| -> (i32, usize) {
        let b = s.as_bytes();
        let Some(r) = b.first().and_then(|b| step(*b)) else { panic!("a chord like G, Em7, Cmaj7 or D/F#, not {name}") };
        match b.get(1) {
            Some(b'#') => (r + 1, 2),
            Some(b'b') => (r - 1, 2),
            _ => (r, 1),
        }
    };
    let (root, n) = read(body);
    let steps: &[i32] = match &body[n..] {
        "" => &[0, 4, 7],
        "m" => &[0, 3, 7],
        "7" => &[0, 4, 7, 10],
        "m7" => &[0, 3, 7, 10],
        "maj7" => &[0, 4, 7, 11],
        "maj9" => &[0, 4, 7, 11, 14],
        "m9" => &[0, 3, 7, 10, 14],
        "9" => &[0, 4, 7, 10, 14],
        "6" => &[0, 4, 7, 9],
        "m6" => &[0, 3, 7, 9],
        "add9" => &[0, 4, 7, 14],
        "sus4" => &[0, 5, 7],
        "sus2" => &[0, 2, 7],
        "7sus4" => &[0, 5, 7, 10],
        "dim" => &[0, 3, 6],
        "dim7" => &[0, 3, 6, 9],
        "m7b5" => &[0, 3, 6, 10],
        "aug" => &[0, 4, 8],
        x => panic!("the chord {name} is not known: after the root comes nothing, m, 7, m7, maj7, maj9, m9, 9, 6, m6, add9, sus4, sus2, 7sus4, dim, dim7, m7b5 or aug, not {x}"),
    };
    Chord { root, bass: low.map_or(root, |l| read(l).0), tones: steps.iter().map(|s| root + s).collect() }
}
impl Chord {
    /// The bass note, not lower than `from`.
    pub(crate) fn low(&self, from: i32) -> i32 {
        from + (self.bass - from).rem_euclid(12)
    }
    pub(crate) fn fifth(&self, from: i32) -> i32 {
        from + (self.tones[2] - from).rem_euclid(12)
    }
    /// `n` tones of the chord upwards from `from`.
    pub(crate) fn up(&self, from: i32, n: usize) -> Vec<i32> {
        (from..from + 48).filter(|m| self.tones.iter().any(|t| (t - m).rem_euclid(12) == 0)).take(n).collect()
    }
    /// Voices close to the last chord, so that the hand hardly moves. The root is left to the bass.
    pub(crate) fn near(&self, last: &[i32], from: i32, n: usize) -> Vec<i32> {
        let tones: Vec<i32> =
            if self.tones.len() > 3 { self.tones.iter().copied().filter(|t| *t != self.root).collect() } else { self.tones.clone() };
        let all: Vec<i32> = (from..from + 26).filter(|m| tones.iter().any(|t| (t - m).rem_euclid(12) == 0)).collect();
        if last.is_empty() {
            return all.into_iter().take(n).collect();
        }
        let sum = |v: &[i32]| -> i32 { v.iter().zip(last).map(|(a, b)| (a - b).abs()).sum() };
        all.windows(n).min_by_key(|w| sum(w)).unwrap_or(&all[..n]).to_vec()
    }
}

/// A resonant filter: low, band and high part of the signal.
#[derive(Default, Clone, Copy)]
pub(crate) struct Tilt {
    a: f32,
    b: f32,
}
impl Tilt {
    pub(crate) fn go(&mut self, x: f32, f: f32, damp: f32) -> [f32; 3] {
        let g = (PI * (f / RATE).min(0.45)).tan();
        let k = damp * 2.0;
        let h = (x - (k + g) * self.a - self.b) / (1.0 + g * (g + k));
        let v = g * h;
        let band = v + self.a;
        self.a = v + band;
        let v = g * band;
        let low = v + self.b;
        self.b = v + low;
        [low, band, h]
    }
}
pub(crate) fn seconds(n: f32) -> usize {
    (n.max(0.0) * RATE) as usize
}
/// A saw at the place `ph` (0..1) that goes on by `d` with every sample, without the sharp corner that would ring.
pub(crate) fn saw(ph: f32, d: f32) -> f32 {
    let corner = match () {
        _ if ph < d => 2.0 * (ph / d) - (ph / d).powi(2) - 1.0,
        _ if ph > 1.0 - d => ((ph - 1.0) / d + 1.0).powi(2),
        _ => 0.0,
    };
    2.0 * ph - 1.0 - corner
}
/// White noise -1..1 that never repeats between notes.
fn white(i: usize, seed: i32) -> f32 {
    hash(i as i32, seed, 3) * 2.0 - 1.0
}

/// One played note: `long` is how long the key or the finger stays down.
pub(crate) fn voice(v: Voice, f: f32, long: f32, vel: f32, seed: i32) -> Vec<f32> {
    match v {
        Voice::Guitar => pluck(f, long, vel, seed, 0.16, 0.62, 3.2, true),
        Voice::Pizz => pluck(f, 0.11_f32.min(long), vel, seed, 0.3, 0.42, 0.55, true),
        Voice::Bass => {
            let mut w = pluck(f, long, vel, seed, 0.28, 0.24, 1.9, false);
            for (i, s) in w.iter_mut().enumerate() {
                let t = i as f32 / RATE;
                let end = 1.0 - smooth(long, long + 0.09, t);
                *s = *s * 0.8 + 0.42 * vel * (TAU * f * t).sin() * (t / 0.012).min(1.0) * (-t * 1.5).exp() * end;
            }
            w
        }
        Voice::Piano => {
            let n = seconds((long + 0.5).min(7.0));
            let mut o = vec![0f32; n];
            let stiff = 0.0002 * (f / 220.0).powf(1.2);
            for h in 1..=14 {
                let k = h as f32;
                let g = f * k * (1.0 + stiff * k * k).sqrt();
                if g > 9000.0 {
                    break;
                }
                // felt: soft notes have few overtones; the hammer does not hit where the 8th has its knot
                let a = k.powf(-lerp(2.3, 1.45, vel)) * (0.25 + 0.75 * (k * PI / 8.3).sin().abs());
                let fade = (0.55 + 0.8 * (f / 262.0).sqrt()) * (1.0 + 0.32 * (k - 1.0));
                for s in [-1.0, 1.0f32] {
                    let g = g * (1.0 + s * 0.00035);
                    let ph = hash(h, seed, 8) * 0.6;
                    for (i, x) in o.iter_mut().enumerate() {
                        let t = i as f32 / RATE;
                        // quick at first, then the long ring
                        let e = 0.72 * (-t * fade * 2.6).exp() + 0.28 * (-t * fade * 0.55).exp();
                        *x += a * e * (TAU * g * t + ph).sin();
                    }
                }
            }
            let mut thump = Tilt::default();
            for (i, x) in o.iter_mut().enumerate() {
                let t = i as f32 / RATE;
                let knock = thump.go(white(i, seed), 420.0, 0.5)[1] * (-t * 70.0).exp() * 1.1;
                *x = (*x * 0.36 * (t / 0.004).min(1.0) + knock * 0.5) * vel * (1.0 - smooth(long, long + 0.35, t));
            }
            o
        }
        Voice::Rhodes => (0..seconds(long + 0.4))
            .map(|i| {
                let t = i as f32 / RATE;
                let w = TAU * f * t;
                // a tine struck by a hammer: a short bell on top of a round tone
                let tine = (w * 14.0).sin() * (-t * 16.0).exp() * 0.32 * vel;
                let bark = (-t * 2.4).exp() * (0.35 + 1.1 * vel) + 0.12;
                let body = (w + bark * (w + tine).sin()).sin();
                (body * 0.62 + (w * 1.002).sin() * 0.3) * vel * (t / 0.003).min(1.0) * (-t * 0.85).exp() * (1.0 - smooth(long, long + 0.25, t))
            })
            .collect(),
        Voice::Strings => {
            let n = seconds(long + 0.7);
            let mut o = vec![0f32; n];
            for p in 0..6 {
                let r = |k: i32| hash(p, seed, k) - 0.5;
                let (cents, rate, start) = (r(1) * 13.0, 5.1 + r(2) * 1.2, r(3).abs() * 0.05);
                let mut ph = hash(p, seed, 4);
                for (i, x) in o.iter_mut().enumerate() {
                    let t = i as f32 / RATE;
                    let vib = 0.0032 * smooth(0.25, 0.9, t) * (TAU * rate * t + p as f32).sin();
                    let d = f * 2f32.powf(cents / 1200.0) * (1.0 + vib) / RATE;
                    ph = (ph + d).fract();
                    // a saw without the hiss of its corner
                    let mut s = 2.0 * ph - 1.0;
                    if ph < d {
                        let z = ph / d;
                        s -= z + z - z * z - 1.0;
                    } else if ph > 1.0 - d {
                        let z = (ph - 1.0) / d;
                        s -= z * z + z + z + 1.0;
                    }
                    *x += s * smooth(start, start + 0.32, t);
                }
            }
            let (mut a, mut b, mut c) = (Tilt::default(), Tilt::default(), Tilt::default());
            for (i, x) in o.iter_mut().enumerate() {
                let t = i as f32 / RATE;
                let open = lerp(900.0, 2300.0, vel) * lerp(0.6, 1.0, smooth(0.0, 0.8, t));
                let v = a.go(*x * 0.17 + white(i, seed) * 0.012, open, 0.8)[0];
                let v = b.go(v, open * 1.7, 0.7)[0];
                let wood = c.go(v, 480.0, 0.35)[1];
                *x = (v + wood * 0.35) * vel * (1.0 - smooth(long, long + 0.6, t));
            }
            o
        }
        Voice::Flute | Voice::Clarinet => {
            let reed = v == Voice::Clarinet;
            let mut air = Tilt::default();
            let mut ph = 0.0f32;
            (0..seconds(long + 0.16))
                .map(|i| {
                    let t = i as f32 / RATE;
                    let vib = smooth(0.18, 0.6, t) * (TAU * 5.0 * t).sin();
                    let scoop = -0.018 * (-t * 38.0).exp();
                    ph += TAU * f * (1.0 + scoop + vib * if reed { 0.0015 } else { 0.0045 }) / RATE;
                    let breath = air.go(white(i, seed), (f * 2.0).min(6000.0), 0.25)[1];
                    let body = if reed {
                        ph.sin()
                            + 0.38 * vel * (3.0 * ph).sin()
                            + 0.17 * vel * (5.0 * ph).sin()
                            + 0.06 * (2.0 * ph).sin()
                            + 0.05 * vel * (7.0 * ph).sin()
                    } else {
                        ph.sin() + (0.28 + 0.1 * vib) * vel * (2.0 * ph).sin() + 0.1 * vel * (3.0 * ph).sin() + 0.03 * (4.0 * ph).sin()
                    };
                    let e = smooth(0.0, 0.055, t) * (1.0 - smooth(long - 0.03, long + 0.14, t)) * (1.0 + 0.1 * vib);
                    (body * 0.4 + breath * (0.1 + 0.5 * (-t * 30.0).exp()) * if reed { 0.25 } else { 0.8 }) * e * vel
                })
                .collect()
        }
        Voice::MusicBox => (0..seconds(2.6))
            .map(|i| {
                let t = i as f32 / RATE;
                let w = TAU * f * t;
                let k = (f / 520.0).sqrt();
                (0.55 * w.sin() * (-t * 2.0 * k).exp()
                    + 0.2 * (w * 2.005).sin() * (-t * 3.2 * k).exp()
                    + 0.16 * (w * 5.42).sin() * (-t * 9.0).exp()
                    + 0.05 * (w * 9.1).sin() * (-t * 24.0).exp()
                    + white(i, seed) * 0.05 * (-t * 420.0).exp())
                    * vel
                    * (t / 0.0015).min(1.0)
            })
            .collect(),
        _ => crate::bands::synth(v, f, long, vel, seed),
    }
}

/// A string: a burst of noise runs round and round and loses its brightness on the way (Karplus and Strong).
/// `at` where it is plucked, `bright` 0..1, `ring` seconds, `body` the wooden box behind it.
fn pluck(f: f32, long: f32, vel: f32, seed: i32, at: f32, bright: f32, ring: f32, body: bool) -> Vec<f32> {
    let n = seconds(long + 0.35);
    // the string filter delays by about half a sample, the rest is tuned by an all-pass
    let mix = ((0.42 + 0.2 * (1.0 - bright)) * (196.0 / f).sqrt()).clamp(0.14, 0.6);
    let full = RATE / f - mix;
    let len = (full - 0.3).floor().max(2.0) as usize;
    let part = full - len as f32;
    let tune = (1.0 - part) / (1.0 + part);
    let soft = lerp(0.12, 0.85, bright * (0.55 + 0.45 * vel));
    let mut burst: Vec<f32> = vec![0.0; len];
    let mut y = 0.0;
    for _ in 0..2 {
        for (i, b) in burst.iter_mut().enumerate() {
            y += (white(i, seed) - y) * soft;
            *b = y;
        }
    }
    let mean = burst.iter().sum::<f32>() / len as f32;
    let pick = ((len as f32 * at) as usize).max(1);
    let mut line: Vec<f32> = (0..len).map(|i| (burst[i] - mean) - 0.85 * (burst[(i + len - pick) % len] - mean)).collect();
    let top = line.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
    line.iter_mut().for_each(|v| *v /= top);
    let ring = ring * (196.0 / f).powf(0.45);
    let keep = 10f32.powf(-3.0 / (ring * f));
    let stop = 10f32.powf(-3.0 / (0.13 * f));
    let (mut i, mut old, mut ap_x, mut ap_y) = (0, 0.0f32, 0.0f32, 0.0f32);
    let mut wood = [Tilt::default(); 3];
    let mut air = 0.0f32;
    (0..n)
        .map(|k| {
            let t = k as f32 / RATE;
            let x = line[i];
            let k = if t < long { keep } else { stop };
            let v = (x * (1.0 - mix) + old * mix) * k;
            old = x;
            let z = tune * v + ap_x - tune * ap_y;
            ap_x = v;
            ap_y = z;
            line[i] = z;
            i = (i + 1) % len;
            let mut o = x * vel;
            if body {
                let b: f32 = [(104.0, 0.12, 0.55), (212.0, 0.1, 0.5), (430.0, 0.16, 0.25)]
                    .iter()
                    .zip(&mut wood)
                    .map(|((f, d, g), w)| w.go(o, *f, *d)[1] * g)
                    .sum();
                air += (o - air) * 0.62;
                o = air * 0.72 + b * 0.8;
            }
            o * (t / 0.0012).min(1.0) * 0.8
        })
        .collect()
}

impl Sound {
    pub fn new(seconds: f32) -> Sound {
        let n = (seconds * RATE) as usize;
        Sound { wave: [vec![0.0; n], vec![0.0; n]], room: [vec![0.0; n], vec![0.0; n]], count: 0, ring: false }
    }
    /// For a film that runs in a circle: what still rings at its end is heard at its beginning, and nothing fades out.
    pub fn around(seconds: f32) -> Sound {
        Sound { ring: true, ..Sound::new(seconds) }
    }
    /// Another sound laid into this one, `gain` times as loud. So a film can keep its music, its drums and its noises apart, each in a `Sound` of
    /// its own, look at their `level()` and set each as a whole: `s.lay(&noises, 0.7)`. Half as loud is `0.5`, that is 6 dB less.
    pub fn lay(&mut self, other: &Sound, gain: f32) {
        self.count += other.count;
        for (mine, more) in [(&mut self.wave, &other.wave), (&mut self.room, &other.room)] {
            for (m, o) in mine.iter_mut().zip(more) {
                m.iter_mut().zip(o).for_each(|(m, o)| *m += o * gain);
            }
        }
    }
    /// Everything that is there so far, louder or quieter at every moment.
    pub(crate) fn quiet(&mut self, level: impl Fn(f32) -> f32) {
        for side in self.wave.iter_mut().chain(&mut self.room) {
            for (i, v) in side.iter_mut().enumerate() {
                *v *= level(i as f32 / RATE);
            }
        }
    }
    /// Mix in a sound. `pan` -1 left .. 1 right, `room` how much of it comes back from the walls.
    pub(crate) fn put(&mut self, at: f32, w: &[f32], gain: f32, pan: f32, room: f32) {
        self.count += 1;
        // what began before the film is heard from its middle on; the few milliseconds by which a hand is early do not count
        let early = at < -0.05;
        let w = if early && !self.ring { w.get(seconds(-at)..).unwrap_or(&[]) } else { w };
        let n = self.wave[0].len();
        let s = if early && self.ring { seconds(at.rem_euclid((n as f32 / RATE).max(1e-3))) } else { seconds(at) };
        let a = (pan.clamp(-1.0, 1.0) + 1.0) * PI / 4.0;
        // one of them would go round in the room for ever and silence everything after it
        if n == 0 || !(gain * room * a).is_finite() || w.iter().any(|v| !v.is_finite()) {
            if n > 0 {
                eprintln!("warning: the sound at {at:.2} s has samples that are not a number (NaN or infinite), it is left out");
            }
            return;
        }
        for (z, g) in [(0, a.cos()), (1, a.sin())] {
            for (i, v) in w.iter().enumerate() {
                let k = if self.ring { (s + i) % n } else { s + i };
                let Some(d) = self.wave[z].get_mut(k) else { break };
                *d += v * gain * g * 1.2;
                self.room[z][k] += v * gain * room;
            }
        }
    }
    /// A noise of your own: `f(t)` for `dur` seconds.
    pub fn make(&mut self, at: f32, dur: f32, pan: f32, room: f32, mut f: impl FnMut(f32, usize) -> f32) {
        let w: Vec<f32> = (0..seconds(dur)).map(|i| f(i as f32 / RATE, i)).collect();
        self.put(at, &w, 1.0, pan, room);
    }
    /// One note of an instrument: `long` seconds, `vel` 0..1 how hard.
    pub fn play(&mut self, v: Voice, at: f32, note: &str, long: f32, vel: f32, pan: f32) {
        self.sing(v, at, midi(note), long, vel, pan);
    }
    pub(crate) fn sing(&mut self, v: Voice, at: f32, m: i32, long: f32, vel: f32, pan: f32) {
        let seed = self.count;
        let w = voice(v, of_midi(m), long, vel, seed);
        let (gain, room) = match v {
            Voice::Guitar => (0.46, 0.26),
            Voice::Pizz => (0.66, 0.4),
            Voice::Bass => (0.29, 0.05),
            Voice::Piano => (0.4, 0.26),
            Voice::Rhodes => (0.26, 0.22),
            Voice::Strings => (0.34, 0.45),
            Voice::Flute => (0.3, 0.4),
            Voice::Clarinet => (0.3, 0.34),
            Voice::MusicBox => (0.24, 0.45),
            Voice::Chip => (0.3, 0.06),
            Voice::ChipBass => (0.34, 0.02),
            Voice::Synth => (0.42, 0.2),
            Voice::Sub => (0.42, 0.02),
            Voice::Honky => (0.36, 0.2),
            Voice::Brass => (0.42, 0.45),
            Voice::Choir => (0.5, 0.6),
        };
        self.put(at, &w, gain, pan, room);
    }

    /// A melody: notes with their length in beats, `-` is a rest. `"B4:1 D5:.5 E5:.5 -:1 G5:2"`. Returns the second when it ends.
    pub fn tune(&mut self, v: Voice, at: f32, bpm: f32, notes: &str, vel: f32) -> f32 {
        let beat = 60.0 / bpm;
        let mut t = 0.0f32;
        for (i, w) in notes.split_whitespace().filter(|w| *w != "|").enumerate() {
            let (n, l) = w.split_once(':').unwrap_or((w, "1"));
            let l: f32 = l.parse().ok().filter(|l: &f32| l.is_finite() && *l >= 0.0).unwrap_or_else(|| panic!("a note like A4:1 or A4:.5, not {w}"));
            if n != "-" {
                // nobody plays like a clock: strong beats a little louder, every note a little off
                let strong = if (t % 2.0).abs() < 0.01 {
                    1.06
                } else if (t % 1.0).abs() < 0.01 {
                    0.98
                } else {
                    0.86
                };
                let vary = 1.0 + (hash(i as i32, 5, 5) - 0.5) * 0.14;
                let off = (hash(i as i32, 6, 6) - 0.5) * 0.014;
                let hold = match v {
                    Voice::Piano | Voice::Guitar | Voice::Rhodes | Voice::Honky => l * beat * 1.15 + 0.12,
                    Voice::Strings | Voice::Choir => l * beat,
                    _ => l * beat * 0.92,
                };
                self.sing(v, at + t * beat + off, midi(n), hold, (vel * strong * vary).min(1.0), 0.06);
            }
            t += l;
        }
        at + t * beat
    }

    /// The whole accompaniment: one chord a bar, `"G D/F# Em7 Cmaj7"`. Two chords in one bar: `"G C+D G"`. A bar cut short to two beats, when
    /// the picture does not wait: `"Em C D:2"`. Returns the second when it ends.
    pub fn band(&mut self, feel: Feel, at: f32, bpm: f32, chords: &str, vel: f32) -> f32 {
        let beat = 60.0 / bpm;
        let mut last: Vec<i32> = vec![];
        let bars: Vec<(&str, f32)> = chords
            .split_whitespace()
            .filter(|w| *w != "|")
            .map(|w| match w.split_once(':') {
                None => (w, 4.0),
                Some((c, l)) => (c, l.parse().ok().filter(|l| *l > 0.0 && *l <= 4.0).unwrap_or_else(|| panic!("a bar like G or D7:2, not {w}"))),
            })
            .collect();
        let way = crate::bands::way(chords, bpm);
        let mut t0 = at;
        for (n, (bar, beats)) in bars.iter().enumerate() {
            let beats = *beats;
            if *bar == "-" {
                t0 += beats * beat;
                continue;
            }
            let parts: Vec<Chord> = bar.split('+').map(chord).collect();
            let of = |b: f32| &parts[((b / beats * parts.len() as f32) as usize).min(parts.len() - 1)];
            // what the bar still has room for
            let fits = |b: f32| b < beats - 0.01;
            let seed = (n * 31) as i32;
            // every eighth has its own weight and its own small mistake
            let hum = |k: i32| 1.0 + (hash(seed, k, 11) - 0.5) * 0.22;
            let off = |k: i32| (hash(seed, k, 12) - 0.5) * 0.012;
            match feel {
                Feel::Stroll => {
                    let swing = |b: f32| if (b % 1.0) > 0.4 { b + 0.07 } else { b };
                    for (i, s) in
                        [(0.0, 0), (0.5, 3), (1.0, 2), (1.5, 4), (2.0, 1), (2.5, 3), (3.0, 2), (3.5, 5)].iter().enumerate().filter(|(_, s)| fits(s.0))
                    {
                        let c = of(s.0);
                        let v = c.up(52, 5);
                        let m = match s.1 {
                            0 => c.low(43),
                            1 => c.fifth(45),
                            k => v[k - 1],
                        };
                        let loud = if s.1 < 2 { 0.62 } else { 0.5 } * hum(i as i32);
                        self.sing(Voice::Guitar, t0 + swing(s.0) * beat + off(i as i32), m, beat * 1.9, vel * loud, -0.28);
                    }
                    for (b, k) in [(0.0, 0), (2.0, 1)].into_iter().filter(|b| fits(b.0)) {
                        let c = of(b);
                        let m = if k == 0 { c.low(31) } else { c.fifth(31) };
                        self.sing(Voice::Bass, t0 + b * beat + off(20 + k), m, beat * 1.6, vel * 0.8 * hum(20 + k), 0.0);
                    }
                    if fits(3.5) {
                        self.sing(Voice::Bass, t0 + swing(3.5) * beat, of(3.5).low(31) + 2 * (n as i32 % 2), beat * 0.4, vel * 0.4, 0.0);
                    }
                    for i in (0..8).filter(|i| fits(*i as f32 * 0.5)) {
                        self.shaker(t0 + swing(i as f32 * 0.5) * beat + off(30 + i), vel * if i % 2 == 0 { 0.4 } else { 0.62 } * hum(30 + i));
                    }
                    self.kick(t0, vel * 0.55);
                    self.brush_drum(t0 + beat, vel * 0.5 * hum(41));
                    if fits(3.0) {
                        self.kick(t0 + 2.0 * beat, vel * 0.42);
                        self.brush_drum(t0 + 3.0 * beat, vel * 0.56 * hum(42));
                    }
                }
                Feel::Chase => {
                    for i in (0..8).filter(|i| fits(*i as f32 * 0.5)) {
                        let b = i as f32 * 0.5;
                        let c = of(b);
                        let v = c.up(60, 6);
                        let k = [0, 2, 4, 3, 1, 3, 5, 2][i as usize];
                        let v2 = v[k.min(v.len() - 1)];
                        self.sing(Voice::Pizz, t0 + b * beat + off(i), v2, 0.2, vel * if i % 2 == 0 { 0.72 } else { 0.5 } * hum(i), 0.3);
                        if i % 2 == 1 {
                            for m in &c.up(55, 3) {
                                self.sing(Voice::Guitar, t0 + b * beat + off(50 + i), *m, 0.09, vel * 0.42, -0.35);
                            }
                        }
                        self.shaker(t0 + b * beat, vel * 0.5 * hum(60 + i));
                        self.shaker(t0 + (b + 0.25) * beat, vel * 0.26);
                    }
                    let next = bars.get(n + 1).filter(|b| b.0 != "-").map(|b| chord(b.0.split('+').next().unwrap()).low(31));
                    for b in (0..4).filter(|b| fits(*b as f32)) {
                        let c = of(b as f32);
                        let (lo, up) = (c.low(31), c.up(c.low(31), 4));
                        let m = match b {
                            0 => lo,
                            1 => up[1],
                            2 => up[2],
                            _ => next.map_or(lo, |x| if x > lo { x - 2 } else { x + 2 }),
                        };
                        self.sing(Voice::Bass, t0 + b as f32 * beat + off(70 + b), m, beat * 0.78, vel * 0.85, 0.0);
                        self.kick(t0 + b as f32 * beat, vel * 0.6);
                        self.brush_drum(t0 + (b as f32 + 0.5) * beat, vel * 0.56 * hum(75 + b));
                    }
                }
                Feel::Lofi => {
                    let c = of(0.0);
                    let hand = c.near(&last, 55, 4.min(c.tones.len().max(3)));
                    for (b, l, g) in [(0.0, 2.3, 0.5), (2.56, 1.3, 0.38)].into_iter().filter(|b| fits(b.0)) {
                        let c = of(b);
                        let v = if parts.len() > 1 { c.near(&hand, 55, 3) } else { hand.clone() };
                        for (i, m) in v.iter().enumerate() {
                            self.sing(
                                Voice::Rhodes,
                                t0 + b * beat + i as f32 * 0.013 + off(i as i32),
                                *m,
                                l * beat,
                                vel * g * hum(i as i32),
                                lerp(-0.3, 0.3, i as f32 / 3.0),
                            );
                        }
                    }
                    last = hand;
                    self.sing(Voice::Bass, t0, c.low(31), beat * 1.5, vel * 0.8, 0.0);
                    if fits(2.56) {
                        self.sing(Voice::Bass, t0 + 2.56 * beat, of(2.5).low(31), beat * 0.9, vel * 0.62, 0.0);
                        self.kick(t0 + 2.56 * beat, vel * 0.62);
                    }
                    if n % 2 == 1 && fits(3.58) {
                        self.sing(Voice::Bass, t0 + 3.58 * beat, of(3.5).fifth(31), beat * 0.35, vel * 0.45, 0.0);
                    }
                    self.kick(t0, vel * 0.8);
                    if n % 2 == 1 && fits(1.58) {
                        self.kick(t0 + 1.58 * beat, vel * 0.4);
                    }
                    for b in [1.0, 3.0].into_iter().filter(|b| fits(*b)) {
                        // the snare is late, that is the whole secret
                        self.snare(t0 + b * beat + 0.018, vel * 0.55);
                    }
                    for i in (0..8).filter(|i| fits(*i as f32 * 0.5)) {
                        let b = i as f32 * 0.5 + if i % 2 == 1 { 0.08 } else { 0.0 };
                        self.hat(t0 + b * beat + off(i), vel * if i % 2 == 0 { 0.34 } else { 0.22 } * hum(i));
                    }
                }
                Feel::Calm => {
                    let c = of(0.0);
                    let v = c.up(55, 5);
                    self.sing(Voice::Piano, t0, c.low(36), beat * 4.0, vel * 0.5, -0.15);
                    for (i, k) in [0, 2, 1, 3, 2, 4, 3].iter().enumerate().filter(|(i, _)| fits((i + 1) as f32 * 0.5)) {
                        let c = of((i + 1) as f32 * 0.5);
                        let v = if parts.len() > 1 { c.up(55, 5) } else { v.clone() };
                        self.sing(
                            Voice::Piano,
                            t0 + (i + 1) as f32 * 0.5 * beat + off(i as i32),
                            v[*k],
                            beat * (3.5 - i as f32 * 0.4),
                            vel * 0.36 * hum(i as i32),
                            0.12,
                        );
                    }
                    self.bowed(&parts, t0, beats * beat, vel * 0.34, &mut last);
                }
                Feel::Dream => {
                    for (i, k) in [0, 2, 4, 1, 3, 2, 4, 3].iter().enumerate().filter(|(i, _)| fits(*i as f32 * 0.5)) {
                        let c = of(i as f32 * 0.5);
                        self.sing(
                            Voice::MusicBox,
                            t0 + i as f32 * 0.5 * beat + off(i as i32),
                            c.up(72, 5)[*k],
                            1.0,
                            vel * 0.5 * hum(i as i32),
                            0.25 * if i % 2 == 0 { 1.0 } else { -1.0 },
                        );
                    }
                    self.sing(Voice::Bass, t0, of(0.0).low(31), beat * 3.6, vel * 0.42, 0.0);
                    self.bowed(&parts, t0, beats * beat, vel * 0.42, &mut last);
                }
                _ => {
                    let next = bars.get(n + 1).filter(|b| b.0 != "-").map(|b| chord(b.0.split('+').next().unwrap()).low(31));
                    self.bar(feel, &crate::bands::Bar { t0, beat, beats, parts: &parts, n, way, next, vel }, &mut last);
                }
            }
            t0 += beats * beat;
        }
        t0
    }
    /// Held strings that go over from chord to chord.
    fn bowed(&mut self, parts: &[Chord], t0: f32, bar: f32, vel: f32, last: &mut Vec<i32>) {
        let long = bar / parts.len() as f32;
        for (i, c) in parts.iter().enumerate() {
            let v = c.near(last, 55, 3);
            for (k, m) in v.iter().enumerate() {
                self.sing(Voice::Strings, (t0 + i as f32 * long - 0.08).max(0.0), *m, long + 0.1, vel, [-0.5, 0.1, 0.5][k]);
            }
            self.sing(Voice::Strings, (t0 + i as f32 * long - 0.08).max(0.0), c.low(43), long + 0.1, vel * 0.9, 0.3);
            *last = v;
        }
    }
    /// Held strings for `dur` seconds, notes by name: under a scene, or as a swell before something happens.
    pub fn swell(&mut self, at: f32, dur: f32, notes: &str, vel: f32) {
        for (i, n) in notes.split_whitespace().enumerate() {
            self.play(Voice::Strings, at, n, dur, vel, [-0.4, 0.4, -0.1, 0.2][i % 4]);
        }
    }

    // ---- drums ----
    pub fn kick(&mut self, at: f32, vel: f32) {
        self.make(at, 0.34, 0.0, 0.05, |t, i| {
            let ph = TAU * (47.0 * t + 62.0 / 34.0 * (1.0 - (-t * 34.0).exp()));
            (ph.sin() * (-t * 11.0).exp() + white(i, 5) * 0.12 * (-t * 260.0).exp()) * vel * 0.44
        });
    }
    pub fn snare(&mut self, at: f32, vel: f32) {
        let seed = self.count;
        let (mut f, mut g) = (Tilt::default(), Tilt::default());
        self.make(at, 0.3, 0.05, 0.22, |t, i| {
            let n = f.go(white(i, seed), 2600.0, 0.6);
            let n = g.go(n[1] + n[2] * 0.25, 7000.0, 0.7)[0];
            (n * (-t * 21.0).exp() * 0.62 + (TAU * 188.0 * t).sin() * (-t * 30.0).exp() * 0.42) * vel * 0.6 * (t / 0.001).min(1.0)
        });
    }
    /// Wire brushes: a tap and a short sweep.
    pub fn brush_drum(&mut self, at: f32, vel: f32) {
        let seed = self.count;
        let mut f = Tilt::default();
        self.make(at, 0.32, 0.12, 0.2, |t, i| {
            let n = f.go(white(i, seed), 3300.0, 0.75)[1];
            let e = (t / 0.004).min(1.0) * (0.75 * (-t * 32.0).exp() + 0.3 * (-((t - 0.09) / 0.055).powi(2)).exp());
            (n * e + (TAU * 205.0 * t).sin() * (-t * 42.0).exp() * 0.12) * vel * 0.62
        });
    }
    pub fn shaker(&mut self, at: f32, vel: f32) {
        let seed = self.count;
        let mut f = Tilt::default();
        self.make(at, 0.12, -0.3, 0.1, |t, i| {
            f.go(white(i, seed), 6800.0, 0.5)[2] * smooth(0.0, 0.022, t) * (-(t - 0.022).max(0.0) * 46.0).exp() * vel * 0.075
        });
    }
    pub fn hat(&mut self, at: f32, vel: f32) {
        let seed = self.count;
        let mut f = Tilt::default();
        self.make(at, 0.09, 0.25, 0.06, |t, i| f.go(white(i, seed), 7600.0, 0.4)[2] * (t / 0.0008).min(1.0) * (-t * 62.0).exp() * vel * 0.17);
    }

    // ---- noises of the picture ----
    /// Noise through a filter: `from` and `to` are its pitch in Hz at the start and the end, `shape` 0 swells in and out, 1 starts at once and dies.
    pub fn whoosh(&mut self, at: f32, dur: f32, from: f32, to: f32, gain: f32, pan: [f32; 2]) {
        let seed = self.count;
        for (z, side) in [(0, -1.0f32), (1, 1.0)] {
            let mut f = Tilt::default();
            let w: Vec<f32> = (0..seconds(dur))
                .map(|i| {
                    let u = i as f32 / (dur * RATE);
                    let here = 1.0 - (lerp(pan[0], pan[1], u) - side).abs() * 0.4;
                    f.go(white(i, seed + z), from * (to / from).powf(u), 0.28)[1] * (u * PI).sin().powf(1.6) * here * gain
                })
                .collect();
            self.put(at, &w, 1.0, side, 0.25);
        }
    }
    /// Wind that comes and goes, for a whole scene.
    pub fn wind(&mut self, at: f32, dur: f32, gain: f32) {
        let seed = self.count;
        for (z, side) in [(0, -1.0f32), (1, 1.0)] {
            let mut f = Tilt::default();
            let mut low = 0.0;
            let w: Vec<f32> = (0..seconds(dur))
                .map(|i| {
                    let t = i as f32 / RATE;
                    let g = crate::geom::fbm(t * 0.55, z as f32 * 3.0, seed);
                    low += (white(i, seed + z) - low) * 0.18;
                    f.go(low, 260.0 + 900.0 * g * g, 0.3)[1] * (0.25 + 1.5 * g * g) * smooth(0.0, 0.8, t) * smooth(0.0, 0.8, dur - t) * gain
                })
                .collect();
            self.put(at, &w, 1.0, side, 0.1);
        }
    }
    pub fn rain(&mut self, at: f32, dur: f32, gain: f32) {
        let seed = self.count;
        for (z, side) in [(0, -1.0f32), (1, 1.0)] {
            let (mut f, mut g) = (Tilt::default(), Tilt::default());
            let mut drop = 0.0f32;
            let w: Vec<f32> = (0..seconds(dur))
                .map(|i| {
                    let t = i as f32 / RATE;
                    let n = f.go(white(i, seed + z), 2100.0, 0.9)[1];
                    // single drops close by
                    if hash(i as i32, seed + z, 21) > 0.99955 {
                        drop = 0.4 + 0.6 * hash(i as i32, seed, 22);
                    }
                    drop *= 0.9965;
                    let d = g.go(white(i, seed + 7 + z) * drop, 3600.0, 0.25)[1];
                    (n * 0.2 + d * 0.42) * smooth(0.0, 0.5, t) * smooth(0.0, 0.7, dur - t) * gain
                })
                .collect();
            self.put(at, &w, 1.0, side, 0.12);
        }
    }
    /// Steady noise that lets low sounds pass: steam, frying, a crowd far away. `bright` 0..1.
    pub fn hiss(&mut self, at: f32, dur: f32, bright: f32, gain: f32, seed: i32) {
        let mut f = Tilt::default();
        self.make(at, dur, 0.0, 0.1, |t, i| {
            f.go(white(i, seed), 200.0 * 45f32.powf(bright), 0.8)[0] * (t / 0.05).min(1.0) * ((dur - t) / 0.05).clamp(0.0, 1.0) * gain
        });
    }
    /// A step: heel and sole. `hard` 0 grass .. 1 stone.
    pub fn foot(&mut self, at: f32, hard: f32, gain: f32, pan: f32) {
        let seed = self.count;
        let (mut f, mut g) = (Tilt::default(), Tilt::default());
        let tone = 1.0 + (hash(seed, 2, 2) - 0.5) * 0.25;
        self.make(at, 0.2, pan, 0.14, |t, i| {
            let n = white(i, seed);
            let heel = f.go(n, 210.0 * tone, 0.4)[1] * (-t * 48.0).exp() * 1.3;
            let sole = g.go(n, lerp(900.0, 2700.0, hard) * tone, 0.6)[1] * (-((t - 0.045) / 0.022).powi(2)).exp() * 0.42;
            (heel + sole) * (t / 0.002).min(1.0) * gain
        });
    }
    /// Paper or dry leaves, moved for `dur` seconds.
    pub fn rustle(&mut self, at: f32, dur: f32, gain: f32, pan: f32) {
        let seed = self.count;
        let mut f = Tilt::default();
        let mut e = 0.0f32;
        self.make(at, dur, pan, 0.12, |t, i| {
            // many small cracks, not one long hiss
            let busy = noise1(t * 14.0, seed);
            if hash(i as i32, seed, 31) > 0.9988 - 0.002 * busy {
                e = 0.3 + 0.7 * hash(i as i32, seed, 32);
            }
            e *= 0.993;
            f.go(white(i, seed) * e, 4200.0, 0.6)[1] * smooth(0.0, 0.03, t) * smooth(0.0, 0.08, dur - t) * gain * 1.4
        });
    }
    /// A flat hit: a hand, a sheet of paper in the face, a book.
    pub fn slap(&mut self, at: f32, gain: f32, pan: f32) {
        let seed = self.count;
        let (mut f, mut g) = (Tilt::default(), Tilt::default());
        self.make(at, 0.24, pan, 0.3, |t, i| {
            let n = white(i, seed);
            (f.go(n, 1500.0, 0.7)[1] * (-t * 60.0).exp() + g.go(n, 330.0, 0.5)[1] * (-t * 34.0).exp() * 0.8) * (t / 0.0008).min(1.0) * gain
        });
    }
    /// A pop or a drop: the pitch runs from one to the other.
    pub fn drop(&mut self, at: f32, from: f32, to: f32, dur: f32, gain: f32) {
        self.make(at, dur, 0.0, 0.25, |t, _| {
            let u = t / dur;
            (TAU * (from * t + (to - from) * t * u * 0.5)).sin() * (1.0 - u).powi(2) * (t / 0.002).min(1.0) * gain
        });
    }
    /// Wood, a bowl on the counter.
    pub fn knock(&mut self, at: f32, pitch: f32, gain: f32) {
        let seed = self.count;
        let mut f = Tilt::default();
        self.make(at, 0.25, 0.0, 0.22, |t, i| {
            ((TAU * pitch * t).sin() * (-t * 44.0).exp()
                + (TAU * pitch * 2.71 * t).sin() * 0.4 * (-t * 70.0).exp()
                + f.go(white(i, seed), pitch * 5.0, 0.6)[1] * (-t * 130.0).exp())
                * gain
        });
    }

    /// Iron that is struck: a bell, a pan, a dropped coin, a barbell. `hz` its lowest tone (240 a heavy plate, 2400 a coin), `long` how long it rings.
    pub fn clang(&mut self, at: f32, hz: f32, long: f32, gain: f32, pan: f32) {
        let seed = self.count;
        // partials that do not fit together
        let parts = [(1.0, 1.0), (1.51, 0.7), (2.76, 0.8), (3.9, 0.45), (5.4, 0.5), (8.9, 0.28)];
        self.make(at, long * 1.6, pan, 0.3, |t, i| {
            let ring: f32 = parts
                .iter()
                .enumerate()
                .map(|(i, (r, g))| {
                    let f = hz * r * (1.0 + 0.012 * (hash(i as i32, hz as i32, 3) - 0.5));
                    if f < 0.45 * RATE { (TAU * f * t).sin() * g * (-t * (3.4 + 1.87 * i as f32) / long).exp() } else { 0.0 }
                })
                .sum();
            (ring * 0.34 + white(i, seed) * (-t * 420.0).exp() * 0.5) * (t / 0.0006).min(1.0) * gain
        });
    }
    /// Something heavy comes down on a hard floor. `iron` 0 a sack or a wardrobe, 1 a barbell or a safe.
    pub fn crash(&mut self, at: f32, iron: f32, gain: f32, pan: f32) {
        self.drop(at, 150.0, 48.0, 0.34, 0.42 * gain);
        self.kick(at, 0.5 * gain);
        self.slap(at, 0.6 * gain, pan);
        let seed = self.count;
        let mut low = 0.0f32;
        self.make(at, 0.8, pan, 0.3, |t, i| {
            low += (white(i, seed) - low) * 0.22;
            low * (-t * 7.0).exp() * 0.5 * gain
        });
        if iron > 0.0 {
            for (late, hz, long, g, side) in [(0.0, 236.0, 0.5, 0.42, -0.35), (0.021, 311.0, 0.42, 0.34, 0.35), (0.06, 742.0, 0.24, 0.16, 0.1)] {
                self.clang(at + late, hz, long, g * gain * iron, (pan + side).clamp(-1.0, 1.0));
            }
        }
    }
    /// The whistle of a coach or a referee, with a pea in it. `hz` about 2800.
    pub fn whistle(&mut self, at: f32, long: f32, hz: f32, gain: f32, pan: f32) {
        let seed = self.count;
        let mut ph = 0.0f32;
        self.make(at, long, pan, 0.3, |t, i| {
            let pea = (TAU * 31.0 * t).sin();
            ph = (ph + hz * (1.0 + 0.05 * pea - 0.05 * (-t * 40.0).exp()) / RATE).fract();
            let z = TAU * ph;
            let e = smooth(0.0, 0.02, t) * smooth(0.0, 0.08, long - t);
            (z.sin() + 0.22 * (2.0 * z).sin() + 0.1 * white(i, seed)) * (0.68 + 0.32 * pea) * e * gain * 0.15
        });
    }
    /// A tone that slides: a slide whistle, a groan, a question, something that falls for a long time. `hz` for the time from 0 to 1:
    /// `s.slide(2.0, 0.8, 0.7, 0.0, |u| 900.0 - 600.0 * u)`.
    pub fn slide(&mut self, at: f32, long: f32, gain: f32, pan: f32, hz: impl Fn(f32) -> f32) {
        let mut ph = 0.0f32;
        self.make(at, long, pan, 0.3, |t, _| {
            let u = t / long;
            ph = (ph + hz(u) * (1.0 + 0.012 * (TAU * 6.5 * t).sin()) / RATE).fract();
            let z = TAU * ph;
            (z.sin() + 0.3 * (2.0 * z).sin() + 0.12 * (3.0 * z).sin()) * smooth(0.0, 0.1, u) * smooth(1.0, 0.8, u) * gain * 0.16
        });
    }
    /// Something hard between the teeth: a nut, a carrot, chips. Also dry twigs and breaking glass far away.
    pub fn crunch(&mut self, at: f32, gain: f32, pan: f32) {
        let k = (at * 100.0) as i32;
        for i in 0..4 {
            self.knock(at + 0.028 * i as f32 + 0.012 * hash(i, k, 4), 1500.0 + 900.0 * hash(i, k, 5), 0.16 * gain);
        }
        self.rustle(at, 0.16, 0.5 * gain, pan);
    }
    /// A fire: a low breath and wood that cracks, the larger the more `gain`.
    pub fn crackle(&mut self, at: f32, long: f32, gain: f32, pan: f32) {
        let seed = self.count;
        self.hiss(at, long, 0.22, 0.2 * gain, seed);
        for i in 0..(long * 15.0) as i32 {
            let v = |q: i32| hash(i, q, 700 + seed);
            let t = at + (i as f32 + v(1)) / 15.0;
            // most are small, now and then a beam bursts
            let loud = v(2).powi(5);
            self.knock(t, 700.0 + 2300.0 * v(3), (0.03 + 0.24 * loud) * gain);
            if loud > 0.55 {
                self.slap(t, 0.14 * loud * gain, pan);
            }
        }
    }
    /// Somebody types, `quick` strokes a second (6 thinks, 14 is in a rage), never quite even. Every seventh is the space bar.
    pub fn keys(&mut self, at: f32, long: f32, quick: f32, gain: f32, pan: f32) {
        let seed = self.count;
        for i in 0..(long * quick) as i32 {
            let v = |q: i32| hash(i, q, 720 + seed);
            let t = at + (i as f32 + 0.75 * v(1)) / quick;
            let (hz, loud) = if v(2) < 0.15 { (420.0, 0.2) } else { (1500.0 + 900.0 * v(3), 0.1 + 0.07 * v(4)) };
            self.knock(t, hz, loud * gain);
            self.foot(t + 0.004, 1.0, 0.16 * loud / 0.2 * gain, pan);
        }
    }
    /// A short electric tone: a message, a button, an alarm clock, a game. Two of them, the second higher, say yes; lower, say no.
    pub fn beep(&mut self, at: f32, hz: f32, long: f32, gain: f32, pan: f32) {
        self.make(at, long, pan, 0.12, |t, _| {
            // a square without its sharp edges
            let z = TAU * hz * t;
            (z.sin() + (3.0 * z).sin() * 0.3 + (5.0 * z).sin() * 0.12) * smooth(0.0, 0.004, t) * smooth(0.0, 0.03, long - t) * gain * 0.3
        });
    }

    /// The room: eight echoes that feed themselves, four all-passes, both sides different (after Schroeder and Moorer).
    /// The echoes drift a little in length, or the room would ring on single notes and pull them to one side.
    fn walls(&self) -> [Vec<f32>; 2] {
        let side = |z: usize| -> Vec<f32> {
            let src = &self.room[z];
            let wide = z * 23;
            let mut combs: Vec<(Vec<f32>, usize, f32)> =
                [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617].iter().map(|n| (vec![0.0; n + wide], 0, 0.0)).collect();
            let mut pass: Vec<(Vec<f32>, usize)> = [556, 441, 341, 225].iter().map(|n| (vec![0.0; n + wide], 0)).collect();
            let late = seconds(0.022);
            let mut clean = Tilt::default();
            // a film that runs in a circle begins with the echo of its end
            let lead = if self.ring { seconds(3.0).min(src.len()) } else { 0 };
            (0..lead + src.len())
                .map(|i| {
                    let from = (i + src.len() - lead).checked_sub(late).filter(|k| self.ring || *k >= src.len());
                    let x = from.map_or(0.0, |k| src[k % src.len()]) * 0.03;
                    let t = i as f32 / RATE;
                    let mut o = 0.0;
                    for (n, (b, k, dull)) in combs.iter_mut().enumerate() {
                        let drift = 9.0 + 8.0 * (t * (2.1 + 0.53 * n as f32) + (n * 5 + z * 3) as f32).sin();
                        let (j, u) = (*k + drift as usize, drift.fract());
                        let y = lerp(b[j % b.len()], b[(j + 1) % b.len()], u);
                        *dull = y * 0.68 + *dull * 0.32;
                        b[*k] = x + *dull * 0.84;
                        *k = (*k + 1) % b.len();
                        o += y;
                    }
                    for (b, k) in &mut pass {
                        let y = b[*k];
                        let v = o + y * 0.5;
                        b[*k] = v;
                        *k = (*k + 1) % b.len();
                        o = y - o;
                    }
                    clean.go(o, 190.0, 0.7)[2] // no mud
                })
                .skip(lead)
                .collect()
        };
        let (l, r) = (side(0), side(1));
        // every wall is heard in both ears
        let both = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * 0.86 + b * 0.42).collect();
        [both(&l, &r), both(&r, &l)]
    }
    /// How loud it is before it is brought to the loudness of a film, in LUFS. Nobody hears the parts of a mix here, but they can be compared:
    /// build the band alone, the drums alone, the noises alone, and see how far they are apart.
    pub fn level(&self) -> f32 {
        let wet = self.walls();
        loudness(&std::array::from_fn(|z| self.wave[z].iter().zip(&wet[z]).map(|(d, w)| d + w * 2.6).collect()))
    }
    /// The finished sound: room added, as loud as the web plays it (-14 LUFS), no peak above -1 dBFS.
    pub fn mix(&self) -> [Vec<f32>; 2] {
        let wet = self.walls();
        let out: [Vec<f32>; 2] = std::array::from_fn(|z| {
            let mut low = Tilt::default();
            let all = self.wave[z].iter().zip(&wet[z]);
            let lead = if self.ring { self.wave[z].len().saturating_sub(seconds(0.3)) } else { self.wave[z].len() };
            all.clone().skip(lead).for_each(|(d, w)| {
                low.go(d + w * 2.6, 32.0, 0.7);
            });
            all.map(|(d, w)| low.go(d + w * 2.6, 32.0, 0.7)[2]).collect()
        });
        // the peak that counts is the usual one: a single crash must not keep the whole film quiet, the limiter takes care of it
        let mut peaks: Vec<f32> =
            (0..out[0].len()).step_by(seconds(0.1)).map(|i| out.iter().flat_map(|o| o[i..].iter().take(seconds(0.1))).fold(1e-5f32, |m, v| m.max(v.abs()))).collect();
        peaks.sort_by(|a, b| b.total_cmp(a));
        let top = peaks.first().map_or(1e-5, |v| *v);
        let busy = peaks.iter().filter(|v| **v > top * 0.05).count() as f32 / peaks.len().max(1) as f32;
        let usual = peaks.get(peaks.len() / 30).map_or(top, |v| *v).max(top / lerp(1.0, 4.0, smooth(0.4, 0.65, busy)));
        // the limiter takes some loudness away again, so listen and turn up once more; a few lonely sounds are not pumped up to music
        let most = 2.2 * CEILING / usual;
        let mut gain = most;
        let mut done = out.clone();
        for turn in 0..5 {
            let miss = LOUD - loudness(&done);
            if turn > 0 && miss.abs() < 0.1 {
                break;
            }
            gain = (if turn == 0 { 1.0 } else { gain } * 10f32.powf(miss / 20.0)).min(most);
            done = limited(&out, gain);
        }
        // no click at the end
        let n = done[0].len();
        let tail = if self.ring { 0 } else { seconds(0.25).min(n) };
        for o in &mut done {
            for i in 0..tail {
                o[n - 1 - i] *= i as f32 / tail as f32;
            }
        }
        done
    }
    pub fn wav(&self) -> Vec<u8> {
        wav(&self.mix())
    }
}
/// A mix as a file.
pub(crate) fn wav(w: &[Vec<f32>; 2]) -> Vec<u8> {
    let n = (w[0].len() * 4) as u32;
    let mut o = vec![];
    o.extend(b"RIFF");
    o.extend((36 + n).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(2u16.to_le_bytes());
    o.extend((RATE as u32).to_le_bytes());
    o.extend((RATE as u32 * 4).to_le_bytes());
    o.extend(4u16.to_le_bytes());
    o.extend(16u16.to_le_bytes());
    o.extend(b"data");
    o.extend(n.to_le_bytes());
    for (l, r) in w[0].iter().zip(&w[1]) {
        o.extend(((l * 32767.0) as i16).to_le_bytes());
        o.extend(((r * 32767.0) as i16).to_le_bytes());
    }
    o
}
fn noise1(x: f32, seed: i32) -> f32 {
    crate::geom::noise(x, 0.5, seed)
}

/// Where nothing is heard (below -60 dB) for two seconds or longer: from, to, in seconds.
pub(crate) fn silences(w: &[Vec<f32>], rate: f32) -> Vec<(f32, f32)> {
    let hop = (rate * 0.1) as usize;
    let mut out: Vec<(f32, f32)> = vec![];
    for i in 0..w[0].len() / hop {
        let power = w.iter().flat_map(|s| &s[i * hop..(i + 1) * hop]).map(|v| v * v).sum::<f32>() / (hop * w.len()) as f32;
        if power < 1e-6 {
            let (from, to) = (i as f32 * 0.1, (i + 1) as f32 * 0.1);
            match out.last_mut() {
                Some(l) if from - l.1 < 0.05 => l.1 = to,
                _ => out.push((from, to)),
            }
        }
    }
    out.retain(|l| l.1 - l.0 > 1.95);
    out
}
/// The same as a sentence, `None` where something is always heard.
pub(crate) fn silent(w: &[Vec<f32>], rate: f32) -> Option<String> {
    let all = silences(w, rate);
    let long: f32 = all.iter().map(|l| l.1 - l.0).sum();
    let at: Vec<String> = all.iter().map(|l| format!("{:.1}-{:.1}", l.0, l.1)).collect();
    let share = 100.0 * long * rate / w[0].len() as f32;
    (!all.is_empty()).then(|| {
        let word = if share > 40.0 { "if there is music, one sound is far too loud and has pushed it down" } else { "right if the film holds its breath there" };
        format!("nothing is heard at {} s, {share:.0}% of the film: {word}", at.join(", "))
    })
}

/// How loud a film is, in LUFS: what the web turns everything to.
const LOUD: f32 = -14.0;
/// Highest sample. The curve between samples and the codec go up to 1 dB higher and still stay under -1 dBFS.
const CEILING: f32 = 0.78;

/// Loudness in LUFS as every platform measures it (ITU-R BS.1770): weighted like the ear, pauses do not count.
pub fn loudness(w: &[Vec<f32>; 2]) -> f32 {
    // a sound shorter than the 0.4 s of one measurement is measured with the silence after it: without that a short word would read as nothing
    let hop = seconds(0.1);
    let n = w[0].len().max(4 * hop);
    let mut parts = vec![0f64; n / hop.max(1) + 1];
    for side in w {
        // a shelf for what the head does to high notes, then less of the low end
        let filter = |f: f32, q: f32| {
            let k = (PI * f / RATE).tan() as f64;
            (k, k / q as f64, 1.0 + k / q as f64 + k * k)
        };
        let (k, kq, a0) = filter(1681.974, 0.707_175);
        let (vh, vb) = (10f64.powf(3.999_844 / 20.0), 10f64.powf(3.999_844 / 20.0 * 0.499_666_8));
        let shelf =
            [(vh + vb * kq + k * k) / a0, 2.0 * (k * k - vh) / a0, (vh - vb * kq + k * k) / a0, 2.0 * (k * k - 1.0) / a0, (1.0 - kq + k * k) / a0];
        let (k, kq, a0) = filter(38.135_47, 0.500_327);
        let cut = [1.0, -2.0, 1.0, 2.0 * (k * k - 1.0) / a0, (1.0 - kq + k * k) / a0];
        let (mut s, mut c) = ([0f64; 2], [0f64; 2]);
        let go = |x: f64, k: &[f64; 5], m: &mut [f64; 2]| {
            let y = x * k[0] + m[0];
            m[0] = x * k[1] - y * k[3] + m[1];
            m[1] = x * k[2] - y * k[4];
            y
        };
        for (i, v) in side.iter().enumerate() {
            let y = go(go(*v as f64, &shelf, &mut s), &cut, &mut c);
            parts[i / hop] += y * y / hop as f64;
        }
    }
    let blocks: Vec<f64> = parts[..n / hop].windows(4).map(|p| p.iter().sum::<f64>() / 4.0).collect();
    let lufs = |v: f64| -0.691 + 10.0 * v.max(1e-12).log10();
    let mean = |gate: f64| {
        let v: Vec<f64> = blocks.iter().copied().filter(|b| lufs(*b) > gate).collect();
        lufs(v.iter().sum::<f64>() / v.len().max(1) as f64)
    };
    mean(mean(-70.0) - 10.0) as f32
}

/// Louder by `gain`, with a limiter that sees peaks coming.
fn limited(w: &[Vec<f32>; 2], gain: f32) -> [Vec<f32>; 2] {
    let mut out = w.clone();
    let ahead = seconds(0.006);
    let n = out[0].len();
    let need: Vec<f32> = (0..n).map(|i| (CEILING / (w[0][i].abs().max(w[1][i].abs()) * gain).max(1e-6)).min(1.0)).collect();
    let mut g = 1.0f32;
    let mut queue: std::collections::VecDeque<usize> = Default::default();
    for i in 0..n + ahead {
        if i < n {
            while queue.back().is_some_and(|b| need[*b] >= need[i]) {
                queue.pop_back();
            }
            queue.push_back(i);
        }
        if i < ahead {
            continue;
        }
        let j = i - ahead;
        while queue.front().is_some_and(|f| *f < j) {
            queue.pop_front();
        }
        let want = queue.front().map_or(1.0, |f| need[*f]);
        g += (want - g) * if want < g { 0.02 } else { 0.0002 };
        for o in &mut out {
            o[j] = (o[j] * gain * g).clamp(-CEILING - 0.02, CEILING + 0.02);
        }
    }
    out
}
