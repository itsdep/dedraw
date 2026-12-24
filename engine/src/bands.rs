//! Six more ways to play: an old game console, a night in the eighties, a lazy beat, a saloon, a held breath, an army with trumpets.
//! The instruments they need, their drums, and what they do in one bar. `Sound::band` calls this for its younger feels.
use crate::{geom::*, sound::*};
use std::f32::consts::TAU;

/// One bar as the band sees it.
pub(crate) struct Bar<'a> {
    pub t0: f32,
    pub beat: f32,
    pub beats: f32,
    pub parts: &'a [Chord],
    /// which bar it is, and which of the ways to play this feel the film got
    pub n: usize,
    pub way: usize,
    /// the bass of the bar that follows
    pub next: Option<i32>,
    pub vel: f32,
}
impl Bar<'_> {
    fn of(&self, b: f32) -> &Chord {
        &self.parts[((b / self.beats * self.parts.len() as f32) as usize).min(self.parts.len() - 1)]
    }
    fn fits(&self, b: f32) -> bool {
        b < self.beats - 0.01
    }
    fn at(&self, b: f32) -> f32 {
        self.t0 + b * self.beat
    }
    fn hum(&self, k: i32) -> f32 {
        1.0 + (hash(self.n as i32 * 31, k, 11) - 0.5) * 0.22
    }
}

