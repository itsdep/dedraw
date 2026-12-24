//! Voices for heroes whom nobody has recorded: what a throat is like, and a murmur out of it that goes with the lips.
use crate::{geom::*, person::*, sound::*, talk::*};
use std::f32::consts::TAU;

/// Who murmurs. Take the one that is nearest and change it: `Throat { pitch: 160.0, ..Throat::old_man() }`, or let the hero choose: `who.throat()`.
/// All from `breath` on go from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Throat {
    /// in Hz: 70 a giant, 120 a man, 210 a woman, 290 a child, 450 a mouse
    pub pitch: f32,
    /// how large the mouth is: 1 a man, 0.8 a child, 0.55 a mouse, 1.45 a giant
    pub size: f32,
    /// how far it goes up and down: 0 all on one note, 1 usual, 2 excited
    pub tune: f32,
    /// 1 is a whisper
    pub breath: f32,
    /// hoarse, a growl
    pub rough: f32,
    /// trembles, as the very old do
    pub shake: f32,
    /// a machine: jumps from note to note, rings like a tin
    pub metal: f32,
    /// through the nose: a duck, a cold
    pub nose: f32,
    /// a whistle instead of a throat: a bird, a small droid
    pub whistle: f32,
    /// another number, another melody. Two of the same kind need two
    pub seed: i32,
}
impl Throat {
    pub fn man() -> Throat {
        Throat { pitch: 118.0, size: 1.02, tune: 1.0, breath: 0.0, rough: 0.0, shake: 0.0, metal: 0.0, nose: 0.0, whistle: 0.0, seed: 0 }
    }
    pub fn woman() -> Throat {
        Throat { pitch: 208.0, size: 0.86, ..Throat::man() }
    }
    pub fn child() -> Throat {
        Throat { pitch: 285.0, size: 0.76, tune: 1.3, ..Throat::man() }
    }
    pub fn old_man() -> Throat {
        Throat { pitch: 134.0, breath: 0.3, rough: 0.7, shake: 1.0, ..Throat::man() }
    }
    pub fn old_woman() -> Throat {
        Throat { pitch: 226.0, breath: 0.3, rough: 0.4, shake: 1.0, nose: 0.25, ..Throat::woman() }
    }
    /// a tin man who speaks
    pub fn robot() -> Throat {
        Throat { pitch: 132.0, size: 0.95, tune: 0.8, metal: 1.0, ..Throat::man() }
    }
    /// a small machine that only beeps
    pub fn droid() -> Throat {
        Throat { pitch: 620.0, size: 0.6, tune: 1.8, metal: 0.7, whistle: 1.0, ..Throat::man() }
    }
    pub fn giant() -> Throat {
        Throat { pitch: 62.0, size: 1.5, tune: 0.6, rough: 0.2, ..Throat::man() }
    }
    pub fn bear() -> Throat {
        Throat { pitch: 104.0, size: 1.15, tune: 0.9, rough: 0.85, nose: 0.35, ..Throat::man() }
    }
    pub fn cat() -> Throat {
        Throat { pitch: 275.0, size: 0.7, tune: 1.8, nose: 0.45, ..Throat::man() }
    }
    pub fn mouse() -> Throat {
        Throat { pitch: 460.0, size: 0.55, tune: 1.4, ..Throat::man() }
    }
    pub fn duck() -> Throat {
        Throat { pitch: 235.0, size: 0.8, rough: 0.6, nose: 1.0, ..Throat::man() }
    }
    pub fn bird() -> Throat {
        Throat { pitch: 980.0, size: 0.5, tune: 1.6, whistle: 1.0, ..Throat::man() }
    }
    pub fn ghost() -> Throat {
        Throat { pitch: 165.0, size: 1.15, tune: 0.6, breath: 0.8, shake: 0.6, ..Throat::man() }
    }
    /// All that come ready, with their names.
    pub fn all() -> Vec<(&'static str, Throat)> {
        vec![
            ("man", Throat::man()),
            ("woman", Throat::woman()),
            ("child", Throat::child()),
            ("old man", Throat::old_man()),
            ("old woman", Throat::old_woman()),
            ("robot", Throat::robot()),
            ("droid", Throat::droid()),
            ("giant", Throat::giant()),
            ("bear", Throat::bear()),
            ("cat", Throat::cat()),
            ("mouse", Throat::mouse()),
            ("duck", Throat::duck()),
            ("bird", Throat::bird()),
            ("ghost", Throat::ghost()),
        ]
    }
}
impl Person {
    /// The voice one expects from such a figure. The same figure always has the same one, another in other colours has another.
    pub fn throat(&self) -> Throat {
        let c = [self.top.base, self.hair.base, self.skin.base].concat();
        let seed = c.iter().fold(7i32, |h, v| h.wrapping_mul(31).wrapping_add((v * 255.0) as i32)) & 0xffff;
        // a little higher or lower, a little larger or smaller than the next one
        let own = |t: Throat| Throat { pitch: t.pitch * (0.87 + 0.26 * hash(seed, 1, 5)), size: t.size * (0.95 + 0.1 * hash(seed, 2, 5)), seed, ..t };
        let age = clamp01(self.age * 1.2 - 0.35);
        own(match self.kind {
            Kind::Robot(_) if self.build * self.trunk < 0.8 => Throat::droid(),
            Kind::Robot(_) => Throat { pitch: 132.0 / self.build.max(0.6), ..Throat::robot() },
            // by the ears one knows the animal
            Kind::Beast(b) => {
                let small = self.trunk < 0.8 || self.head > 1.4;
                let t = match b.ears {
                    Ears::None if b.beak.is_some() && b.muzzle > 0.6 => return own(Throat::duck()),
                    _ if b.beak.is_some() => return own(Throat::bird()),
                    Ears::Round if b.ear > 1.2 => return own(Throat::mouse()),
                    Ears::Round if matches!(b.coat, Coat::Spines(_)) => Throat { pitch: 300.0, size: 0.72, nose: 0.35, ..Throat::mouse() },
                    Ears::Round if small => return own(Throat { pitch: 380.0, size: 0.62, ..Throat::mouse() }),
                    Ears::Round => Throat::bear(),
                    Ears::Long => Throat { pitch: 310.0, size: 0.72, breath: 0.1, ..Throat::child() },
                    Ears::Pointed if b.muzzle < 0.35 => Throat::cat(),
                    Ears::Hanging => Throat { pitch: 145.0, rough: 0.45, nose: 0.15, tune: 1.4, ..Throat::man() },
                    _ => Throat { pitch: 185.0, size: 0.9, rough: 0.3, nose: 0.3, ..Throat::man() },
                };
                if small { Throat { pitch: t.pitch * 1.3, size: t.size * 0.85, ..t } } else { t }
            }
            Kind::Thing(_) => Throat { pitch: 260.0, size: 0.7, nose: 0.35, metal: 0.25, ..Throat::child() },
            // nobody can know how it sounds: large and low or small and high, and better chosen by name
            Kind::Own(_) if self.head > 1.18 || self.trunk < 0.8 => Throat { pitch: 330.0, size: 0.66, nose: 0.25, ..Throat::child() },
            Kind::Own(_) => Throat { pitch: 128.0, size: 1.05, rough: 0.35, ..Throat::man() },
            Kind::Human => {
                let man = self.beard || self.moustache > 0.0 || self.stubble > 0.0 || self.muscle > 0.4 || self.jaw > 0.4;
                let woman = !man && (self.lashes > 0.5 || self.lips.is_some() || self.wear == Wear::Dress || self.low == Low::Skirt);
                match () {
                    _ if self.head > 1.18 && age < 0.1 => Throat::child(),
                    _ if woman && age > 0.4 => Throat::old_woman(),
                    _ if woman => Throat::woman(),
                    _ if age > 0.4 => Throat::old_man(),
                    _ if self.build > 1.7 => Throat::giant(),
                    _ if self.muscle > 0.9 => Throat { pitch: 92.0, size: 1.15, rough: 0.2, ..Throat::man() },
                    _ if man => Throat::man(),
                    _ => Throat { pitch: 150.0, size: 0.95, ..Throat::man() },
                }
            }
        })
    }
}

