//! A small complete film: a set, a character made of whole drawings, words, music. Replace everything.
#![allow(dead_code)] // while you draft
use dedraw::*;
use std::{f32::consts::PI, sync::OnceLock};

const W: f32 = 1920.0;
const H: f32 = 1080.0;
// Picture and sound take their times from here: a landing falls on a beat, a new bar of four beats brings something new.
const TEMPO: f32 = 96.0;
const BEAT: f32 = 60.0 / TEMPO;
const TITLE: f32 = 4.0 * BEAT;
const END: f32 = 8.0 * BEAT;
/// Jumps of the bird: from, to, how high.
const HOPS: [(f32, f32, f32); 3] = [(2.0 * BEAT, 3.0 * BEAT, 0.3), (5.5 * BEAT, 6.0 * BEAT, 0.07), (6.5 * BEAT, 7.0 * BEAT, 0.07)];

/// What stands still. Painted once and kept.
fn set(a: &mut Art) {
    let (w, h) = (W, H);
    a.fill(&board(0.0, 0.0, w, h, 0.0, 1), |q| (mixc(hex("#8fc9dc"), hex("#f8e3b4"), smooth(0.0, h * 0.75, q[1])), 1.0));
    a.glow(p(w * 0.78, h * 0.26), h * 0.5, [1.0, 0.85, 0.5], 0.6);
    a.obj(&oval(p(w * 0.78, h * 0.26), h * 0.085, h * 0.085), &Mat::new("#ffd76a").glow(0.8), 5.0);
    for (y, c, s) in [(0.62, "#7fb59a", 3.0), (0.74, "#5f9a70", 9.0)] {
        let hill = blob(&[
            p(-200.0, h * 1.2),
            p(-200.0, h * (y + 0.06)),
            p(w * 0.25, h * (y - 0.04 + 0.01 * s)),
            p(w * 0.6, h * (y + 0.05)),
            p(w * 0.9, h * (y - 0.02)),
            p(w + 200.0, h * y),
            p(w + 200.0, h * 1.2),
        ]);
        a.obj(&hill, &Mat::new(c).round(60.0).flow(0.1, 90.0, 6.0).seed(s as i32), 5.0);
    }
}
/// Lines of the bird: 0 body, 1 wing, 2 beak, 3 tail, 4 legs. Every pose has the same lines with the same number of points.
fn poses() -> Vec<Drawing> {
    let v = |s: &[(f32, f32)]| -> Vec<P> { s.iter().map(|q| p(q.0, q.1)).collect() };
    vec![
        // stands
        vec![
            v(&[(-70., -60.), (-50., -140.), (10., -165.), (62., -130.), (72., -70.), (40., -18.), (-30., -14.)]),
            v(&[(-10., -90.), (-60., -80.), (-92., -48.), (-40., -44.)]),
            v(&[(60., -128.), (108., -112.), (62., -98.)]),
            v(&[(-60., -62.), (-112., -88.), (-120., -58.)]),
            v(&[(-8., -18.), (-8., 0.), (22., -18.), (22., 0.)]),
        ],
        // crouches
        vec![
            v(&[(-84., -44.), (-62., -106.), (8., -122.), (74., -98.), (88., -50.), (50., -8.), (-38., -6.)]),
            v(&[(-10., -62.), (-70., -62.), (-108., -36.), (-46., -24.)]),
            v(&[(70., -98.), (120., -76.), (76., -66.)]),
            v(&[(-74., -48.), (-122., -92.), (-138., -66.)]),
            v(&[(-14., -8.), (-14., 0.), (28., -8.), (28., 0.)]),
        ],
        // flies
        vec![
            v(&[(-60., -70.), (-46., -156.), (16., -196.), (66., -162.), (68., -92.), (30., -36.), (-30., -34.)]),
            v(&[(-6., -110.), (-60., -176.), (-124., -196.), (-52., -96.)]),
            v(&[(62., -164.), (112., -166.), (68., -134.)]),
            v(&[(-52., -62.), (-104., -40.), (-96., -14.)]),
            v(&[(-14., -36.), (-30., -12.), (12., -36.), (-4., -10.)]),
        ],
    ]
}
fn bird(a: &mut Art, d: &Drawing, t: f32) {
    let red = Mat::new("#e8604a").round(46.0);
    for i in 0..2 {
        a.pen(&line(&d[4][i * 2..i * 2 + 2]), 7.0, hex("#5a3428"));
    }
    a.obj(&blob(&d[3]), &red.round(12.0).seed(3), 5.0);
    a.obj(&blob(&d[0]), &red, 6.0);
    a.clip(&blob(&d[0]), |a| a.soft(&blob(&d[0]).mv(26.0, 62.0), hex("#fff0d0"), 0.75, 9.0));
    a.obj(&blob(&d[1]), &red.round(14.0).seed(5), 5.0);
    a.obj(&blob(&d[2]), &Mat::new("#f2b03c").round(9.0), 4.5);
    let e = mix2(d[2][0], p(d[0][2][0], d[0][2][1] + 26.0), 0.55);
    let shut = blink(t, &[0.7, 2.7, 4.0]);
    a.tone(&oval(e, 9.0 + 2.0 * shut, lerp(11.0, 2.0, shut)), hex("#2a1620"), 1.0);
    a.tone(&oval(p(e[0] + 3.0, e[1] - 4.0), 3.2, 3.6), [1.0; 3], 1.0 - shut);
}