/// The instruments that are made of electricity, brass and throats.
pub(crate) fn synth(v: Voice, f: f32, long: f32, vel: f32, seed: i32) -> Vec<f32> {
    let end = |t: f32, after: f32| 1.0 - smooth(long, long + after, t);
    match v {
        // a console has sixteen steps of loudness and no filter
        Voice::Chip => {
            let (mut ph, wide) = (0.0f32, [0.25, 0.5, 0.125][(seed % 3) as usize]);
            (0..seconds(long + 0.03))
                .map(|i| {
                    let t = i as f32 / RATE;
                    let d = f * (1.0 + 0.008 * smooth(0.22, 0.4, t) * (TAU * 6.0 * t).sin()) / RATE;
                    ph = (ph + d).fract();
                    let e = (0.55 + 0.45 * (-t * 9.0).exp()) * end(t, 0.02);
                    (saw(ph, d) - saw((ph + wide).fract(), d)) * 0.42 * (e * 15.0).ceil() / 15.0 * vel * (t / 0.001).min(1.0)
                })
                .collect()
        }
        // its bass: a triangle made of steps
        Voice::ChipBass => (0..seconds(long + 0.03))
            .map(|i| {
                let t = i as f32 / RATE;
                let u = (f * t).fract();
                let tri = 1.0 - 4.0 * (u - 0.5).abs();
                (tri * 7.5).round() / 7.5 * 0.7 * vel * (t / 0.001).min(1.0) * end(t, 0.02)
            })
            .collect(),
        // three saws, a filter that shuts after every key
        Voice::Synth => {
            let mut ph: [f32; 3] = std::array::from_fn(|k| hash(seed, k as i32, 2));
            let (mut a, mut b) = (Tilt::default(), Tilt::default());
            (0..seconds(long + 0.25))
                .map(|i| {
                    let t = i as f32 / RATE;
                    let x: f32 = ph
                        .iter_mut()
                        .zip([-7.0f32, 0.0, 8.0])
                        .map(|(ph, cents)| {
                            let d = f * 2f32.powf(cents / 1200.0) / RATE;
                            *ph = (*ph + d).fract();
                            saw(*ph, d)
                        })
                        .sum();
                    let open = (f * 1.5 + 500.0 + (900.0 + 4200.0 * vel) * (-t * 5.0).exp()).min(9000.0);
                    let x = b.go(a.go(x * 0.24, open, 0.42)[0], open * 1.4, 0.8)[0];
                    x * vel * (t / 0.004).min(1.0) * (0.55 + 0.45 * (-t * 3.0).exp()) * end(t, 0.2)
                })
                .collect()
        }
        // a drum that is a bass: it falls onto its note, and a little dirt lets a phone hear it
        Voice::Sub => {
            let mut ph = 0.0f32;
            (0..seconds(long + 0.12))
                .map(|i| {
                    let t = i as f32 / RATE;
                    ph += TAU * f * (1.0 + 1.6 * (-t * 45.0).exp()) / RATE;
                    let x = ph.sin();
                    (3.4 * x + 1.1 * x.abs()).tanh() * 0.46 * vel * (t / 0.002).min(1.0) * (-t * 1.1).exp() * end(t, 0.1)
                })
                .collect()
        }
        // two strings of every key have gone out of tune
        Voice::Honky => {
            let hit = lerp(vel, 1.0, 0.45);
            let (a, b) = (voice(Voice::Piano, f * 2f32.powf(11.0 / 1200.0), long, hit, seed), voice(Voice::Piano, f * 2f32.powf(-13.0 / 1200.0), long, hit, seed + 1));
            a.iter().zip(&b).map(|(a, b)| (a + b) * 0.62 * vel / hit).collect()
        }
        // the harder one blows, the brighter it is
        Voice::Brass => {
            let mut ph: [f32; 3] = std::array::from_fn(|k| hash(seed, k as i32, 2));
            let (mut a, mut b) = (Tilt::default(), Tilt::default());
            (0..seconds(long + 0.2))
                .map(|i| {
                    let t = i as f32 / RATE;
                    let e = smooth(0.0, 0.07, t) * (0.78 + 0.22 * (-t * 6.0).exp() + 0.12 * smooth(0.4, 1.4, t)) * end(t, 0.16);
                    let vib = 1.0 + 0.004 * smooth(0.35, 0.8, t) * (TAU * 5.3 * t).sin() - 0.022 * (-t * 32.0).exp();
                    let x: f32 = ph
                        .iter_mut()
                        .zip([-5.0f32, 1.0, 6.0])
                        .map(|(ph, cents)| {
                            let d = f * 2f32.powf(cents / 1200.0) * vib / RATE;
                            *ph = (*ph + d).fract();
                            saw(*ph, d)
                        })
                        .sum();
                    let open = (f * lerp(1.2, 7.5, e * (0.35 + 0.65 * vel))).min(8000.0);
                    b.go(a.go(x * 0.25, open, 0.6)[0], 9000.0, 0.8)[0] * e * vel
                })
                .collect()
        }
        // eight people on one "ah"
        Voice::Choir => {
            let mut row: [(f32, f32, f32); 8] = std::array::from_fn(|k| (hash(seed, k as i32, 2), (hash(seed, k as i32, 3) - 0.5) * 22.0, 4.7 + 1.4 * hash(seed, k as i32, 4)));
            let mut mouth = [Tilt::default(); 4];
            let mut soft = Tilt::default();
            (0..seconds(long + 0.6))
                .map(|i| {
                    let t = i as f32 / RATE;
                    let x: f32 = row
                        .iter_mut()
                        .map(|(ph, cents, rate)| {
                            let d = f * 2f32.powf(*cents / 1200.0) * (1.0 + 0.006 * smooth(0.2, 0.8, t) * (TAU * *rate * t + *cents).sin()) / RATE;
                            *ph = (*ph + d).fract();
                            saw(*ph, d)
                        })
                        .sum();
                    let x = soft.go(x * 0.12 + noise_at(i, seed) * 0.03, 2400.0, 0.8)[0];
                    let v: f32 = [(700.0, 0.16, 0.36), (1120.0, 0.13, 0.4), (2750.0, 0.1, 0.42), (260.0, 0.5, 0.3)].iter().zip(&mut mouth).map(|((hz, damp, g), m)| m.go(x, *hz, *damp)[1] * g).sum();
                    v * vel * smooth(0.0, 0.28, t) * end(t, 0.5)
                })
                .collect()
        }
        _ => vec![],
    }
}
fn noise_at(i: usize, seed: i32) -> f32 {
    hash(i as i32, seed, 3) * 2.0 - 1.0
}

