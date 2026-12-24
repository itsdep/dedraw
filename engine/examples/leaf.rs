//! An explainer for a phone screen: why leaves turn yellow. Captions, a cutaway, characters for things nobody can see.
use dedraw::*;
use std::f32::consts::PI;
use std::sync::OnceLock;

const W: f32 = 1080.0;
const H: f32 = 1920.0;
// 72 beats a minute, four beats a bar: every part of the story starts with a bar or on a beat of it
const TEMPO: f32 = 72.0;
const BEAT: f32 = 60.0 / TEMPO;
const IN: f32 = 4.0 * BEAT; // into the leaf
const COLD: f32 = 8.0 * BEAT;
const GO: f32 = 9.5 * BEAT; // the green ones leave
const OUT: f32 = 13.0 * BEAT; // back outside
const FALL: f32 = 14.0 * BEAT;
const LAND: f32 = 16.0 * BEAT;
const END: f32 = 19.0 * BEAT;

fn v(s: &[(f32, f32)]) -> Vec<P> {
    s.iter().map(|q| p(q.0, q.1)).collect()
}
fn green() -> Mat {
    Mat::new("#5fa345").shade("#2f6b43", "#1c3f3a").lit("#b8d86a")
}
fn yellow() -> Mat {
    Mat::new("#f2b12e").shade("#c9702a", "#6a3030").lit("#ffe27a")
}
fn blend(a: Mat, b: Mat, u: f32) -> Mat {
    Mat { deep: mixc(a.deep, b.deep, u), dark: mixc(a.dark, b.dark, u), base: mixc(a.base, b.base, u), light: mixc(a.light, b.light, u), ..a }
}

fn sheet(scale: f32) -> Art {
    let mut a = Art::new(W as usize, H as usize, scale);
    a.ambient = [0.4, 0.4, 0.46];
    a.lamps = vec![Lamp { at: [220.0, 100.0, 900.0], color: [1.0, 0.94, 0.82], power: 1.15, reach: 2600.0 }];
    a
}
/// The leaf hangs from 0,0 downwards, 620 long. `u`: 0 green, 1 yellow.
fn leaf(a: &mut Art, u: f32, curl: f32) {
    let half = [(10.0, 60.0), (120.0, 96.0), (196.0, 190.0), (214.0, 300.0), (170.0, 430.0), (84.0, 540.0)];
    let mut edge = vec![];
    for (i, q) in half.iter().enumerate() {
        edge.push(p(q.0 * (1.0 - curl * 0.3), q.1));
        if i < 5 {
            let n = half[i + 1];
            edge.push(p((q.0 + n.0) / 2.0 * (1.0 - curl * 0.3) + 20.0, (q.1 + n.1) / 2.0 + 14.0));
        }
    }
    edge.push(p(-20.0 * curl, 630.0));
    for (i, q) in half.iter().enumerate().rev() {
        if i < 5 {
            let n = half[i + 1];
            edge.push(p(-(q.0 + n.0) / 2.0 * (1.0 + curl * 0.1) - 20.0, (q.1 + n.1) / 2.0 + 14.0));
        }
        edge.push(p(-q.0 * (1.0 + curl * 0.1), q.1));
    }
    let s = blob(&edge);
    let m = blend(green(), yellow(), u).round(36.0).flow(1.2, 60.0, 6.0);
    a.obj(
        &tube(&line(&v(&[(0., -96.), (8., -30.), (0., 70.)])), |k| 15.0 - 5.0 * k),
        &blend(Mat::new("#6b8a3c"), Mat::new("#a8702c"), u).round(6.0),
        5.0,
    );
    a.obj(&s, &m, 7.0);
    a.clip(&s, |a| {
        // the green goes first from the edge, last along the veins
        if u > 0.02 && u < 0.98 {
            for i in 0..11 {
                let y = 90.0 + i as f32 * 46.0;
                for d in [-1.0, 1.0] {
                    a.soft(&oval(p(d * 26.0, y), 46.0 * (1.0 - u) + 8.0, 30.0), green().base, 0.75 * (1.0 - u), 12.0);
                }
            }
        }
        let vein = mixc(m.base, m.light, 0.75);
        a.brush(&line(&[p(0.0, 40.0), p(6.0, 320.0), p(-14.0 * curl, 620.0)]), &Brush::of(vein, 15.0).dry(0.1).taper(0.0, 0.7));
        for i in 0..6 {
            let y = 110.0 + i as f32 * 76.0;
            for d in [-1.0f32, 1.0] {
                a.brush(
                    &line(&[p(2.0, y), p(d * 80.0, y - 8.0 + 12.0 * i as f32 * 0.4), p(d * 190.0, y - 66.0 + i as f32 * 14.0)]),
                    &Brush::of(vein, 8.0).dry(0.1).taper(0.0, 0.7),
                );
            }
        }
    });
}