static SET: OnceLock<Art> = OnceLock::new();
static FONT: OnceLock<Font> = OnceLock::new();

fn main() {
    Film { width: W as usize, height: H as usize, fps: 60, seconds: END, look: look("painted") }.run(
        |t, scale| {
            let mut a = SET
                .get_or_init(|| {
                    let mut a = Art::new(W as usize, H as usize, scale);
                    a.ambient = [0.42, 0.42, 0.5];
                    a.lamps = vec![Lamp { at: [W * 0.8, H * 0.1, 700.0], color: [1.0, 0.93, 0.78], power: 1.1, reach: 2600.0 }];
                    set(&mut a);
                    a
                })
                .clone();
            a.time = t;
            let size = H.min(W) / 1080.0 * 1.7;
            // a cloud passes, so that the set lives too
            a.with(Aff::at(p(W * 0.12 + t * 26.0, H * 0.22), 0.0, size * 0.8, size * 0.8), |a| {
                let puffs = [(-88.0, 2.0, 66.0, 30.0), (-14.0, -24.0, 66.0, 54.0), (74.0, -4.0, 80.0, 36.0)].map(|(x, y, w, h)| oval(p(x, y), w, h));
                a.form(&puffs.each_ref(), &Mat::new("#fff8ea").shade("#c3d8e0", "#8fa9ba").round(30.0), None)
            });
            // the bird crouches before a jump, flies, sinks in on landing, rises again
            let mut plan = vec![(0.0, 0, 0.1)];
            let (mut x, mut up) = (W * 0.26, 0.0);
            for (i, (from, to, high)) in HOPS.into_iter().enumerate() {
                plan.extend([(from - 0.24, 1, 0.2), (from, 2, 0.13), (to - 0.02, 1, 0.08), (to + 0.08, 0, 0.26)]);
                let u = clamp01((t - from) / (to - from));
                up += 4.0 * u * (1.0 - u) * high * H * smooth(0.0, 0.16, u); // the legs push first, at once it would jerk
                x += if i == 0 { u * W * 0.24 } else { 0.0 };
            }
            // the body leads, wing and tail come behind it
            let mut d = Reel { keys: &poses(), plan: &plan }.loose(t, |line| [0.0, 0.06, 0.02, 0.09, 0.0][line]);
            redraw(&mut d, t, 0.8);
            let (ground, breath) = (H * 0.86, 1.0 + 0.012 * (t * 3.6).sin());
            a.soft(&oval(p(x, ground), 120.0 * size * (1.0 - 0.4 * up / H), 16.0 * size), hex("#1c2a3c"), 0.5 - 0.6 * up / H, 10.0);
            a.with(Aff::at(p(x, ground - up), 0.0, size / breath, size * breath), |a| a.steady(1, |a| bird(a, &d, t)));
            // every letter jumps out with its note
            let f = FONT.get_or_init(|| Font::find("sans bold"));
            for (i, l) in f.letters("Hello", p(W * 0.5, H * 0.3), H.min(W) * 0.2).iter().enumerate() {
                let u = t - TITLE - i as f32 * BEAT / 4.0;
                if u > 0.0 {
                    let k = 1.0 - (-u * 9.0).exp() * (u * 17.0).cos(); // a spring
                    let sway = 0.03 * (t * 2.4 + i as f32 * PI / 3.0).sin();
                    a.with(Aff::at(l.at, sway, k, k), |a| {
                        a.steady(10 + i as i32, |a| a.glyph(l, &Mat::new("#fff4dc").round(12.0).seed(i as i32), 7.0))
                    });
                }
            }
            a.finish(0.5, 0.045, 0.35, (t * 12.0) as i32);
            a
        },
        || {
            let mut s = Sound::new(END);
            // chosen for this bird, not for your film: `references/sound.md` has eleven kinds and says how to choose
            s.band(Feel::Dream, 0.0, TEMPO, "F+G C", 0.9);
            s.tune(Voice::Clarinet, 0.0, TEMPO, "A4:.5 C5:.5 F5:.75 E5:.25 D5:1.5 -:.5 | C5:.25 E5:.25 G5:.25 B5:.25 C6:1.5 G5:.5 C6:1", 0.8);
            for (from, to, high) in HOPS {
                s.drop(from, 300.0, 420.0 + 1000.0 * high, 0.22, 0.12 + 0.5 * high);
                s.foot(to, 0.3, 0.8 + high, 0.0);
            }
            Some(s)
        },
    );
}