impl Sound {
    // ---- more drums ----
    /// Drums of a console: 0 the low one, 1 the snare, 2 the hat.
    pub fn chip_drum(&mut self, at: f32, kind: usize, vel: f32) {
        let mut ph = 0.0f32;
        let (long, fade, rate) = [(0.13, 26.0, 0.0), (0.13, 24.0, 9000.0), (0.035, 90.0, 22000.0)][kind.min(2)];
        self.make(at, long, 0.0, 0.03, move |t, i| {
            let e = ((-t * fade).exp() * 15.0).round() / 15.0 * vel;
            if kind == 0 {
                ph = (ph + (48.0 + 260.0 * (-t * 38.0).exp()) / RATE).fract();
                (1.0 - 4.0 * (ph - 0.5).abs()) * e * 0.62
            } else {
                // noise that stands still between its steps
                noise_at((i as f32 * rate / RATE) as usize, 40 + kind as i32) * e * if kind == 1 { 0.2 } else { 0.09 }
            }
        });
    }
    /// Many hands at once, the snare of a lazy beat.
    pub fn clap(&mut self, at: f32, vel: f32) {
        let mut f = Tilt::default();
        self.make(at, 0.28, 0.0, 0.3, |t, i| {
            let hands: f32 = [0.0, 0.011, 0.023].iter().filter(|h| t >= **h).map(|h| (-(t - h) * 190.0).exp()).sum();
            f.go(noise_at(i, 51), 1500.0, 0.45)[1] * (hands + 0.55 * (-t * 19.0).exp() * smooth(0.02, 0.03, t)) * vel * 0.5
        });
    }
    /// The snare of the eighties: a hall that is shut off at once.
    pub fn gated(&mut self, at: f32, vel: f32) {
        let (mut f, mut g) = (Tilt::default(), Tilt::default());
        self.make(at, 0.3, 0.0, 0.12, |t, i| {
            let n = g.go(f.go(noise_at(i, 52), 1700.0, 0.7)[1], 6500.0, 0.7)[0];
            let hall = (0.5 + 0.5 * (-t * 14.0).exp()) * (1.0 - smooth(0.19, 0.22, t));
            (n * hall * 0.75 + (TAU * (178.0 + 90.0 * (-t * 60.0).exp()) * t).sin() * (-t * 17.0).exp() * 0.5) * vel * 0.6
        });
    }
    /// A deep kick with a long end.
    pub fn boom(&mut self, at: f32, vel: f32) {
        self.make(at, 0.6, 0.0, 0.1, |t, i| {
            let ph = TAU * (44.0 * t + 95.0 / 30.0 * (1.0 - (-t * 30.0).exp()));
            ((1.8 * ph.sin()).tanh() * (-t * 6.5).exp() + noise_at(i, 5) * 0.2 * (-t * 240.0).exp()) * vel * 0.5
        });
    }
    /// A kettledrum on a note.
    pub fn timpani(&mut self, at: f32, note: &str, vel: f32) {
        self.kettle(at, midi(note), vel);
    }
    fn kettle(&mut self, at: f32, m: i32, vel: f32) {
        let f = of_midi(m);
        let mut skin = Tilt::default();
        self.make(at, 1.5, -0.15, 0.5, |t, i| {
            let w = TAU * f * (t + 0.0011 * (1.0 - (-t * 40.0).exp()));
            let tone = w.sin() * (-t * 2.6).exp() + 0.5 * (w * 1.504).sin() * (-t * 3.6).exp() + 0.3 * (w * 1.99).sin() * (-t * 5.0).exp() + 0.14 * (w * 2.44).sin() * (-t * 8.0).exp();
            (tone * 0.5 + skin.go(noise_at(i, 53), 300.0, 0.6)[1] * (-t * 45.0).exp() * 1.3) * vel * 0.52 * (t / 0.0015).min(1.0)
        });
    }
    /// A cymbal that is struck and rings.
    pub fn cymbal(&mut self, at: f32, vel: f32) {
        let mut f = [Tilt::default(); 3];
        self.make(at, 2.2, 0.2, 0.3, |t, i| {
            let n = noise_at(i, 54);
            let v: f32 = [(3400.0, 0.3), (5900.0, 0.3), (9300.0, 0.4)].iter().zip(&mut f).map(|((hz, g), f)| f.go(n, *hz, 0.35)[1] * g).sum();
            v * ((-t * 2.0).exp() * 0.7 + (-t * 18.0).exp() * 0.5) * vel * 0.32 * (t / 0.002).min(1.0)
        });
    }