/// What lives in the leaf. `look`: where the eyes point, `mood`: -1 freezes, 0 calm, 1 happy.
fn bead(a: &mut Art, at: P, r: f32, m: &Mat, look: P, mood: f32, squash: f32, seed: i32, t: f32) {
    a.with(Aff::at(at, (hash(seed, 1, 1) - 0.5) * 0.3, 1.0 + squash, 1.0 - squash), |a| {
        let s = blob(
            &(0..8)
                .map(|i| {
                    let g = i as f32 * PI / 4.0;
                    let k = r * (0.95 + 0.1 * hash(i, seed, 2));
                    p(g.cos() * k, g.sin() * k)
                })
                .collect::<Vec<_>>(),
        );
        a.obj(&s, &m.round(r * 0.8).gloss(0.6).seed(seed), 5.0);
        // some press their eyes shut in the cold
        let fear = if hash(seed, 4, 4) > 0.5 { smooth(-0.2, -0.6, mood) } else { 0.0 };
        let shut = blink((t + hash(seed, 3, 3) * 4.0) % 3.7, &[0.3]).max(fear);
        for d in [-1.0f32, 1.0] {
            let e = p(d * r * 0.33 + look[0] * r * 0.12, -r * 0.12 + look[1] * r * 0.12);
            if shut > 0.85 {
                a.pen(
                    &line(&[p(e[0] - r * 0.17, e[1] - r * 0.04 * d), p(e[0], e[1] + r * 0.03), p(e[0] + r * 0.17, e[1] + r * 0.04 * d)]),
                    r * 0.09,
                    hex("#2a1a24"),
                );
                continue;
            }
            let white = oval(e, r * 0.2, r * 0.24 * (1.0 - shut));
            a.tone(&white, hex("#fffaf0"), 1.0);
            a.clip(&white, |a| {
                a.tone(&oval(p(e[0] + look[0] * r * 0.08, e[1] + look[1] * r * 0.1), r * 0.12, r * 0.14), hex("#2a1a24"), 1.0);
                a.tone(&oval(p(e[0] + look[0] * r * 0.08 - r * 0.04, e[1] + look[1] * r * 0.1 - r * 0.06), r * 0.04, r * 0.045), [1.0; 3], 1.0);
            });
        }
        let y = r * 0.3 + look[1] * r * 0.08;
        let x = look[0] * r * 0.12;
        let open = smooth(0.25, 1.0, mood);
        if open > 0.05 {
            let low = y + r * 0.22 * open;
            let s =
                blob(&[p(x - r * 0.24, y), p(x - r * 0.24, y), p(x + r * 0.24, y), p(x + r * 0.24, y), p(x + r * 0.12, low), p(x - r * 0.12, low)]);
            a.tone(&s, hex("#7a2430"), 1.0);
        } else {
            // a small smile that begins to tremble
            let k = smooth(0.0, -0.8, mood);
            let wave = r * 0.04 * k * (t * 24.0 + seed as f32).sin();
            let at = |u: f32, calm: f32, cold: f32| p(x + r * u, y + r * lerp(calm, cold, k) + wave * (u * 40.0).sin());
            a.pen(&line(&[at(-0.2, 0.0, 0.08), at(-0.07, 0.08, 0.02), at(0.07, 0.08, 0.1), at(0.2, 0.0, 0.03)]), r * 0.08, hex("#2a1a24"));
        }
    });
}

