//! Trees, plants, stones and what hangs in the sky. Most are drawings that look at us; they stand on (0, 0), y goes down.
use super::*;
use crate::art::Brush;

/// A drawing with its foot at (0, 0): `wide` and `high` are its own measures, one of them is `unit` in the room.
fn drawn(t: &Prop, wide: f32, high: f32, unit: f32, f: fn(&mut Art, &Prop)) -> Solid {
    let t = t.clone();
    Solid::new().card([0.0, high * unit / 2.0, 0.0], wide * unit, high * unit).on(Side::Front, move |a, s| {
        let foot = s.frame(p(wide * unit / 2.0, high * unit));
        a.with(foot.mul(Aff::at(p(0.0, 0.0), 0.0, unit, unit)), |a| f(a, &t));
    })
}
/// From deep shade to full sun.
pub(crate) fn tones(c: C) -> [C; 6] {
    let m = Mat::of(c);
    [mixc(m.dark, m.deep, 0.45), mixc(c, m.dark, 0.7), c, mixc(c, m.light, 0.45), mixc(c, hex("#ffe98a"), 0.55), mixc(c, hex("#fff6c0"), 0.8)]
}
/// One leaf seen from far away.
fn dab(a: &mut Art, q: P, l: f32, turn: f32, c: C) {
    let (s, k) = turn.sin_cos();
    let v = |x: f32, y: f32| p(q[0] + (x * k - y * s) * l, q[1] + (x * s + y * k) * l);
    a.tone(&blob(&[v(-1.0, 0.0), v(-1.0, 0.0), v(-0.25, -0.5), v(0.4, -0.42), v(1.05, 0.0), v(1.05, 0.0), v(0.4, 0.42), v(-0.25, 0.5)]), c, 1.0);
}
/// Clouds of leaves with light on them: the middle, how far it reaches, how thick the leaves are.
pub(crate) fn crown(a: &mut Art, c: P, rx: f32, ry: f32, pal: &[C; 6], leaf: f32, seed: i32) {
    let mut r = Rng::new(seed as u32 * 17 + 3);
    let n = 17;
    let lump = rx.min(ry) * 0.44;
    let heaps: Vec<(P, f32)> = (0..n)
        .map(|i| {
            let (an, d) = (i as f32 * 2.4, (i as f32 / n as f32).sqrt());
            (p(c[0] + an.cos() * (rx - lump) * d, c[1] + an.sin() * (ry - lump * 0.8) * d), lump * r.r(0.8, 1.15))
        })
        .collect();
    let shapes: Vec<Shape> = heaps
        .iter()
        .map(|(q, rr)| {
            let pts: Vec<P> = (0..26)
                .map(|k| {
                    let b = k as f32 / 26.0 * 2.0 * PI;
                    let e = rr * if k % 2 == 0 { r.r(1.04, 1.16) } else { r.r(0.9, 0.98) };
                    p(q[0] + b.cos() * e * 1.12, q[1] + b.sin() * e)
                })
                .collect();
            blob(&pts)
        })
        .collect();
    let m = Mat { base: pal[2], dark: pal[1], deep: pal[0], light: pal[3], ..Mat::new("#d05c2c") }.round(lump * 0.85).rough(1.0).flow(0.9, 13.0, 9.0).seed(seed);
    for h in &shapes {
        a.contour(h, &m, 6.0);
    }
    a.form(&shapes.iter().collect::<Vec<_>>(), &m, None);
    // back to front: those near the sun lie on top
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|i, j| (heaps[*j].0[0] + heaps[*j].0[1]).total_cmp(&(heaps[*i].0[0] + heaps[*i].0[1])));
    let many = ((lump / leaf).powi(2) * 2.6) as i32;
    for i in order {
        let (q, rr) = heaps[i];
        // the whole crown is round as well: its lower right is in the shade
        let place = ((c[0] - q[0]) / rx + (c[1] - q[1]) / ry) * 0.6;
        for _ in 0..many {
            let (an, d) = (r.f() * 2.0 * PI, r.f().sqrt());
            let e = p(q[0] + an.cos() * rr * 1.16 * d, q[1] + an.sin() * rr * 1.02 * d);
            let v = 2.4 + (-an.cos() * 0.8 - an.sin()) * 1.35 * d + place + r.r(-0.75, 0.75);
            dab(a, e, r.r(0.8, 1.25) * leaf, r.r(-0.5, 1.6), pal[(v.round().clamp(0.0, 5.0)) as usize]);
        }
    }
    for _ in 0..(many * 2 / 3) {
        let an = r.f() * 2.0 * PI;
        let far = r.r(0.94, 1.06);
        let e = p(c[0] + an.cos() * rx * far, c[1] + an.sin() * ry * far);
        if heaps.iter().any(|h| dist(h.0, e) < h.1 * 1.3) {
            dab(a, e, r.r(0.8, 1.1) * leaf, r.f() * 6.0, pal[1 + (r.f() * 4.5) as usize]);
        }
    }
}
/// Snow that lies on heaps of leaves or boughs: caps on the upper side.
fn cap(a: &mut Art, c: P, rx: f32, ry: f32, k: f32, seed: i32) {
    let snow = Mat::new("#eef4fb").shade("#a9b8dc", "#7c8cc0").lit("#ffffff").round(14.0).rough(0.3).seed(seed);
    for i in 0..9 {
        let h = |z: i32| hash(i, z, seed + 90);
        if h(1) > k {
            continue;
        }
        let an = PI * (1.12 + 0.76 * (i as f32 + h(2) * 0.6) / 9.0);
        let d = 0.35 + 0.6 * h(3);
        let q = p(c[0] + an.cos() * rx * d, c[1] + an.sin() * ry * d);
        let w = rx * (0.2 + 0.16 * h(4));
        a.obj(&blob(&[p(q[0] - w, q[1] + w * 0.2), p(q[0] - w * 0.5, q[1] - w * 0.3), p(q[0] + w * 0.3, q[1] - w * 0.34), p(q[0] + w, q[1] + w * 0.16), p(q[0] + w * 0.4, q[1] + w * 0.3), p(q[0], q[1] + w * 0.14), p(q[0] - w * 0.45, q[1] + w * 0.36)]), &snow, 3.5);
    }
}
fn bark(c: &str) -> Mat {
    Mat::new(c).round(15.0).rough(0.8).flow(PI / 2.0, 70.0, 4.0)
}