    /// One bar of the younger feels.
    pub(crate) fn bar(&mut self, feel: Feel, q: &Bar, last: &mut Vec<i32>) {
        match feel {
            Feel::Chip => self.chip(q),
            Feel::Synth => self.night(q, last),
            Feel::Beat => self.lazy(q, last),
            Feel::Saloon => self.saloon(q),
            Feel::Tension => self.tension(q),
            _ => self.epic(q, last),
        }
    }
    fn chip(&mut self, q: &Bar) {
        let (v, way) = (q.vel, q.way);
        let run: [[usize; 8]; 3] = [[0, 1, 2, 3, 0, 1, 2, 3], [0, 2, 1, 3, 2, 3, 1, 2], [0, 3, 1, 3, 2, 3, 1, 3]];
        for i in (0..16).filter(|i| q.fits(*i as f32 * 0.25)) {
            let b = i as f32 * 0.25;
            let c = q.of(b);
            let m = c.up(if way == 1 { 67 } else { 60 }, 4)[run[way][i % 8]];
            self.sing(Voice::Chip, q.at(b), m, q.beat * 0.22, v * if i % 4 == 0 { 0.85 } else { 0.62 }, if i % 2 == 0 { -0.3 } else { 0.3 });
        }
        for i in (0..8).filter(|i| q.fits(*i as f32 * 0.5)) {
            let b = i as f32 * 0.5;
            let lo = q.of(b).low(36);
            let m = match way {
                0 => lo + if i % 2 == 1 { 12 } else { 0 },
                1 if [1, 4, 6].contains(&i) => continue,
                1 => [lo, lo, lo, lo + 12, lo, q.of(b).fifth(36), lo, lo + 12][i],
                _ => [lo, lo, q.of(b).fifth(36), lo, lo + 12, lo, q.of(b).fifth(36), q.next.map_or(lo, |x| x + 7)][i],
            };
            self.sing(Voice::ChipBass, q.at(b), m, q.beat * 0.42, v * 0.45, 0.0);
            self.chip_drum(q.at(b), 2, v * if i % 2 == 0 { 0.5 } else { 0.8 });
        }
        for b in [&[0.0, 2.0][..], &[0.0, 1.5, 2.0][..], &[0.0, 2.0, 2.5][..]][way].iter().filter(|b| q.fits(**b)) {
            self.chip_drum(q.at(*b), 0, v * 0.9);
        }
        for b in [1.0, 3.0].into_iter().filter(|b| q.fits(*b)) {
            self.chip_drum(q.at(b), 1, v * 0.9);
        }
        if q.n % 4 == 3 && q.fits(3.75) {
            self.chip_drum(q.at(3.5), 1, v * 0.6);
            self.chip_drum(q.at(3.75), 1, v * 0.75);
        }
    }
    fn night(&mut self, q: &Bar, last: &mut Vec<i32>) {
        let (v, way) = (q.vel, q.way);
        for i in (0..8).filter(|i| q.fits(*i as f32 * 0.5)) {
            let b = i as f32 * 0.5;
            let lo = q.of(b).low(33);
            let m = lo + [[0, 0, 0, 0, 0, 0, 0, 0], [0, 12, 0, 12, 0, 12, 0, 12], [0, 0, 12, 0, 0, 12, 0, 0]][way][i];
            self.sing(Voice::Synth, q.at(b), m, q.beat * 0.4, v * if i % 2 == 0 { 0.72 } else { 0.55 } * q.hum(i as i32), 0.0);
            self.hat(q.at(b), v * if i % 2 == 0 { 0.4 } else { 0.7 });
        }
        // a wide chord that lies under everything
        let long = q.beats * q.beat / q.parts.len() as f32;
        for (i, c) in q.parts.iter().enumerate() {
            let hand = c.near(last, 57, 3);
            for (k, m) in hand.iter().enumerate() {
                self.sing(Voice::Strings, (q.t0 + i as f32 * long - 0.06).max(0.0), *m, long + 0.05, v * 0.24, [-0.6, 0.0, 0.6][k]);
            }
            *last = hand;
        }
        if way > 0 {
            for i in (0..16).filter(|i| q.fits(*i as f32 * 0.25) && (way == 2 || i % 4 != 0)) {
                let b = i as f32 * 0.25;
                let m = q.of(b).up(69, 4)[[0, 1, 2, 3, 2, 1, 3, 2][i % 8]];
                self.sing(Voice::Synth, q.at(b), m, q.beat * 0.16, v * 0.42, if i % 2 == 0 { -0.45 } else { 0.45 });
            }
        }
        for b in [&[0.0, 2.0][..], &[0.0, 1.0, 2.0, 3.0][..], &[0.0, 2.0, 2.5][..]][way].iter().filter(|b| q.fits(**b)) {
            self.boom(q.at(*b), v * 0.5);
        }
        for b in [1.0, 3.0].into_iter().filter(|b| q.fits(*b)) {
            self.gated(q.at(b), v * 0.95);
        }
    }
    fn lazy(&mut self, q: &Bar, last: &mut Vec<i32>) {
        let (v, way) = (q.vel, q.way);
        let odd = q.n % 2 == 1;
        // the low drum plays the bass
        let hits: &[(f32, f32)] = match (way, odd) {
            (0, false) => &[(0.0, 1.3), (1.5, 0.4), (2.5, 1.2)],
            (0, true) => &[(0.0, 0.6), (0.75, 0.6), (2.5, 0.4), (3.25, 0.6)],
            (1, false) => &[(0.0, 1.7), (2.75, 1.0)],
            (1, true) => &[(0.0, 1.2), (1.75, 0.6), (2.75, 0.3), (3.5, 0.4)],
            (_, false) => &[(0.0, 0.7), (1.25, 0.6), (2.25, 1.4)],
            (_, true) => &[(0.0, 0.7), (1.25, 1.0), (3.0, 0.3), (3.5, 0.4)],
        };
        for (i, (b, l)) in hits.iter().enumerate().filter(|(_, h)| q.fits(h.0)) {
            let c = q.of(*b);
            let m = if odd && i + 1 == hits.len() { c.fifth(29) } else { c.low(29) };
            self.sing(Voice::Sub, q.at(*b), m, l * q.beat, v * 0.75, 0.0);
            self.boom(q.at(*b), v * 0.42);
        }
        let back: &[f32] = if way == 1 { &[2.0] } else { &[1.0, 3.0] };
        for b in back.iter().filter(|b| q.fits(**b)) {
            self.clap(q.at(*b) + 0.008, v * 1.1);
        }
        for i in (0..16).filter(|i| q.fits(*i as f32 * 0.25) && (way == 1 || i % 2 == 0 || i % 8 == 7)) {
            self.hat(q.at(i as f32 * 0.25) + if i % 2 == 1 { 0.02 } else { 0.0 }, v * if i % 4 == 0 { 0.75 } else { 0.5 } * q.hum(i));
        }
        if odd && q.fits(3.5) {
            // the hat stumbles over itself
            for k in 0..6 {
                self.hat(q.at(3.5 + k as f32 / 12.0), v * lerp(0.35, 0.8, k as f32 / 5.0));
            }
        }
        // few notes, and always late
        let hand = q.of(0.0).near(last, 57, 3);
        let (bell, high) = [(Voice::Rhodes, 0), (Voice::Pizz, 12), (Voice::MusicBox, 12)][way];
        for (b, k) in [(0.0, 0), (0.75, 1), (1.5, 2), (2.75, 1)].into_iter().filter(|b| q.fits(b.0) && !(odd && b.0 > 1.0)) {
            let m = q.of(b).near(&hand, 57, 3)[k] + high;
            self.sing(bell, q.at(b) + 0.015, m, q.beat * 0.8, v * 0.95 * q.hum(k as i32), [-0.35, 0.1, 0.4][k]);
        }
        *last = hand;
    }
    fn saloon(&mut self, q: &Bar) {
        let (v, way) = (q.vel * 1.3, q.way);
        for i in (0..4).filter(|i| q.fits(*i as f32)) {
            let b = i as f32;
            let c = q.of(b);
            let late = (hash(q.n as i32, i, 12) - 0.5) * 0.02;
            if i % 2 == 0 {
                let m = if i == 0 { c.low(33) } else { c.fifth(33) };
                for m in [m, m + 12] {
                    self.sing(Voice::Honky, q.at(b) + late, m, q.beat * 0.6, v * 0.6 * q.hum(i), -0.3);
                }
                self.kick(q.at(b), v * 0.35);
            } else {
                // one plays it plain, one doubles the chord, one runs with the left hand
                for m in c.up(55, 3) {
                    self.sing(Voice::Honky, q.at(b) + late, m, q.beat * 0.3, v * 0.42 * q.hum(i), -0.1);
                    if way == 1 && q.fits(b + 0.5) {
                        self.sing(Voice::Honky, q.at(b + 0.5) + late, m, q.beat * 0.2, v * 0.3 * q.hum(i + 9), -0.1);
                    }
                }
                if way == 2 {
                    let m = if i == 1 { c.up(40, 2)[1] } else { q.next.map_or(c.low(33), |x| x + 11) };
                    self.sing(Voice::Honky, q.at(b) + late, m, q.beat * 0.5, v * 0.55 * q.hum(i), -0.35);
                }
                self.brush_drum(q.at(b), v * 0.45);
            }
        }
        // the right hand is always between the beats
        let run: &[(f32, usize)] = [
            &[(0.0, 3), (0.5, 2), (1.5, 3), (2.0, 1), (2.5, 2), (3.5, 0)][..],
            &[(0.5, 1), (1.0, 2), (1.5, 3), (2.5, 3), (3.0, 2), (3.5, 1)][..],
            &[(0.0, 0), (0.75, 1), (1.5, 2), (2.25, 3), (3.0, 1), (3.5, 2)][..],
        ][(way + q.n % 2) % 3];
        for (i, (b, k)) in run.iter().enumerate().filter(|(_, r)| q.fits(r.0)) {
            let m = q.of(*b).up(67, 4)[*k];
            self.sing(Voice::Honky, q.at(*b) + 0.012 * q.hum(60 + i as i32), m, q.beat * 0.4, v * 0.44 * q.hum(50 + i as i32), 0.3);
        }
        for i in (0..8).filter(|i| q.fits(*i as f32 * 0.5)) {
            self.shaker(q.at(i as f32 * 0.5), v * if i % 2 == 0 { 0.3 } else { 0.6 });
        }
    }
    fn tension(&mut self, q: &Bar) {
        let (v, way) = (q.vel, q.way);
        let long = q.beats * q.beat;
        let c = q.of(0.0);
        let lo = c.low(28);
        for (m, g, pan) in [(lo, 0.6, -0.2), (lo + 7, 0.25, 0.3)] {
            self.sing(Voice::Strings, (q.t0 - 0.05).max(0.0), m, long + 0.1, v * g, pan);
        }
        self.sing(Voice::Sub, q.t0, lo, long * 0.9, v * 0.2, 0.0);
        // a half step that does not belong here comes nearer and goes
        if q.n % 2 == 1 {
            self.sing(Voice::Strings, q.t0, c.up(67, 1)[0] + 1, long * 0.8, v * 0.3, 0.55);
        }
        let ticks = if way == 2 { 8 } else { 4 };
        for i in (0..ticks).filter(|i| q.fits(*i as f32 * 4.0 / ticks as f32)) {
            self.knock(q.at(i as f32 * 4.0 / ticks as f32), if i % 2 == 0 { 2300.0 } else { 1900.0 }, v * 0.2);
        }
        for (b, m, g) in match way {
            0 => [(0.5, c.up(79, 2)[0], 0.42), (2.5, c.up(79, 2)[1], 0.34)],
            1 => [(1.5, c.up(84, 2)[1], 0.36), (3.5, c.up(84, 2)[0] - 1, 0.28)],
            _ => [(0.0, c.up(72, 2)[1] + 1, 0.3), (1.0, c.up(72, 2)[1], 0.42)],
        }
        .into_iter()
        .filter(|n| q.fits(n.0))
        {
            self.sing(if way == 1 { Voice::MusicBox } else { Voice::Piano }, q.at(b), m, q.beat * 2.5, v * g, 0.35);
        }
        // a heart
        for b in [0.0, 0.32, 2.0, 2.32].into_iter().filter(|b| q.fits(*b)) {
            self.kick(q.at(b), v * if b % 1.0 < 0.1 { 0.75 } else { 0.5 });
        }
    }
    fn epic(&mut self, q: &Bar, last: &mut Vec<i32>) {
        // so many play at once that each has to hold back
        let (v, way) = (q.vel * 0.62, q.way);
        let long = q.beats * q.beat / q.parts.len() as f32;
        for (i, c) in q.parts.iter().enumerate() {
            let t = q.t0 + i as f32 * long;
            let hand = c.near(last, 57, 3);
            for (k, m) in hand.iter().enumerate() {
                self.sing(Voice::Choir, (t - 0.1).max(0.0), *m, long + 0.05, v * 0.6, [-0.5, 0.0, 0.5][k]);
                self.sing(Voice::Brass, t, *m - 12, long * if way == 1 { 0.45 } else { 0.8 }, v * 0.45, [0.4, 0.2, -0.2][k]);
            }
            self.sing(Voice::Brass, t, c.low(36), long * 0.85, v * 0.5, -0.3);
            *last = hand;
        }
        // bows that gallop under it
        for i in (0..16).filter(|i| q.fits(*i as f32 * 0.25) && (way == 2 || i % 4 != 1)) {
            let b = i as f32 * 0.25;
            let c = q.of(b);
            let m = if i % 8 == 6 { c.fifth(48) } else { c.low(48) };
            self.sing(Voice::Pizz, q.at(b), m, 0.12, v * if i % 4 == 0 { 0.75 } else { 0.5 } * q.hum(i), 0.35);
        }
        let hits: &[(f32, f32)] = match way {
            0 => &[(0.0, 1.0), (1.5, 0.6), (2.0, 0.9), (3.5, 0.6)],
            1 => &[(0.0, 1.0), (0.75, 0.55), (1.0, 0.7), (2.0, 0.95), (3.0, 0.7), (3.5, 0.7)],
            _ => &[(0.0, 1.0), (2.0, 0.8), (2.5, 0.55), (3.0, 0.8)],
        };
        for (b, g) in hits.iter().filter(|h| q.fits(h.0)) {
            let c = q.of(*b);
            self.kettle(q.at(*b), if *b >= 3.0 { c.fifth(36) } else { c.low(36) }, v * 0.85 * g);
            self.boom(q.at(*b), v * 0.35 * g);
        }
        for b in [1.0, 3.0].into_iter().filter(|b| q.fits(*b)) {
            self.snare(q.at(b), v * 0.55);
        }
        if q.n % 4 == 3 && q.fits(3.0) {
            for k in 0..8 {
                self.snare(q.at(3.0 + k as f32 / 8.0), v * lerp(0.15, 0.6, k as f32 / 7.0));
            }
        }
        if q.n % 4 == 0 {
            self.cymbal(q.t0, v * 0.8);
        }
    }
}
/// Which of the ways to play it a film gets: from its chords and its tempo, so that two films with the same feel are not the same music.
pub(crate) fn way(chords: &str, bpm: f32) -> usize {
    let h = chords.bytes().fold(bpm as i32 * 7, |h, b| h.wrapping_mul(33).wrapping_add(b as i32));
    ((hash(h & 0xffff, 5, 9) * 3.0) as usize).min(2)
}