fn outside(a: &mut Art) {
    a.fill(&board(0.0, 0.0, W, H, 0.0, 1), |q| (mixc(hex("#a9d3dc"), hex("#f7e6c0"), smooth(100.0, 1400.0, q[1])), 1.0));
    for (i, (x, y, k)) in [(200.0, 330.0, 1.0), (900.0, 520.0, 1.3), (130.0, 900.0, 0.8)].iter().enumerate() {
        a.with(Aff::at(p(*x, *y), 0.0, *k, *k), |a| {
            a.obj(
                &blob(&v(&[(-130., 20.), (-110., -22.), (-60., -34.), (-26., -72.), (40., -64.), (70., -26.), (124., -14.), (134., 20.)])),
                &Mat::new("#fff8ea").shade("#cddbe0", "#8fa6b8").round(26.0).seed(i as i32),
                4.0,
            )
        });
    }
    for (y, c, s) in [(1330.0, "#c3c67a", 3), (1450.0, "#a3a552", 5)] {
        let d = if s == 3 { 1.0 } else { -1.0 };
        a.obj(
            &blob(&[p(-200.0, 2300.0), p(-200.0, y), p(260.0, y - 60.0 * d), p(700.0, y + 40.0 * d), p(1280.0, y - 50.0 * d), p(1280.0, 2300.0)]),
            &Mat::new(c).round(50.0).flow(0.1, 90.0, 6.0).seed(s),
            5.0,
        );
    }
    // far trees, already yellow and red
    for (i, (x, y, r, c)) in
        [(120.0, 1240.0, 92.0, "#e0893a"), (270.0, 1210.0, 70.0, "#c9523a"), (900.0, 1250.0, 100.0, "#d8a03a"), (1020.0, 1220.0, 76.0, "#c9523a")]
            .iter()
            .enumerate()
    {
        a.obj(&board(x - 9.0, *y, 18.0, r + 60.0, 2.0, i as i32), &Mat::new("#6a4434").round(7.0), 4.0);
        a.obj(
            &blob(
                &(0..9)
                    .map(|k| {
                        let g = k as f32 * 2.0 * PI / 9.0;
                        let q = r * (0.9 + 0.25 * hash(k, i as i32, 5));
                        p(x + g.cos() * q, y - 20.0 + g.sin() * q * 1.1)
                    })
                    .collect::<Vec<_>>(),
            ),
            &Mat::new(c).round(r * 0.7).seed(i as i32),
            5.0,
        );
    }
    // heap of fallen leaves
    for i in 0..70 {
        let (x, k) = (hash(i, 1, 8) * W, hash(i, 2, 8));
        let y = 1640.0 + k * 230.0;
        a.with(Aff::at(p(x, y), hash(i, 3, 8) * 6.3, 0.9 + k * 0.5, 0.6 + k * 0.4), |a| {
            a.obj(
                &blob(&v(&[(-46., 0.), (-16., -22.), (26., -18.), (52., 0.), (24., 20.), (-18., 20.)])),
                &Mat::new(["#e0893a", "#c9523a", "#e8b23c", "#a85a34"][i as usize % 4]).round(9.0).seed(i),
                4.0,
            )
        });
    }
}
fn branch(a: &mut Art) {
    let bark = Mat::new("#7a5040").round(16.0).flow(0.15, 70.0, 5.0);
    a.obj(&tube(&line(&v(&[(1160., 470.), (900., 500.), (700., 540.), (540., 566.), (420., 548.)])), |u| 58.0 - 44.0 * u), &bark, 6.0);
    a.obj(&tube(&line(&v(&[(820., 512.), (770., 460.), (742., 412.)])), |u| 26.0 - 16.0 * u), &bark, 5.0);
    for (x, y, r, k) in [(430.0, 552.0, 1.2, 0.3), (930.0, 500.0, -0.3, 0.36)] {
        a.with(Aff::at(p(x, y), r, k, k), |a| leaf(a, 0.75, 0.3));
    }
}
fn hedgehog(a: &mut Art, t: f32, look: P, joy: f32, nod: f32, squash: f32) {
    let at = p(400.0, 1650.0);
    a.with(Aff::at(p(at[0], at[1] + 105.0 * squash), 0.0, 1.45 * (1.0 + squash * 0.6), 1.45 * (1.0 - squash)), |a| {
        let quill = Mat::new("#7d5a4c").shade("#4a3440", "#2a1c30").lit("#c99a74");
        a.soft(&oval(p(0.0, 74.0), 170.0, 20.0), hex("#2a1620"), 0.5, 10.0);
        for ring in 0..4 {
            for i in 0..15 {
                let g = PI * (1.02 + i as f32 / 14.0 * 0.96) + ring as f32 * 0.03;
                let r = 126.0 - ring as f32 * 22.0;
                let b = p(-14.0 + g.cos() * r, 56.0 + g.sin() * r * 0.95);
                let tip = p(b[0] + g.cos() * 44.0 + 6.0, b[1] + g.sin() * 40.0);
                let n = p(-g.sin() * 13.0, g.cos() * 13.0);
                a.obj(&cut(&[p(b[0] - n[0], b[1] - n[1]), tip, p(b[0] + n[0], b[1] + n[1])], 1.0, i), &quill.round(6.0).seed(i + ring), 3.6);
            }
        }
        a.obj(&blob(&v(&[(-110., 62.), (-104., 0.), (-60., -46.), (0., -50.), (50., -16.), (60., 66.)])), &quill.round(40.0), 0.0);
        // face
        let skin = Mat::new("#f0cda2").shade("#b98068", "#6a4048");
        for x in [-40.0, 40.0] {
            a.obj(&oval(p(x, 74.0), 24.0, 13.0), &skin.round(9.0), 4.0);
        }
        a.with(Aff::at(p(20.0, 40.0), nod, 1.0, 1.0).mul(Aff::at(p(-20.0, -40.0), 0.0, 1.0, 1.0)), |a| {
            a.obj(&oval(p(24.0, -28.0), 17.0, 19.0), &skin.round(9.0), 4.0);
            a.obj(
                &blob(&v(&[(-6., 66.), (0., 6.), (34., -26.), (80., -16.), (112., 14.), (150., 30.), (146., 48.), (100., 66.), (50., 74.)])),
                &skin.round(30.0),
                5.0,
            );
            a.obj(&oval(p(150.0, 32.0), 14.0, 12.0), &Mat::new("#3a2430").round(9.0).gloss(1.0), 0.0);
            let e = p(76.0, 14.0);
            let shut = blink(t % 3.1, &[0.4]);
            if shut > 0.85 {
                a.pen(&line(&[p(e[0] - 12.0, e[1]), p(e[0], e[1] + 4.0), p(e[0] + 12.0, e[1])]), 5.0, hex("#2a1a24"));
            } else {
                let white = oval(p(e[0], e[1] + 3.0 * shut), 17.0, 19.0 * (1.0 - shut));
                a.obj(&white, &Mat::new("#fffaf0").round(4.0), 3.0);
                a.clip(&white, |a| {
                    let q = p(e[0] + look[0] * 7.0, e[1] + look[1] * 8.0);
                    a.tone(&oval(q, 9.5, 11.0), hex("#2a1a24"), 1.0);
                    a.tone(&oval(p(q[0] - 3.0, q[1] - 4.0), 3.2, 3.6), [1.0; 3], 1.0);
                });
            }
            if joy > 0.05 {
                let low = 45.0 + 17.0 * joy;
                a.tone(&blob(&[p(94.0, 46.0), p(94.0, 46.0), p(130.0, 44.0), p(130.0, 44.0), p(120.0, low), p(104.0, low)]), hex("#7a2430"), 1.0);
            } else {
                a.pen(&line(&v(&[(98., 50.), (114., 56.), (130., 48.)])), 4.4, hex("#2a1a24"));
            }
            a.soft(&oval(p(66.0, 46.0), 17.0, 9.0), hex("#e8705a"), 0.45, 5.0);
        });
    });
}
/// The wall of the leaf from inside: cells.
fn inside(a: &mut Art) {
    a.fill(&board(0.0, 0.0, W, H, 0.0, 1), |_| (hex("#2f6b43"), 1.0));
    for j in 0..9 {
        for i in 0..6 {
            let c = p(i as f32 * 232.0 - 60.0 + (j % 2) as f32 * 116.0, j as f32 * 236.0 - 10.0);
            let k = i + j * 7;
            a.obj(
                &blob(
                    &(0..6)
                        .map(|n| {
                            let g = n as f32 * PI / 3.0 + 0.52;
                            let r = 122.0 + 8.0 * hash(n, k, 2);
                            p(c[0] + g.cos() * r, c[1] + g.sin() * r)
                        })
                        .collect::<Vec<_>>(),
                ),
                &Mat::new(if hash(k, 2, 2) > 0.5 { "#94bf62" } else { "#86b45a" }).shade("#4f8a4a", "#2a5a40").round(28.0).seed(k),
                5.0,
            );
        }
    }
    vein(a, 0.0);
}
/// The way to the stem runs through the middle.
fn vein(a: &mut Art, u: f32) {
    let (g, y) = (Mat::new("#cfe39a").shade("#8fb866", "#4f8a4a"), Mat::new("#ffe9a6").shade("#e0a840", "#a86a30"));
    for i in 0..5 {
        for d in [-1.0f32, 1.0] {
            let q = 420.0 + i as f32 * 340.0;
            a.obj(
                &tube(&line(&[p(W / 2.0, q + 60.0), p(W / 2.0 + d * 260.0, q - 20.0), p(W / 2.0 + d * 640.0, q - 200.0)]), |k| 62.0 - 34.0 * k),
                &blend(g, y, u).round(14.0),
                5.0,
            );
        }
    }
    a.obj(
        &tube(&line(&[p(W / 2.0, -80.0), p(W / 2.0 - 14.0, 700.0), p(W / 2.0 + 10.0, 1300.0), p(W / 2.0, 2020.0)]), |k| 170.0 + 40.0 * k),
        &blend(g, y, u).round(40.0),
        6.0,
    );
    a.tone(
        &tube(&line(&[p(W / 2.0, -80.0), p(W / 2.0 - 14.0, 700.0), p(W / 2.0 + 10.0, 1300.0), p(W / 2.0, 2020.0)]), |k| 104.0 + 30.0 * k),
        mixc(hex("#7fae5c"), hex("#e8b44c"), u),
        1.0,
    );
}
fn snow(a: &mut Art, time: f32, k: f32) {
    if k <= 0.0 {
        return;
    }
    for i in 0..26 {
        let h = hash(i, 1, 3);
        let y = (hash(i, 2, 3) * 2300.0 + time * (170.0 + 160.0 * h)) % 2300.0 - 190.0;
        let x = hash(i, 3, 3) * W + (time * 1.4 + h * 9.0).sin() * 50.0;
        let r = (17.0 + 20.0 * h) * k;
        a.with(Aff::at(p(x, y), time * (h - 0.5) * 2.0, 1.0, 1.0), |a| {
            let star: Vec<P> = (0..12)
                .map(|n| {
                    let g = n as f32 * PI / 6.0;
                    let r = if n % 2 == 0 { r } else { r * 0.42 };
                    p(g.cos() * r, g.sin() * r)
                })
                .collect();
            a.obj(&cut(&star, 0.6, i), &Mat::new("#f6fbff").round(3.0), 3.0);
        });
    }
}
fn caption(a: &mut Art, text: &str, y: f32, show: f32, hide: f32, t: f32) {
    let u = seg(t, show, show + 0.4) * (1.0 - seg(t, hide - 0.25, hide));
    if u <= 0.0 {
        return;
    }
    let f = FONT.get_or_init(|| Font::find("sans bold"));
    let text = f.wrap(text, 84.0, 860.0);
    let rows = text.lines().count() as f32;
    let wide = text.lines().map(|l| f.width(l, 84.0)).fold(0.0, f32::max);
    let swing = (u * PI).sin() * 0.05;
    a.with(Aff::at(p(W / 2.0, y - 560.0 * (1.0 - u)), -0.012 + swing, 1.0, 1.0), |a| {
        a.obj(
            &board(-wide / 2.0 - 48.0, -92.0, wide + 96.0, rows * 97.0 + 42.0, 4.0, 7),
            &Mat::new("#fdf3dc").shade("#e0c9a4", "#a88468").round(6.0),
            6.0,
        );
        a.words(f, &text, p(0.0, 0.0), 84.0, hex("#33202c"));
    });
}
static FONT: OnceLock<Font> = OnceLock::new();
static OUTSIDE: OnceLock<Art> = OnceLock::new();
static INSIDE: OnceLock<Art> = OnceLock::new();