impl Talk {
    /// Gives a text a voice while nobody has recorded one: it murmurs, no words, but every syllable where the lips are, as people in games do.
    /// `pitch` in Hz: 125 a man, 210 a woman, 290 a child. For voices with more character see [`Talk::murmur`]. A recording stays as it is.
    pub fn mumble(self, pitch: f32) -> Talk {
        // short throats are higher
        self.murmur(&Throat { pitch, size: (125.0 / pitch).powf(0.3), ..Throat::man() })
    }
    /// The same out of a throat of its own: `Talk::words("Hello!", 0.0).murmur(&Throat::robot())`, or `.murmur(&who.throat())` for a hero.
    pub fn murmur(mut self, who: &Throat) -> Talk {
        if !self.wave.is_empty() || self.air.is_empty() {
            return self;
        }
        let z = *who;
        // every word has its note, as in a tune; a sentence comes down at its end, a question goes up
        let mut notes = vec![0.0; self.air.len()];
        let mut place = 0;
        for (i, (from, to, word)) in self.text.iter().enumerate() {
            let last = word.ends_with(['.', '!', '?', '…']);
            let step = if last { 0 } else { ((hash(i as i32, 3, 9 + z.seed) * 3.0) as i32 - 1 + (i as i32 % 2)).clamp(-1, 2) };
            place = if last { 0 } else { (place + step).clamp(-1, 4) };
            // steps of a scale in which nothing sounds wrong
            let tone = [-3.0, 0.0, 2.0, 4.0, 7.0, 9.0][(place + 1) as usize];
            let end = match () {
                _ if word.ends_with('?') => 5.0,
                _ if last => -3.0,
                _ => 0.0,
            };
            for (j, n) in notes.iter_mut().enumerate().skip((from / STEP) as usize) {
                let n0 = (tone + end * smooth(0.35, 1.0, (j as f32 * STEP - from) / (to - from).max(0.05))) * z.tune;
                *n = lerp(n0, n0.round(), z.metal);
            }
        }
        let mut f: [Tilt; 8] = Default::default();
        let [first, second, third, body, air, dull, nasal, husk] = &mut f;
        let (mut turn, mut note, mut loud, mut hiss) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        // from one swing of the cords to the next nothing is quite the same in a rough voice
        let (mut swing, mut off, mut weak) = (0i32, 0.0f32, 1.0f32);
        let (mut pipe, mut lips) = (0.0f32, 0.0f32);
        let mut tin = vec![0.0f32; (0.0047 * RATE) as usize];
        let slow = |ms: f32| 1.0 - (-1000.0 / (ms * RATE)).exp();
        let (glide, quick) = (slow(lerp(28.0, 3.0, z.metal)), slow(12.0));
        let short = 1.0 / z.size;
        self.wave = (0..(self.seconds() * RATE) as usize)
            .map(|i| {
                let t = i as f32 / RATE;
                let s = self.at(t);
                let j = ((t / STEP) as usize).min(self.air.len() - 1);
                note += (notes[j] + 1.6 * z.tune.min(1.0) * s.beat - note) * glide;
                loud += (self.air[j][0] * s.on - loud) * slow(9.0);
                hiss += (self.air[j][1] * s.on - hiss) * slow(6.0);
                let alive = 0.006 * (1.0 - z.metal) * (t * 34.0).sin() + 0.035 * z.shake * (TAU * 5.6 * t + (t * 3.1).sin()).sin();
                let hz = z.pitch * 2f32.powf(note / 12.0) * (1.0 + alive) * (1.0 + off);
                let dt = hz / RATE;
                turn += dt;
                if turn >= 1.0 {
                    turn -= 1.0;
                    swing += 1;
                    off = 0.07 * z.rough * (hash(swing, z.seed, 5) * 2.0 - 1.0);
                    weak = 1.0 - z.rough * (0.3 * hash(swing, z.seed, 6) + 0.45 * (swing % 2) as f32);
                }
                let one = saw(turn, dt);
                let tube = if z.metal > 0.0 { lerp(one, 0.8 * (one - saw((turn + 0.5).fract(), dt)), z.metal) } else { one };
                let cords = dull.go(tube * weak * (1.0 - z.breath), 1500.0, 0.8)[0]
                    + if z.breath > 0.0 { 0.75 * z.breath * husk.go(hash(i as i32, 78, 3) * 2.0 - 1.0, 2600.0, 0.8)[0] } else { 0.0 };
                // the mouth: the first resonance goes with the jaw, the second with the lips
                let a = first.go(cords, lerp(270.0, 820.0, s.open) * short, 0.09)[1];
                let b = second.go(cords, lerp(720.0, 2250.0, clamp01(s.wide)) * short, 0.07)[1];
                let c = third.go(cords, 2800.0 * short, 0.06)[1];
                let hum = body.go(cords, hz * 1.3, 0.5)[0];
                let mut out = 0.5 * a + 0.3 * b + 0.1 * c + 0.5 * hum * (1.0 - 0.8 * z.breath);
                if z.nose > 0.0 {
                    out = lerp(out, 0.2 * a + 0.6 * nasal.go(cords, 1150.0 * short, 0.045)[1] + 0.35 * b + 0.12 * c, z.nose);
                }
                if z.whistle > 0.0 {
                    // the lips bend the tone within a syllable
                    lips += (s.wide - 0.4 + 0.5 * s.open - lips) * quick;
                    pipe = (pipe + dt * (1.0 + 0.45 * lips)).fract();
                    out = lerp(out, 0.4 * ((TAU * pipe).sin() + 0.12 * (2.0 * TAU * pipe).sin()), z.whistle);
                }
                if z.metal > 0.0 {
                    // a tin around it: one short echo that goes round and round, and a hum that cuts it into pieces
                    let k = i % tin.len();
                    out = lerp(out, 0.62 * (out + 0.72 * tin[k]), z.metal);
                    tin[k] = out;
                    out *= 1.0 - 0.45 * z.metal * (0.5 + 0.5 * (TAU * 47.0 * t).sin());
                }
                let s = air.go(hash(i as i32, 77, 3) * 2.0 - 1.0, 5200.0, 0.35)[1];
                out * loud * (0.35 + 0.65 * smooth(0.0, 0.35, self.at(t).open)) + 0.05 * s * hiss
            })
            .collect();
        self
    }
}