/// Everybody who writes music for a joke has the same three ideas. So the first idea comes from dice: `n` proposals, each another feel, with a tempo, a key,
/// a row of chords in it and an instrument for the tune that the band does not have. The same `seed` gives the same ones.
pub fn proposals(seed: i32, n: usize) -> Vec<String> {
    // feel, slowest and quickest, rows as steps above the key note, who may play the tune
    type Kind = (Feel, i32, i32, [&'static str; 3], [&'static str; 4]);
    let all: [Kind; 11] = [
        (Feel::Chip, 130, 170, ["0m 8 3 10", "0 7 9m 5", "0m 5m 8 7"], ["Synth", "Flute", "Brass", "MusicBox"]),
        (Feel::Synth, 90, 115, ["0m 8 3 10", "0m 3 10 5", "0m 8 5m 7"], ["Flute", "Choir", "Guitar", "Chip"]),
        (Feel::Beat, 75, 95, ["0m7 0m7 5m7 7", "0m7 8maj7 5m7 7", "0maj7 4m7 9m7 5maj7"], ["Brass", "Honky", "Flute", "Pizz"]),
        (Feel::Saloon, 150, 190, ["0 0 7 0", "0 5 0 7", "0 9 2 7"], ["Clarinet", "Brass", "Pizz", "Flute"]),
        (Feel::Tension, 60, 85, ["0m 0m 8 7", "0m 1 0m 6dim", "0m 5m 0m 8"], ["Clarinet", "MusicBox", "Choir", "Rhodes"]),
        (Feel::Epic, 110, 140, ["0m 8 3 10", "0m 5m 8 10", "0m 10 8 7"], ["Flute", "Strings", "Piano", "Honky"]),
        (Feel::Lofi, 70, 85, ["0maj7 9m7 2m7 7", "0m9 8maj7 3maj7 5m7", "2m7 7 0maj7 9m7"], ["Clarinet", "Guitar", "Flute", "Honky"]),
        (Feel::Calm, 60, 80, ["0 7 9m 5", "0 4m 5 7", "0m 8 3 10"], ["Flute", "Clarinet", "Guitar", "Choir"]),
        (Feel::Dream, 70, 95, ["0 10 5 0", "0maj7 4m7 5maj7 7", "0 8 3 10"], ["Flute", "Rhodes", "Choir", "Clarinet"]),
        (Feel::Stroll, 90, 115, ["0 4m 5 7", "0 9m 2m 7", "0 5 0 7"], ["Honky", "MusicBox", "Flute", "Brass"]),
        (Feel::Chase, 130, 160, ["0m 5m 7 0m", "0m 10 8 7", "0m 0m 5m 7"], ["Brass", "Flute", "Honky", "Clarinet"]),
    ];
    let dice = |k: i32, sides: usize| ((hash(seed & 0xffff, k, 17) * sides as f32) as usize).min(sides - 1);
    let mut left: Vec<usize> = (0..all.len()).collect();
    (0..n.min(all.len()))
        .map(|i| {
            let k = i as i32 * 5;
            let (feel, slow, quick, rows, leads) = all[left.remove(dice(k, left.len()))];
            let key = dice(k + 1, 12);
            let row: Vec<String> = rows[dice(k + 2, 3)]
                .split(' ')
                .map(|c| {
                    let digits = c.find(|c: char| !c.is_ascii_digit()).unwrap_or(c.len());
                    // `7` and `m7` belong to the name of the chord, the number before them does not
                    let (step, kind) = c.split_at(digits);
                    let names = ["C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
                    format!("{}{kind}", names[(key + step.parse::<usize>().unwrap_or(0)) % 12])
                })
                .collect();
            let bpm = slow + dice(k + 3, (quick - slow + 1) as usize) as i32;
            format!("Feel::{feel:?}, {bpm}.0, \"{}\", tune: Voice::{}", row.join(" "), leads[dice(k + 4, 4)])
        })
        .collect()
}
