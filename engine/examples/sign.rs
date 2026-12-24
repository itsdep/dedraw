//! An animated title: letters fall, bounce and light up over wet ground, each on its own note.
use dedraw::*;
use std::sync::OnceLock;

const TEXT: &str = "OPEN LATE";
const TEMPO: f32 = 84.0;
const BEAT: f32 = 60.0 / TEMPO;
const END: f32 = 8.0 * BEAT;
const GROUND: f32 = 760.0;
const FALL: f32 = 0.35;
static FONT: OnceLock<Font> = OnceLock::new();

/// When a letter hits the ground: four on every beat, the last one on the third. The first is in the air in the very first picture.
fn hit(i: usize) -> f32 {
    (0.25 + i as f32 / 4.0) * BEAT
}
/// One tube is tired and flickers. The picture and the buzz ask the same question.
fn tired(t: f32) -> bool {
    t > 4.0 * BEAT && t < 5.5 * BEAT && noise(t * 13.0, 0.5, 4) < 0.45
}

fn main() {
    Film { width: 1920, height: 1080, fps: 60, seconds: END, look: look("neon") }.run(
        |t, scale| {
            let mut a = Art::new(1920, 1080, scale);
            a.ambient = [0.4; 3];
            a.lamps = vec![Lamp { at: [960.0, 150.0, 600.0], color: [0.8, 0.8, 1.0], power: 0.8, reach: 1300.0 }];
            a.fill(&board(0.0, 0.0, 1920.0, 1080.0, 0.0, 1), |_| (hex("#0a0820"), 1.0));
            let font = FONT.get_or_init(|| Font::find("sans bold"));
            for (i, l) in font.letters(TEXT, p(960.0, GROUND - 50.0), 310.0).iter().enumerate() {
                let u = t - hit(i);
                if u < -FALL {
                    continue;
                }
                let y = if u < 0.0 { -800.0 * (1.0 - (1.0 + u / FALL).powi(2)) } else { -130.0 * (u * 9.0).sin().abs() * (-u * 4.5).exp() };
                let off = i == 6 && tired(t);
                // the tube warms up after the blow, then the light only breathes
                let warm = 12.0 * (1.0 - 0.6 * (-u.max(0.0) * 3.0).exp()) + 0.8 * (t * 5.0 + i as f32).sin();
                let mat = Mat::new(if off { "#3a3058" } else { ["#ff3b7a", "#ffb02e", "#39e0ff"][i % 3] });
                let turn = (hash(i as i32, 2, 2) - 0.5) * 0.5 * (-(u + FALL) * 3.4).exp() * ((u + FALL) * 7.0).cos();
                a.with(Aff::at(p(l.at[0], l.at[1] + y), turn, 1.0, 1.0), |a| a.glyph(l, &mat, if off { 0.0 } else { warm }));
            }
            // sparks where a letter hits the ground
            for (i, l) in font.letters(TEXT, p(960.0, GROUND - 50.0), 310.0).iter().enumerate() {
                let u = t - hit(i);
                for k in (0..9).filter(|_| u > 0.0 && u < 0.7) {
                    let (h, r) = (hash(i as i32, k, 5), hash(i as i32, k, 6));
                    let fly = |u: f32| p(l.at[0] + (h - 0.5) * 900.0 * u, GROUND - 14.0 - (330.0 + 420.0 * r) * u + 1500.0 * u * u);
                    if fly(u)[1] < GROUND {
                        a.pen(&line(&[fly((u - 0.045).max(0.0)), fly(u - 0.02), fly(u)]), 5.0 * (1.0 - u / 0.7) + 1.0, hex("#fff2c0"));
                    }
                }
            }
            a.mirror(GROUND, t, |_| 0.6);
            a.bloom(0.6, 28.0, 0.6);
            a.finish(0.0, 0.03, 0.3, (t * 12.0) as i32);
            a
        },
        || {
            let mut s = Sound::new(END);
            s.band(Feel::Synth, 0.0, TEMPO, "Am9 Fmaj7", 0.95);
            for (i, n) in ["A4", "C5", "E5", "G5", "A5", "C6", "E6", "G6"].iter().enumerate() {
                s.play(Voice::Rhodes, hit(i), n, 1.2, 0.8, i as f32 * 0.16 - 0.55);
                s.knock(hit(i), 190.0 + 14.0 * i as f32, 0.5);
            }
            s.tune(Voice::Rhodes, 4.0 * BEAT, TEMPO, "-:1.5 E5:.5 C5:.5 A4:1.5", 0.7);
            s.make(4.0 * BEAT, 1.5 * BEAT, 0.4, 0.3, |u, i| {
                if tired(4.0 * BEAT + u) {
                    ((u * 100.0).fract() - 0.5) * 0.05 + (hash(i as i32, 0, 1) - 0.5) * 0.03
                } else {
                    0.0
                }
            });
            Some(s)
        },
    );
}
