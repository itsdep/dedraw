//! Eleven kinds of music, about ten seconds each, and a look that suits each of them. Only the band plays: a film adds a tune, a voice, noises.
//! Take tempo and chords from here and change both: the engine plays the same feel in another way for other chords.
use dedraw::*;
use std::sync::OnceLock;

const W: f32 = 1920.0;
const H: f32 = 1080.0;
/// Silence between two of them.
const REST: f32 = 0.7;

/// feel, name, tempo, chords, look, sky above and below, letters
type Kind = (Feel, &'static str, f32, &'static str, &'static str, [&'static str; 3]);
const ALL: [Kind; 11] = [
    (Feel::Chip, "Chip", 148.0, "Am F C G Am F E7 Am:1", "pixel", ["#2c2c6c", "#6a5cc8", "#ffd23c"]),
    (Feel::Synth, "Synth", 104.0, "F#m D A E F#m:1", "neon", ["#0a0820", "#1c0c3c", "#ff3b9a"]),
    (Feel::Beat, "Beat", 86.0, "Em7 Em7 Am7 B7:1", "flat", ["#f0c848", "#f0a040", "#28283c"]),
    (Feel::Saloon, "Saloon", 176.0, "C C G7 G7 C C7 F+G7 C:1", "engraving", ["#efe2c4", "#e0cca0", "#4a3424"]),
    (Feel::Tension, "Tension", 74.0, "Dm Dm A7:1", "chalk", ["#1c2430", "#28323c", "#d8e4e8"]),
    (Feel::Epic, "Epic", 126.0, "Dm Bb F C Dm:1", "painted", ["#5c2030", "#e87c3c", "#ffe08c"]),
    (Feel::Stroll, "Stroll", 104.0, "G D/F# Em7 Cmaj7 G:1", "cartoon", ["#8fd0f0", "#e8f4c8", "#e8604a"]),
    (Feel::Chase, "Chase", 152.0, "Am Dm E7 Am Dm E7 Am:1", "comic", ["#ffdc4c", "#ff9c3c", "#e03c3c"]),
    (Feel::Lofi, "Lofi", 78.0, "Am9 Fmaj7 Cmaj7:3", "watercolor", ["#a8b8d8", "#e8d0d8", "#5c5c94"]),
    (Feel::Calm, "Calm", 72.0, "C G/B Am:3", "papercut", ["#c8dcd0", "#f4ecd8", "#4c8478"]),
    (Feel::Dream, "Dream", 84.0, "Eb Bb Cm Ab:1", "clay", ["#8c84d0", "#f0b8d0", "#fff0c0"]),
];
/// From when to when each one plays.
fn plan() -> &'static ([(f32, f32); 11], f32) {
    static PLAN: OnceLock<([(f32, f32); 11], f32)> = OnceLock::new();
    PLAN.get_or_init(|| {
        let (mut s, mut t) = (Sound::new(0.1), 0.0);
        let all = ALL.map(|k| {
            let from = t;
            t = s.band(k.0, from, k.2, k.3, 0.0) + REST;
            (from, t)
        });
        (all, t)
    })
}
fn scene(t: f32, scale: f32) -> Art {
    let i = plan().0.iter().rposition(|q| t >= q.0).unwrap_or(0);
    let (_, name, bpm, _, style, [up, down, ink]) = ALL[i];
    let (u, beat) = (t - plan().0[i].0, 60.0 / bpm);
    let mut a = Art::styled(look(style), W as usize, H as usize, scale);
    a.time = t;
    a.ambient = [0.55; 3];
    a.lamps = vec![Lamp { at: [W * 0.7, 0.0, 800.0], color: [1.0, 0.95, 0.85], power: 0.9, reach: 2600.0 }];
    a.fill(&board(0.0, 0.0, W, H, 0.0, 1), |q| (mixc(hex(up), hex(down), q[1] / H), 1.0));
    static FONT: OnceLock<Font> = OnceLock::new();
    let f = FONT.get_or_init(|| Font::find("sans bold"));
    let glow = if style == "neon" { 7.0 } else { 0.0 };
    // the letters hop one after another, each on its beat
    let all = f.letters(name, p(W * 0.5, H * 0.52), 330.0);
    let far = plan().0[i].1 - REST - plan().0[i].0;
    for (k, l) in all.iter().enumerate() {
        let b = u / beat - k as f32 * 4.0 / all.len() as f32;
        let hop = if b > 0.0 && u < far { let v = (b % 4.0).min(1.0); 4.0 * v * (1.0 - v) } else { 0.0 };
        a.with(Aff::at(p(l.at[0], l.at[1] - 90.0 * hop), 0.0, 1.0, 1.0), |a| a.steady(k as i32, |a| a.glyph(l, &Mat::new(ink).round(14.0).glow(glow), 7.0)));
    }
    // four lamps for the four beats of a bar
    let now = (u / beat) as usize % 4;
    for k in 0..4 {
        let on = k == now && u < far;
        let r = if on { 34.0 - 12.0 * (u / beat).fract() } else { 16.0 };
        a.obj(&oval(p(W * 0.5 + (k as f32 - 1.5) * 130.0, H * 0.78), r, r), &Mat::new(ink).round(12.0).glow(if on { glow } else { 0.0 }), 5.0);
    }
    a.finish(0.4, 0.04, 0.3, (t * 12.0) as i32);
    a
}
fn main() {
    let end = plan().1;
    Film { width: W as usize, height: H as usize, fps: 60, seconds: end, look: look("painted") }.run(scene, || {
        let mut s = Sound::new(end);
        for (k, (from, _)) in ALL.iter().zip(plan().0) {
            s.band(k.0, from, k.2, k.3, 0.9);
        }
        Some(s)
    });
}