pub fn tree(t: &Prop) -> Solid {
    drawn(t, 760.0, 800.0, 6.2, |a, t| {
        let h = |k: i32| t.h(0, k);
        let pal = tones(t.c("#4f9a4c"));
        let bark = bark("#8a6054").shade("#553444", "#2c1a34").lit("#cf9c70");
        let (rx, ry) = (255.0 + 60.0 * h(1), 205.0 + 60.0 * h(2));
        let c = p(26.0 * (h(3) - 0.5), -505.0);
        let top = p(40.0 * (h(4) - 0.5), -360.0);
        let trunk = limb(&line(&[p(0.0, 3.0), p(7.0 + 14.0 * (h(5) - 0.5), -120.0), p(top[0] * 0.5, -240.0), top]), |u| 52.0 - 28.0 * u + 36.0 * (1.0 - u).powi(9), 0.16, 1.0);
        a.obj(&trunk, &bark, 5.0);
        for (dx, dy, k) in [(-104.0, -130.0, 0.62), (104.0, -130.0, 0.6), (-40.0, -190.0, 0.8)] {
            let q = p(4.0, -330.0 * k - 40.0);
            a.bent(&tube(&line(&[q, p(q[0] + dx * 0.4, q[1] + dy * 0.6), p(q[0] + dx, q[1] + dy)]), |u| 20.0 - 12.0 * u), &bark, 3.4);
        }
        crown(a, c, rx, ry, &pal, 9.0, t.seed);
        if t.snow > 0.0 {
            cap(a, p(c[0], c[1] - 10.0), rx, ry, t.snow, t.seed);
        }
        if let Some(fruit) = t.second {
            for i in 0..16 {
                let (an, d) = (t.h(i, 20) * 2.0 * PI, t.h(i, 21).sqrt() * 0.86);
                a.obj(&oval(p(c[0] + an.cos() * rx * d, c[1] + an.sin() * ry * d), 15.0, 15.0), &Mat::of(fruit).round(14.0).gloss(0.7), 3.0);
            }
        }
    })
}
pub fn birch(t: &Prop) -> Solid {
    drawn(t, 560.0, 1060.0, 6.2, |a, t| {
        let h = |i: i32, k: i32| t.h(i, k);
        let trunk = line(&[p(0.0, 3.0), p(24.0 * (h(0, 1) - 0.5), -300.0), p(14.0, -640.0), p(50.0 * (h(0, 2) - 0.5), -980.0)]);
        let pal = tones(t.c("#86b84a"));
        for i in 0..9 {
            let u = 0.4 + 0.52 * i as f32 / 9.0;
            let (q, s) = (trunk.at(u), if i % 2 == 0 { 1.0 } else { -1.0 });
            let e = p(q[0] + s * 220.0 * (1.2 - u), q[1] - 130.0 * (1.2 - u));
            a.obj(&tube(&line(&[q, mix2(q, e, 0.5), e]), |v| lerp(13.0, 4.0, v)), &Mat::new("#6d5a5a"), 3.0);
        }
        let body = tube(&trunk, |u| lerp(50.0, 9.0, u));
        a.obj(&body, &Mat::new("#e4dfd6").lit("#ffffff").shade("#a59cae", "#6f6888").round(20.0).rough(0.3), 5.0);
        a.clip(&body, |a| {
            for i in 0..34 {
                let q = trunk.at(h(i, 5));
                a.tone(&oval(p(q[0] + 40.0 * (h(i, 6) - 0.5), q[1]), 6.0 + 15.0 * h(i, 7), 2.5 + 4.0 * h(i, 8)), hex("#3a3040"), 0.9);
            }
        });
        // light heaps that hang, one sees the trunk between them
        for i in 0..8 {
            let u = 0.44 + 0.56 * i as f32 / 7.0;
            let q = trunk.at(u.min(1.0));
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let w = lerp(150.0, 84.0, u);
            crown(a, p(q[0] + s * lerp(118.0, 10.0, (u - 0.44) / 0.56) + 20.0 * (h(i, 9) - 0.5), q[1] + 10.0), w, w * 0.8, &pal, 7.5, t.seed * 9 + i);
        }
    })
}
pub fn spruce(t: &Prop) -> Solid {
    drawn(t, 640.0, 1140.0, 6.2, |a, t| {
        let h = |i: i32, k: i32| t.h(i, k);
        let c = t.c("#4a7a56");
        let bark = Mat::new("#6a4a42").lit("#b98a62").shade("#44304a", "#2a2036").rough(0.4);
        a.obj(&tube(&line(&[p(0.0, 2.0), p(2.0, -400.0), p(0.0, -960.0)]), |u| lerp(46.0, 8.0, u)), &bark.round(18.0), 5.0);
        let green = Mat::of(c).lit("#b3c46c").rough(0.75).flow(0.5, 60.0, 9.0);
        let (sun, dark) = (mixc(c, hex("#e0dc7c"), 0.6), mixc(green.dark, green.deep, 0.5));
        let snow = Mat::new("#eef4fb").shade("#a9b8dc", "#7c8cc0").lit("#ffffff").round(12.0).rough(0.3);
        let slim = 0.82 + 0.36 * h(0, 9);
        let n = 10;
        for i in (0..n).rev() {
            let u = i as f32 / (n - 1) as f32;
            let y = lerp(150.0, 1080.0, u.powf(0.92)) - 1180.0;
            let wide = lerp(46.0, 275.0, u.powf(0.85)) * (0.88 + 0.24 * h(i, 1)) * slim;
            let lean = 16.0 * (h(i, 2) - 0.5);
            let drop = lerp(26.0, 74.0, u);
            let tip = p(lean * 0.3, y - lerp(110.0, 170.0, u));
            let mut pts = vec![tip, tip];
            let m = 5 + i;
            for j in 0..=m {
                let x = 1.0 - 2.0 * j as f32 / m as f32;
                let q = p(lean + x * wide, y + drop * (x.abs().powf(1.3) - 0.35) + 26.0 * h(i * 31 + j, 3));
                pts.extend([q, q]);
                if j < m {
                    let x = x - 1.0 / m as f32;
                    pts.push(p(lean + x * wide * 0.96, y + drop * (x.abs().powf(1.3) - 0.35) - 24.0 - 16.0 * h(i * 31 + j, 4)));
                }
            }
            let s = blob(&pts);
            a.obj(&s, &green.round(lerp(30.0, 70.0, u)).seed(t.seed * 7 + i), 5.0);
            a.clip(&s, |a| {
                a.soft(&oval(p(0.0, y - lerp(100.0, 150.0, u)), wide * 0.7, 46.0), a.style.mix(dark), 0.5, 22.0);
                for j in 0..(6 + i * 2) {
                    let x = 2.0 * h(i * 17 + j, 5) - 1.0;
                    let q = p(lean + x * wide * 0.8, y - 60.0 + drop * x.abs() * 0.9 + 34.0 * h(i * 17 + j, 6));
                    let e = p(q[0] + x * 58.0, q[1] + 34.0);
                    a.brush(&line(&[q, p((q[0] + e[0]) / 2.0, (q[1] + e[1]) / 2.0 - 6.0), e]), &Brush::of(if h(i * 17 + j, 7) < 0.55 { sun } else { dark }, 9.0).a(0.7).dry(0.35).taper(0.2, 0.8).seed(j));
                }
            });
            if t.snow > 0.0 {
                // heaps that lie on the bough, each a little lower than the one before
                for s in [-1.0, 1.0] {
                    for j in 0..3 {
                        if h(i * 7 + j, 11 + s as i32) > t.snow {
                            continue;
                        }
                        let v = 0.24 + 0.27 * j as f32;
                        let q = p(lean + s * wide * v, y - lerp(66.0, 104.0, u) * (1.0 - v) + drop * v * 0.7 - 8.0);
                        let w = lerp(9.0, 46.0, u) * (1.0 - 0.18 * j as f32);
                        let r = |x: f32, y: f32| p(q[0] + s * x * w, q[1] + (y + 0.42 * x) * w);
                        a.obj(&blob(&[r(-1.05, 0.05), r(-0.6, -0.46), r(0.1, -0.52), r(0.75, -0.36), r(1.1, 0.06), r(0.6, 0.24), r(0.2, 0.1), r(-0.3, 0.3), r(-0.7, 0.14)]), &snow, 3.0);
                    }
                }
            }
        }
    })
}
pub fn palm(t: &Prop) -> Solid {
    drawn(t, 900.0, 1010.0, 6.2, |a, t| {
        let h = |i: i32, k: i32| t.h(i, k);
        let lean = 150.0 * (h(0, 1) - 0.5) + 60.0;
        let trunk = line(&[p(-lean * 0.6, 2.0), p(-lean * 0.45, -240.0), p(0.0, -500.0), p(lean * 0.5, -700.0)]);
        let body = limb(&trunk, |u| 58.0 - 26.0 * u + 26.0 * (1.0 - u).powi(8), 0.1, 0.6);
        a.obj(&body, &bark("#b08a62").lit("#eccb94").shade("#7c5654", "#45304a").flow(0.0, 30.0, 8.0), 5.0);
        a.clip(&body, |a| {
            for i in 0..22 {
                let (q, w) = (trunk.at(i as f32 / 22.0), 34.0);
                a.pen(&line(&[p(q[0] - w, q[1] - 6.0), p(q[0], q[1] + 7.0), p(q[0] + w, q[1] - 6.0)]), 4.0, hex("#6b4a48"));
            }
        });
        let top = trunk.at(1.0);
        let c = t.c("#4f9e52");
        let mut all: Vec<(f32, i32)> = (0..11).map(|i| (i as f32 / 10.0 * 2.0 - 1.0 + 0.1 * (h(i, 2) - 0.5), i)).collect();
        // those that hang at the sides first, those that stand up last
        all.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
        for (k, (x, i)) in all.into_iter().enumerate() {
            let long = 330.0 + 70.0 * h(i, 3);
            let end = p(top[0] + x * long * 1.05, top[1] - 215.0 * (1.0 - x * x * 1.9) + 46.0 * h(i, 4));
            let high = p(top[0] + x * long * 0.5, top[1] - 190.0 * (1.0 - 0.45 * x * x) - 24.0);
            let rib = line(&[top, high, end]);
            let n = 13;
            let mut pts = vec![top, top];
            for side in [1.0f32, -1.0] {
                for j in 0..n {
                    let j = if side > 0.0 { j } else { n - 1 - j };
                    let v = (j as f32 + 0.7) / n as f32;
                    let (q, e) = (rib.at(v), rib.at((v + 0.04).min(1.0)));
                    let l = dist(q, e).max(0.1);
                    let d = [(e[0] - q[0]) / l, (e[1] - q[1]) / l];
                    let w = 66.0 * (v * PI * 0.94).sin().max(0.12).powf(0.7);
                    // leaflets hang down and point outwards
                    let tip = p(q[0] - d[1] * w * side + d[0] * 34.0, q[1] + d[0] * w * side + d[1] * 34.0 + 16.0);
                    let notch = p(q[0] - d[1] * w * 0.45 * side - d[0] * 4.0, q[1] + d[0] * w * 0.45 * side - d[1] * 4.0);
                    if side > 0.0 {
                        pts.extend([notch, tip, tip]);
                    } else {
                        pts.extend([tip, tip, notch]);
                    }
                }
                if side > 0.0 {
                    pts.extend([end, end]);
                }
            }
            let m = Mat::of(mixc(c, if k % 2 == 0 { hex("#2c6a58") } else { hex("#a9d060") }, 0.28)).round(22.0).rough(0.5).flow(0.8, 40.0, 7.0).seed(i);
            a.obj(&blob(&pts), &m, 5.0);
            a.pen(&rib, 5.0, mixc(m.light, m.base, 0.3));
        }
        for (x, y) in [(-22.0, 18.0), (24.0, 22.0), (2.0, 34.0)] {
            a.obj(&oval(p(top[0] + x, top[1] + y), 24.0, 25.0), &Mat::of(t.d("#8a5a3c")).round(22.0).gloss(0.4), 4.0);
        }
    })
}
pub fn bare_tree(t: &Prop) -> Solid {
    drawn(t, 760.0, 840.0, 6.2, |a, t| {
        let m = Mat::of(t.c("#7a5a52")).round(14.0).rough(0.8).flow(PI / 2.0, 60.0, 4.0);
        struct Bough(P, f32, f32, f32, i32, i32);
        let mut all = vec![Bough(p(0.0, 3.0), -PI / 2.0, 250.0, 54.0, 0, 1)];
        let mut out: Vec<(f32, Shape)> = vec![];
        while let Some(Bough(q, an, long, w, deep, id)) = all.pop() {
            let h = |k: i32| t.h(id, k);
            let bend = 0.5 * (h(1) - 0.5);
            let mid = p(q[0] + (an + bend).cos() * long * 0.5, q[1] + (an + bend).sin() * long * 0.5);
            let e = p(q[0] + an.cos() * long, q[1] + an.sin() * long);
            let root = if deep == 0 { 34.0 } else { 0.0 };
            let way = line(&[q, mid, e]);
            out.push((w, limb(&way, |u| lerp(w, w * 0.58, u) + root * (1.0 - u).powi(8), if deep == 0 { 0.1 } else { 1.0 }, 1.0)));
            if deep < 4 {
                let n = if deep == 0 { 3 } else { 2 + (h(2) < 0.4) as i32 };
                for i in 0..n {
                    let side = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
                    let from = way.at(1.0 - 0.32 * h(10 + i) * (deep > 0) as i32 as f32);
                    // boughs want up again
                    let a2 = an + side * 0.95 + 0.4 * (h(20 + i) - 0.5);
                    let a2 = a2 + 0.16 * (-PI / 2.0 - a2);
                    all.push(Bough(from, a2, long * (0.62 + 0.2 * h(30 + i)), w * 0.6, deep + 1, id * 4 + i + 1));
                }
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (w, s) in &out {
            a.contour(s, &m, if *w > 12.0 { 7.0 } else { 3.6 });
        }
        a.form(&out.iter().map(|s| &s.1).collect::<Vec<_>>(), &m, None);
        if t.snow > 0.0 {
            for (i, (w, s)) in out.iter().enumerate() {
                let b = s.bounds();
                if *w > 5.0 && b[2] - b[0] > (b[3] - b[1]) * 0.7 && t.h(i as i32, 77) < t.snow {
                    a.clip(s, |a| a.obj(&s.mv(0.0, -w * 0.75), &Mat::new("#f2f6fc").round(4.0), 0.0));
                }
            }
        }
    })
}
pub fn bush(t: &Prop) -> Solid {
    drawn(t, 480.0, 300.0, 3.4, |a, t| {
        let pal = tones(t.c("#4c944e"));
        let (rx, ry) = (190.0 + 30.0 * t.h(0, 1), 118.0 + 22.0 * t.h(0, 2));
        crown(a, p(0.0, -ry * 0.86), rx, ry, &pal, 10.0, t.seed + 30);
        if let Some(c) = t.second {
            for i in 0..18 {
                let (an, d) = (t.h(i, 20) * 2.0 * PI, t.h(i, 21).sqrt() * 0.86);
                bloom(a, p(an.cos() * rx * d, -ry * 0.86 + an.sin() * ry * d), 17.0, c, 5, i as f32);
            }
        }
        if t.snow > 0.0 {
            cap(a, p(0.0, -ry * 0.8), rx, ry, t.snow, t.seed);
        }
    })
}
/// An open flower seen from the front.
fn bloom(a: &mut Art, q: P, r: f32, c: C, n: i32, turn: f32) {
    let m = Mat::of(c).round(r * 0.3).rough(0.3);
    for i in 0..n {
        let z = i as f32 / n as f32 * 2.0 * PI + turn;
        let w = r * 2.3 / n as f32;
        let (s, k) = z.sin_cos();
        let v = |x: f32, y: f32| p(q[0] + x * k - y * s, q[1] + x * s + y * k);
        a.obj(&blob(&[v(0.0, -w * 0.3), v(r * 0.55, -w), v(r, -w * 0.45), v(r, w * 0.45), v(r * 0.55, w), v(0.0, w * 0.3)]), &m, r * 0.07);
    }
    a.obj(&oval(q, r * 0.3, r * 0.28), &Mat::new(if c[0] > 0.8 && c[1] > 0.7 && c[2] < 0.5 { "#9c5a2c" } else { "#ffc83c" }).round(r * 0.25), r * 0.06);
}
pub fn flower(t: &Prop) -> Solid {
    drawn(t, 200.0, 330.0, 1.0, |a, t| {
        let green = Mat::new("#4f9a50").round(8.0).rough(0.4);
        let sway = 30.0 * (t.h(0, 1) - 0.5);
        let stem = line(&[p(0.0, 0.0), p(sway, -110.0), p(sway * 0.6, -235.0)]);
        a.obj(&tube(&stem, |_| 9.0), &green, 4.0);
        for (s, u) in [(-1.0, 0.2), (1.0, 0.34)] {
            let q = stem.at(u);
            let v = |x: f32, y: f32| p(q[0] + s * x, q[1] + y);
            a.obj(&blob(&[v(0.0, 0.0), v(0.0, 0.0), v(30.0, -46.0), v(78.0, -64.0), v(78.0, -64.0), v(60.0, -14.0)]), &green.round(12.0), 4.0);
            a.pen(&line(&[v(0.0, 0.0), v(36.0, -30.0), v(68.0, -56.0)]), 2.4, green.dark);
        }
        let q = stem.at(1.0);
        let c = t.c("#f2677c");
        if t.seed % 3 == 2 {
            // a tulip
            let m = Mat::of(c).round(26.0).rough(0.4).flow(PI / 2.0, 40.0, 6.0);
            let v = |x: f32, y: f32| p(q[0] + x, q[1] + y);
            a.obj(&blob(&[v(-40.0, -88.0), v(-40.0, -88.0), v(-46.0, -30.0), v(0.0, 6.0), v(46.0, -30.0), v(40.0, -88.0), v(40.0, -88.0), v(20.0, -56.0), v(0.0, -92.0), v(0.0, -92.0), v(-20.0, -56.0)]), &m, 5.0);
            a.obj(&blob(&[v(0.0, -80.0), v(0.0, -80.0), v(26.0, -40.0), v(0.0, 4.0), v(-26.0, -40.0)]), &toned(&m, 0.25), 4.0);
        } else {
            bloom(a, q, 58.0 * (0.35 + 0.65 * t.state), c, if t.seed % 3 == 0 { 12 } else { 6 }, 0.3);
        }
    })
}
pub fn grass(t: &Prop) -> Solid {
    drawn(t, 260.0, 170.0, 1.0, |a, t| {
        let c = t.c("#6aa84a");
        let ink = Mat::of(c).deep;
        for i in 0..28 {
            let h = |k: i32| t.h(i, k);
            let x = 90.0 * (h(1) - 0.5);
            let (dx, up) = (130.0 * (h(2) - 0.5), 62.0 + 80.0 * h(3));
            let blade = line(&[p(x, 2.0), p(x + dx * 0.3, -up * 0.6), p(x + dx, -up)]);
            let c = [mixc(c, ink, 0.35), c, mixc(c, hex("#f0ec90"), 0.45)][(i as usize * 3 / 28).min(2)];
            a.pen(&blade, 6.0, ink);
            a.brush(&blade, &Brush::of(c, 9.0).dry(0.05).taper(0.1, 0.85).seed(i));
        }
    })
}
pub fn mushroom(t: &Prop) -> Solid {
    let hat = Mat::of(t.c("#d8483c")).round(40.0).rough(0.25).gloss(0.6);
    let spots = t.d("#fff4e0");
    Solid::new()
        .turned([0.0; 3], &[(0.0, 26.0), (20.0, 30.0), (60.0, 21.0), (100.0, 19.0)], &Mat::new("#f2e4cc").round(18.0).rough(0.4))
        .turned([0.0, 88.0, 0.0], &[(0.0, 82.0), (14.0, 84.0), (42.0, 72.0), (68.0, 46.0), (82.0, 14.0), (84.0, 1.0)], &hat).smooth()
        .on(Side::Skin, move |a, f| {
            for i in 0..14 {
                let q = p((i as f32 / 14.0 - 0.5) * f.wide, f.high * (0.32 + 0.5 * hash(i, 1, 4)));
                a.tone(&f.shape(&oval(q, 10.0 + 6.0 * hash(i, 2, 4), 8.0 + 4.0 * hash(i, 2, 4))), spots, 1.0);
            }
        })
}
pub fn stone(t: &Prop) -> Solid {
    drawn(t, 400.0, 200.0, 1.3, |a, t| {
        let o = |x: f32, y: f32, k: i32| p(x - 200.0 + 34.0 * (t.h(k, 3) - 0.5), y - 262.0 + 30.0 * (t.h(k, 4) - 0.5));
        let rim = [o(34.0, 250.0, 1), o(48.0, 178.0, 2), o(98.0, 116.0, 3), o(168.0, 92.0, 4), o(248.0, 104.0, 5), o(318.0, 142.0, 6), o(362.0, 204.0, 7), o(372.0, 252.0, 8)];
        let mut pts = rim.to_vec();
        pts.extend([p(110.0, 6.0), p(-100.0, 6.0)]);
        let all = cut(&pts, 5.0, t.seed);
        let g = Mat::of(t.c("#8f8a98")).rough(0.6).flow(0.5, 50.0, 9.0);
        a.obj(&all, &g.round(46.0).seed(t.seed), 6.0);
        a.clip(&all, |a| {
            let (l, m, r) = (o(120.0, 166.0, 11), o(214.0, 176.0, 12), o(300.0, 168.0, 13));
            a.paint(&cut(&[rim[1], rim[2], rim[3], rim[4], rim[5], r, m, l], 6.0, t.seed), &toned(&g, 0.7).round(9.0).seed(t.seed + 5));
            a.soft(&cut(&[m, r, rim[5], rim[6], rim[7], p(130.0, 28.0), o(236.0, 236.0, 14)], 5.0, 2), a.style.mix(g.deep), 0.5, 5.0);
            if let Some(moss) = t.second {
                for i in 0..14 {
                    let q = p(-150.0 + 230.0 * t.h(i, 31), -146.0 + 40.0 * t.h(i, 32));
                    a.brush(&line(&[q, p(q[0] + 24.0, q[1] - 5.0), p(q[0] + 50.0, q[1] + 2.0)]), &Brush::of(mixc(moss, g.dark, 0.4 * t.h(i, 33)), 15.0).a(0.85).dry(0.4).taper(0.3, 0.5).seed(i));
                }
            }
            a.pen(&line(&[o(150.0, 178.0, 21), o(140.0, 206.0, 22), o(158.0, 232.0, 23)]), 2.6, g.deep);
            a.pen(&line(&[o(262.0, 128.0, 24), o(284.0, 150.0, 25), o(280.0, 172.0, 26)]), 2.4, g.dark);
        });
        if t.snow > 0.0 {
            let mut up = rim[1..7].to_vec();
            up.extend((0..5).map(|i| p(140.0 - 70.0 * i as f32, -118.0 + 26.0 * t.h(i, 41))));
            a.obj(&blob(&up), &Mat::new("#eef4fb").shade("#a9b8dc", "#7c8cc0").lit("#ffffff").round(20.0), 5.0);
        }
    })
}
pub fn stump(_: &Prop) -> Solid {
    let bark = bark("#8a6248");
    Solid::new().turned([0.0; 3], &[(0.0, 150.0), (30.0, 118.0), (170.0, 108.0)], &bark).on(Side::Top, |a, f| {
        let c = p(f.wide / 2.0, f.high / 2.0);
        f.obj(a, &oval(c, 97.0, 97.0), &Mat::new("#e8bf84").round(6.0).rough(0.5), 2.0);
        for r in [78.0, 58.0, 40.0, 22.0, 8.0] {
            f.pen(a, &oval(p(c[0] + 5.0, c[1] - 3.0), r, r * 0.96), 2.6, "#a06a44");
        }
    })
}
pub fn cactus(t: &Prop) -> Solid {
    drawn(t, 420.0, 640.0, 2.4, |a, t| {
        let m = Mat::of(t.c("#5a9c5c")).round(44.0).rough(0.4).flow(PI / 2.0, 90.0, 6.0);
        let arm = |s: f32, y: f32, out: f32, up: f32| limb(&line(&[p(0.0, y), p(s * out * 0.8, y + 4.0), p(s * out, y - 40.0), p(s * out, y - up)]), |_| 62.0, 1.0, 1.0);
        let parts = [limb(&line(&[p(0.0, 4.0), p(4.0, -280.0), p(0.0, -540.0)]), |u| 100.0 - 14.0 * u, 0.1, 1.0), arm(-1.0, -210.0, 128.0, 180.0 + 60.0 * t.h(0, 1)), arm(1.0, -290.0, 122.0, 150.0 + 60.0 * t.h(0, 2))];
        for s in &parts {
            a.contour(s, &m, 9.0);
        }
        a.form(&parts.iter().collect::<Vec<_>>(), &m, None);
        let ribs = [line(&[p(-24.0, 0.0), p(-20.0, -560.0)]), line(&[p(4.0, 0.0), p(4.0, -575.0)]), line(&[p(30.0, 0.0), p(26.0, -560.0)])];
        for r in &ribs {
            a.pen(r, 3.4, m.dark);
        }
        for i in 0..54 {
            let s = &parts[[0, 0, 1, 2][i as usize % 4]];
            let b = s.bounds();
            let q = p(lerp(b[0] + 12.0, b[2] - 12.0, t.h(i, 5)), lerp(b[1] + 12.0, b[3] - 12.0, t.h(i, 6)));
            a.clip(s, |a| {
                a.pen(&line(&[q, p(q[0] + 9.0, q[1] - 9.0)]), 2.6, hex("#fff4d0"));
                a.pen(&line(&[q, p(q[0] - 9.0, q[1] - 8.0)]), 2.6, hex("#fff4d0"));
            });
        }
        bloom(a, p(4.0, -586.0), 34.0, t.d("#f2779c"), 7, 0.2);
    })
}
pub fn fish(t: &Prop) -> Solid {
    // it swims to the right
    drawn(t, 360.0, 220.0, 0.8, |a, t| {
        let m = Mat::of(t.c("#ff9a3c")).round(46.0).rough(0.2).gloss(0.5).flow(0.0, 60.0, 8.0);
        let fin = Mat::of(t.d("#ff6a3c")).round(14.0).rough(0.4);
        let y = -108.0;
        a.obj(&blob(&[p(-84.0, y), p(-84.0, y), p(-160.0, y - 74.0), p(-160.0, y - 74.0), p(-136.0, y), p(-160.0, y + 74.0), p(-160.0, y + 74.0)]), &fin, 5.0);
        a.obj(&blob(&[p(-50.0, y - 50.0), p(-50.0, y - 50.0), p(-26.0, y - 104.0), p(44.0, y - 92.0), p(60.0, y - 40.0), p(60.0, y - 40.0)]), &fin, 5.0);
        let body = blob(&[p(-104.0, y), p(-40.0, y - 58.0), p(50.0, y - 66.0), p(124.0, y - 24.0), p(140.0, y + 4.0), p(120.0, y + 30.0), p(50.0, y + 62.0), p(-40.0, y + 54.0)]);
        a.obj(&body, &m, 6.0);
        a.clip(&body, |a| {
            for x in [-52.0, 28.0] {
                a.tone(&tube(&line(&[p(x, y - 80.0), p(x + 18.0, y), p(x, y + 80.0)]), |_| 26.0), hex("#fff6ea"), 0.9);
            }
        });
        a.obj(&blob(&[p(20.0, y + 8.0), p(20.0, y + 8.0), p(-22.0, y + 46.0), p(-36.0, y + 26.0)]), &fin, 4.0);
        a.obj(&oval(p(92.0, y - 16.0), 18.0, 19.0), &Mat::new("#ffffff").round(8.0), 4.0);
        a.tone(&oval(p(97.0, y - 15.0), 9.0, 10.0), hex("#2a1c34"), 1.0);
        a.tone(&oval(p(100.0, y - 19.0), 3.4, 3.4), [1.0; 3], 1.0);
        a.pen(&line(&[p(134.0, y + 16.0), p(118.0, y + 20.0), p(106.0, y + 14.0)]), 4.0, m.deep);
    })
    .shadow(0.0)
}
pub fn cloud(t: &Prop) -> Solid {
    drawn(t, 760.0, 320.0, 6.0, |a, t| {
        cloud_at(a, p(0.0, -60.0), 1.15, t.c("#f6eee6"), t.seed);
    })
    .shadow(0.0)
}
/// A heap of cloud: flat below, round above. `q` is the middle of its foot, it is about 600 wide.
pub(crate) fn cloud_at(a: &mut Art, q: P, s: f32, c: C, seed: i32) {
    let old = a.style;
    a.style.line *= 0.0;
    let mut r = Rng::new(seed as u32 * 7 + 1);
    let m = Mat { dark: mixc(c, hex("#8f8cc0"), 0.42), deep: mixc(c, hex("#6f70ac"), 0.6), light: mixc(c, [1.0, 1.0, 0.97], 0.75), ..Mat::of(c) }.round(56.0 * s).rough(0.35).flow(0.1, 70.0, 12.0).seed(seed);
    let mut balls = vec![];
    let peak = r.r(-0.2, 0.2);
    for i in 0..11 {
        let u = i as f32 / 10.0 - 0.5;
        let h = (1.0 - ((u - peak) * 1.7).powi(2)).max(0.0).sqrt() * smooth(0.52, 0.36, u.abs());
        let rr = (38.0 + 112.0 * h * r.r(0.55, 1.0)) * s;
        balls.push(oval(p(q[0] + u * 520.0 * s, q[1] - rr * 0.55), rr * 1.2, rr));
    }
    let foot = blob(&[p(q[0] - 300.0 * s, q[1] - 14.0 * s), p(q[0], q[1] - 40.0 * s), p(q[0] + 300.0 * s, q[1] - 14.0 * s), p(q[0] + 230.0 * s, q[1] + 14.0 * s), p(q[0] - 230.0 * s, q[1] + 14.0 * s)]);
    let mut all: Vec<&Shape> = balls.iter().collect();
    all.push(&foot);
    a.form(&all, &m, None);
    for i in 0..26 {
        let c = balls[2 + (r.f() * 6.9) as usize].center();
        let (an, k) = (r.r(2.9, 5.2), r.r(0.35, 0.92));
        let e = p(c[0] + an.cos() * 50.0 * s * k, c[1] + an.sin() * 46.0 * s * k);
        a.brush(&arc(e, 34.0 * s, 24.0 * s, 3.3, 5.3), &Brush::of(mixc(m.light, m.dark, 0.35 * r.f()), 15.0 * s).a(0.5).dry(0.5).seed(i));
    }
    a.style = old;
}
pub fn sun(t: &Prop) -> Solid {
    drawn(t, 460.0, 460.0, 2.0, |a, t| {
        let c = t.c("#ffc93c");
        let q = p(0.0, -230.0);
        a.glow(q, 330.0, [1.0, 0.8, 0.4], 0.35);
        for i in 0..14 {
            let an = i as f32 / 14.0 * 2.0 * PI;
            let (long, w) = (if i % 2 == 0 { 206.0 } else { 178.0 }, 0.11);
            let v = |r: f32, b: f32| p(q[0] + (an + b).cos() * r, q[1] + (an + b).sin() * r);
            a.obj(&blob(&[v(134.0, -w), v(134.0, -w), v(long, 0.0), v(long, 0.0), v(134.0, w), v(134.0, w)]), &Mat::of(mixc(c, hex("#ff9a3c"), 0.4)).round(8.0), 5.0);
        }
        a.obj(&oval(q, 116.0, 116.0), &Mat::of(c).round(70.0).rough(0.3).glow(0.25), 6.0);
    })
    .shadow(0.0)
}
pub fn moon(t: &Prop) -> Solid {
    drawn(t, 380.0, 380.0, 2.0, |a, t| {
        let q = p(0.0, -190.0);
        let m = Mat::of(t.c("#f2ead0")).round(60.0).rough(0.3).glow(0.2);
        a.glow(q, 280.0, [0.7, 0.8, 1.0], 0.25);
        // `state` is how full it is
        let k = t.state;
        let edge = |x: f32| -> Vec<P> { (0..=16).map(|i| (i as f32 / 16.0 - 0.5) * PI).map(|an| p(q[0] + x * an.cos() * 130.0, q[1] + an.sin() * 130.0)).collect() };
        let mut pts = edge(-1.0);
        pts.extend(edge(lerp(-0.72, 1.0, k)).into_iter().rev());
        let s = Shape { pts, closed: true };
        a.obj(&s, &m, 6.0);
        a.clip(&s, |a| {
            for (x, y, r) in [(-40.0, -50.0, 26.0), (30.0, -10.0, 18.0), (-20.0, 46.0, 34.0), (60.0, 56.0, 14.0), (56.0, -70.0, 20.0), (-84.0, 10.0, 15.0)] {
                a.tone(&oval(p(q[0] + x, q[1] + y), r, r * 0.94), m.dark, 0.35);
                a.pen(&arc(p(q[0] + x, q[1] + y), r, r * 0.94, 2.6, 5.2), 3.0, m.dark);
            }
        });
    })
    .shadow(0.0)
}