/// Where the beads sit: (place, size, is it green)
fn crowd() -> Vec<(P, f32, bool)> {
    let mut o = vec![];
    for (x, y, r) in [(300.0, 980.0, 104.0), (760.0, 900.0, 98.0), (500.0, 1200.0, 112.0), (230.0, 1500.0, 96.0), (850.0, 1430.0, 106.0)] {
        o.push((p(x, y), r, false));
    }
    for (x, y, r) in [
        (170.0, 800.0, 120.0),
        (430.0, 850.0, 138.0),
        (690.0, 770.0, 124.0),
        (930.0, 850.0, 130.0),
        (180.0, 1090.0, 134.0),
        (610.0, 1040.0, 142.0),
        (890.0, 1130.0, 136.0),
        (380.0, 1300.0, 136.0),
        (700.0, 1330.0, 140.0),
        (130.0, 1390.0, 116.0),
        (960.0, 1590.0, 128.0),
        (330.0, 1610.0, 140.0),
        (650.0, 1620.0, 136.0),
    ] {
        o.push((p(x, y), r, true));
    }
    o
}

fn main() {
    Film { width: W as usize, height: H as usize, fps: 60, seconds: END, look: look("papercut") }.run(
        |t, scale| {
            let mut a;
            if t < IN || t >= OUT {
                let set = OUTSIDE.get_or_init(|| {
                    let mut a = sheet(scale);
                    outside(&mut a);
                    a
                });
                // the camera flies into the leaf and comes out of it again; the leaf hangs nearer, so it grows faster than the rest
                let near = if t < IN { clamp01((t - IN + 0.7) / 0.7) } else { 1.0 - clamp01((t - OUT) / 0.7) };
                let still = 1.02 + 0.012 * t.min(IN) + 0.016 * (t - OUT).max(0.0);
                let (zoom, far) = (1.0 + 8.5 * near * near * near, still + 1.3 * near * near * near);
                let focus = p(W / 2.0, 1000.0);
                a = sheet(scale);
                a.time = t;
                a.lay_at(set, |q| mix2(focus, q, 1.0 / far));
                let world = Aff::at(mix2(focus, p(0.0, 0.0), far), 0.0, far, far);
                // a breath of wind goes through the branch
                let (root, bend) = (p(1160.0, 470.0), (t * 1.3).sin() * 0.008);
                let home = p(556.0 + (640.0 - root[1]) * -bend, 640.0 + (556.0 - root[0]) * bend);
                let wind = (t * 2.0).sin() * 0.05 + (t * 3.3).sin() * 0.02;
                // he looks up, follows the leaf, and starts when it lands on him
                let hit = (t - LAND).max(0.0);
                let look = mix2(p(0.5, lerp(-0.9, -0.2, seg(t, FALL, LAND))), p(0.6, -0.5), seg(t, LAND + 0.05, LAND + 0.25));
                let nod = lerp(-0.2, -0.04, seg(t, FALL + 0.5, LAND)) + 0.16 * seg(t, LAND, LAND + 0.08) - 0.36 * seg(t, LAND + 0.25, LAND + 0.6)
                    + 0.02 * (t * 2.6 - 0.8).sin();
                let squash = 0.16 * (hit * 17.0).sin() * (-hit * 5.0).exp() + (t * 2.6).sin() * 0.012; // he breathes
                let hog = |a: &mut Art| a.steady(10, |a| hedgehog(a, t, look, seg(t, LAND + 0.3, LAND + 0.45), nod, squash));
                a.with(world, |a| {
                    a.with(Aff::at(root, bend, 1.0, 1.0).mul(Aff::at(p(-root[0], -root[1]), 0.0, 1.0, 1.0)), |a| a.steady(11, branch));
                    for i in 0..8 {
                        let (h, k) = (hash(i, 4, 21), 0.42 + 0.3 * hash(i, 6, 21));
                        let u = (t * (0.09 + 0.06 * k) + h).fract();
                        let q = p(W * hash(i, 5, 21) + (u * 14.0 + h * 6.0).sin() * 70.0, 330.0 + u * 1200.0);
                        a.steady(30 + i, |a| {
                            a.with(Aff::at(q, (u * 14.0 + h * 6.0).cos() * 0.9 + h * 6.0, k, k * (0.55 + 0.45 * (u * 23.0 + h * 9.0).sin())), |a| {
                                a.obj(
                                    &blob(&v(&[(-46., 0.), (-16., -22.), (26., -18.), (52., 0.), (24., 20.), (-18., 20.)])),
                                    &Mat::new(["#e0893a", "#c9523a", "#e8b23c"][i as usize % 3]).round(9.0).seed(i),
                                    4.0,
                                )
                            })
                        });
                    }
                    hog(a);
                });
                let close = |q: P| mix2(mix2(focus, q, still), p(W / 2.0, 960.0 - 300.0 * zoom), smooth(0.0, 0.7, near));
                if t < IN {
                    a.with(Aff::at(close(home), wind * (1.0 - near), zoom * still, zoom * still), |a| a.steady(20, |a| leaf(a, 0.0, 0.0)));
                } else {
                    // falls like paper: from side to side, turning with every swing
                    let u = clamp01((t - FALL) / (LAND - FALL));
                    let q = p(lerp(home[0], 330.0, u) + (u * PI * 3.0).sin() * 150.0 * (1.0 - u * 0.4), lerp(home[1], 1300.0, u * (0.75 + 0.25 * u)));
                    // the stem gives way first, then the leaf tips over
                    let tug = seg(t, FALL - 0.5, FALL) * (1.0 - smooth(0.0, 0.1, u));
                    let r = lerp(
                        wind * (1.0 - near) + tug * 0.12,
                        lerp(((u - 0.1) * PI * 3.0).sin() * 0.8, 1.35, smooth(0.5, 1.0, u)),
                        smooth(0.0, 0.22, u),
                    ) + 0.1 * (hit * 13.0).sin() * (-hit * 4.0).exp();
                    // it settles on his spines and rides on his breath
                    let q = p(q[0] + 190.0 * smooth(0.8, 1.0, u), q[1] + 60.0 * smooth(0.8, 1.0, u) + 190.0 * squash * smooth(0.99, 1.0, u));
                    let k = lerp(1.0, 0.72, u) * zoom * still;
                    let curl = 0.25 + 0.2 * (u * 9.0).sin().abs() + 0.05 * (t * 2.6).sin() * smooth(0.9, 1.0, u);
                    a.with(Aff::at(close(q), r, k, k), |a| a.steady(20, |a| leaf(a, 1.0, curl * (1.0 - near))));
                    if t >= FALL {
                        a.with(world, hog);
                    } // it comes down behind his spines
                }
                a.steady(300, |a| caption(a, "Why do leaves turn yellow?", 190.0, 0.2, IN - 0.4, t));
                a.steady(301, |a| caption(a, "Yellow was there all along.", 190.0, OUT + 0.6, END + 1.0, t));
            } else {
                let set = INSIDE.get_or_init(|| {
                    let mut a = sheet(scale);
                    inside(&mut a);
                    a
                });
                // the wall is alive: it swells and sinks a little everywhere
                a = sheet(scale);
                a.time = t;
                a.lay_at(set, |q| {
                    let r = p(q[0] + (q[1] / 170.0 + t * 1.2).sin() * 7.0, q[1] + (q[0] / 190.0 + t * 0.9).cos() * 7.0);
                    mix2(p(W / 2.0, H / 2.0), r, 0.975)
                });
                let cold = seg(t, COLD, COLD + 0.8);
                let chill = |h: f32| seg(t, COLD + h * 0.9, COLD + 0.35 + h * 0.9);
                let gone = seg(t, GO, GO + 2.2);
                a.fill(&board(0.0, 0.0, W, H, 0.0, 1), |q| {
                    (
                        mixc(hex("#f0b43c"), hex("#f7d070"), fbm(q[0] / 200.0, q[1] / 200.0, 3)),
                        0.78 * smooth(0.0, 0.5, gone * 1.4 - (1.0 - q[1] / H) * 0.4),
                    )
                });
                if gone > 0.0 {
                    a.steady(12, |a| vein(a, gone));
                }
                a.steady(13, |a| snow(a, t, cold * (1.0 - gone)));
                for (i, (at, r, is_green)) in crowd().into_iter().enumerate() {
                    let i = i as i32;
                    let h = hash(i, 7, 7);
                    if is_green {
                        // one after another they go down into the stem
                        let s = GO + h * 1.5;
                        let u = clamp01((t - s) / 1.1);
                        if u >= 1.0 {
                            continue;
                        }
                        let shake = if t > COLD + h * 0.4 { ((t * 24.0 + h * 9.0).sin()) * 5.0 * cold } else { 0.0 };
                        let push = (t * 2.2 + h * 6.0).sin();
                        let (side, rise) = (smooth(0.0, 0.45, u), smooth(0.25, 1.0, u).powf(1.5));
                        let q = p(lerp(at[0] + shake + push * 7.0, W / 2.0, side), lerp(at[1] + (t * 2.6 + h * 5.0).sin() * 6.0, -220.0, rise));
                        let cold = chill(h);
                        let r = r * lerp(1.0, 0.5, side);
                        // they jump up one after the other, like on a spring
                        let born = t - IN - h * 0.35;
                        if born <= 0.0 {
                            continue;
                        }
                        let pop = 1.0 - (-born * 8.0).exp() * (born * 15.0).cos();
                        let look = mix2(p((t * 0.9 + h * 7.0).sin(), (t * 0.7 + h * 3.0).cos() * 0.6), p((h - 0.5) * 1.4, 0.2), smooth(0.3, 0.7, cold));
                        let look = mix2(look, p(0.0, -1.0), smooth(0.0, 0.08, u));
                        a.steady(100 + i, |a| bead(
                            a,
                            q,
                            r * pop.max(0.05),
                            &blend(green(), Mat::new("#6f9fae"), cold * 0.55),
                            look,
                            lerp(lerp(1.0, -1.0, cold), 0.0, smooth(0.0, 0.08, u)),
                            0.05 * push - 0.12 * smooth(0.0, 0.1, u),
                            i,
                            t,
                        ));
                    } else {
                        // the yellow ones sit behind all the t, then there is room
                        let free = seg(t, GO + 1.3 + h * 0.5, GO + 2.0 + h * 0.5);
                        let hop = (((t - GO) * 5.0 + h * 6.0).sin().abs()) * 46.0 * free;
                        a.steady(100 + i, |a| bead(
                            a,
                            p(at[0], at[1] - hop),
                            r * (1.0 + 0.45 * free),
                            &yellow(),
                            mix2(p((t + h * 9.0).sin() * 0.7, -0.5), p(0.0, -0.2), free),
                            free,
                            0.08 * free * ((t - GO) * 10.0 + h * 12.0).cos(),
                            i + 40,
                            t,
                        ));
                    }
                }
                a.steady(302, |a| caption(a, "In summer, green crowds out every other color.", 190.0, IN + 0.4, COLD, t));
                a.steady(303, |a| caption(a, "Cold comes. The tree takes the green back.", 190.0, COLD + 0.1, OUT, t));
            }
            a.finish(0.4, 0.04, 0.3, (t * 12.0) as i32);
            a
        },
        || {
            let mut s = Sound::new(END);
            s.band(Feel::Dream, 0.0, TEMPO, "Cadd9 F+G", 1.0);
            s.band(Feel::Calm, COLD, TEMPO, "Am+Fm6", 1.0);
            s.band(Feel::Dream, 12.0 * BEAT, TEMPO, "Dm7+G7sus4 C:3", 1.0);
            // a question, summer, the cold; then the tune comes down with the leaf
            s.tune(
                Voice::Flute,
                0.0,
                TEMPO,
                "E5:1.5 D5:.5 G5:1.5 -:.5 | A5:.5 G5:.5 F5:.5 A5:.5 B5:.5 A5:.5 G5:.5 D5:.5 | C5:1 E5:1 Ab4:1.5 -:.5 | -:1 F5:.5 A5:.5 G5:.5 F5:.5 E5:.5 D5:.5 | C5:2.5",
                0.72,
            );
            s.whoosh(IN - 0.65, 0.9, 400.0, 1500.0, 0.5, [0.0, 0.0]);
            s.whoosh(OUT - 0.25, 0.9, 1500.0, 400.0, 0.5, [0.0, 0.0]);
            for i in 0..13 {
                let h = hash(i + 5, 7, 7);
                s.drop(IN + h * 0.35, 300.0 + 40.0 * i as f32, 520.0 + 40.0 * i as f32, 0.12, 0.2);
                s.drop(GO + h * 1.5, 700.0 - 20.0 * i as f32, 220.0, 0.4, 0.12);
            }
            s.wind(COLD - 0.3, GO + 1.6 - COLD, 0.7);
            for i in 0..9 {
                s.play(Voice::MusicBox, COLD + 0.2 + i as f32 * 0.21, ["E7", "C7", "A6", "B6"][i % 4], 0.6, 0.22, hash(i as i32, 2, 8) * 1.6 - 0.8);
            }
            for (i, n) in ["C5", "E5", "G5", "C6", "E6"].iter().enumerate() {
                s.play(Voice::Pizz, GO + 1.7 + i as f32 * BEAT / 4.0, n, 0.3, 0.7, i as f32 * 0.2 - 0.4);
            }
            s.rustle(FALL, LAND - FALL, 0.16, 0.1);
            s.rustle(LAND - 0.03, 0.35, 0.6, -0.1);
            s.foot(LAND, 0.0, 0.9, -0.1);
            Some(s)
        },
    );
}
