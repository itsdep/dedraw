//! A drawing, a gust of wind and somebody's face. Two people, a street that passes in layers, everything moves in the wind.
use dedraw::*;
use std::f32::consts::PI;
use std::sync::OnceLock;

const W: f32 = 1920.0;
const H: f32 = 1080.0;
/// Where the houses end and the pavement starts; where the people walk.
const WALL: f32 = 772.0;
const GROUND: f32 = 956.0;
/// Ink of far things is thin and pale, so that people stand out.
fn far_ink(a: &mut Art, k: f32) {
    a.style.ink = mixc(a.style.ink, hex("#a07c88"), k);
}
fn sheet(w: f32, scale: f32) -> Art {
    let mut a = Art::new(w as usize, H as usize, scale);
    a.ambient = [0.5, 0.46, 0.54];
    a.lamps = vec![sun()];
    a.track();
    a
}
/// Late sun from the upper left, so far away that all of the street gets the same.
fn sun() -> Lamp {
    Lamp { at: [-26000.0, -21000.0, 30000.0], color: [1.0, 0.87, 0.62], power: 0.98, reach: 1.0e9 }
}

// ---- the layers of the street, painted once ----

fn sky(a: &mut Art) {
    let c = |y: f32| mixc(mixc(hex("#6fb0c4"), hex("#bcd9cf"), smooth(0.0, 330.0, y)), hex("#ffe3ac"), smooth(240.0, 700.0, y));
    a.fill(&board(0.0, 0.0, W + 700.0, H, 0.0, 1), |q| (c(q[1]), 1.0));
    let mut r = Rng::new(3);
    for i in 0..260 {
        let (x, y) = (r.r(-100.0, W + 700.0), r.r(-20.0, 640.0));
        let k = mixc(c(y), [1.0, 0.95, 0.84], r.r(0.0, 0.3));
        a.brush(
            &line(&[p(x, y), p(x + 120.0, y - r.r(2.0, 16.0)), p(x + r.r(220.0, 380.0), y + r.r(-8.0, 10.0))]),
            &Brush::of(k, r.r(24.0, 60.0)).a(0.22).dry(0.35).seed(i),
        );
    }
}
/// One heap of cloud: flat below, round above, warm where the sun is.
fn clouds(a: &mut Art) {
    a.style.line = 0.0;
    let mut r = Rng::new(8);
    for (n, (x, y, s)) in [(330.0f32, 250.0f32, 1.0f32), (1010.0, 170.0, 0.62), (1520.0, 330.0, 1.15), (2180.0, 200.0, 0.75), (2560.0, 380.0, 0.6)]
        .into_iter()
        .enumerate()
    {
        let m = Mat::new("#f4e2d0").shade("#c4b2c6", "#a59abc").lit("#fffaf0").round(56.0 * s).rough(0.35).flow(0.1, 70.0, 12.0).seed(n as i32);
        let mut balls = vec![];
        for i in 0..11 {
            let u = i as f32 / 10.0 - 0.5;
            let h = (1.0 - (u * 2.0).powi(2)).max(0.0).sqrt();
            let rr = (42.0 + 74.0 * h * r.r(0.65, 1.0)) * s;
            balls.push(oval(p(x + u * 520.0 * s, y - rr * 0.55), rr * 1.2, rr));
        }
        let foot = blob(&[
            p(x - 300.0 * s, y - 14.0),
            p(x, y - 40.0 * s),
            p(x + 300.0 * s, y - 14.0),
            p(x + 230.0 * s, y + 14.0 * s),
            p(x - 230.0 * s, y + 14.0 * s),
        ]);
        let mut all: Vec<&Shape> = balls.iter().collect();
        all.push(&foot);
        a.form(&all, &m, None);
        for i in 0..26 {
            let b = &balls[(r.f() * 10.9) as usize];
            let c = b.center();
            let (an, k) = (r.r(2.9, 5.2), r.r(0.35, 0.92));
            let q = p(c[0] + an.cos() * 50.0 * s * k, c[1] + an.sin() * 46.0 * s * k);
            a.brush(
                &arc(q, 34.0 * s, 24.0 * s, 3.3, 5.3),
                &Brush::of(mixc(hex("#fff6e2"), hex("#e8c8c0"), r.f() * 0.8), 15.0 * s).a(0.5).dry(0.5).seed(i),
            );
        }
    }
}
/// Hills with woods, a town and its tower.
fn hills(a: &mut Art) {
    far_ink(a, 0.75);
    let mut r = Rng::new(5);
    for (y, c, lit, s) in [(590.0, "#a3b2ba", "#cfccc0", 1), (650.0, "#b3a68e", "#e0c79a", 2)] {
        let mut top = vec![p(-300.0, 1200.0)];
        for i in 0..14 {
            top.push(p(-300.0 + i as f32 * 260.0, y + 58.0 * (i as f32 * 1.3 * s as f32).sin() + 24.0 * (i as f32 * 2.9).cos()));
        }
        top.push(p(3300.0, 1200.0));
        let hill = blob(&top);
        a.obj(&hill, &Mat::new(c).lit(lit).round(80.0).rough(0.5).flow(0.2, 90.0, 12.0).seed(s), 2.5);
        a.clip(&hill, |a| {
            for i in 0..420 {
                let x = r.r(-100.0, 3000.0);
                let yy = y - 40.0 + r.f().powi(2) * 200.0;
                let k = ["#c98e5c", "#d8a860", "#a3806c", "#8f9a86", "#c27a56"][(r.f() * 4.99) as usize];
                a.brush(&arc(p(x, yy), 12.0, 10.0, 3.1, 6.2), &Brush::of(mixc(hex(k), hex(c), 0.55), 13.0).a(0.7).dry(0.4).seed(i));
            }
        });
    }
    // the town far away
    for i in 0..34 {
        let (x, w, h) = (r.r(0.0, 2900.0), r.r(46.0, 96.0), r.r(50.0, 120.0));
        let y = 742.0;
        let c = mixc(hex(["#d9b99a", "#c9a08c", "#cfc6b0", "#b8a7a0"][i % 4]), hex("#c8c2c0"), 0.35);
        a.obj(&board(x, y - h, w, h + 40.0, 1.0, i as i32), &Mat::of(c).round(5.0).rough(0.3), 2.0);
        a.obj(
            &cut(&[p(x - 5.0, y - h), p(x + w * 0.5, y - h - w * 0.45), p(x + w + 5.0, y - h)], 1.0, 2),
            &Mat::new(["#b07a6a", "#a56c62", "#8c86a0"][i % 3]).round(6.0),
            2.0,
        );
        for k in 0..4 {
            a.tone(&board(x + 10.0 + (k % 2) as f32 * w * 0.45, y - h + 14.0 + (k / 2) as f32 * 30.0, 9.0, 13.0, 0.0, 1), hex("#7c7488"), 0.7);
        }
    }
    for x in [820.0, 2150.0] {
        a.obj(&board(x, 470.0, 62.0, 300.0, 1.0, 3), &Mat::new("#d6c0a4").round(12.0).rough(0.4), 2.2);
        a.obj(&cut(&[p(x - 8.0, 472.0), p(x + 31.0, 352.0), p(x + 70.0, 472.0)], 1.0, 3), &Mat::new("#8f8aa6").round(18.0), 2.2);
        a.obj(&oval(p(x + 31.0, 510.0), 15.0, 15.0), &Mat::new("#f5ead0").round(3.0), 2.0);
        a.pen(&line(&[p(x + 31.0, 510.0), p(x + 31.0, 500.0)]), 2.0, hex("#5c4860"));
        a.pen(&line(&[p(x + 31.0, 510.0), p(x + 38.0, 513.0)]), 2.0, hex("#5c4860"));
    }
}

/// Everything about a window but the wall around it.
fn window(a: &mut Art, x: f32, y: f32, w: f32, h: f32, shut: Option<&str>, seed: i32) {
    if let Some(c) = shut {
        for s in [-1.0f32, 1.0] {
            let sx = if s < 0.0 { x - w * 0.52 } else { x + w * 1.04 };
            let b = board(sx, y - 3.0, w * 0.48, h + 6.0, 1.0, seed);
            a.soft(&b.mv(5.0, 6.0), hex("#5a2c40"), 0.3, 4.0);
            a.obj(&b, &Mat::new(c).round(4.0).rough(0.4).flow(PI / 2.0, 60.0, 4.0).seed(seed), 2.6);
            for k in 1..8 {
                let yy = y + h * k as f32 / 8.0;
                a.pen(&line(&[p(sx + 5.0, yy), p(sx + w * 0.24, yy + 0.5), p(sx + w * 0.48 - 5.0, yy)]), 1.6, mixc(hex(c), hex("#2a1430"), 0.5));
            }
        }
    }
    a.obj(&board(x - 6.0, y - 6.0, w + 12.0, h + 12.0, 1.0, seed), &Mat::new("#f0e2c8").round(4.0).rough(0.3), 2.6);
    let pane = board(x, y, w, h, 0.5, seed);
    a.fill(&pane, |q| (mixc(hex("#4c5c7c"), hex("#a9c4c4"), clamp01((q[1] - y) / h * 0.7 + (q[0] - x) / w * 0.5)), 1.0));
    a.clip(&pane, |a| {
        // curtains and the sky in the glass
        for s in [-1.0f32, 1.0] {
            let c = x + w * 0.5 + s * w * 0.5;
            a.paint(
                &blob(&[
                    p(c, y - 8.0),
                    p(c - s * w * 0.3, y - 8.0),
                    p(c - s * w * 0.2, y + h * 0.5),
                    p(c - s * w * 0.34, y + h + 9.0),
                    p(c, y + h + 9.0),
                ]),
                &Mat::new("#ead8c4").shade("#b29ab0", "#7f6c92").round(7.0).flow(PI / 2.0, 80.0, 5.0),
            );
        }
        a.fill(&cut(&[p(x + w * 0.62, y), p(x + w * 0.92, y), p(x + w * 0.4, y + h), p(x + w * 0.1, y + h)], 0.0, 1), |_| ([1.0, 0.96, 0.86], 0.28));
        a.soft(&board(x - 5.0, y - 9.0, w + 10.0, 14.0, 0.0, 1), hex("#241838"), 0.55, 4.0);
    });
    for l in [[p(x + w * 0.5, y), p(x + w * 0.5, y + h)], [p(x, y + h * 0.38), p(x + w, y + h * 0.38)]] {
        a.pen(&line(&l), 4.4, hex("#f0e2c8"));
    }
    a.pen(&pane, 2.2, a.style.ink);
    a.obj(&board(x - 13.0, y + h + 5.0, w + 26.0, 9.0, 1.0, seed), &Mat::new("#e8d6b8").round(4.0), 2.6);
    a.soft(&board(x - 11.0, y + h + 15.0, w + 24.0, 8.0, 0.0, 1), hex("#5a2c40"), 0.35, 4.0);
}
/// Geraniums in a box.
fn flowers(a: &mut Art, x: f32, y: f32, w: f32, seed: i32) {
    let mut r = Rng::new(seed as u32 + 40);
    a.obj(&board(x, y, w, 17.0, 1.0, seed), &Mat::new("#a8583c").round(6.0), 2.6);
    for i in 0..(w / 2.6) as i32 {
        let q = p(x + r.f() * w, y - r.f() * 17.0 + 3.0);
        a.brush(
            &line(&[q, p(q[0] + r.r(-5.0, 5.0), q[1] - 7.0), p(q[0] + r.r(-9.0, 9.0), q[1] - 11.0)]),
            &Brush::new(["#5a8a4c", "#7fa850", "#3f6c4c"][i as usize % 3], 6.5).dry(0.1).seed(i),
        );
    }
    for i in 0..(w / 7.0) as i32 {
        let q = p(x + r.f() * w, y - 7.0 - r.f() * 14.0);
        a.obj(&oval(q, 5.2, 4.8), &Mat::new(["#e8483c", "#f2788a", "#ffe08a"][(i % 5 / 2) as usize]).round(4.0), 1.2);
    }
}
fn tiles(a: &mut Art, roof: &Shape, c: &str, seed: i32) {
    let b = roof.bounds();
    let m = Mat::new(c).round(10.0).rough(0.5).flow(0.0, 60.0, 5.0).seed(seed);
    a.obj(roof, &m, 3.4);
    let mut r = Rng::new(seed as u32 + 7);
    a.clip(roof, |a| {
        let mut y = b[1] + 12.0;
        let mut row = 0;
        while y < b[3] {
            let mut x = b[0] - 14.0 + (row % 2) as f32 * 11.0;
            while x < b[2] {
                if r.f() > 0.55 {
                    a.brush(
                        &line(&[p(x + 3.0, y - 6.0), p(x + 11.0, y - 4.0), p(x + 19.0, y - 6.0)]),
                        &Brush::of(mixc(m.base, if r.f() > 0.5 { m.light } else { m.dark }, 0.6), 12.0).a(0.7).dry(0.2).seed(row),
                    );
                }
                a.pen(&arc(p(x + 11.0, y - 3.0), 11.0, 7.0, 0.2, 2.94), 1.7, mixc(m.dark, m.deep, 0.35));
                x += 22.0;
            }
            y += 15.0;
            row += 1;
        }
    });
}
struct House {
    x: f32,
    w: f32,
    top: f32,
    wall: &'static str,
    roof: &'static str,
    shut: Option<&'static str>,
    gable: bool,
    shop: Option<(&'static str, &'static str)>,
}
fn house(a: &mut Art, h: &House, n: i32) {
    let (x, w, top) = (h.x, h.w, h.top);
    let mut r = Rng::new(n as u32 * 13 + 5);
    // chimney behind the roof
    let cx = x + w * (0.2 + 0.55 * r.f());
    let high = if h.gable { w * 0.42 } else { 96.0 };
    a.obj(&board(cx, top - high - 34.0, 36.0, high + 10.0, 1.0, n), &Mat::new("#b8705a").round(8.0).rough(0.6).flow(0.0, 20.0, 4.0), 3.0);
    a.obj(&board(cx - 5.0, top - high - 44.0, 46.0, 13.0, 1.0, n), &Mat::new("#d8c4a4").round(5.0), 3.0);
    let m = Mat::new(h.wall).round(12.0).rough(0.42).flow(PI / 2.0, 130.0, 11.0).seed(n);
    if h.gable {
        let g = cut(&[p(x, top), p(x + w * 0.5, top - w * 0.46), p(x + w, top)], 1.0, n);
        a.obj(&g, &m, 3.4);
        a.obj(&oval(p(x + w * 0.5, top - w * 0.14), 24.0, 24.0), &Mat::new("#f0e2c8").round(4.0), 2.6);
        a.fill(&oval(p(x + w * 0.5, top - w * 0.14), 17.0, 17.0), |q| {
            (mixc(hex("#4c5c7c"), hex("#a9c4c4"), clamp01((q[1] - top + w * 0.14 + 17.0) / 34.0)), 1.0)
        });
        for (s, e) in [(p(x - 20.0, top + 13.0), p(x + w * 0.5, top - w * 0.50)), (p(x + w + 20.0, top + 13.0), p(x + w * 0.5, top - w * 0.50))] {
            a.soft(
                &tube(
                    &line(&[p(s[0] + 4.0, s[1] + 16.0), mix2(p(s[0] + 4.0, s[1] + 16.0), p(e[0], e[1] + 18.0), 0.5), p(e[0], e[1] + 18.0)]),
                    |_| 16.0,
                ),
                hex("#5a2c40"),
                0.3,
                5.0,
            );
            a.bent(&limb(&line(&[s, mix2(s, e, 0.5), e]), |_| 21.0, 0.2, 0.2), &Mat::new(h.roof).round(8.0).rough(0.5), 3.4);
        }
    }
    let wall = board(x, top, w, WALL - top, 1.5, n);
    a.obj(&wall, &m, 3.4);
    a.clip(&wall, |a| {
        // where the plaster has come off
        for _ in 0..3 {
            let (bx, by) = (x + r.f() * (w - 60.0), top + 30.0 + r.f() * (WALL - top - 120.0));
            for k in 0..7 {
                let q = p(bx + (k % 3) as f32 * 21.0 + (k / 3 % 2) as f32 * 10.0, by + (k / 3) as f32 * 10.0);
                if r.f() > 0.25 {
                    a.obj(&board(q[0], q[1], 18.0, 7.5, 0.8, k), &Mat::new("#b9654c").round(2.0).seed(k), 1.1);
                }
            }
        }
        for i in 0..26 {
            let q = p(x + r.f() * w, top + r.f() * (WALL - top));
            a.brush(
                &line(&[q, p(q[0] + r.r(-5.0, 5.0), q[1] + 40.0), p(q[0] + r.r(-9.0, 9.0), q[1] + r.r(60.0, 130.0))]),
                &Brush::of(mixc(m.base, if i % 3 == 0 { m.dark } else { m.light }, 0.45), r.r(14.0, 34.0)).a(0.35).dry(0.7).seed(i),
            );
        }
        a.soft(&board(x - 8.0, top - 6.0, w + 16.0, 30.0, 0.0, 1), hex("#4a2240"), 0.5, 9.0);
        // the plinth
        a.obj(&board(x - 4.0, WALL - 34.0, w + 8.0, 40.0, 1.5, 2), &Mat::new("#a89488").round(6.0).rough(0.6).flow(0.0, 60.0, 6.0), 2.8);
    });
    if !h.gable {
        let roof = cut(&[p(x - 18.0, top + 9.0), p(x + 26.0, top - 92.0), p(x + w - 26.0, top - 92.0), p(x + w + 18.0, top + 9.0)], 1.5, n);
        tiles(a, &roof, h.roof, n);
        a.obj(&board(x - 20.0, top + 5.0, w + 40.0, 10.0, 1.0, n), &Mat::new("#8c5a4c").round(4.0), 2.8);
    }
    let floors = ((WALL - top - 60.0) / 150.0).floor() as i32;
    let cols = ((w - 30.0) / 118.0).floor().max(1.0) as i32;
    let gap = w / cols as f32;
    for f in 0..floors {
        let y = top + 48.0 + f as f32 * 150.0;
        let ground = f == floors - 1;
        for c in 0..cols {
            let (ww, hh) = (46.0, 80.0);
            let wx = x + gap * (c as f32 + 0.5) - ww * 0.5;
            if ground && h.shop.is_some() {
                continue;
            }
            if ground && c == cols / 2 {
                // a door with a step
                let (dw, dh) = (62.0, 132.0);
                let dx = x + gap * (c as f32 + 0.5) - dw * 0.5;
                let dy = WALL - dh - 8.0;
                a.obj(&board(dx - 10.0, dy - 10.0, dw + 20.0, dh + 14.0, 1.0, n), &Mat::new("#e8d6b8").round(6.0), 2.8);
                a.obj(
                    &board(dx, dy, dw, dh + 4.0, 0.8, n),
                    &Mat::new(h.shut.unwrap_or("#7a4a3c")).round(5.0).rough(0.5).flow(PI / 2.0, 90.0, 4.0),
                    2.8,
                );
                for (px, py) in [(9.0, 12.0), (35.0, 12.0), (9.0, 74.0), (35.0, 74.0)] {
                    a.obj(&board(dx + px, dy + py, 19.0, 46.0, 0.6, 1), &Mat::new(h.shut.unwrap_or("#7a4a3c")).round(5.0), 1.8);
                }
                a.obj(&oval(p(dx + dw - 8.0, dy + 70.0), 3.4, 3.4), &Mat::new("#f2cf6a").gloss(0.8).round(3.0), 1.4);
                a.obj(&board(dx - 18.0, WALL - 9.0, dw + 36.0, 14.0, 1.0, 3), &Mat::new("#cdbca8").round(4.0), 2.8);
                continue;
            }
            window(a, wx, y, ww, hh, h.shut, n * 10 + f * 3 + c);
            if hash(n, f * 5 + c, 3) > 0.45 {
                flowers(a, wx - 8.0, y + hh - 8.0, ww + 16.0, n * 7 + c + f);
            }
        }
        if f > 0 {
            a.obj(&board(x - 3.0, y - 34.0, w + 6.0, 9.0, 1.0, f), &Mat::of(mixc(m.base, m.light, 0.6)).round(4.0), 2.2);
        }
    }
    if let Some((stripe, sign)) = h.shop {
        let y = WALL - 168.0;
        let pane = board(x + 26.0, y + 34.0, w - 150.0, 102.0, 0.8, n);
        a.obj(&board(x + 18.0, y + 20.0, w - 134.0, 128.0, 1.0, n), &Mat::new(stripe).round(5.0).rough(0.4), 2.8);
        a.fill(&pane, |q| (mixc(hex("#5c5468"), hex("#ffd892"), clamp01((q[1] - y - 30.0) / 110.0)), 1.0));
        // what is for sale
        a.clip(&pane, |a| {
            let c = ["#d8904a", "#e8b25c", "#b8683c", "#f0cf8a", "#c8503c"];
            for i in 0..((w - 160.0) / 23.0) as i32 {
                for k in 0..2 {
                    let q = p(x + 40.0 + i as f32 * 23.0, y + 86.0 + k as f32 * 48.0);
                    if sign == "books" {
                        let hh = 26.0 + 10.0 * hash(i, k, 5);
                        a.obj(
                            &board(q[0] - 9.0, q[1] - hh, 9.0, hh, 0.4, i),
                            &Mat::new(["#c8503c", "#4c7a86", "#e8b25c", "#6a5a86", "#7f9a5c"][(i * 2 + k) as usize % 5]).round(3.0),
                            1.6,
                        );
                        a.obj(
                            &board(q[0] + 1.0, q[1] - hh * 0.86, 10.0, hh * 0.86, 0.4, i),
                            &Mat::new(["#e8b25c", "#b8503c", "#4c6a8a", "#efe0c0", "#8a5a4c"][(i + k) as usize % 5]).round(3.0),
                            1.6,
                        );
                    } else if sign == "tea" {
                        let r = if (i + k) % 3 == 0 { 11.0 } else { 8.0 };
                        a.obj(
                            &blob(&[
                                p(q[0] - r, q[1] - r * 1.5),
                                p(q[0] - r, q[1] - r * 1.5),
                                p(q[0] + r, q[1] - r * 1.5),
                                p(q[0] + r, q[1] - r * 1.5),
                                p(q[0] + r * 0.6, q[1]),
                                p(q[0] - r * 0.6, q[1]),
                            ]),
                            &Mat::new(["#e8f0e8", "#7fa8b0", "#e07a5c", "#f0cf8a"][(i * 3 + k) as usize % 4]).round(6.0),
                            1.6,
                        );
                    } else {
                        a.obj(
                            &oval(p(q[0], q[1] - 9.0), 11.0, if (i + k) % 3 == 0 { 12.0 } else { 8.0 }),
                            &Mat::new(c[(i + k * 2) as usize % 5]).round(8.0).glow(0.15),
                            1.8,
                        );
                        for z in [-4.0, 1.0, 6.0] {
                            a.pen(
                                &line(&[p(q[0] + z - 2.0, q[1] - 14.0), p(q[0] + z, q[1] - 11.0), p(q[0] + z + 1.0, q[1] - 7.0)]),
                                1.2,
                                hex("#8c4a34"),
                            );
                        }
                    }
                }
            }
            for k in 0..2 {
                a.obj(&board(x + 20.0, y + 86.0 + k as f32 * 48.0, w - 130.0, 6.0, 0.5, 1), &Mat::new("#8c5a4c").round(3.0), 1.8);
            }
            a.fill(&cut(&[p(x + 90.0, y + 30.0), p(x + 130.0, y + 30.0), p(x + 70.0, y + 140.0), p(x + 30.0, y + 140.0)], 0.0, 1), |_| {
                ([1.0; 3], 0.25)
            });
        });
        a.pen(&pane, 2.2, a.style.ink);
        // door of the shop
        let dx = x + w - 92.0;
        a.obj(&board(dx, y + 18.0, 66.0, 152.0, 0.8, n), &Mat::new(stripe).round(5.0).rough(0.4), 2.8);
        a.fill(&board(dx + 11.0, y + 32.0, 44.0, 84.0, 0.5, 2), |q| (mixc(hex("#4c5c7c"), hex("#c9c4a4"), clamp01((q[1] - y - 32.0) / 84.0)), 1.0));
        a.pen(&board(dx + 11.0, y + 32.0, 44.0, 84.0, 0.5, 2), 2.0, a.style.ink);
        // the awning
        let n2 = ((w - 10.0) / 30.0).round() as i32;
        let ww = (w - 10.0) / n2 as f32;
        a.soft(&board(x + 8.0, y + 24.0, w - 6.0, 26.0, 0.0, 1), hex("#3a1a38"), 0.55, 8.0);
        for i in 0..n2 {
            let (l, rr) = (x + 5.0 + i as f32 * ww, x + 5.0 + (i + 1) as f32 * ww);
            let out = |v: f32| v + (v - x - w * 0.5) * 0.05;
            let s = cut(&[p(l, y - 34.0), p(rr, y - 34.0), p(out(rr), y + 18.0), p(out(l), y + 18.0)], 0.4, i);
            let c = if i % 2 == 0 { stripe } else { "#fbeed2" };
            a.obj(&s, &Mat::new(c).round(3.0).rough(0.3).flow(PI / 2.0, 60.0, 6.0), 2.0);
            a.obj(
                &blob(&[p(out(l), y + 14.0), p(out(l), y + 14.0), p(out(rr), y + 14.0), p(out(rr), y + 14.0), p(out((l + rr) * 0.5), y + 40.0)]),
                &Mat::new(c).round(5.0),
                2.0,
            );
        }
    }
}
/// How long the row of houses is before it starts again.
const ROW: f32 = 3480.0;
const HOUSES: [House; 11] = [
    House { x: 0.0, w: 330.0, top: 286.0, wall: "#eebd78", roof: "#b8553e", shut: Some("#5f8a78"), gable: false, shop: None },
    House { x: 330.0, w: 290.0, top: 372.0, wall: "#dc8f70", roof: "#8f5046", shut: Some("#f0dfba"), gable: true, shop: None },
    House { x: 620.0, w: 380.0, top: 236.0, wall: "#d9cfae", roof: "#a8503f", shut: Some("#8c5e58"), gable: false, shop: Some(("#c8503c", "bread")) },
    House { x: 1000.0, w: 250.0, top: 400.0, wall: "#9fbcb0", roof: "#7c5566", shut: Some("#f0dfba"), gable: true, shop: None },
    House { x: 1250.0, w: 360.0, top: 300.0, wall: "#f0d3a0", roof: "#b8553e", shut: Some("#6f86a0"), gable: false, shop: None },
    House { x: 1610.0, w: 310.0, top: 250.0, wall: "#c9795f", roof: "#6c5a78", shut: Some("#f0dfba"), gable: false, shop: None },
    House { x: 1920.0, w: 330.0, top: 356.0, wall: "#efe0bd", roof: "#a8503f", shut: Some("#c8674c"), gable: true, shop: Some(("#5f8a78", "books")) },
    House { x: 2250.0, w: 280.0, top: 268.0, wall: "#e3a765", roof: "#8f5046", shut: Some("#5f7f86"), gable: false, shop: None },
    House { x: 2530.0, w: 350.0, top: 330.0, wall: "#b9c2a0", roof: "#b8553e", shut: Some("#9c5a4c"), gable: false, shop: None },
    House { x: 2880.0, w: 270.0, top: 392.0, wall: "#e8a48a", roof: "#7c5566", shut: Some("#f0dfba"), gable: true, shop: None },
    House { x: 3150.0, w: 330.0, top: 276.0, wall: "#dbc49a", roof: "#a8503f", shut: Some("#5f8a78"), gable: false, shop: Some(("#d8903c", "tea")) },
];

/// One leaf seen from far away.
fn dab(a: &mut Art, q: P, l: f32, turn: f32, c: C) {
    let (s, k) = turn.sin_cos();
    let v = |x: f32, y: f32| p(q[0] + (x * k - y * s) * l, q[1] + (x * s + y * k) * l);
    a.tone(&blob(&[v(-1.0, 0.0), v(-1.0, 0.0), v(-0.25, -0.5), v(0.4, -0.42), v(1.05, 0.0), v(1.05, 0.0), v(0.4, 0.42), v(-0.25, 0.5)]), c, 1.0);
}
/// A tree: trunk, clouds of leaves with light on them, single leaves around.
fn tree(a: &mut Art, x: f32, y: f32, s: f32, tone: usize, seed: i32) {
    let mut r = Rng::new(seed as u32 * 17 + 3);
    // from deep shade to full sun
    let pal: [C; 6] = [
        ["#7c2f3a", "#a8402f", "#d05c2c", "#ec8432", "#fbae4a", "#ffd98a"],
        ["#8a4a30", "#b87230", "#dc9a30", "#f2bc40", "#fcd968", "#fff2b4"],
        ["#6a2438", "#96303a", "#bf4434", "#df6438", "#f58e4e", "#ffc68a"],
    ][tone]
        .map(hex);
    let bark = Mat::new("#8a6054").shade("#553444", "#2c1a34").lit("#cf9c70").round(15.0 * s).rough(0.8).flow(PI / 2.0, 70.0, 4.0);
    let top = p(x + r.r(-16.0, 16.0) * s, y - 330.0 * s);
    // the shadow lies away from the sun
    a.soft(&oval(p(x + 150.0 * s, y + 9.0), 235.0 * s, 15.0), hex("#4a2244"), 0.42, 9.0);
    a.obj(&oval(p(x, y + 2.0), 96.0 * s, 14.0), &Mat::new("#7a5648").round(5.0).rough(0.8), 3.0);
    let trunk = limb(
        &line(&[p(x, y + 3.0), p(x + 7.0 * s, y - 120.0 * s), mix2(p(x, y - 230.0 * s), top, 0.5), top]),
        |u| (50.0 - 28.0 * u + 34.0 * (1.0 - u).powi(9)) * s,
        0.16,
        1.0,
    );
    a.obj(&trunk, &bark, 4.0);
    for (dx, dy, k) in [(-104.0, -130.0, 0.62), (104.0, -130.0, 0.6), (-40.0, -190.0, 0.8)] {
        let q = p(x + 4.0, y - 330.0 * s * k - 40.0 * s);
        a.bent(
            &tube(&line(&[q, p(q[0] + dx * 0.4 * s, q[1] + dy * 0.6 * s), p(q[0] + dx * s, q[1] + dy * s)]), |u| (20.0 - 12.0 * u) * s),
            &bark,
            3.4,
        );
    }
    // grass around the foot
    for i in 0..46 {
        let gx = x + r.r(-86.0, 86.0) * s;
        let h = r.r(12.0, 30.0);
        a.brush(
            &line(&[p(gx, y + 7.0), p(gx + r.r(-3.0, 3.0), y - h * 0.5), p(gx + r.r(-10.0, 12.0), y - h)]),
            &Brush::new(["#6f9a52", "#93b45c", "#4c7a50"][i % 3], 5.0).dry(0.0).taper(0.0, 0.8).seed(i as i32),
        );
    }
    let c = p(x, y - 480.0 * s);
    let mut heaps = vec![];
    for i in 0..17 {
        let (an, d) = (i as f32 * 2.4, (i as f32 / 17.0).sqrt());
        heaps.push((p(c[0] + an.cos() * 205.0 * d * s, c[1] + an.sin() * 158.0 * d * s), r.r(58.0, 84.0) * s));
    }
    let lump = |q: P, rr: f32, r: &mut Rng| -> Shape {
        let n = 26;
        let pts: Vec<P> = (0..n)
            .map(|k| {
                let b = k as f32 / n as f32 * 2.0 * PI;
                let e = rr * if k % 2 == 0 { r.r(1.04, 1.16) } else { r.r(0.9, 0.98) };
                p(q[0] + b.cos() * e * 1.12, q[1] + b.sin() * e)
            })
            .collect();
        blob(&pts)
    };
    let shapes: Vec<Shape> = heaps.iter().map(|h| lump(h.0, h.1, &mut r)).collect();
    let m = Mat { base: pal[2], dark: pal[1], deep: pal[0], light: pal[3], ..Mat::new("#d05c2c") }
        .round(60.0 * s)
        .rough(1.0)
        .flow(0.9, 13.0, 9.0)
        .seed(seed);
    for h in &shapes {
        a.contour(h, &m, 5.5);
    }
    a.form(&shapes.iter().collect::<Vec<_>>(), &m, None);
    // back to front: those near the sun lie on top
    let mut order: Vec<usize> = (0..heaps.len()).collect();
    order.sort_by(|i, j| (heaps[*j].0[0] + heaps[*j].0[1]).total_cmp(&(heaps[*i].0[0] + heaps[*i].0[1])));
    for i in order {
        let (q, rr) = heaps[i];
        // the whole crown is round as well: its lower right is in the shade
        let place = ((c[0] - q[0]) / (205.0 * s) + (c[1] - q[1]) / (158.0 * s)) * 0.55;
        for k in 0..210 {
            let (an, d) = (r.f() * 2.0 * PI, r.f().sqrt());
            let e = p(q[0] + an.cos() * rr * 1.18 * d, q[1] + an.sin() * rr * 1.04 * d);
            let v = 2.5 + (-an.cos() * 0.8 - an.sin()) * 1.35 * d + place + r.r(-0.75, 0.75);
            dab(a, e, r.r(6.5, 10.5) * s, r.r(-0.5, 1.6), pal[(v.round().clamp(0.0, 5.0)) as usize]);
            let _ = k;
        }
    }
    // the edge is made of leaves, and some have already let go
    for k in 0..190 {
        let an = r.f() * 2.0 * PI;
        let far = if k < 150 { r.r(0.94, 1.05) } else { r.r(1.06, 1.24) };
        let e = p(c[0] + an.cos() * 282.0 * s * far, c[1] + an.sin() * 232.0 * s * far);
        // only next to a heap
        if k < 150 && !heaps.iter().any(|h| dist(h.0, e) < h.1 * 1.3) {
            continue;
        }
        dab(a, e, r.r(6.5, 9.5) * s, r.f() * 6.0, pal[1 + (r.f() * 4.5) as usize]);
    }
}
fn street_lamp(a: &mut Art, x: f32, y: f32) {
    let m = Mat::new("#4c5c62").shade("#2c3444", "#161a2c").lit("#9cb8ac").round(6.0).rough(0.3).flow(PI / 2.0, 90.0, 4.0);
    a.obj(&board(x - 6.0, y - 470.0, 12.0, 470.0, 0.5, 1), &m, 3.6);
    a.obj(&blob(&[p(x - 16.0, y + 4.0), p(x - 13.0, y - 44.0), p(x, y - 62.0), p(x + 13.0, y - 44.0), p(x + 16.0, y + 4.0)]), &m, 3.6);
    a.obj(&board(x - 26.0, y - 424.0, 52.0, 7.0, 0.5, 1), &m, 3.0);
    a.obj(
        &cut(&[p(x - 15.0, y - 476.0), p(x + 15.0, y - 476.0), p(x + 24.0, y - 532.0), p(x - 24.0, y - 532.0)], 0.5, 1),
        &Mat::new("#ffe9b0").glow(0.35).round(8.0),
        3.6,
    );
    a.obj(&cut(&[p(x - 30.0, y - 530.0), p(x, y - 562.0), p(x + 30.0, y - 530.0)], 0.5, 1), &m, 3.6);
}
/// The row of trees and lamps between the houses and the people.
const TREES: f32 = 2600.0;
const ROOTS: f32 = 812.0;
fn trees(a: &mut Art) {
    far_ink(a, 0.35);
    for (x, s, t) in [(260.0, 1.0, 0), (1130.0, 1.08, 1), (1990.0, 0.95, 2)] {
        tree(a, x, ROOTS, s, t, (x * 0.1) as i32);
    }
    for x in [700.0, 1560.0, 2430.0] {
        street_lamp(a, x, ROOTS + 8.0);
    }
}
/// The pavement as seen from above; `pave` puts it into perspective.
const PAVE: f32 = 2400.0;
const ROWS: [f32; 7] = [740.0, 786.0, 822.0, 872.0, 940.0, 1026.0, 1140.0];
fn stones(a: &mut Art) {
    let mut r = Rng::new(21);
    a.fill(&board(0.0, 740.0, PAVE + 8.0, 340.0, 0.0, 1), |q| (mixc(hex("#dcbf9c"), hex("#c49a7c"), smooth(780.0, 1080.0, q[1])), 1.0));
    let rows = ROWS;
    for (n, v) in rows.windows(2).enumerate() {
        let wide = 200.0;
        for i in -1..(PAVE / wide) as i32 + 1 {
            let x = (i as f32 + if n % 2 == 0 { 0.0 } else { 0.5 }) * wide;
            let k = (i + 12) % 12;
            let c = mixc(
                hex(["#e2c6a0", "#d2ae8c", "#dcbc98", "#c8a486", "#e6cda8"][(hash(k, n as i32, 4) * 4.99) as usize]),
                hex("#b88c78"),
                0.25 * n as f32 / 5.0,
            );
            a.paint(
                &board(x + 1.0, v[0] + 1.0, wide - 2.0, v[1] - v[0] - 2.0, 0.6, k),
                &Mat::of(c).round(3.0).rough(0.35).flow(0.0, 90.0, 8.0).seed(k * 7 + n as i32),
            );
        }
    }
    for i in 0..500 {
        let (x, y) = (r.f() * PAVE, 745.0 + r.f().sqrt() * 335.0);
        let c = mixc(hex("#f0d8b4"), hex("#9c7470"), r.f());
        a.brush(&line(&[p(x, y), p(x + 30.0, y + 1.0), p(x + r.r(50.0, 130.0), y)]), &Brush::of(c, r.r(3.0, 12.0)).a(0.28).dry(0.7).seed(i));
    }
    for (n, v) in rows.windows(2).enumerate() {
        a.pen(&line(&[p(-10.0, v[0]), p(PAVE * 0.5, v[0]), p(PAVE + 10.0, v[0])]), 2.0 + n as f32 * 0.5, hex("#8f6a68"));
    }
    // the kerb in front of the houses
    a.paint(&board(-10.0, 774.0, PAVE + 20.0, 13.0, 0.0, 1), &Mat::new("#efe0c4").round(5.0));
    a.pen(&line(&[p(-10.0, 788.0), p(PAVE * 0.5, 788.0), p(PAVE + 10.0, 788.0)]), 3.0, hex("#7c5860"));
}

// ---- small things that move ----

const LEAVES: [&str; 5] = ["#e8702c", "#f4a83c", "#d8482c", "#ffcc58", "#b85a30"];
/// A leaf: `flat` 1 seen from above, 0 edge on, less than 0 from below.
fn leaf(a: &mut Art, at: P, s: f32, turn: f32, flat: f32, seed: i32) {
    let c = hex(LEAVES[(seed.unsigned_abs() % 5) as usize]);
    let c = if flat < 0.0 { mixc(c, hex("#7a3030"), 0.35) } else { mixc(c, hex("#fff0b0"), 0.2 * flat) };
    let k = if flat.abs() < 0.14 { 0.14 } else { flat.abs() };
    a.steady(20_000 + seed, |a| {
        a.with(Aff::at(at, 0.0, 1.0, k).mul(Aff::at(p(0.0, 0.0), turn, s, s)), |a| {
            let l = blob(&[
                p(1.12, 0.05),
                p(1.12, 0.05),
                p(0.62, -0.36),
                p(0.05, -0.56),
                p(-0.55, -0.42),
                p(-0.86, 0.0),
                p(-0.55, 0.42),
                p(0.05, 0.56),
                p(0.62, 0.4),
            ]);
            a.tone(&l, c, 1.0);
            if s > 5.0 {
                let dark = mixc(c, hex("#4a1430"), 0.6);
                a.clip(&l, |a| a.tone(&blob(&[p(-1.0, 0.02), p(0.1, 0.03), p(1.2, 0.05), p(0.6, 0.7), p(-0.7, 0.7)]), mixc(c, dark, 0.28), 1.0));
                a.pen(&l, 0.17, dark);
                a.pen(&line(&[p(-1.5, 0.14), p(-0.6, 0.0), p(0.9, 0.04)]), 0.15, dark);
                for (x, y) in [(-0.3, 0.3), (0.15, 0.36), (0.52, 0.24)] {
                    a.pen(&line(&[p(x - 0.2, 0.0), p(x - 0.05, -y * 0.6), p(x + 0.12, -y)]), 0.08, dark);
                    a.pen(&line(&[p(x - 0.2, 0.0), p(x - 0.05, y * 0.6), p(x + 0.12, y)]), 0.08, dark);
                }
            }
        })
    });
}
/// How far the wind has blown until `t`: its speed summed up. `gusts`: from, to, how strong.
fn blown(t: f32, gusts: &[(f32, f32, f32)]) -> f32 {
    // a gust swells and dies as sin^2, so its sum is known
    t * 60.0
        + gusts
            .iter()
            .map(|(f, e, k)| {
                let u = clamp01((t - f) / (e - f));
                (u - (u * 2.0 * PI).sin() / (2.0 * PI)) * (e - f) * 0.5 * k
            })
            .sum::<f32>()
}
fn gust(t: f32, gusts: &[(f32, f32, f32)]) -> f32 {
    gusts
        .iter()
        .map(|(f, e, k)| {
            let u = clamp01((t - f) / (e - f));
            (u * PI).sin().powi(2) * k / 1400.0
        })
        .sum::<f32>()
}
/// Leaves on the pavement: they lie, and slide and roll when the wind takes them.
fn fallen(a: &mut Art, cam: f32, way: f32) {
    let wide = 3800.0;
    for i in 0..120 {
        let h = |k: i32| hash(i, k, 77);
        let y = 800.0 + h(1).powf(0.8) * 268.0;
        // each needs its own strength of wind before it goes
        let go = way * (0.25 + 0.5 * h(2));
        let hop = (go / 90.0 + h(3) * 6.0).sin().abs() * 9.0 * smooth(0.0, 40.0, (go - way * 0.4).abs());
        let x = (h(4) * wide + go - cam + wide * 0.5).rem_euclid(wide) - wide * 0.5;
        let q = p(W * 0.5 + x * pace(y), y);
        if q[0] > -40.0 && q[0] < W + 40.0 {
            let s = 6.5 + (y - 800.0) / 268.0 * 8.5;
            a.soft(&oval(p(q[0] + 4.0, y + 3.0), s, s * 0.32), hex("#5a2c40"), 0.35, 2.0);
            leaf(a, p(q[0], y - hop), s, h(5) * 6.3 + go / 130.0, 0.42 + 0.1 * (go / 60.0 + i as f32).sin(), i);
        }
    }
}
/// Leaves in the air. `near` 0 behind the people, 1 in front of them.
/// Those in front flow round the `faces`, as the air does: a leaf on a nose reads as a mistake.
fn flying(a: &mut Art, cam: f32, t: f32, way: f32, wind: f32, near: f32, faces: &[P]) {
    let wide = 2700.0;
    let n = if near > 0.5 { 16 } else { 44 };
    for i in 0..n {
        let h = |k: i32| hash(i, k, 91 + near as i32);
        let z = lerp(0.75 + 0.35 * h(1), 1.5 + 0.5 * h(1), near);
        // the wind carries, the leaf falls slowly and is lifted again
        let go = way * (0.7 + 0.5 * h(2)) * z;
        let x = (h(3) * wide + go - cam * z + wide * 0.5).rem_euclid(wide) - wide * 0.5;
        let fall = (h(4) + t * (0.045 + 0.03 * h(5)) * (1.0 - 0.7 * wind.min(1.0))).fract();
        let swing = t * (1.3 + h(6)) + h(7) * 6.0 + go / 260.0;
        let y = -60.0 + fall * 1060.0 + swing.sin() * 34.0 * z - wind * 60.0 * (go / 300.0 + h(8) * 6.0).sin();
        let s = (6.0 + 5.0 * h(9)) * z * if near > 0.5 { 1.25 } else { 1.0 };
        let mut q = p(W * 0.5 + x, y);
        for f in faces {
            let f = p(f[0] - cam + W * 0.5, f[1]);
            let d = dist(q, f).max(1.0);
            let k = (d.powi(3) + 150f32.powi(3)).cbrt() / d;
            q = p(f[0] + (q[0] - f[0]) * k, f[1] + (q[1] - f[1]) * k);
        }
        leaf(a, q, s, swing * 0.9 + go / 200.0, (swing * 1.7 + go / 90.0).cos(), i);
    }
}

// ---- the sheet of paper ----

/// One stroke of a felt pen: its way on a sheet of 200 x 150, colour, width.
type Stroke = (Vec<P>, &'static str, f32);
/// Legs and arms of a drawn figure: where feet and hands are, right and left.
struct Limbs {
    legs: [(f32, f32); 2],
    arms: [(f32, f32); 2],
}
/// What is drawn on the sheet: 0 a man with a sheet on his face, 1 both of them running after it.
/// At the very end the second one comes alive, ten drawings a second.
fn picture(n: usize, t: f32) -> Vec<Stroke> {
    let v = |s: &[(f32, f32)]| -> Vec<P> { s.iter().map(|q| p(q.0, q.1)).collect() };
    // which drawing of the running ones it is; 0 is the still one
    let k = if n == 1 { ((t - ALIVE) * 10.0).max(-1.0).floor() as i32 + 1 } else { 0 };
    let live = k as f32;
    let mut o = vec![
        (
            v(&[(10., 136.), (28., 130.), (46., 137.), (66., 131.), (88., 137.), (110., 131.), (134., 137.), (158., 130.), (190., 136.)]),
            "#6aa84a",
            5.0,
        ),
        (v(&[(12., 142.), (50., 139.), (96., 143.), (150., 139.), (188., 142.)]), "#4a8a4a", 4.0),
        (v(&[(14., 22.), (24., 12.), (35., 22.), (25., 33.), (14., 23.), (20., 16.), (30., 26.)]), "#f4b428", 4.6),
        (v(&[(42., 23.), (50., 24.)]), "#f4b428", 3.0),
        (v(&[(36., 34.), (41., 41.)]), "#f4b428", 3.0),
        (v(&[(22., 40.), (21., 49.)]), "#f4b428", 3.0),
        (v(&[(41., 12.), (49., 8.)]), "#f4b428", 3.0),
    ];
    let leaves = |o: &mut Vec<Stroke>, at: &[(f32, f32)]| {
        for (i, (x, y)) in at.iter().enumerate() {
            let (x, y) = (12.0 + (x - 12.0 + live * 6.0).rem_euclid(178.0), y + 3.0 * (live * 1.1 + i as f32).sin() * live.min(1.0));
            o.push((
                v(&[(x - 4., y + 2.), (x, y - 3.), (x + 4., y + 1.), (x, y + 3.), (x - 3., y + 2.)]),
                ["#e8702c", "#d8482c", "#f0a030"][i % 3],
                2.6,
            ));
        }
    };
    // a little girl, moved and leaning: the same strokes for both pictures
    let girl = |o: &mut Vec<Stroke>, x: f32, y: f32, lean: f32, l: Limbs, cry: bool| {
        let g = |s: &[(f32, f32)]| -> Vec<P> { s.iter().map(|q| p(x + q.0 - (q.1 - 50.) * lean, y + q.1)).collect() };
        let (legs, arms, wave) = (l.legs, l.arms, 4.0 * (live * 1.9).sin() * live.min(1.0));
        o.push((g(&[(-4., 48.), (legs[0].0 * 0.6 - 2., 62.), legs[0]]), "#3c5a9c", 4.4));
        o.push((g(&[(5., 48.), (legs[1].0 * 0.6 + 2., 62.), legs[1]]), "#3c5a9c", 4.4));
        o.push((g(&[(-7., 24.), (8., 27.), (-9., 32.), (10., 36.), (-10., 41.), (10., 46.), (-9., 49.)]), "#f0b028", 6.0));
        o.push((g(&[(7., 27.), (arms[0].0 * 0.6, arms[0].1 * 0.6 + 10.), arms[0]]), "#f0b028", 4.0));
        o.push((g(&[(-7., 27.), (arms[1].0 * 0.6, arms[1].1 * 0.6 + 10.), arms[1]]), "#f0b028", 4.0));
        o.push((g(&[(-11., 21.), (0., 25.), (11., 21.), (2., 20.), (-9., 23.)]), "#d8342c", 5.0));
        o.push((g(&[(-9., 23.), (-22., 29. + wave), (-29., 23. - wave), (-38., 29. + wave)]), "#d8342c", 4.6));
        o.push((g(&[(0., -9.), (12., 0.), (10., 13.), (0., 18.), (-10., 13.), (-12., 0.), (0., -9.)]), "#e08a60", 2.6));
        o.push((g(&[(-13., 14.), (-15., -2.), (-6., -13.), (6., -13.), (15., -2.), (13., 13.)]), "#7a3c28", 5.4));
        o.push((g(&[(-11., -4.), (-4., -7.), (3., -4.), (10., -7.)]), "#7a3c28", 4.6));
        for e in [-4., 5.] {
            o.push((g(&[(e, 2.), (e + 0.4, 4.6)]), "#2a1a2c", 2.6));
        }
        o.push(if cry {
            (g(&[(0., 9.), (3., 11.), (0., 14.), (-2., 11.), (0., 9.)]), "#c02c3c", 2.4)
        } else {
            (g(&[(-5., 9.), (0., 13.), (6., 8.)]), "#c02c3c", 2.4)
        });
    };
    let man = |o: &mut Vec<Stroke>, x: f32, y: f32, lean: f32, l: Limbs, face: bool| {
        let g = |s: &[(f32, f32)]| -> Vec<P> { s.iter().map(|q| p(x + q.0 - (q.1 - 60.) * lean, y + q.1)).collect() };
        let (legs, arms) = (l.legs, l.arms);
        o.push((g(&[(-5., 66.), (legs[0].0 * 0.6 - 2., 78.), legs[0]]), "#4a4a5c", 4.6));
        o.push((g(&[(6., 66.), (legs[1].0 * 0.6 + 2., 78.), legs[1]]), "#4a4a5c", 4.6));
        o.push((
            g(&[(-8., 24.), (9., 27.), (-10., 32.), (11., 37.), (-11., 42.), (12., 47.), (-13., 53.), (14., 58.), (-14., 64.), (15., 68.)]),
            "#2f7a78",
            6.6,
        ));
        o.push((g(&[(8., 28.), (arms[0].0 * 0.6 + 2., arms[0].1 * 0.6 + 11.), arms[0]]), "#2f7a78", 4.6));
        o.push((g(&[(-8., 28.), (arms[1].0 * 0.6 - 2., arms[1].1 * 0.6 + 11.), arms[1]]), "#2f7a78", 4.6));
        o.push((g(&[(0., -12.), (13., -2.), (11., 14.), (0., 20.), (-11., 14.), (-13., -2.), (0., -12.)]), "#e08a60", 2.6));
        o.push((g(&[(-12., -4.), (-6., -13.), (2., -10.), (8., -15.), (13., -4.)]), "#3a2c3c", 5.0));
        // the cup keeps its tea
        let (cx, cy) = (arms[1].0 - 1.0, arms[1].1 - 3.0);
        o.push((g(&[(cx - 6., cy - 6.), (cx - 4., cy + 4.), (cx + 4., cy + 4.), (cx + 6., cy - 6.), (cx - 6., cy - 6.)]), "#c8583c", 3.0));
        o.push((g(&[(cx, cy - 11.), (cx + 2.5, cy - 16.), (cx, cy - 21.)]), "#8aa0b8", 1.8));
        if face {
            for (z, w) in [(0.0, 4.6), (-3.6, 4.0)] {
                o.push((
                    g(&[
                        (-11.5 - z * 0.7, 8.0 + z * 0.4),
                        (-8. - z * 0.5, 17. + z),
                        (0., 21. + z),
                        (9. + z * 0.5, 17. + z),
                        (12.5 + z * 0.7, 8. + z * 0.4),
                    ]),
                    "#3a2c3c",
                    w,
                ));
            }
            for e in [-5., 6.] {
                o.push((g(&[(e, -3.), (e + 4.4, 1.), (e, 5.), (e - 4.4, 1.), (e, -3.)]), "#2a1a2c", 1.7));
                o.push((g(&[(e + 1., 0.4), (e + 1.2, 2.0)]), "#2a1a2c", 2.2));
            }
            o.push((g(&[(-5., 8.), (0., 12.), (6., 7.5)]), "#c02c3c", 2.4));
        }
    };
    let paper = |o: &mut Vec<Stroke>, c: &[P]| {
        for k in 0..7 {
            let u = k as f32 / 6.0;
            o.push((vec![mix2(c[0], c[3], u), mix2(mix2(c[0], c[3], u), mix2(c[1], c[2], u), 0.5), mix2(c[1], c[2], u)], "#fffdf4", 6.0));
        }
        for e in 0..4 {
            o.push((vec![c[e], mix2(c[e], c[e + 1], 0.5), c[e + 1]], "#4a6a9c", 2.5));
        }
    };
    if n == 0 {
        girl(&mut o, 60.0, 63.0, 0.0, Limbs { legs: [(-7., 70.), (8., 70.)], arms: [(26., 14.), (-20., 12.)] }, true);
        man(&mut o, 142.0, 44.0, -0.06, Limbs { legs: [(-7., 89.), (9., 89.)], arms: [(31., 20.), (-31., 24.)] }, false);
        // the sheet on his face, with something on it
        paper(&mut o, &v(&[(126., 32.), (156., 28.), (161., 58.), (130., 64.), (126., 32.)]));
        o.push((v(&[(134., 52.), (137., 42.), (140., 53.)]), "#f0b028", 2.6));
        o.push((v(&[(148., 51.), (150., 40.), (153., 50.)]), "#2f7a78", 2.6));
        o.push((v(&[(132., 57.), (144., 55.), (156., 54.)]), "#6aa84a", 2.0));
        leaves(&mut o, &[(88., 26.), (98., 104.), (112., 20.), (180., 34.), (30., 72.), (182., 92.), (72., 28.), (92., 60.)]);
    } else {
        // a run in eight drawings: a foot goes back on the ground and comes forward through the air
        let foot = |half: f32, long: f32, low: f32| {
            let a = (live / 8.0 + half) * 2.0 * PI;
            (long * a.cos(), low - 11.0 * (-a.sin()).max(0.0))
        };
        let (swing, hop) = ((live / 8.0 * 2.0 * PI).cos(), 3.0 * (live / 8.0 * 4.0 * PI).cos());
        let far = |s: f32| 3.0 * (live * 1.3 + s).sin() * live.min(1.0);
        girl(
            &mut o,
            100.0,
            62.0 - hop,
            0.2,
            Limbs {
                legs: [foot(0.0, 22., 70.), foot(0.5, 22., 70.)],
                arms: [(24. + far(0.0), 2. + far(1.0)), (-18. - 5.0 * swing, 24. + 3.0 * swing)],
            },
            false,
        );
        man(
            &mut o,
            52.0,
            47.0 - 3.0 * (live / 8.0 * 4.0 * PI + 1.6).cos(),
            0.16,
            Limbs { legs: [foot(0.3, 24., 88.), foot(0.8, 24., 88.)], arms: [(28. + far(2.0), 6. + far(3.0)), (-26., 30.)] },
            true,
        );
        let (x, y) = (far(0.4) * 1.3, far(1.7) * 1.3);
        paper(&mut o, &v(&[(148. + x, 34. + y), (178. + x, 22. - y), (186. + x, 46. + y), (156. + x, 57. - y), (148. + x, 34. + y)]));
        // the wind
        let s = (live * 5.0) % 15.0;
        o.push((v(&[(98. + s, 24.), (116. + s, 18.), (132. + s, 25.), (127. + s, 32.), (121. + s, 27.)]), "#7ab0d0", 2.6));
        o.push((v(&[(136. + s, 74.), (150. + s, 79.), (164. + s, 84.), (174. + s, 80.)]), "#7ab0d0", 2.6));
        o.push((v(&[(76. + s, 13.), (92. + s, 9.), (106. + s, 14.)]), "#7ab0d0", 2.6));
        leaves(&mut o, &[(134., 98.), (158., 108.), (176., 96.), (136., 12.), (186., 72.), (18., 74.), (84., 34.), (142., 66.)]);
    }
    if k > 0 {
        // every drawing is made anew, so no line is quite where it was
        for (i, (l, _, _)) in o.iter_mut().enumerate() {
            for (j, q) in l.iter_mut().enumerate() {
                let h = |z: i32| hash(i as i32 * 40 + j as i32, k, z) - 0.5;
                *q = p(q[0] + 1.5 * h(1), q[1] + 1.5 * h(2));
            }
        }
    }
    o
}
/// How the sheet lies in space: turned around the upright, the level and its own axis; `bend` rolls it, `flap` ripples it.
#[derive(Clone, Copy)]
struct Sheet {
    at: P,
    size: f32,
    turn: [f32; 3],
    bend: f32,
    flap: f32,
}
impl Sheet {
    /// A place on the sheet, 0..200 and 0..150, in the scene, and how near it is.
    fn go(&self, q: P, t: f32) -> (P, f32) {
        let (x, y) = (q[0] - 100.0, q[1] - 75.0);
        let u = x / 100.0;
        let z = self.bend * 60.0 * (0.5 - u * u)
            + self.flap * 11.0 * ((u * 3.4 - t * 11.0).sin() * (0.4 + 0.6 * u.abs()) + 0.5 * (y / 30.0 + t * 8.0).sin());
        let x = x * (1.0 - 0.13 * self.bend * self.bend);
        let ([a, b, c], mut v) = (self.turn, [x, y, z]);
        let (s, k) = c.sin_cos();
        v = [v[0] * k - v[1] * s, v[0] * s + v[1] * k, v[2]];
        let (s, k) = b.sin_cos();
        v = [v[0], v[1] * k - v[2] * s, v[1] * s + v[2] * k];
        let (s, k) = a.sin_cos();
        v = [v[0] * k + v[2] * s, v[1], -v[0] * s + v[2] * k];
        let far = 1.0 / (1.0 - v[2] / 900.0);
        (p(self.at[0] + v[0] * self.size * far, self.at[1] + v[1] * self.size * far), v[2])
    }
    /// The place on its rim that is nearest to `to`.
    fn rim(&self, to: P, t: f32) -> P {
        (0..56)
            .map(|i| {
                let u = i as f32 / 8.0 % 1.75 / 1.75;
                match i / 14 {
                    0 => p(200.0 * u, 0.0),
                    1 => p(200.0, 150.0 * u),
                    2 => p(200.0 - 200.0 * u, 150.0),
                    _ => p(0.0, 150.0 - 150.0 * u),
                }
            })
            .map(|q| self.go(q, t).0)
            .min_by(|a, b| dist(*a, to).total_cmp(&dist(*b, to)))
            .unwrap()
    }
    /// The same sheet, moved so that `gap` pixels of air are left between its rim and `to`.
    fn away(mut self, to: P, gap: f32, t: f32) -> Sheet {
        for _ in 0..5 {
            let (q, d) = (self.rim(to, t), dist(self.at, to).max(1.0));
            let k = gap - dist(q, to);
            self.at = p(self.at[0] + (self.at[0] - to[0]) / d * k, self.at[1] + (self.at[1] - to[1]) / d * k);
        }
        self
    }
    fn draw(&self, a: &mut Art, t: f32, n: usize) {
        let strips = if self.size > 1.5 { 26 } else { 12 };
        let edge = |i: usize| i as f32 * 200.0 / strips as f32;
        let mut all: Vec<(f32, usize)> = (0..strips).map(|i| (self.go(p((edge(i) + edge(i + 1)) * 0.5, 75.0), t).1, i)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let w = (3.6 * self.size.powf(0.35)).max(1.4);
        let mut front = 0.0;
        for (_, i) in all {
            let (x0, x1) = (edge(i), edge(i + 1));
            let c: Vec<P> = [p(x0 - 0.7, 0.0), p(x1 + 0.7, 0.0), p(x1 + 0.7, 150.0), p(x0 - 0.7, 150.0)].iter().map(|q| self.go(*q, t).0).collect();
            // which side we see, and how it stands to the sun
            let ((q0, z0), (q1, z1), (q2, z2)) = (self.go(p(x0, 0.0), t), self.go(p(x1, 0.0), t), self.go(p(x0, 150.0), t));
            let k = self.size;
            let (e, f) = ([q1[0] - q0[0], q1[1] - q0[1], (z1 - z0) * k], [q2[0] - q0[0], q2[1] - q0[1], (z2 - z0) * k]);
            let m = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]];
            let l = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt().max(1e-4);
            let s = if m[2] >= 0.0 { 1.0 } else { -1.0 };
            front += s;
            let light = clamp01(0.62 + 0.55 * (m[0] * -0.55 + m[1] * -0.5 + m[2] * 0.62) / l * s);
            let paper = mixc(mixc(hex("#a08aa6"), hex("#f2e2c8"), smooth(0.2, 0.7, light)), hex("#fffbee"), smooth(0.66, 1.0, light));
            let paper = if s < 0.0 { mixc(paper, hex("#d8c4b8"), 0.35) } else { paper };
            a.fill(&Shape { pts: c.clone(), closed: true }, |_| (paper, 1.0));
            let mut rim = vec![(0, 1), (2, 3)];
            if i == 0 {
                rim.push((3, 0));
            }
            if i == strips - 1 {
                rim.push((1, 2));
            }
            for (u, v) in rim {
                let l = Shape { pts: vec![c[u], mix2(c[u], c[v], 0.5), c[v]], closed: false };
                let ink = a.style.ink;
                a.tone(&tube(&l, |_| w), ink, 1.0);
            }
        }
        // through the back shines only the first drawing: what the second one is, is a surprise
        let seen = if front > 0.0 { 0.94 } else { 0.13 };
        if front > 0.0 || n == 0 {
            for (i, (l, c, wide)) in picture(n, t).iter().enumerate() {
                let l = line(&line(l).pts.iter().map(|q| self.go(*q, t).0).collect::<Vec<_>>());
                // how much the sheet is turned away thins the strokes
                let thin = clamp01(front.abs() / strips as f32);
                a.brush(
                    &l,
                    &Brush::of(hex(c), wide * self.size * lerp(0.6, 1.0, thin))
                        .a(seen)
                        .dry(if self.size > 1.5 { 0.34 } else { 0.1 })
                        .taper(0.0, 0.0)
                        .seed(i as i32),
                );
            }
        }
    }
}

struct World {
    sky: Art,
    clouds: Art,
    hills: Art,
    row: Art,
    trees: Art,
    stones: Art,
}
static WORLD: OnceLock<World> = OnceLock::new();
fn layers(scale: f32) -> &'static World {
    WORLD.get_or_init(|| {
        let make = |w: f32, f: &(dyn Fn(&mut Art) + Sync)| {
            let mut a = sheet(w, scale);
            f(&mut a);
            a
        };
        // all at once, each on its own core
        std::thread::scope(|s| {
            let sky = s.spawn(|| make(W + 700.0, &sky));
            let clouds = s.spawn(|| make(2900.0, &clouds));
            let hills = s.spawn(|| make(3000.0, &hills));
            let row = s.spawn(|| {
                make(ROW + 60.0, &|a: &mut Art| {
                    far_ink(a, 0.45);
                    let mut all: Vec<usize> = (0..HOUSES.len()).collect();
                    all.sort_by(|i, j| HOUSES[*j].top.total_cmp(&HOUSES[*i].top));
                    for i in all {
                        house(a, &HOUSES[i], i as i32);
                    }
                })
            });
            let trees = s.spawn(|| make(TREES, &trees));
            let stones = s.spawn(|| make(PAVE + 8.0, &stones));
            World {
                sky: sky.join().unwrap(),
                clouds: clouds.join().unwrap(),
                hills: hills.join().unwrap(),
                row: row.join().unwrap(),
                trees: trees.join().unwrap(),
                stones: stones.join().unwrap(),
            }
        })
    })
}
/// How fast a thing passes that stands at height `y` of the picture.
fn pace(y: f32) -> f32 {
    0.56 + (y - WALL).max(0.0) / (GROUND - WALL) * 0.44
}
/// The street seen from `cam`. `wind` 0 a breeze .. 1 a gust; `t` moves it.
fn street(a: &mut Art, cam: f32, t: f32, wind: f32) {
    let w = layers(a_scale(a));
    a.lay_at(&w.sky, |q| p(q[0] + 200.0 + (cam * 0.01).rem_euclid(300.0), if q[1] < 2.0 { 4.0 - q[1] } else { q[1] }));
    a.lay_at(&w.clouds, |q| p((q[0] + cam * 0.03 - t * 9.0 + 400.0).rem_euclid(2880.0), q[1] + 10.0));
    a.lay_at(&w.hills, |q| p((q[0] + cam * 0.09).rem_euclid(2900.0), q[1]));
    a.fill(&board(-50.0, 300.0, W + 100.0, 520.0, 0.0, 1), |q| (hex("#ffe2b0"), 0.34 * smooth(330.0, 720.0, q[1])));
    a.lay_at(&w.row, |q| p((q[0] - W * 0.5 + cam * pace(0.0) + 960.0).rem_euclid(ROW), q[1]));
    // the air between here and there
    a.fill(&board(-50.0, -300.0, W + 100.0, 1160.0, 0.0, 1), |q| (hex("#ffdca8"), 0.10 + 0.16 * smooth(400.0, 780.0, q[1])));
    // the pavement
    a.lay_at(&w.stones, |q| if q[1] < WALL { p(-9999.0, 0.0) } else { p((cam + (q[0] - W * 0.5) / pace(q[1])).rem_euclid(PAVE), q[1]) });
    // its joints run to the horizon; each keeps its own hand, however far the street has moved
    for (n, v) in ROWS.windows(2).enumerate().skip(1) {
        let off = if n % 2 == 0 { 0.0 } else { 100.0 };
        let first = ((cam - W * 0.62 / pace(v[0]) - off) / 200.0).floor() as i32;
        for i in first..first + 14 {
            let at = |y: f32| p(W * 0.5 + (i as f32 * 200.0 + off - cam) * pace(y), y);
            let joint = line(&[at(v[0]), at((v[0] + v[1]) * 0.5), at(v[1])]);
            a.steady(n as i32 * 1000 + i.rem_euclid(997), |a| a.pen(&joint, 2.2 + n as f32 * 0.4, hex("#8f6a68")));
        }
    }
    // shade under the houses
    a.soft(&board(-60.0, WALL - 8.0, W + 120.0, 22.0, 0.0, 1), hex("#5a3048"), 0.5, 9.0);
    // trees: the higher, the more they sway; leaves shiver
    let k = pace(ROOTS);
    let force = 5.0 + 26.0 * wind;
    a.lay_at(&w.trees, |q| {
        let x = q[0] - W * 0.5 + cam * k + 960.0;
        // the lamps between the trees stand still
        let tree = [260.0, 1130.0, 1990.0].iter().map(|c| (x.rem_euclid(TREES) - c).abs()).fold(1e9, f32::min);
        let up = clamp01((ROOTS - q[1]) / 700.0) * (1.0 - smooth(310.0, 400.0, tree));
        let lean = up * up * force * (1.6 * wind + (t * 1.3 + x * 0.002).sin() * 0.7 + (t * 2.9 + x * 0.004).sin() * 0.3);
        let leafy = smooth(0.26, 0.5, up) * (1.6 + 5.0 * wind);
        let (n, m) = (noise(x / 26.0 - t * 3.0, q[1] / 26.0 + t * 1.1, 3) - 0.5, noise(x / 24.0 + t * 1.7, q[1] / 24.0 - t * 2.3, 4) - 0.5);
        p((x - lean + n * 2.0 * leafy).rem_euclid(TREES), q[1] + m * 2.0 * leafy)
    });
}
/// The scale the sheets are painted in: that of the film, not of the lens.
fn a_scale(a: &Art) -> f32 {
    a.w as f32 / W
}

// ---- who plays ----

fn girl() -> Person {
    Person { scarf: Some(Mat::new("#d83c34").shade("#94283c", "#4c1430").lit("#ff8a5c").rough(0.2)), iris: hex("#4f7a4c"), ..Person::new() }
}
fn man() -> Person {
    Person {
        wear: Wear::Coat,
        style: Hair::Short,
        hair: Mat::new("#5c3a30").shade("#3a2228", "#1e1218").lit("#b0764e").rough(0.3).flow(1.3, 80.0, 6.0),
        nose: 1.9,
        skin: Mat::new("#e8a37c").shade("#bf6c5c", "#7c3c50").lit("#ffd2a6").rough(0.05).flow(0.9, 70.0, 18.0),
        top: Mat::new("#2f7f7c").shade("#1f4f5c", "#142a40").lit("#74bfa8").rough(0.22).flow(1.2, 80.0, 9.0),
        legs: Mat::new("#5a4a5c").shade("#3a2c44", "#1e162c").lit("#94809c").rough(0.25).flow(1.4, 80.0, 8.0),
        shoes: Mat::new("#8a5238").shade("#54303c", "#281628").lit("#d8945c").rough(0.15).gloss(0.4),
        iris: hex("#6a4a34"),
        head: 0.94,
        build: 1.12,
        eyes: 0.9,
        lashes: 0.0,
        brows: 1.5,
        age: 0.3,
        beard: true,
        glasses: true,
        ..Person::new()
    }
}
const TALL: f32 = 0.76;
const SMALL: f32 = 0.67;

/// Set the lower foot on the pavement.
fn grounded(who: &Person, mut q: Pose) -> Pose {
    q.at[1] = GROUND - who.reach(&q) * q.size;
    q
}
/// Down and back before one goes off: `k` how far.
fn gather(who: &Person, q: Pose, k: f32, busy: bool) -> Pose {
    if k <= 0.0 {
        return q;
    }
    let c = Pose {
        legs: [[0.95, 0.05, 1.05, 0.1], [0.0, 0.05, 0.95, 0.8]],
        lean: 0.42,
        twist: -0.25,
        arms: [if busy { q.arms[0] } else { [-0.8, 0.2, 1.1, 0.0, 0.0, 0.0] }, [0.5, 0.2, 1.4, 0.0, 0.0, 0.0]],
        grip: [if busy { q.grip[0] } else { FIST }, FIST],
        ..q
    };
    grounded(who, q.to(&c, k))
}
/// A value that runs through `(second, value)`, soft at every key.
fn keyed<const N: usize>(k: &[(f32, [f32; N])], t: f32) -> [f32; N] {
    let n = k.len();
    let i = k.iter().position(|q| q.0 > t).unwrap_or(n);
    if i == 0 {
        return k[0].1;
    }
    if i == n {
        return k[n - 1].1;
    }
    let (a, b) = (k[i - 1], k[i]);
    let (u, long) = ((t - a.0) / (b.0 - a.0), b.0 - a.0);
    // the speed at a key comes from its neighbours
    let slope = |j: usize| -> [f32; N] {
        if j == 0 || j == n - 1 {
            [0.0; N]
        } else {
            std::array::from_fn(|z| (k[j + 1].1[z] - k[j - 1].1[z]) / (k[j + 1].0 - k[j - 1].0))
        }
    };
    let (s, e) = (slope(i - 1), slope(i));
    let (u2, u3) = (u * u, u * u * u);
    std::array::from_fn(|z| {
        a.1[z] * (2.0 * u3 - 3.0 * u2 + 1.0) + s[z] * long * (u3 - 2.0 * u2 + u) + b.1[z] * (3.0 * u2 - 2.0 * u3) + e[z] * long * (u3 - u2)
    })
}

// ---- small players ----

/// A town pigeon, about 80 long, looks to the right. `wing` -1 down .. 1 up when it flies, `None` when it walks.
fn pigeon(a: &mut Art, at: P, s: f32, flip: bool, wing: Option<f32>, peck: f32, i: i32) {
    let tone = ["#8a90a8", "#a09aa8", "#6f7894", "#b8a89c"][i as usize % 4];
    let m = Mat::new(tone).lit("#e0dce0").round(13.0).rough(0.3).seed(i);
    let dark = Mat::new("#565a78").round(8.0).rough(0.3).seed(i + 3);
    a.with(Aff::at(at, 0.0, if flip { -s } else { s }, s), |a| {
        let fly = wing.is_some();
        let feather = |a: &mut Art, up: f32, m: &Mat, x: f32| {
            let l = up * 80.0;
            let q = |dx: f32, y: f32, k: f32| p(x + dx, y - l * k);
            let tips = [q(-13.0, -32.0, 1.08), q(-27.0, -30.0, 0.93), q(-37.0, -29.0, 0.72), q(-41.0, -28.0, 0.46)];
            let w = blob(&[
                q(17.0, -31.0, 0.0),
                q(13.0, -34.0, 0.5),
                q(3.0, -33.0, 0.9),
                tips[0],
                q(-17.0, -31.0, 0.9),
                tips[1],
                q(-25.0, -30.0, 0.72),
                tips[2],
                q(-29.0, -29.0, 0.5),
                tips[3],
                q(-28.0, -27.0, 0.2),
                q(-16.0, -24.0, 0.0),
            ]);
            a.obj(&w, m, 3.2);
            for (k, z) in tips.iter().enumerate() {
                let r = q(2.0 - 7.0 * k as f32, -30.0, 0.34 - 0.05 * k as f32);
                a.pen(&line(&[r, mix2(r, *z, 0.5), mix2(r, *z, 0.86)]), 1.5, m.deep);
            }
        };
        if let Some(w) = wing {
            feather(a, w * 0.9 + 0.1, &Mat { base: m.dark, light: m.base, ..m }, 6.0);
        }
        a.obj(&blob(&[p(-26.0, -24.0), p(-58.0, -26.0), p(-64.0, -16.0), p(-54.0, -12.0), p(-22.0, -15.0)]), &dark, 3.0);
        if !fly {
            for x in [-3.0, 7.0] {
                a.pen(&line(&[p(x, -10.0), p(x + 1.0, -3.0), p(x + 7.0, 0.0)]), 3.0, hex("#d8604c"));
            }
        }
        a.obj(&blob(&[p(-34.0, -24.0), p(-16.0, -40.0), p(12.0, -42.0), p(28.0, -30.0), p(20.0, -14.0), p(-6.0, -7.0), p(-26.0, -13.0)]), &m, 3.4);
        let h = if fly { p(38.0, -46.0) } else { p(lerp(26.0, 42.0, peck), lerp(-60.0, -13.0, peck)) };
        a.bent(
            &tube(&line(&[p(16.0, -32.0), mix2(p(22.0, -34.0), h, 0.55), h]), |u| 25.0 - 7.0 * u),
            &Mat::new("#5c8a80").lit("#a8d0a0").round(9.0).seed(i),
            3.2,
        );
        let k = lerp(0.0, 1.0, peck);
        a.with(Aff::at(h, k, 1.0, 1.0), |a| {
            a.obj(&cut(&[p(8.0, -4.0), p(21.0, 1.0), p(8.0, 4.0)], 0.2, 1), &Mat::new("#e8b070").round(3.0), 2.4);
            a.obj(&oval(p(0.0, 0.0), 11.0, 10.0), &m.round(8.0), 3.0);
            a.tone(&oval(p(4.0, -2.0), 3.6, 3.6), hex("#f08a3c"), 1.0);
            a.tone(&oval(p(4.4, -2.0), 1.9, 1.9), hex("#1a1020"), 1.0);
        });
        match wing {
            Some(w) => feather(a, w, &m, 0.0),
            None => {
                a.obj(
                    &blob(&[p(12.0, -33.0), p(-8.0, -36.0), p(-36.0, -24.0), p(-50.0, -17.0), p(-30.0, -13.0), p(-4.0, -15.0)]),
                    &m.seed(i + 5),
                    2.8,
                );
                for (x, y) in [(-14.0, -28.0), (-22.0, -20.0)] {
                    a.pen(&line(&[p(x + 12.0, y - 1.0), p(x + 2.0, y + 5.0), p(x - 8.0, y + 5.0)]), 3.4, dark.dark);
                }
            }
        }
    });
}
/// A puff of dust: `u` 0 fresh .. 1 gone.
fn puff(a: &mut Art, at: P, u: f32, size: f32, seed: i32) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let e = 1.0 - (1.0 - u).powi(3);
    for i in 0..6 {
        let h = |k: i32| hash(i, k, seed);
        let q = p(at[0] + (h(1) - 0.6) * 130.0 * size * e, at[1] - h(2) * 60.0 * size * e + 4.0);
        let r = (13.0 + 15.0 * h(3)) * size * (0.45 + 0.75 * e);
        let k = (1.0 - u).powf(1.3);
        a.soft(&oval(p(q[0] + 2.0, q[1] + 4.0), r, r * 0.86), hex("#a8766c"), 0.45 * k, 3.0);
        a.soft(&oval(q, r * 0.9, r * 0.78), hex("#fff0d4"), 0.85 * k, 2.5);
    }
}
/// Gusts one can see: a white line that runs along a curl. It bends around the `faces`, over the hair or under the chin.
fn streaks(a: &mut Art, t: f32, from: f32, to: f32, cam: f32, faces: &[P]) {
    if t < from || t > to {
        return;
    }
    for i in 0..9 {
        let h = |k: i32| hash(i, k, 55);
        let start = from + h(1) * (to - from - 0.5).max(0.0);
        let u = (t - start) / (0.5 + 0.25 * h(2));
        if !(0.0..1.4).contains(&u) {
            continue;
        }
        let (x, y) = (h(3) * 2300.0 - 500.0, 150.0 + h(4) * 640.0);
        let mut pts = vec![p(x, y), p(x + 190.0, y - 26.0), p(x + 390.0, y + 12.0), p(x + 560.0, y - 22.0)];
        if i % 2 == 0 {
            // a curl at the end
            pts.extend([p(x + 690.0, y - 62.0), p(x + 740.0, y - 118.0), p(x + 690.0, y - 146.0), p(x + 656.0, y - 108.0), p(x + 700.0, y - 82.0)]);
        } else {
            pts.extend([p(x + 780.0, y - 4.0), p(x + 980.0, y - 30.0)]);
        }
        let l = faces.iter().fold(line(&pts), |l, f| {
            const FREE: f32 = 185.0;
            let f = p(f[0] - cam + W * 0.5, f[1]);
            let side = if y < f[1] + 30.0 { -1.0 } else { 1.0 };
            l.map(|q| {
                let near = (-((q[0] - f[0]) / FREE / 1.15).powi(2)).exp();
                let (is, must) = ((q[1] - f[1]) * side, FREE * near);
                let clear = 0.5 * (is + must + (is - must).hypot(50.0));
                p(q[0], f[1] + lerp(is, clear, smooth(0.0, 0.5, near)) * side)
            })
        });
        let (b, e) = (clamp01(u - 0.4), clamp01(u));
        if e - b > 0.02 {
            a.brush(&l.part(b, e), &Brush::of(hex("#fffaf0"), 5.0 + 3.0 * h(6)).a(0.72).dry(0.0).taper(0.7, 0.2).seed(i));
        }
    }
}
/// A paper cup. `tilt` as the hand holds it.
fn cup(a: &mut Art, at: P, s: f32, tilt: f32, t: f32, steam: f32) {
    a.with(Aff::at(at, tilt, s, s), |a| {
        // a thin thread of steam that sways and thins out
        for i in 0..2 {
            let u = (t * 0.36 + i as f32 / 2.0).fract();
            let q = |v: f32| p(-2.0 + ((u + v) * 5.0 + i as f32 * 2.1 + t * 0.8).sin() * (2.0 + 9.0 * (u + v)), -54.0 - (u * 0.7 + v) * 74.0);
            let l = line(&[q(0.0), q(0.14), q(0.28), q(0.42), q(0.56), q(0.7)]);
            a.soft(&tube(&l, |v| (3.4 + 4.0 * u) * (v * PI).sin().max(0.08)), hex("#fffaf0"), 0.62 * steam * (u * PI).sin(), 2.4);
        }
        let c = cut(&[p(-20.0, -40.0), p(20.0, -40.0), p(14.5, 34.0), p(-14.5, 34.0)], 0.2, 1);
        a.obj(&c, &Mat::new("#fbf0dc").round(14.0).rough(0.1), 3.8);
        a.obj(&cut(&[p(-18.4, -20.0), p(18.4, -20.0), p(16.0, 14.0), p(-16.0, 14.0)], 0.2, 1), &Mat::new("#c8583c").round(14.0).rough(0.3), 2.6);
        a.obj(&board(-23.0, -48.0, 46.0, 10.0, 0.2, 1), &Mat::new("#fffaf0").round(4.0), 3.4);
        a.obj(&board(-18.0, -54.0, 36.0, 7.0, 0.2, 1), &Mat::new("#fffaf0").round(3.0), 2.8);
    });
}

// ---- the story: every moment has its name, picture and sound use the same ----

const BAR: f32 = 240.0 / 104.0;
/// the wind takes the sheet
const GUST: f32 = 1.25 * BAR;
/// she is off
const RUN: f32 = GUST + 0.785;
/// One running step of hers in the chase; the music counts the same. 0.9 is the sine of her turn: she runs a little towards us,
/// so on the picture a step is shorter.
const STEP: f32 = 575.0 * SMALL * 0.9 / SPEED;
/// twice she closes her fingers on air
const NEARLY: [f32; 2] = [RUN + 4.6 * STEP, RUN + 9.1 * STEP];
const LEAP: f32 = RUN + 12.0 * STEP;
/// as long as gravity allows
const FLY: f32 = 0.62;
const STOP: f32 = LEAP + 1.06;
const SLAP: f32 = STOP + 1.15;
const SKID: f32 = SLAP + 1.0;
const PEEL: f32 = SLAP + 2.7;
const SHOW: f32 = SLAP + 4.45;
const LOOK: f32 = SHOW + 2.0;
const LAUGH: f32 = LOOK + 1.2;
/// one "ha"; the band plays eighths of the same length
const HA: f32 = 60.0 / 141.0 / 2.0;
const AGAIN: f32 = LAUGH + 8.0 * HA;
const OFF: f32 = AGAIN + 0.72;
/// the last run is a little slower
const SPEED6: f32 = 940.0;
const STEP6: f32 = 575.0 * SMALL * 0.8415 / SPEED6;
const LENS: f32 = OFF + 8.0 * STEP6;
/// the drawn ones start to run
const ALIVE: f32 = LENS + 0.55;
const END: f32 = LENS + 2.35;
const GUSTS: [(f32, f32, f32); 4] =
    [(GUST - 0.7, RUN + 1.0, 1300.0), (RUN + 0.9, STOP, 700.0), (SLAP - 0.9, SLAP + 0.9, 1100.0), (AGAIN - 0.5, END, 1000.0)];

// ---- one: she walks and looks at her drawing ----

/// one step a beat
const STROLL: f32 = 265.0 * SMALL * 0.8134 * 4.0 / BAR;
const YAW: f32 = 0.95;
/// she starts between two trees: a yellow sweater before a yellow tree is hard to see
const X1: f32 = 857.0;
fn one_x(t: f32) -> f32 {
    let u = clamp01((t - GUST) / 0.5);
    let go = (t - RUN + 0.24).max(0.0);
    X1 + STROLL * (t.min(GUST) + 0.5 * (u - u * u / 2.0)) + 1500.0 * go * go
}
/// She holds it up against the sun, and that is just what the wind waited for.
fn lifts(t: f32) -> f32 {
    smooth(0.5, 1.12, t)
}
fn one_body(t: f32) -> Pose {
    let x = one_x(t);
    let mut q = Pose::walk(p(x, GROUND), SMALL, YAW, (x - X1) / (SMALL * YAW.sin()));
    let up = lifts(t);
    q.arms = [[lerp(0.75, 1.75, up), 0.05, lerp(1.0, 0.75, up), -0.1, 0.0, 0.0], [lerp(0.7, 1.7, up), 0.05, lerp(1.1, 0.8, up), -0.15, 0.0, 0.0]];
    q.head = [-0.12, q.head[1] - 0.1 + 0.32 * up, 0.05 * (t * 1.7).sin()];
    q.lean -= 0.06 * up;
    q.face = Face::CALM.look(0.5, 0.35).to(&Face { eyes: 1.0, ..Face::JOY }.look(0.5, -0.3), up);
    q.wind = p(10.0 + 95.0 * gust(t, &GUSTS), -6.0);
    if t > GUST {
        // stands, both hands after it
        let mut w = Pose::stand(p(x, GROUND), SMALL, YAW);
        w.legs = [[0.34, 0.05, 0.12, -0.2], [-0.3, 0.05, 0.12, 0.36]];
        w.lean = 0.14;
        w.arms = [[1.5, 0.15, 0.55, 0.0, 0.1, 0.0], [2.0, 0.12, 0.35, 0.0, 0.1, 0.0]];
        w.grip = [OPEN; 2];
        w.head = [0.1, 0.3, 0.0];
        w.face = Face::WOW.look(0.6, -0.5);
        w.wind = q.wind;
        let (fast, slow) = (smooth(GUST, GUST + 0.2, t), smooth(GUST, GUST + 0.42, t));
        let mut m = q.to(&w, slow);
        m.arms = std::array::from_fn(|i| std::array::from_fn(|k| lerp(q.arms[i][k], w.arms[i][k], fast)));
        m.grip = [REST.to(&OPEN, fast); 2];
        m.face = q.face.to(&w.face, fast);
        // down before it goes off
        let mut c = w;
        c.legs = [[0.95, 0.05, 1.05, 0.1], [0.05, 0.05, 1.0, 0.75]];
        c.lean = 0.32;
        c.arms = [[-0.7, 0.2, 0.9, 0.0, 0.0, 0.0], [0.5, 0.2, 1.3, 0.0, 0.0, 0.0]];
        c.face = Face::EFFORT.look(0.6, -0.5);
        m = m.to(&c, smooth(RUN - 0.42, RUN - 0.22, t));
        m.at[0] = x;
        m = grounded(&girl(), m);
        let mut r = Pose::dash(p(x, GROUND), SMALL, 1.15, (x - one_x(RUN - 0.24)) / (SMALL * 1.15f32.sin()));
        r.face = c.face;
        r.wind = q.wind;
        q = m.to(&r, smooth(RUN - 0.22, RUN - 0.02, t));
    }
    q
}
fn one_sheet(t: f32) -> Sheet {
    let s = t.min(GUST);
    let q = one_body(s);
    let up = lifts(s);
    let pull = smooth(GUST - 0.75, GUST, t);
    let mut c = Sheet {
        at: p(q.at[0] + lerp(158.0, 166.0, up) + 10.0 * pull, q.at[1] - lerp(206.0, 352.0, up) + 5.0 * (t * 2.3).sin()),
        size: 0.9,
        turn: [-0.72 + 0.06 * (t * 1.9).sin() + 0.2 * pull, -0.12 + 0.12 * up, 0.05 * (t * 1.4).sin() - 0.12 * pull],
        bend: 0.22 + 0.1 * (t * 2.1).sin() - 0.5 * pull,
        flap: 0.22 + 0.9 * pull,
    };
    if t > GUST {
        let u = t - GUST;
        let [x, y] = keyed(
            &[
                (0.0, [0.0, 0.0]),
                (0.1, [46.0, -30.0]),
                (0.32, [210.0, -150.0]),
                (0.62, [470.0, -190.0]),
                (0.95, [900.0, -130.0]),
                (1.3, [1500.0, -180.0]),
            ],
            u,
        );
        c.at = p(c.at[0] + x, c.at[1] + y);
        c.turn = [c.turn[0] + 8.0 * u, c.turn[1] + 5.0 * u, c.turn[2] + 3.4 * u];
        c.bend += 0.8 * (u * 9.0).sin();
    }
    c
}
fn one_pose(t: f32) -> Pose {
    let mut q = one_body(t);
    if t < GUST + 0.16 {
        // the lower corners lie between thumb and fingers
        let (me, c) = (girl(), one_sheet(t.min(GUST)));
        let mut h = q;
        h.grip = [HOLD; 2];
        // the palms look at us, as the sheet does
        (h.arms[0][4], h.arms[0][5]) = (0.8, -1.9);
        (h.arms[1][4], h.arms[1][5]) = (0.5, 0.0);
        me.touch(&mut h, 0, c.go(p(140.0, 140.0), t).0);
        me.touch(&mut h, 1, c.go(p(22.0, 138.0), t).0);
        let k = 1.0 - smooth(GUST, GUST + 0.16, t);
        q.arms = std::array::from_fn(|i| std::array::from_fn(|j| lerp(q.arms[i][j], h.arms[i][j], k)));
        q.grip = [HOLD.to(&q.grip[0], 1.0 - k), HOLD.to(&q.grip[1], 1.0 - k)];
    }
    q
}
/// The frame of the street in which people move.
fn on_street(a: &mut Art, cam: f32, f: impl FnOnce(&mut Art)) {
    a.with(Aff::at(p(W * 0.5 - cam, 0.0), 0.0, 1.0, 1.0), f);
}
/// The shadow of a person: dark at the feet, long and soft away from the sun. In the air it gets small and pale.
fn shade(a: &mut Art, x: f32, up: f32, s: f32) {
    let k = 1.0 - 0.45 * smooth(0.0, 260.0, up);
    let c = hex("#43203f");
    let long = blob(&[
        p(x - 60.0 * s, GROUND + 2.0),
        p(x + 90.0 * s, GROUND - 16.0),
        p(x + 330.0 * s, GROUND - 40.0),
        p(x + 560.0 * s, GROUND - 62.0),
        p(x + 640.0 * s, GROUND - 56.0),
        p(x + 560.0 * s, GROUND - 34.0),
        p(x + 330.0 * s, GROUND - 6.0),
        p(x + 90.0 * s, GROUND + 14.0),
    ]);
    a.soft(&long, c, 0.34 * k, 7.0);
    a.soft(&oval(p(x + 14.0 * s, GROUND + 3.0), 150.0 * s * (0.7 + 0.3 * k), 17.0 * s), c, 0.62 * k, 6.0);
}
fn one(a: &mut Art, t: f32) {
    let off = RUN - 0.2;
    let x = one_x(t.min(off)) + 60.0 * (t - off).max(0.0);
    let cam = x + lerp(250.0, 140.0, smooth(0.0, 3.0, t)) + 190.0 * smooth(GUST, RUN, t);
    let z = lerp(1.1, 1.0, smooth(0.0, 2.6, t));
    a.camera(p(960.0, 540.0 + 44.0 * (z - 1.0) * 10.0), z);
    let (way, wind) = (blown(t, &GUSTS), gust(t, &GUSTS));
    street(a, cam, t, wind);
    fallen(a, cam, way);
    flying(a, cam, t, way, wind, 0.0, &[]);
    let me = girl();
    let c = one_sheet(t);
    on_street(a, cam, |a| {
        shade(a, one_x(t), 0.0, SMALL);
        me.draw_holding(a, t, one_pose, |a| {
            if t < GUST + 0.05 {
                c.draw(a, t, 0)
            }
        });
        if t >= GUST + 0.05 {
            c.draw(a, t, 0);
        }
        puff(a, p(one_x(off), GROUND), (t - off) / 0.5, 0.8, 5);
    });
    flying(a, cam, t, way, wind, 1.0, &[me.face_at(&one_pose(t))]);
    streaks(a, t, GUST - 0.35, RUN + 0.6, cam, &[me.face_at(&one_pose(t))]);
}

// ---- two: after it ----

const SPEED: f32 = 1000.0;
const X2: f32 = 6030.0;
/// where the pigeons sit
const FLOCK: f32 = X2 + SPEED * 2.15;
/// on the ground again
const LAND: f32 = LEAP + FLY;
fn two_x(t: f32) -> f32 {
    // she comes down with all her speed and slides until it is gone
    let u = (t - LAND).max(0.0);
    X2 + SPEED * (t.min(LAND) - RUN) + SPEED * (1.0 - (-4.2 * u).exp()) / 4.2
}
fn two_up(t: f32) -> f32 {
    let u = clamp01((t - LEAP) / FLY);
    880.0 * u * (1.0 - u)
}
/// The arm that reaches for the sheet: how far it is out, and whether the fingers have closed on air.
fn reach(t: f32) -> (f32, f32) {
    let at = NEARLY.iter().copied().min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs())).unwrap();
    (smooth(at - 0.42, at - 0.08, t) * (1.0 - smooth(at + 0.12, at + 0.42, t)), smooth(at - 0.02, at + 0.07, t))
}
/// Where the sheet is: ahead of her and above the ground. Twice she nearly has it, the third time she jumps.
fn two_sheet(t: f32) -> Sheet {
    let [n, m] = NEARLY;
    let [dx, dy] = keyed(
        &[
            (RUN - 0.2, [330.0, 640.0]),
            (RUN + 0.7, [420.0, 590.0]),
            (n - 0.1, [262.0, 590.0]),
            (n + 0.03, [262.0, 600.0]),
            (n + 0.4, [470.0, 760.0]),
            (0.5 * (n + m), [430.0, 610.0]),
            (m - 0.12, [270.0, 640.0]),
            (m + 0.03, [268.0, 652.0]),
            (m + 0.4, [440.0, 800.0]),
            (LEAP - 0.05, [400.0, 800.0]),
            (LEAP + 0.32, [300.0, 850.0]),
            (LEAP + 0.42, [320.0, 860.0]),
            (LEAP + 0.75, [660.0, 830.0]),
            (LEAP + 1.2, [1300.0, 700.0]),
        ],
        t,
    );
    let c = Sheet {
        at: p(two_x(t) + dx, GROUND - dy),
        size: 0.9,
        turn: [0.4 + (t * 2.6).sin() * 1.0, 0.5 * (t * 3.3 + 1.0).sin(), 0.55 * (t * 2.1).sin() + 0.2],
        bend: 0.75 * (t * 4.4).sin(),
        flap: 0.7,
    };
    if t > LEAP {
        // in the jump it is a hand's breadth away, whatever she does
        let tip = finger(&two_body(t));
        let k = smooth(LEAP + 0.02, LEAP + 0.26, t) * (1.0 - smooth(LEAP + 0.36, LEAP + 0.6, t));
        let near = Sheet { at: p(tip[0] + 90.0, tip[1] - 70.0), ..c }.away(tip, 34.0, t);
        return Sheet { at: mix2(c.at, near.at, k), ..c };
    }
    // it never comes nearer than just too far for her arm
    let from = shoulder(&two_body(t));
    if dist(c.rim(from, t), from) < LONG + 40.0 {
        return c.away(from, LONG + 40.0, t);
    }
    c
}
/// From her shoulder to her finger tips.
const LONG: f32 = 238.0;
fn shoulder(q: &Pose) -> P {
    let f = girl().face_at(q);
    p(f[0] + 6.0, f[1] + 88.0)
}
/// The tip of the middle finger of the hand she reaches with.
fn finger(q: &Pose) -> P {
    let mut z = *q;
    let palm = girl().hand(q, 1);
    z.grip[1].tip = z.grip[1].f[2][3];
    let tip = girl().hand(&z, 1);
    p(palm[0] + (tip[0] - palm[0]) * 1.06, palm[1] + (tip[1] - palm[1]) * 1.06)
}
fn two_body(t: f32) -> Pose {
    let me = girl();
    let x = two_x(t);
    let mut q = Pose::run(p(x, GROUND), SMALL, 1.12, (x - X2) / (SMALL * 1.12f32.sin()));
    // she still gathers speed: far forward at first
    q.lean += 0.26 * (-(t - RUN).max(0.0) * 3.0).exp();
    q.head = [-0.1, 0.22, 0.0];
    // it is her drawing that flies away: she smiles only when they run after it together
    q.face = Face { open: 0.5, brow: 0.75, frown: -0.9, wide: 0.42, smile: -0.45, eyes: 1.18, squint: 0.0, ..Face::CALM }.look(0.45, -0.6);
    q.wind = p(0.0, -4.0);
    let mut l = q;
    if t > LEAP - 0.34 {
        // gather, push off, stretch, come down, slide, and look where it went
        let base = Pose { at: p(x, GROUND - 517.0 * SMALL), ..q };
        let keys = [
            (
                LEAP - 0.16,
                Pose {
                    legs: [[1.15, 0.04, 1.25, 0.1], [0.35, 0.04, 1.3, 0.75]],
                    arms: [[-1.0, 0.2, 0.8, 0.0, 0.0, 0.0], [-0.8, 0.2, 0.7, 0.0, 0.0, 0.0]],
                    lean: 0.5,
                    face: Face::EFFORT.look(0.4, -0.6),
                    ..base
                },
            ),
            (
                LEAP + 0.08,
                Pose {
                    legs: [[1.25, 0.04, 1.35, 0.3], [-0.45, 0.04, 0.12, 0.9]],
                    arms: [[-0.4, 0.3, 0.9, 0.0, 0.0, 0.0], [2.0, 0.1, 0.5, 0.0, 0.0, 0.0]],
                    lean: 0.16,
                    face: Face::EFFORT.look(0.4, -0.8),
                    grip: [FIST, OPEN],
                    ..base
                },
            ),
            (
                LEAP + 0.28,
                Pose {
                    legs: [[0.4, 0.05, 1.2, 0.7], [-0.68, 0.05, 0.8, 0.9]],
                    arms: [[-0.95, 0.45, 0.35, 0.1, -0.2, 0.0], [2.42, 0.05, 0.05, 0.0, 0.05, 0.0]],
                    lean: 0.32,
                    head: [0.0, 0.36, 0.0],
                    face: Face { open: 0.35, ..Face::EFFORT }.look(0.4, -0.8),
                    grip: [OPEN, OPEN],
                    ..base
                },
            ),
            (
                LAND - 0.04,
                Pose {
                    legs: [[0.86, 0.06, 0.62, -0.1], [0.28, 0.06, 0.62, 0.15]],
                    arms: [[-0.6, 0.7, 0.4, 0.1, 0.0, 0.0], [1.5, 0.5, 0.4, 0.0, 0.0, 0.0]],
                    lean: 0.1,
                    head: [0.0, 0.26, 0.0],
                    face: Face::WOW.look(0.5, -0.7),
                    grip: [OPEN, OPEN],
                    ..base
                },
            ),
            (
                LAND + 0.14,
                Pose {
                    legs: [[1.5, 0.08, 1.75, 0.05], [0.95, 0.08, 1.85, 0.7]],
                    arms: [[-0.7, 0.85, 0.5, 0.1, 0.0, 0.0], [0.6, 0.6, 0.5, 0.0, 0.0, 0.0]],
                    lean: 0.6,
                    head: [0.0, 0.1, 0.0],
                    face: Face::EFFORT.look(0.5, -0.2),
                    grip: [OPEN, OPEN],
                    ..base
                },
            ),
            (
                LAND + 0.4,
                Pose {
                    legs: [[0.62, 0.06, 0.66, 0.0], [0.05, 0.06, 0.6, 0.45]],
                    arms: [[-0.35, 0.4, 0.8, 0.1, 0.0, 0.0], [0.9, 0.35, 1.2, 0.0, 0.0, 0.0]],
                    lean: 0.24,
                    head: [0.0, 0.3, 0.0],
                    face: Face::WOW.look(0.6, -0.6),
                    grip: [OPEN, OPEN],
                    ..base
                },
            ),
        ];
        l = play(&keys, t);
        l.at = p(x, 0.0);
        l = grounded(&me, l);
        l.at[1] -= two_up(t);
    }
    let mut o = q.to(&l, smooth(LEAP - 0.34, LEAP - 0.16, t));
    if t > LEAP {
        o.at = l.at;
    }
    o
}
fn two_pose(t: f32) -> Pose {
    let mut q = two_body(t);
    // on the run she reaches twice, and what she gets is air
    let (k, shut) = reach(t);
    if k > 0.0 && t < LEAP - 0.3 {
        let (me, c) = (girl(), two_sheet(t));
        q.lean += 0.1 * k;
        let mut h = q;
        h.grip[1] = OPEN;
        h.arms[1] = [1.7, 0.1, 0.35, 0.0, 0.0, 0.0];
        // towards the nearest place of its rim, as far as the arm goes
        let from = shoulder(&h);
        let rim = c.rim(from, t);
        let far = (LONG - 44.0) / dist(rim, from).max(1.0);
        me.touch(&mut h, 1, mix2(from, rim, far));
        q.arms[1] = std::array::from_fn(|j| lerp(q.arms[1][j], h.arms[1][j], k));
        q.grip[1] = FIST.to(&OPEN, k * (1.0 - shut));
    }
    q
}
/// `front`: those between her and us, or those behind her.
fn birds(a: &mut Art, t: f32, front: bool) {
    for i in 0..13 {
        let h = |k: i32| hash(i, k, 33);
        let x = FLOCK + (i as f32 * 5.0).rem_euclid(13.0) * 74.0 - 300.0 + 40.0 * h(2);
        let y = if i % 3 == 0 { GROUND + 26.0 + 34.0 * h(3) } else { GROUND - 86.0 + 40.0 * h(3) };
        if front != (y > GROUND) {
            continue;
        }
        // each goes when she is close, some lose their nerve earlier
        let start = RUN + (x - X2 - 400.0 - 260.0 * h(4)) / SPEED;
        let u = t - start;
        let s = 0.9 + (y - GROUND) / 300.0;
        if u < 0.0 {
            let walk = (t * 1.4 + h(5) * 9.0).sin();
            let peck = smooth(0.35, 0.75, (t * (1.7 + h(6)) + h(7) * 7.0).sin()) * smooth(-0.35, -0.55, u);
            a.soft(&oval(p(x + 5.0, y + 2.0), 40.0 * s, 6.0), hex("#43203f"), 0.5, 3.0);
            a.steady(21_000 + i, |a| pigeon(a, p(x + walk * 9.0, y - 6.0 * smooth(-0.12, 0.0, u)), s, h(8) > 0.5, None, peck, i));
        } else {
            // up and to a side, those in front of her towards us
            let left = h(9) > 0.6;
            let dir = if left { -1.0 } else { 1.0 };
            let e = u * u;
            let q = p(x + dir * (90.0 * u + 420.0 * e) + if left { 0.0 } else { 380.0 * u }, y - 190.0 * u - (620.0 + 360.0 * h(10)) * e);
            let beat = ((u * (8.0 + 2.0 * h(6)) + h(7)) * 2.0 * PI).sin();
            a.steady(21_000 + i, |a| pigeon(a, p(q[0], q[1] - beat * 8.0), s * (1.0 + if front { 0.9 } else { 0.25 } * u), left, Some(beat), 0.0, i));
        }
    }
}
fn two(a: &mut Art, t: f32) {
    let k = smooth(LEAP - 0.1, LEAP + 0.3, t) * (1.0 - smooth(LAND, LAND + 0.4, t));
    let cam = two_x(t) + lerp(330.0, 170.0, smooth(LEAP - 0.5, LEAP + 0.2, t)) + 40.0 * (t * 0.9).sin();
    let step = if t < LEAP { 2.4 * ((t - RUN) / STEP * 2.0 * PI).sin() } else { 0.0 };
    let thud = if t > LAND { 9.0 * (-(t - LAND) * 9.0).exp() * ((t - LAND) * 55.0).sin() } else { 0.0 };
    // first we run beside her, then we see how far it is
    let far = smooth(RUN + 0.35, RUN + 1.25, t);
    let at = mix2(p(two_x(t) + 150.0 - cam + W * 0.5, 440.0), p(960.0 + 20.0 * k, 540.0 - 130.0 * k), far);
    a.camera(p(at[0], at[1] + step + thud), lerp(1.55, 1.0, far) + 0.05 * k);
    let (way, wind) = (blown(t, &GUSTS), gust(t, &GUSTS).max(0.35));
    street(a, cam, t, wind);
    fallen(a, cam, way);
    flying(a, cam, t, way, wind, 0.0, &[]);
    let c = two_sheet(t);
    on_street(a, cam, |a| {
        let x = two_x(t);
        shade(a, x, two_up(t), SMALL);
        birds(a, t, false);
        c.draw(a, t, 0);
        girl().draw(a, t, two_pose);
        birds(a, t, true);
        // dust under every landing foot
        for n in 0..14 {
            let at = RUN + (n as f32 + 0.04) * STEP;
            if at < LEAP - 0.2 {
                puff(a, p(two_x(at) + 30.0, GROUND + 2.0), (t - at) / 0.42, 0.5, n);
            }
        }
        puff(a, p(two_x(LEAP), GROUND + 2.0), (t - LEAP) / 0.6, 1.0, 40);
        for i in 0..4 {
            let at = LAND + 0.02 + 0.07 * i as f32;
            puff(a, p(two_x(at) + 70.0, GROUND + 4.0), (t - at) / 0.6, 1.25 - 0.18 * i as f32, 41 + i);
        }
    });
    flying(a, cam, t, way, wind, 1.0, &[girl().face_at(&two_pose(t))]);
    streaks(a, t, RUN + 0.7, RUN + 3.4, cam, &[girl().face_at(&two_pose(t))]);
}

// ---- three: somebody is having tea ----

const X3: f32 = 10874.0;
/// From the picture to the street.
fn here(x: f32) -> f32 {
    X3 - 960.0 + x
}
const HIS: f32 = 1190.0;
fn his_base() -> Pose {
    let mut b = Pose::stand(p(here(HIS), GROUND), TALL, -0.36);
    b.arms = [[0.42, 0.10, 1.35, -0.12, 0.0, 0.0], [0.04, 0.16, 0.22, 0.0, 0.0, 0.0]];
    b.grip = [HOLD, REST];
    b.head = [-0.3, 0.0, 0.0];
    grounded(&man(), b)
}
/// The cup is at his lips (1) or before his chest (0).
fn sips(t: f32) -> f32 {
    1.0 - smooth(STOP + 0.34, STOP + 0.7, t)
}
/// Where in the cup his fingers are, seen from its middle.
const ROUND: P = p(-6.0, 4.0);
/// The cup is where his right hand is: its middle and how far it is tilted.
fn his_cup(q: &Pose, tilt: f32) -> P {
    let (h, d) = (man().hand(q, 0), Aff::at(p(0.0, 0.0), tilt, 1.0, 1.0).go(ROUND));
    p(h[0] - d[0], h[1] - d[1])
}
const SIP: f32 = 0.7;
fn drinking(b: &Pose) -> Pose {
    let who = man();
    let mut q = *b;
    q.head = [-0.2, 0.14, -0.05];
    q.face = Face { eyes: 0.0, squint: 0.0, smile: 0.2, brow: 0.4, open: 0.06, wide: 0.1, ..Face::CALM };
    // the near rim of the lid comes to the lips, and the hand goes with the cup
    let (lips, rim) = (who.mouth_at(&q), Aff::at(p(0.0, 0.0), SIP, 1.0, 1.0).go(p(17.0 - ROUND[0], -53.0 - ROUND[1])));
    q.arms[0] = [0.7, 0.35, 1.9, -0.1, 0.0, 0.0];
    who.touch(&mut q, 0, p(lips[0] - rim[0], lips[1] - rim[1]));
    q
}
/// He holds the sheet by its lower corner and looks at it. `f` is the middle of his head.
fn reading(b: &Pose, f: P, roll: f32) -> Pose {
    let mut q = *b;
    q.grip[1] = HOLD;
    // the elbow is out, so the hand comes from the side: the wrist stays off the paper, only the fingers lie on it
    q.arms[1] = [0.2, 0.6, 1.75, -0.9, 0.0, roll];
    man().touch(&mut q, 1, p(f[0] + 92.0, f[1] + 226.0));
    q
}
/// The sheet in that hand.
fn in_hand(q: &Pose, t: f32) -> Sheet {
    let h = man().hand(q, 1);
    let mut c = Sheet {
        at: h,
        size: 0.94,
        turn: [PI + 0.5, -0.25 + 0.05 * (t * 3.0).sin(), 0.06 + 0.05 * (t * 2.3).sin()],
        bend: 0.25 + 0.12 * (t * 2.9).sin(),
        flap: 0.35,
    };
    let g = c.go(CORNER, t).0;
    c.at = p(2.0 * h[0] - g[0], 2.0 * h[1] - g[1]);
    c
}
/// that corner, from behind the sheet the lower right one
const CORNER: P = p(12.0, 132.0);
/// The sheet as it sticks to his face.
fn mask(q: &Pose, t: f32) -> Sheet {
    let f = man().face_at(q);
    let yaw = q.yaw + q.head[0];
    let hit = t - SLAP;
    Sheet {
        at: p(f[0] + 34.0 * yaw, f[1] + 12.0),
        size: 0.94,
        turn: [PI + yaw * 0.9, 0.12 * q.head[1], q.head[2] + 0.05],
        bend: 0.85,
        flap: 0.10 + 0.8 * (-hit.max(0.0) * 3.0).exp() + 0.10 * (t * 1.7).sin().max(0.0),
    }
}
fn three_man(t: f32) -> Pose {
    let who = man();
    let b = his_base();
    let sip = drinking(&b);
    // it was good
    let mut good = b;
    good.head = [-0.24, 0.06, 0.05];
    good.face = Face { eyes: 0.0, squint: 0.3, smile: 0.9, wide: 0.6, brow: 0.5, blush: 0.6, ..Face::CALM };
    let mut look = b;
    look.head = [-0.5, 0.05, 0.0];
    look.face = Face { brow: 0.6, eyes: 1.1, ..Face::CALM }.look(-0.7, -0.2);
    // hit
    let mut hit = b;
    hit.side = 0.15;
    hit.lean = -0.2;
    hit.head = [0.15, 0.42, 0.22];
    hit.arms = [[0.5, 0.85, 0.75, 0.45, 0.1, 0.0], [0.35, 1.05, 0.6, 0.4, 0.2, 0.0]];
    hit.grip = [HOLD, OPEN];
    let mut still = b;
    still.head = [-0.02, 0.02, 0.03];
    still.arms = [[0.42, 0.34, 1.25, 0.12, 0.0, 0.0], [0.12, 0.42, 0.35, 0.15, 0.1, 0.0]];
    still.grip = [HOLD, OPEN];
    // the free hand goes up at his side, takes the corner and pulls
    let mut take = still;
    let f = who.face_at(&still);
    take.grip[1] = HOLD;
    take.arms[1] = [0.35, 0.75, 2.1, -0.5, 0.0, 1.5];
    who.touch(&mut take, 1, mask(&still, PEEL).go(CORNER, PEEL).0);
    let mut down = reading(&take, f, 1.5);
    down.face = Face { eyes: 0.0, brow: 0.0, smile: -0.1, ..Face::CALM };
    let mut wide = down;
    wide.face = Face { eyes: 1.15, brow: 0.7, smile: -0.1, ..Face::CALM }.look(-0.2, 0.1);
    let mut read = down;
    read.head = [0.05, -0.2, 0.06];
    read.face = Face { eyes: 0.95, brow: 0.9, smile: 0.0, ..Face::CALM }.look(0.0, 0.75);
    let mut q = play(
        &[
            (STOP - 0.3, sip),
            (STOP + 0.32, sip),
            (STOP + 0.68, good),
            (STOP + 0.9, good),
            (SLAP - 0.06, look),
            (SLAP + 0.09, hit),
            (SLAP + 0.26, hit),
            (SLAP + 0.62, still),
            (PEEL - 0.55, still),
            (PEEL - 0.12, take),
            (PEEL + 0.02, take),
            (PEEL + 0.42, down),
            (PEEL + 0.72, down),
            (PEEL + 0.86, wide),
            (PEEL + 1.15, wide),
            (PEEL + 1.42, read),
        ],
        t,
    )
    .alive(t, 1.0);
    q.at = b.at;
    q.wind = p(8.0 + 70.0 * gust(t, &GUSTS), -4.0);
    grounded(&who, q)
}
/// Where the sheet sticks: on the face until he pulls it off, then in his hand.
fn three_sheet(t: f32) -> Sheet {
    let q = three_man(t);
    let face = mask(&q, t);
    if t < SLAP {
        // it comes flying from the left
        let f = man().face_at(&q);
        let u = clamp01((t - (SLAP - 0.62)) / 0.62);
        let from = p(f[0] - 1450.0, f[1] - 260.0);
        let e = u.powf(1.25);
        let v = 1.0 - e;
        return Sheet {
            at: p(lerp(from[0], face.at[0], e), lerp(from[1], face.at[1], e) + (u * 7.0).sin() * 90.0 * v),
            size: 0.94,
            turn: [face.turn[0] - v * 5.5, face.turn[1] + v * 3.2, face.turn[2] - v * 2.2],
            bend: lerp(-0.6, 0.85, e),
            flap: 0.7,
        };
    }
    let free = in_hand(&q, t);
    let k = smooth(PEEL + 0.02, PEEL + 0.34, t);
    Sheet {
        at: mix2(face.at, free.at, k),
        size: 0.94,
        turn: std::array::from_fn(|z| lerp(face.turn[z], free.turn[z], k)),
        bend: lerp(face.bend, free.bend, k) - 1.1 * (k * PI).sin(),
        flap: lerp(face.flap, free.flap, k) + 0.8 * (k * PI).sin(),
    }
}
const HERS: f32 = 690.0;
fn three_girl(t: f32) -> Pose {
    let me = girl();
    // comes running, brakes with both heels
    let brake = 0.55;
    let u = clamp01((t - SKID) / brake);
    let x =
        here(HERS) - SPEED * (SKID - t).max(0.0) - 275.0 * (1.0 - u).powi(2) * if t >= SKID { 1.0 } else { 0.0 } - if t < SKID { 275.0 } else { 0.0 };
    let mut r = Pose::run(p(x, GROUND), SMALL, 1.05, x / (SMALL * 1.05f32.sin()));
    r.head = [-0.05, 0.1, 0.0];
    r.face = Face { open: 0.5, brow: 0.6, ..Face::CALM }.look(0.6, 0.0);
    if t < SKID - 0.16 {
        return r;
    }
    let b = Pose { yaw: 0.78, legs: [[0.10, 0.05, 0.04, 0.0], [-0.10, 0.05, 0.16, 0.12]], ..Pose::stand(p(x, GROUND), SMALL, 0.78) };
    let slide = Pose {
        lean: -0.42,
        legs: [[0.85, 0.06, 0.12, 0.05], [0.5, 0.06, 0.75, 0.3]],
        arms: [[1.5, 0.5, 0.3, 0.2, -0.4, 0.0], [1.7, 0.6, 0.35, 0.2, -0.4, 0.0]],
        grip: [OPEN; 2],
        head: [0.05, -0.25, 0.0],
        face: Face::WOW.look(0.5, -0.1),
        ..b
    };
    let over = Pose {
        lean: 0.26,
        legs: [[0.3, 0.06, 0.3, 0.0], [-0.12, 0.06, 0.35, 0.45]],
        arms: [[-0.5, 0.6, 0.5, 0.2, 0.0, 0.0], [-0.3, 0.7, 0.6, 0.2, 0.0, 0.0]],
        head: [0.1, 0.12, 0.0],
        face: Face::WOW.look(0.5, -0.2),
        grip: [OPEN; 2],
        ..b
    };
    // both hands before the mouth
    let mut oh = Pose {
        lean: -0.05,
        head: [0.02, 0.04, 0.05],
        face: Face { open: 0.55, ..Face::WOW }.look(0.5, -0.2),
        arms: [[0.75, 0.12, 2.0, -0.35, 0.0, 0.0], [0.8, 0.1, 2.0, -0.3, 0.0, 0.0]],
        grip: [REST; 2],
        ..b
    };
    let f = me.face_at(&oh);
    me.touch(&mut oh, 0, p(f[0] + 46.0, f[1] + 58.0));
    me.touch(&mut oh, 1, p(f[0] + 66.0, f[1] + 60.0));
    let mut shy = oh;
    shy.face = Face { eyes: 1.05, brow: 0.9, frown: -0.7, open: 0.0, smile: 0.35, wide: 0.6, ..Face::CALM }.look(0.6, -0.1);
    shy.head = [0.02, -0.06, 0.12];
    me.touch(&mut shy, 0, p(f[0] + 34.0, f[1] + 128.0));
    me.touch(&mut shy, 1, p(f[0] + 56.0, f[1] + 124.0));
    let mut q = play(&[(SKID - 0.02, slide), (SKID + 0.36, slide), (SKID + 0.62, over), (SKID + 0.98, oh), (PEEL + 0.6, oh), (PEEL + 1.2, shy)], t)
        .alive(t, 2.0);
    q.at[0] = x;
    q = grounded(&me, q);
    q.wind = p(10.0 + 80.0 * gust(t, &GUSTS), -4.0);
    let mut o = r.to(&q, smooth(SKID - 0.16, SKID + 0.04, t));
    if t > SKID {
        o.at = q.at;
    }
    o
}
/// What stands at the stop: a bench, a post with a sign.
fn stop_things(a: &mut Art) {
    let wood = |i: i32| Mat::new("#b8744c").round(6.0).rough(0.7).flow(0.0, 110.0, 4.0).seed(i);
    let iron = Mat::new("#4c5c62").shade("#2c3444", "#161a2c").lit("#9cb8ac").round(6.0).rough(0.3);
    let (x, y) = (here(1420.0), GROUND - 46.0);
    a.soft(&oval(p(x + 190.0, y + 6.0), 260.0, 14.0), hex("#4a2244"), 0.45, 8.0);
    for dx in [24.0, 316.0] {
        a.obj(&limb(&line(&[p(x + dx, y - 176.0), p(x + dx + 4.0, y - 90.0), p(x + dx, y)]), |_| 13.0, 0.4, 0.2), &iron, 4.0);
        a.obj(&limb(&line(&[p(x + dx - 30.0, y), p(x + dx - 26.0, y - 44.0), p(x + dx - 24.0, y - 78.0)]), |_| 12.0, 0.4, 0.2), &iron, 4.0);
    }
    for (i, (dy, h)) in [(-178.0, 22.0), (-150.0, 22.0), (-122.0, 22.0)].iter().enumerate() {
        a.obj(&board(x - 14.0, y + dy, 372.0, *h, 1.2, i as i32), &wood(i as i32), 4.0);
    }
    for (i, dy) in [-88.0, -76.0].iter().enumerate() {
        a.obj(&board(x - 40.0 + 20.0 * i as f32, y + dy, 392.0, 15.0, 1.2, i as i32 + 5), &wood(i as i32 + 5), 4.0);
    }
    let (x, y) = (here(190.0), GROUND - 78.0);
    a.soft(&oval(p(x + 60.0, y + 5.0), 100.0, 9.0), hex("#4a2244"), 0.4, 6.0);
    a.obj(&board(x - 7.0, y - 610.0, 14.0, 612.0, 0.8, 3), &iron, 4.0);
    a.obj(&oval(p(x, y - 600.0), 62.0, 62.0), &Mat::new("#f4e2b8").round(6.0).rough(0.3), 5.0);
    a.pen(&oval(p(x, y - 600.0), 50.0, 50.0), 7.0, hex("#c8483c"));
    // a small tram, for those who cannot read
    a.obj(
        &blob(&[
            p(x - 28.0, y - 584.0),
            p(x - 28.0, y - 584.0),
            p(x - 28.0, y - 612.0),
            p(x - 20.0, y - 621.0),
            p(x + 20.0, y - 621.0),
            p(x + 28.0, y - 612.0),
            p(x + 28.0, y - 584.0),
            p(x + 28.0, y - 584.0),
        ]),
        &Mat::new("#c8483c").round(4.0),
        3.0,
    );
    for i in 0..3 {
        a.tone(&board(x - 22.0 + i as f32 * 16.0, y - 613.0, 12.0, 12.0, 0.2, 1), hex("#fff4d8"), 1.0);
    }
    for dx in [-15.0, 15.0] {
        a.obj(&oval(p(x + dx, y - 582.0), 5.0, 5.0), &iron, 2.4);
    }
    a.pen(&line(&[p(x - 10.0, y - 622.0), p(x, y - 634.0), p(x + 10.0, y - 622.0)]), 3.0, hex("#2c3444"));
    a.obj(&board(x - 38.0, y - 420.0, 76.0, 100.0, 1.0, 4), &Mat::new("#f4ead0").round(4.0), 4.0);
    for i in 0..6 {
        a.pen(
            &line(&[p(x - 28.0, y - 404.0 + i as f32 * 14.0), p(x, y - 404.0 + i as f32 * 14.0), p(x + 26.0, y - 404.0 + i as f32 * 14.0)]),
            2.4,
            hex("#8a7a88"),
        );
    }
}
/// The stop with both of them, for any moment after `STOP`.
fn pair(a: &mut Art, t: f32, her: &dyn Fn(f32) -> Pose, his: &dyn Fn(f32) -> Pose, c: Option<Sheet>, in_hand: bool, close: bool) {
    let (way, wind) = (blown(t, &GUSTS), gust(t, &GUSTS));
    street(a, X3, t, wind);
    fallen(a, X3, way);
    flying(a, X3, t, way, wind, 0.0, &[]);
    let (me, who) = (girl(), man());
    if close {
        on_street(a, X3, |a| a.steady(22_000, stop_things));
        a.defocus(2.6);
    }
    on_street(a, X3, |a| {
        if !close {
            a.steady(22_000, stop_things);
        }
        let (h, g) = (his(t), her(t));
        shade(a, h.at[0], 0.0, TALL);
        shade(a, g.at[0], 0.0, SMALL);
        let tea = |a: &mut Art| {
            let shock = if t > SLAP { 0.5 * (-(t - SLAP) * 5.0).exp() * ((t - SLAP) * 22.0).sin() } else { 0.0 };
            let up = sips(t);
            cup(a, his_cup(&h, SIP * up), 1.0, SIP * up + shock, t, 1.0 - up);
        };
        let sheet = |a: &mut Art| {
            let Some(c) = &c else { return };
            c.draw(a, t, 0);
            // while it sticks, glasses and nose press through
            let k = smooth(SLAP, SLAP + 0.12, t) * (1.0 - smooth(PEEL, PEEL + 0.1, t));
            if k > 0.0 {
                let on = |x: f32, y: f32| c.go(p(x, y), t).0;
                for s in [-1.0f32, 1.0] {
                    let ring: Vec<P> = (0..=14)
                        .map(|i| i as f32 / 14.0 * 2.0 * PI)
                        .map(|an| on(100.0 + s * 29.0 + 22.0 * an.cos(), 72.0 + 23.0 * an.sin()))
                        .collect();
                    let ring = Shape { pts: ring, closed: false };
                    a.soft(&tube(&ring, |_| 5.0).mv(2.0, 3.0), hex("#5c3a5c"), 0.30 * k, 2.0);
                    a.soft(&tube(&ring, |_| 3.0).mv(-1.0, -1.5), hex("#fffdf4"), 0.8 * k, 1.2);
                }
                let nose = on(100.0, 96.0);
                a.soft(&oval(p(nose[0] + 3.0, nose[1] + 6.0), 17.0, 13.0), hex("#5c3a5c"), 0.32 * k, 4.0);
                a.soft(&oval(p(nose[0] - 1.0, nose[1] - 2.0), 14.0, 12.0), hex("#fffaf0"), 0.75 * k, 4.0);
                // it is pulled tight from the nose to the corners
                for (x, y) in [(16.0, 142.0), (186.0, 140.0), (58.0, 146.0), (148.0, 146.0), (10.0, 18.0), (190.0, 20.0)] {
                    let l =
                        line(&[mix2(on(100.0, 96.0), on(x, y), 0.34), mix2(on(100.0, 98.0), on(x, y), 0.6), mix2(on(100.0, 96.0), on(x, y), 0.86)]);
                    a.brush(&l, &Brush::of(hex("#6a4a68"), 3.4).a(0.34 * k).dry(0.0).taper(0.4, 0.7));
                }
            }
        };
        if in_hand {
            who.draw_holding(a, t, his, |a| {
                tea(a);
                sheet(a);
            });
        } else {
            who.draw_holding(a, t, his, tea);
            sheet(a);
        }
        me.draw(a, t, her);
    });
    if close {
        near_leaves(a, t, way);
    } else {
        flying(a, X3, t, way, wind, 1.0, &[who.face_at(&his(t)), me.face_at(&her(t))]);
    }
}
/// Big blurred leaves right in front of the lens: they pass at the edges and never over a face.
fn near_leaves(a: &mut Art, t: f32, way: f32) {
    for i in 0..5 {
        let h = |k: i32| hash(i, k, 19);
        let x = (h(1) * 3400.0 + way * 1.5 + t * 90.0).rem_euclid(3400.0) - 700.0;
        let y = if i % 2 == 0 { 860.0 + 130.0 * h(2) } else { 130.0 + 90.0 * h(2) } + 40.0 * (t * 2.0 + h(3) * 6.0).sin();
        let (s, an) = (40.0 + 18.0 * h(4), t * (1.0 + h(5)) + h(6) * 6.0);
        let l = blob(&[p(1.1, 0.0), p(0.5, -0.5), p(-0.5, -0.46), p(-0.95, 0.0), p(-0.5, 0.46), p(0.5, 0.5)]);
        let l = l.map(|v| p(v[0] * s, v[1] * s * (0.35 + 0.65 * (t * 2.6 + h(7) * 6.0).cos().abs())));
        let l = l.map(|v| p(x + v[0] * an.cos() - v[1] * an.sin(), y + v[0] * an.sin() + v[1] * an.cos()));
        a.soft(&l, hex(["#d8582c", "#e89a38", "#b8402c"][i as usize % 3]), 0.9, 8.0);
    }
}
fn three(a: &mut Art, t: f32) {
    let u = smooth(STOP, SHOW, t);
    let jolt = if t > SLAP { 9.0 * (-(t - SLAP) * 9.0).exp() * ((t - SLAP) * 60.0).sin() } else { 0.0 };
    let z = lerp(1.0, 1.12, u);
    a.camera(p(960.0 + jolt + 20.0 * u, 540.0 - 26.0 * u + jolt * 0.4), z);
    pair(a, t, &three_girl, &three_man, Some(three_sheet(t)), t > PEEL - 0.4, false);
    on_street(a, X3, |a| {
        puff(a, p(three_girl(SKID + 0.1).at[0] + 60.0, GROUND + 4.0), (t - SKID) / 0.6, 1.1, 7);
        puff(a, p(three_girl(SKID + 0.3).at[0] + 70.0, GROUND + 4.0), (t - SKID - 0.2) / 0.6, 1.3, 8);
        // drops of tea
        let u = t - SLAP;
        if (0.0..0.7).contains(&u) {
            let h = man().hand(&three_man(SLAP + 0.03), 0);
            for i in 0..7 {
                let (vx, vy) = ((hash(i, 1, 6) - 0.7) * 520.0, -420.0 - 260.0 * hash(i, 2, 6));
                let q = p(h[0] + vx * u, h[1] - 50.0 + vy * u + 1500.0 * u * u);
                if q[1] < GROUND {
                    let (s, an) = (6.0 + 5.0 * hash(i, 3, 6), (vy + 3000.0 * u).atan2(vx));
                    a.with(Aff::at(q, an, s, s), |a| {
                        let drop = blob(&[p(1.0, 0.0), p(0.3, 0.75), p(-0.6, 0.55), p(-2.0, 0.0), p(-0.6, -0.55), p(0.3, -0.75)]);
                        a.tone(&drop, hex("#8a4a2c"), 1.0);
                        a.tone(&oval(p(0.2, -0.25), 0.3, 0.2), hex("#ffe0b0"), 0.9);
                    });
                }
            }
        }
    });
    streaks(a, t, SLAP - 0.7, SLAP + 0.5, X3, &[man().face_at(&three_man(t)), girl().face_at(&three_girl(t))]);
}

// ---- four: what is on it ----

fn four(a: &mut Art, t: f32) {
    let u = (t - SHOW) / (LOOK - SHOW);
    let w = layers(a_scale(a));
    let way = blown(t, &GUSTS);
    // the pavement far below, out of focus
    a.lay_at(&w.stones, |q| p(400.0 + q[0] * 0.62, 800.0 + q[1] * 0.25));
    fallen(a, 500.0 + 30.0 * u, way);
    a.fill(&board(-50.0, -50.0, W + 100.0, H + 100.0, 0.0, 1), |q| (hex("#8c5a68"), 0.30 + 0.12 * q[1] / H));
    a.defocus(13.0);
    a.camera(p(960.0, 540.0), 1.0 + 0.07 * u);
    let c = Sheet {
        at: p(1000.0, 528.0 + 5.0 * (t * 2.0).sin()),
        size: 5.7,
        turn: [0.10 + 0.05 * (t * 1.6).sin(), 0.10 + 0.03 * (t * 2.2).sin(), -0.035 + 0.012 * (t * 1.9).sin()],
        bend: 0.10 + 0.05 * (t * 2.4).sin(),
        flap: 0.16,
    };
    // his left hand: the fingers behind the sheet, the thumb on it
    let edge = c.go(p(0.0, 112.0), t).0;
    let (wrist, an, big) = (p(edge[0] - 84.0, edge[1] + 186.0), -0.66, 2.3);
    let who = man();
    let mut hand = OPEN.to(&CUP, 0.35);
    hand.f[0] = [p(20.0, -14.0), p(64.0, -44.0), p(110.0, -58.0), p(150.0, -60.0)];
    let sleeve = limb(
        &line(&[p(wrist[0] - 470.0, wrist[1] + 500.0), p(wrist[0] - 240.0, wrist[1] + 240.0), p(wrist[0] - 4.0, wrist[1] + 4.0)]),
        |u| lerp(265.0, 215.0, u),
        0.2,
        0.12,
    );
    let paint = |a: &mut Art| a.steady(23_000, |a| a.with(Aff::at(wrist, an, big, big), |a| hand.draw(a, &who.skin, 3.2, false)));
    paint(a);
    a.steady(23_001, |a| {
        a.obj(&sleeve, &who.top.round(90.0), 10.0);
        let k = |x: f32| {
            sides(&line(&[p(wrist[0] - 118.0, wrist[1] + 118.0), p(wrist[0] - 70.0, wrist[1] + 70.0), p(wrist[0] - 62.0, wrist[1] + 62.0)]), |_| x)
        };
        let (l, r) = (&k(214.0)[0], &k(214.0)[1]);
        a.pen(&line(&[l.at(0.5), p(wrist[0] - 80.0, wrist[1] + 80.0), r.at(0.5)]), 6.0, who.top.deep);
    });
    a.soft(
        &Shape {
            pts: [p(0.0, 0.0), p(200.0, 0.0), p(200.0, 150.0), p(0.0, 150.0)]
                .iter()
                .map(|q| {
                    let q = c.go(*q, t).0;
                    p(q[0] + 16.0, q[1] + 26.0)
                })
                .collect(),
            closed: true,
        },
        hex("#3a1834"),
        0.4,
        20.0,
    );
    a.steady(23_002, |a| c.draw(a, t, 0));
    // two leaves drift by between us and the paper, each with its shadow on it
    let rim = Shape {
        pts: (0..=20).map(|i| c.go(p(i as f32 * 10.0, 0.0), t).0).chain((0..=20).rev().map(|i| c.go(p(i as f32 * 10.0, 150.0), t).0)).collect(),
        closed: true,
    };
    let drift = |i: i32, by: P| {
        let h = |k: i32| hash(i, k, 12);
        let k = (t - SHOW + 0.25 - 0.8 * i as f32) / 1.7;
        let q = p(lerp(260.0, 1900.0, k) + by[0], lerp(210.0, 420.0, k) + 380.0 * i as f32 + 60.0 * (k * 6.0 + h(3) * 6.0).sin() + by[1]);
        let (s, r) = (44.0 + 10.0 * h(4), k * 7.0 + h(5) * 6.0);
        let flat = 0.35 + 0.65 * (k * 8.0 + h(6)).sin().abs();
        let l = blob(&[p(1.1, 0.0), p(0.4, -0.52), p(-0.5, -0.44), p(-0.95, 0.0), p(-0.5, 0.44), p(0.4, 0.52)]);
        let l = l.map(|v| p(v[0] * s, v[1] * s * flat));
        l.map(|v| p(q[0] + v[0] * r.cos() - v[1] * r.sin(), q[1] + v[0] * r.sin() + v[1] * r.cos()))
    };
    a.clip(&rim, |a| {
        for i in 0..2 {
            a.soft(&drift(i, p(34.0, 52.0)), hex("#5c3a5c"), 0.2, 12.0);
        }
    });
    for i in 0..2 {
        a.soft(&drift(i, p(0.0, 0.0)), hex(["#e89a38", "#d8582c"][i as usize]), 0.92, 6.0);
    }
    // only the thumb comes back over the edge: it grows out of the hand
    a.steady(23_000, |a| {
        a.with(Aff::at(wrist, an, big, big), |a| {
            let (bone, m) = (line(&hand.f[0]), who.skin.round(14.0));
            let wide = |u: f32| 33.0 * (1.06 - 0.16 * u + 0.07 * (-((u - 0.62) / 0.08).powi(2)).exp() + 0.5 * (1.0 - clamp01(u / 0.42)).powf(1.5));
            let flesh = tube(&bone, wide);
            a.clip(&board(34.0, -200.0, 300.0, 300.0, 0.0, 1), |a| {
                a.soft(&tube(&bone.part(0.3, 1.0), |_| 27.0).mv(6.0, 8.0), hex("#3a1834"), 0.45, 4.0);
                a.contour(&tube(&bone.part(0.55, 1.0), |u| wide(0.55 + 0.45 * u)), &m, 6.0);
            });
            a.form(&[&flesh], &m, Some((bone.at(0.1), bone.at(0.42))));
            for s in sides(&bone, wide) {
                a.pen(&s.part(0.2, 0.98), 2.9, a.ink);
            }
            // the nail
            let (e, d) = (bone.at(0.9), bone.at(0.8));
            a.with(Aff::at(e, (e[1] - d[1]).atan2(e[0] - d[0]), 1.0, 1.0), |a| {
                let nail = blob(&[p(-9.0, -7.5), p(3.0, -8.5), p(11.0, -5.0), p(12.0, 0.0), p(11.0, 5.0), p(3.0, 7.5), p(-9.0, 6.5), p(-12.0, 0.0)]);
                a.tone(&nail, hex("#ffdcc0"), 0.9);
                a.soft(&oval(p(3.0, -3.0), 6.0, 2.0), hex("#fffaf0"), 0.8, 1.2);
                a.pen(&line(&[p(3.0, 7.5), p(-9.0, 6.5), p(-12.0, 0.0), p(-9.0, -7.5), p(3.0, -8.5)]), 1.7, who.skin.deep);
            });
            // creases over the joint
            for u in [0.6, 0.65] {
                let (q, n) = (bone.at(u), sides(&bone, |_| 13.0));
                a.pen(&line(&[mix2(q, n[0].at(u), 0.9), q, mix2(q, n[1].at(u), 0.6)]), 1.4, who.skin.deep);
            }
        });
    });
    // one real leaf comes down on the drawn ones
    let k = clamp01((t - SHOW - 0.5) / 0.85);
    if k > 0.0 {
        let e = 1.0 - (1.0 - k).powi(2);
        let q = p(lerp(1560.0, 1330.0, e) + 90.0 * (1.0 - e) * (k * 9.0).sin(), lerp(-120.0, 742.0, e));
        a.soft(&oval(p(q[0] + 16.0, q[1] + 22.0 + 70.0 * (1.0 - e)), 42.0, 25.0), hex("#3a1834"), 0.42 * e, 9.0);
        leaf(a, q, 46.0, 0.5 + 2.6 * (1.0 - e), lerp((k * 8.0).cos(), 0.85, e), 1);
    }
    near_leaves(a, t, way);
}

// ---- five: they look at each other ----

const NEAR: f32 = 758.0;
const HIS5: f32 = 1140.0;
/// Shoulders jump while one laughs; it comes in fits.
fn shake(t: f32, k: f32) -> f32 {
    let u = t - LAUGH;
    let fit = smooth(0.0, 0.25, u) * (0.62 + 0.38 * (u * 2.2).cos()) * (1.0 - smooth(AGAIN, AGAIN + 0.3, t));
    (u / HA * 2.0 * PI + k).sin() * fit
}
fn five_man(t: f32) -> Pose {
    let who = man();
    let mut b = his_base();
    b.at[0] = here(HIS5);
    b.arms[0] = [0.42, 0.14, 1.35, -0.05, 0.0, 0.0];
    let f = who.face_at(&b);
    let mut read = reading(&b, f, 1.9);
    read.head = [0.12, -0.22, 0.05];
    read.face = Face { eyes: 0.95, brow: 0.9, smile: 0.0, ..Face::CALM }.look(0.1, 0.75);
    // that is me!
    let mut oh = read;
    oh.head = [0.0, 0.26, -0.07];
    oh.lean = -0.16;
    oh.face = Face { eyes: 1.36, brow: 1.0, frown: -0.25, open: 0.72, smile: 0.1, wide: 0.2, blush: 0.5, ..Face::CALM }.look(0.05, 0.6);
    let mut her = read;
    her.head = [-0.48, 0.02, 0.0];
    her.lean = -0.04;
    her.face = Face { eyes: 1.25, brow: 1.0, smile: 0.35, open: 0.3, wide: 0.5, blush: 0.5, ..Face::CALM }.look(-0.7, 0.2);
    let mut grin = her;
    grin.head = [-0.32, -0.06, -0.04];
    grin.face = Face { eyes: 0.9, squint: 0.6, brow: 0.6, smile: 0.9, wide: 0.8, open: 0.0, blush: 0.6, ..Face::CALM }.look(-0.6, 0.2);
    let mut ha = read;
    ha.head = [-0.25, 0.26, -0.06];
    ha.lean = -0.08;
    ha.side = 0.05;
    ha.face = Face::LAUGH;
    ha.arms[0] = [0.35, 0.28, 1.25, 0.05, 0.0, 0.0];
    who.touch(&mut ha, 1, p(f[0] + 100.0, f[1] + 252.0));
    let mut ha2 = ha;
    ha2.head = [-0.15, -0.12, 0.06];
    ha2.lean = 0.12;
    ha2.face = Face { open: 0.8, ..Face::LAUGH };
    // gone again
    let mut wow = ha;
    wow.arms = [[0.36, 0.36, 1.42, 0.12, 0.0, 0.0], [1.5, 0.45, 0.6, 0.1, 0.0, 0.0]];
    wow.grip[1] = OPEN;
    wow.head = [0.95, 0.24, 0.05];
    wow.yaw = 0.1;
    wow.lean = 0.0;
    wow.face = Face::WOW.look(0.6, -0.5);
    // and he is off: the cut comes while he moves
    let mut go = wow;
    go.yaw = 0.6;
    go.lean = 0.3;
    go.head = [0.35, 0.2, 0.0];
    go.arms[1] = [1.9, 0.3, 0.3, 0.1, 0.0, 0.0];
    go.face = Face::JOY.look(0.6, -0.5);
    let mut q = play(
        &[
            (LOOK - 0.2, read),
            (LOOK + 0.02, read),
            (LOOK + 0.17, oh),
            (LOOK + 0.4, oh),
            (LOOK + 0.58, her),
            (LOOK + 0.76, her),
            (LOOK + 0.95, grin),
            (LAUGH - 0.02, grin),
            (LAUGH + 0.2, ha),
            (LAUGH + 0.7, ha),
            (LAUGH + 1.0, ha2),
            (LAUGH + 1.3, ha),
            (AGAIN + 0.08, ha),
            (AGAIN + 0.32, wow),
            (AGAIN + 0.46, wow),
            (AGAIN + 0.8, go),
        ],
        t,
    )
    .alive(t, 1.0);
    let s = shake(t, 0.0);
    q.at = p(b.at[0], b.at[1]);
    q = grounded(&who, q);
    q.lean += s * 0.022;
    q.head[1] += s * 0.03;
    for i in 0..2 {
        q.arms[i][1] += s * 0.035;
    }
    q.at[1] -= s * 5.0;
    q.wind = p(8.0 + 75.0 * gust(t, &GUSTS), -5.0);
    gather(&who, q, smooth(OFF - 0.2, OFF, t), true)
}
fn five_girl(t: f32) -> Pose {
    let me = girl();
    let b = grounded(&me, Pose { legs: [[0.02, 0.07, 0.0, 0.0], [0.12, 0.02, 0.3, 0.1]], ..Pose::stand(p(here(NEAR), GROUND), SMALL, 0.36) });
    let f = me.face_at(&b);
    let mut shy = b;
    shy.arms = [[0.55, 0.12, 1.9, -0.4, 0.0, 0.0], [0.55, 0.1, 1.9, -0.45, 0.0, 0.0]];
    me.touch(&mut shy, 0, p(f[0] - 12.0, f[1] + 138.0));
    me.touch(&mut shy, 1, p(f[0] + 26.0, f[1] + 134.0));
    shy.head = [0.35, -0.02, 0.06];
    shy.face = Face { eyes: 1.1, brow: 0.9, frown: -0.8, smile: 0.1, wide: 0.5, ..Face::CALM }.look(0.6, -0.35);
    // he has seen it: she would rather be a snail
    let mut worse = shy;
    worse.head = [0.3, 0.16, 0.1];
    worse.lean = 0.1;
    worse.at[1] += 6.0;
    worse.face = Face { eyes: 1.25, brow: 1.0, frown: -1.0, open: 0.22, smile: -0.5, wide: 0.75, blush: 0.9, ..Face::CALM }.look(0.65, -0.3);
    // well, yes, that was me
    let mut shrug = b;
    shrug.arms = [[0.3, 0.2, 1.75, 0.5, 0.2, 0.9], [0.3, 0.14, 1.75, 0.38, 0.2, 0.9]];
    shrug.grip = [OPEN; 2];
    shrug.head = [0.3, 0.05, 0.22];
    shrug.face = Face { eyes: 0.95, squint: 0.4, brow: 1.0, frown: -0.9, smile: 0.9, wide: 0.85, blush: 0.8, ..Face::CALM }.look(0.6, -0.3);
    let mut ha = b;
    ha.arms = [[0.5, 0.12, 1.55, -0.6, 0.0, 0.0], [0.65, 0.1, 2.1, -0.4, 0.0, 0.0]];
    me.touch(&mut ha, 0, p(f[0] + 4.0, f[1] + 224.0));
    ha.head = [0.2, 0.12, 0.10];
    ha.side = -0.04;
    ha.face = Face::LAUGH;
    let mut ha2 = ha;
    ha2.lean = 0.24;
    ha2.head = [0.15, -0.28, 0.0];
    let mut wow = b;
    wow.yaw = 0.7;
    wow.head = [0.3, 0.3, 0.0];
    wow.arms = [[0.7, 0.4, 1.0, 0.1, 0.0, 0.0], [1.5, 0.3, 0.6, 0.1, 0.0, 0.0]];
    wow.grip = [OPEN; 2];
    wow.face = Face::WOW.look(0.6, -0.5);
    let mut go = wow;
    go.yaw = 0.95;
    go.lean = 0.42;
    go.arms = [[-0.5, 0.4, 1.1, 0.1, 0.0, 0.0], [1.7, 0.3, 0.4, 0.1, 0.0, 0.0]];
    go.face = Face::JOY.look(0.6, -0.5);
    let mut q = play(
        &[
            (LOOK - 0.2, shy),
            (LOOK + 0.12, shy),
            (LOOK + 0.28, worse),
            (LOOK + 0.56, worse),
            (LOOK + 0.8, shrug),
            (LAUGH + 0.02, shrug),
            (LAUGH + 0.3, ha),
            (LAUGH + 0.6, ha),
            (LAUGH + 0.9, ha2),
            (LAUGH + 1.25, ha2),
            (LAUGH + 1.5, ha),
            (AGAIN + 0.1, ha),
            (AGAIN + 0.34, wow),
            (AGAIN + 0.44, wow),
            (AGAIN + 0.78, go),
        ],
        t,
    )
    .alive(t, 2.0);
    let s = shake(t - 0.08, 1.4);
    q.at = b.at;
    q = grounded(&me, q);
    q.at[1] -= s * 5.5;
    q.lean += s * 0.03;
    q.head[1] -= s * 0.035;
    for i in 0..2 {
        q.arms[i][1] += s * 0.03;
    }
    q.wind = p(10.0 + 85.0 * gust(t, &GUSTS), -5.0);
    gather(&me, q, smooth(OFF - 0.24, OFF, t), false)
}
fn five_sheet(t: f32) -> Sheet {
    let free = AGAIN + 0.1;
    let mut c = in_hand(&five_man(t.min(free)), t);
    let pull = smooth(AGAIN - 0.35, free, t);
    let h = c.go(CORNER, t).0;
    c.turn = [c.turn[0] - 0.3 * pull, c.turn[1], c.turn[2] - 0.3 * pull];
    c.bend -= 0.6 * pull;
    c.flap += 0.7 * pull;
    // the wind pulls at it, but its corner stays between his fingers
    let g = c.go(CORNER, t).0;
    c.at = p(c.at[0] + h[0] - g[0], c.at[1] + h[1] - g[1]);
    if t > free {
        let u = t - free;
        let [x, y] = keyed(&[(0.0, [0.0, 0.0]), (0.12, [40.0, -70.0]), (0.4, [190.0, -330.0]), (0.75, [420.0, -420.0]), (1.2, [900.0, -520.0])], u);
        c.at = p(c.at[0] + x, c.at[1] + y);
        c.turn = [c.turn[0] + 7.0 * u, c.turn[1] + 4.0 * u, c.turn[2] + 3.0 * u];
        c.bend += 0.8 * (u * 9.0).sin();
    }
    c
}
fn five(a: &mut Art, t: f32) {
    let u = (t - LOOK) / (OFF - LOOK);
    let up = smooth(AGAIN + 0.1, OFF, t);
    a.camera(p(975.0 + 30.0 * up, 432.0 - 22.0 * up), lerp(1.4, 1.5, smooth(0.0, 0.8, u)) - 0.1 * up);
    pair(a, t, &five_girl, &five_man, Some(five_sheet(t)), t < AGAIN + 0.14, true);
    streaks(a, t, AGAIN - 0.2, OFF, X3, &[man().face_at(&five_man(t)), girl().face_at(&five_girl(t))]);
}

// ---- six: both of them ----

const X6: f32 = 15900.0;
/// Speed comes to a heavy body slowly, to a light one at once.
fn off(t: f32, speed: f32, slow: f32) -> f32 {
    let s = (t - OFF).max(0.0);
    speed * (s - slow * (1.0 - (-s / slow).exp()))
}
/// Her way: she dashes, and when she is past him she holds back and looks where he is.
fn her_way(t: f32) -> f32 {
    let late = (t - OFF - 1.4).max(0.0);
    let held = if late < 0.5 { late * late } else { late - 0.25 };
    off(t, 1300.0, 0.32) - 420.0 * held
}
/// He stood nearer to the sheet, so he starts in front, but she is the faster one and dashes past him.
fn six_at(t: f32) -> (f32, f32) {
    (X6 - 470.0 + her_way(t), X6 + 40.0 + off(t, 800.0, 0.6))
}
/// The way of each in their own measure.
fn six_hers(t: f32) -> f32 {
    her_way(t) / (SMALL * 1f32.sin())
}
fn six_his(t: f32) -> f32 {
    off(t, 800.0, 0.6) / (TALL * 0.95f32.sin())
}
/// When a foot of the one with this way comes down.
fn six_feet(way: fn(f32) -> f32) -> Vec<f32> {
    let (mut all, mut n) = (Vec::new(), 1.0);
    let mut t = OFF;
    while t < LENS {
        if Pose::steps(way(t)) >= n {
            all.push(t);
            n += 1.0;
        }
        t += 0.002;
    }
    all
}
fn six_girl(t: f32) -> Pose {
    let x = six_at(t).0;
    let mut q = Pose::dash(p(x, GROUND), SMALL, 1.0, six_hers(t));
    // both arms work until she is fast, then one goes up after the sheet
    let up = smooth(OFF + 0.8, OFF + 1.15, t);
    let pump = q.arms[1];
    let high = [2.0 + 0.3 * (pump[0] + 0.3), 0.15, 0.4, 0.0, 0.1, 0.0];
    q.arms[1] = std::array::from_fn(|k| lerp(pump[k], high[k], up));
    q.grip[1] = FIST.to(&OPEN, up);
    // is he coming? he is
    let back = smooth(OFF + 1.3, OFF + 1.55, t) * (1.0 - smooth(OFF + 2.0, OFF + 2.25, t));
    q.head = [-0.15 - 1.5 * back, 0.2 - 0.08 * back, 0.08 * back];
    q.face = Face { squint: 0.25, ..Face::JOY }.look(0.4, -0.6).to(&Face { squint: 0.7, ..Face::JOY }.look(-0.7, -0.2), back);
    q
}
fn six_man(t: f32) -> Pose {
    let x = six_at(t).1;
    let mut q = Pose::dash(p(x, GROUND), TALL, 0.95, six_his(t));
    let up = smooth(OFF + 0.55, OFF + 1.0, t);
    let pump = q.arms[1];
    let high = [2.1 + 0.3 * (pump[0] + 0.3), 0.2, 0.4, 0.1, 0.1, 0.0];
    q.arms[1] = std::array::from_fn(|k| lerp(pump[k], high[k], up));
    q.grip = [HOLD, FIST.to(&OPEN, up)];
    // not a drop lost
    q.arms[0] = [0.35 + 0.06 * (t * 13.0).sin(), 0.42, 1.3, 0.3, 0.0, 0.0];
    let nod = smooth(OFF + 1.45, OFF + 1.65, t) * (1.0 - smooth(OFF + 2.0, OFF + 2.2, t));
    q.head = [-0.1, 0.16 - 0.14 * nod, 0.0];
    q.face = Face { squint: 0.3, ..Face::JOY }.look(0.4, -0.6).to(&Face::LAUGH, nod);
    q
}
fn six_sheet(t: f32, cam: f32) -> Sheet {
    // in the picture: ahead of them, a loop, then straight into the lens
    let k = |v: f32| LENS - v;
    let [x, y, s] = keyed(
        &[
            (OFF - 0.2, [1480.0, 420.0, 0.94]),
            (OFF + 0.5, [1560.0, 250.0, 0.94]),
            (OFF + 1.1, [1440.0, 330.0, 0.94]),
            (k(0.85), [1620.0, 190.0, 0.96]),
            (k(0.45), [1330.0, 210.0, 1.9]),
            (k(0.18), [1010.0, 420.0, 4.6]),
            (LENS, [955.0, 545.0, 6.8]),
            (LENS + 0.25, [960.0, 540.0, 6.4]),
            (END + 1.0, [960.0, 540.0, 6.65]),
        ],
        t,
    );
    // what is on it now nobody sees before the end: it flies with its back to us and turns over in front of the lens
    let u = smooth(k(0.5), LENS, t);
    let v = 1.0 - u;
    let w = t - OFF;
    Sheet {
        at: p(x + cam - W * 0.5, y),
        size: s,
        turn: [PI + PI * u + v * 0.55 * (w * 2.7).sin(), v * 0.5 * (w * 3.1).sin(), v * 0.5 * (w * 2.3).cos() - 0.055],
        bend: v * 0.8 * (w * 4.3).sin() + 0.05 * u,
        flap: 0.7 * v + 0.05 * u + 0.5 * u * (-(t - LENS).max(0.0) * 6.0).exp() * smooth(k(0.2), LENS, t),
    }
}
fn six(a: &mut Art, t: f32) {
    // the camera starts with them, a little late
    let cam = X6 + off(t, 1010.0, 0.5) - 40.0 + 60.0 * smooth(OFF, OFF + 1.0, t);
    let (way, wind) = (blown(t, &GUSTS), gust(t, &GUSTS).max(0.4));
    let near = smooth(LENS - 0.35, LENS, t);
    street(a, cam, t, wind);
    fallen(a, cam, way);
    flying(a, cam, t, way, wind, 0.0, &[]);
    let c = six_sheet(t, cam);
    on_street(a, cam, |a| {
        let (h, g) = (six_man(t), six_girl(t));
        shade(a, h.at[0], 0.0, TALL);
        shade(a, g.at[0], 0.0, SMALL);
        if c.size < 1.0 {
            c.draw(a, t, 1);
        }
        let who = man();
        who.draw_holding(a, t, six_man, |a| {
            cup(a, his_cup(&h, 0.0), 1.0, 0.08 * (t * 13.0).sin(), t, 1.0);
        });
        girl().draw(a, t, six_girl);
        for (n, at) in six_feet(six_hers).into_iter().enumerate() {
            puff(a, p(six_at(at).0 + 20.0, GROUND + 2.0), (t - at) / 0.42, 0.5, n as i32);
        }
        for (n, at) in six_feet(six_his).into_iter().enumerate() {
            puff(a, p(six_at(at).1 + 60.0, GROUND + 2.0), (t - at) / 0.42, 0.6, n as i32 + 20);
        }
    });
    let faces = [man().face_at(&six_man(t)), girl().face_at(&six_girl(t))];
    flying(a, cam, t, way, wind, 1.0, &faces);
    streaks(a, t, OFF, OFF + 1.8, cam, &faces);
    if near > 0.0 {
        a.defocus(11.0 * near);
    }
    if c.size >= 1.0 {
        on_street(a, cam, |a| {
            let u = smooth(3.0, 8.0, c.size);
            a.soft(
                &Shape {
                    pts: [p(0.0, 0.0), p(200.0, 0.0), p(200.0, 150.0), p(0.0, 150.0)]
                        .iter()
                        .map(|q| {
                            let q = c.go(*q, t).0;
                            p(q[0] + 22.0, q[1] + 30.0)
                        })
                        .collect(),
                    closed: true,
                },
                hex("#3a1834"),
                0.45 * u,
                26.0,
            );
            c.draw(a, t, 1);
        });
        // and a leaf after it
        let k = smooth(LENS + 0.1, LENS + 0.32, t);
        if k > 0.0 {
            let e = p(lerp(700.0, 1505.0, k), lerp(-90.0, 850.0, k));
            a.soft(&oval(p(e[0] + 16.0, e[1] + 20.0), 58.0, 34.0), hex("#3a1834"), 0.4 * k, 9.0);
            leaf(a, e, 62.0, 0.4 + 2.0 * (1.0 - k) + 0.06 * (t * 5.0).sin(), 0.9, 0);
        }
    }
}

// ---- what is heard ----

/// She is a flute, he is a clarinet. The wind takes the tune away in the middle of a phrase, and it comes home only at the very end,
/// tiny, when the drawing plays it.
fn score() -> Sound {
    let mut s = Sound::new(END);
    let (walk, chase, chase6) = (240.0 / BAR, 60.0 / STEP, 60.0 / STEP6);
    use Voice::*;
    // a good day
    s.band(Feel::Stroll, 0.0, walk, "G D7:1", 1.05);
    s.tune(Flute, 0.0, walk, "D5:.5 G5:.5 F#5:.5 G5:.5 B5:.75 A5:.25 G5:1 E5:.5 F#5:.45", 0.85);
    s.wind(0.0, GUST + 0.6, 0.12);
    for k in 0..5 {
        s.foot(k as f32 * BAR / 4.0, 0.7, 0.9, -0.1);
    }
    s.rustle(0.62, 0.4, 0.14, 0.1);
    // the wind takes the sheet and the tune
    let gone = |s: &mut Sound, at: f32| {
        s.whoosh(at - 0.45, 1.25, 260.0, 2600.0, 0.75, [-0.7, 0.8]);
        s.swell(at, 0.85, "E4 Bb4 C#5 G5", 0.55);
        s.kick(at, 0.7);
        s.tune(Flute, at, 60.0 / 0.32, "B5:.25 C6:.25 D6:.25 E6:.25 F#6:.25 G6:.25 A6:.25 B6:.25", 0.5);
        for (i, n) in ["G3", "Bb3", "C#4", "E4", "G4", "Bb4", "C#5", "E5"].iter().enumerate() {
            s.play(Pizz, at + 0.06 + i as f32 * 0.075, n, 0.2, 0.42 + 0.03 * i as f32, 0.3 - 0.08 * i as f32);
        }
        s.rustle(at - 0.1, 0.7, 0.5, 0.3);
    };
    s.wind(GUST - 0.7, RUN - GUST + 1.6, 0.7);
    gone(&mut s, GUST);
    s.foot(GUST + 0.3, 0.7, 1.1, 0.0);
    // after it: a step on every beat
    s.band(Feel::Chase, RUN, chase, "Em C D", 0.86);
    s.tune(
        Flute,
        RUN,
        chase,
        "E5:.5 G5:.5 F#5:.5 G5:.5 B5:1 A5:.5 G5:.5 E5:.5 G5:.5 C6:.5 B5:.5 A5:.5 G5:.5 F#5:.5 G5:.5 A5:.5 B5:.5 C6:.5 D6:.5 E6:.5 D6:.5 F#6:.9",
        0.82,
    );
    s.wind(RUN + 0.5, LEAP - RUN, 0.4);
    for k in 0..12 {
        s.foot(RUN + (k as f32 + 0.04) * STEP, 0.85, 1.3, 0.0);
    }
    for at in NEARLY {
        // nearly
        s.whoosh(at - 0.12, 0.3, 700.0, 1900.0, 0.4, [0.0, 0.5]);
        s.rustle(at, 0.25, 0.4, 0.4);
    }
    // the pigeons
    for i in 0..13 {
        let h = |k: i32| hash(i, k, 71);
        let at = RUN + 1.4 + 0.8 * h(1);
        for k in 0..5 {
            let pan = lerp(0.7, -0.5, h(2)) * 0.9;
            s.whoosh(at + k as f32 * (0.085 + 0.02 * h(3)), 0.075, 1500.0, 600.0, 0.36 * (1.0 - k as f32 * 0.15), [pan, pan]);
        }
    }
    // in the air
    s.whoosh(LEAP - 0.05, FLY + 0.1, 220.0, 1300.0, 0.5, [-0.4, 0.4]);
    s.swell(LEAP - 0.04, FLY + 0.2, "C4 G4 B4 E5", 0.62);
    s.play(Bass, LEAP, "C2", 0.6, 0.6, 0.0);
    for (i, n) in ["E5", "G5", "B5", "D6", "E6", "G6", "B6"].iter().enumerate() {
        s.play(MusicBox, LEAP + 0.03 + i as f32 * 0.075, n, 0.7, 0.5, -0.4 + 0.13 * i as f32);
    }
    s.rustle(LEAP + 0.34, 0.3, 0.45, 0.4);
    // and down
    s.kick(LAND, 0.85);
    s.foot(LAND, 0.9, 1.9, 0.0);
    s.foot(LAND + 0.05, 0.9, 1.5, 0.05);
    s.whoosh(LAND + 0.01, 0.42, 2600.0, 700.0, 0.36, [0.0, 0.1]);
    for (i, n) in ["B3", "G3"].iter().enumerate() {
        s.play(Pizz, LAND + 0.13 * i as f32, n, 0.2, 0.75, 0.1);
    }
    // he knows nothing yet
    s.tune(Clarinet, STOP + 0.02, walk, "B3:.5 D4:.5 G4:.75", 0.8);
    for (i, n) in ["G2", "D3", "B3", "E4"].iter().enumerate() {
        s.play(Guitar, STOP + 0.02 + i as f32 * 0.03, n, 1.1, 0.42, -0.2);
    }
    s.wind(STOP, SHOW - STOP, 0.16);
    s.hiss(STOP + 0.06, 0.26, 0.62, 0.10, 5);
    s.whoosh(SLAP - 0.62, 0.72, 300.0, 2400.0, 0.6, [-0.9, 0.2]);
    s.slap(SLAP, 3.4, 0.2);
    s.play(Pizz, SLAP, "G2", 0.3, 0.9, 0.2);
    s.play(Pizz, SLAP + 0.01, "Db3", 0.3, 0.7, 0.2);
    s.kick(SLAP, 0.8);
    for (i, k) in [0.52, 0.6, 0.71].iter().enumerate() {
        s.drop(SLAP + k, 900.0 + 260.0 * i as f32, 1500.0, 0.05, 0.16);
    }
    // only the paper trembles
    s.rustle(SLAP + 0.2, 0.7, 0.2, 0.2);
    for k in 0..12 {
        // she is heard before she is seen
        let at = SKID - STEP * k as f32 - 0.06;
        if at > SLAP + 0.15 {
            s.foot(at, 0.85, 1.6 * (1.0 - (SKID - at) * 0.7), lerp(-0.5, -1.0, (SKID - at).min(1.0)));
        }
    }
    s.whoosh(SKID - 0.03, 0.62, 3000.0, 900.0, 0.45, [-0.7, -0.3]);
    s.tune(Flute, SKID, 240.0, "G5:.5 F5:.5 Eb5:.5 Db5:.5", 0.4);
    // the most awkward second of the day
    s.play(Pizz, SKID + 0.95, "D4", 0.2, 0.9, -0.3);
    s.play(Pizz, SKID + 1.3, "Ab3", 0.2, 0.9, 0.3);
    s.rustle(SKID + 0.7, 0.8, 0.13, 0.2);
    // he takes it off
    for (i, n) in ["C4", "Db4", "D4", "Eb4", "E4"].iter().enumerate() {
        s.play(Pizz, PEEL - 0.42 + i as f32 * 0.085, n, 0.12, 0.5 + 0.08 * i as f32, 0.25);
    }
    s.rustle(PEEL, 0.45, 0.4, 0.2);
    s.drop(PEEL + 0.03, 320.0, 1100.0, 0.09, 0.4);
    for k in [0.0, 0.13] {
        s.play(MusicBox, PEEL + 0.86 + k, "C7", 0.3, 0.42, 0.2);
    }
    // what is on it
    s.band(Feel::Dream, SHOW, 120.0, "G+Cmaj7", 0.85);
    s.tune(Flute, SHOW, 120.0, "D5:.5 G5:.5 F#5:.5 G5:.5 B5:1 A5:.95", 0.62);
    s.rustle(SHOW + 0.05, 0.5, 0.16, -0.2);
    s.knock(SHOW + 1.3, 760.0, 0.10);
    // "that is me!", a question and an answer
    s.tune(Clarinet, LOOK + 0.12, walk, "D4:.2 A4:.5", 0.75);
    s.tune(Clarinet, LOOK + 0.66, walk, "D4:.2 F#4:.2 A4:.35", 0.75);
    s.tune(Flute, LOOK + 1.0, walk, "D5:.25 C5:.25 B4:.4", 0.75);
    // both laugh
    s.band(Feel::Stroll, LAUGH, 30.0 / HA, "G+C", 1.05);
    for k in 0..8 {
        let first = k < 4;
        let (his, hers) = if first { (["D4", "B3"][k % 2], ["B5", "G5"][k % 2]) } else { (["E4", "C4"][k % 2], ["C6", "G5"][k % 2]) };
        let loud = if k == 4 { 0.5 } else { 0.85 };
        s.play(Clarinet, LAUGH + 0.02 + k as f32 * HA, his, 0.08, loud, 0.35);
        s.play(Flute, LAUGH + 0.12 + k as f32 * HA, hers, 0.07, loud * 0.8, -0.35);
    }
    // and again
    s.wind(AGAIN - 0.6, END - AGAIN, 0.5);
    gone(&mut s, AGAIN);
    s.band(Feel::Chase, OFF, chase6, "C D", 0.9);
    s.tune(Flute, OFF, chase6, "E5:.5 G5:.5 F#5:.5 G5:.5 B5:1 A5:.5 G5:.5 F#5:.5 A5:.5 C6:.5 B5:.5 A5:.5 B5:.5 C6:.5 D6:.45", 0.82);
    s.tune(Clarinet, OFF, chase6, "C4:.5 E4:.5 D4:.5 E4:.5 G4:1 F#4:.5 E4:.5 D4:.5 F#4:.5 A4:.5 G4:.5 F#4:.5 G4:.5 A4:.5 C5:.45", 0.62);
    s.rustle(OFF - 0.14, 0.3, 0.26, 0.0); // two soles on the pavement
    for at in six_feet(six_hers) {
        s.foot(at, 0.85, 1.2, 0.1);
    }
    for at in six_feet(six_his) {
        s.foot(at, 0.7, 1.4, -0.2);
    }
    s.whoosh(LENS - 0.7, 0.8, 300.0, 2800.0, 0.6, [0.7, 0.0]);
    // home
    s.slap(LENS, 2.4, 0.0);
    s.kick(LENS, 0.8);
    s.swell(LENS - 0.03, 1.9, "G3 D4 B4 G5", 0.6);
    s.play(Bass, LENS, "G1", 1.6, 0.8, 0.0);
    for (i, n) in ["G2", "D3", "G3", "B3", "D4", "G4"].iter().enumerate() {
        s.play(Guitar, LENS + i as f32 * 0.022, n, 1.8, 0.6, -0.25);
    }
    s.tune(Flute, LENS, walk, "G5:.9", 0.6);
    s.tune(Clarinet, LENS, walk, "B4:.9", 0.5);
    s.knock(LENS + 0.32, 700.0, 0.16);
    // the drawing plays the tune of the beginning to its end, with small steps on paper
    for (i, n) in ["D6", "G6", "F#6", "G6", "B6", "A6", "G6"].iter().enumerate() {
        s.play(MusicBox, ALIVE + i as f32 * 0.2, n, 0.8, 0.62, 0.25);
        s.knock(ALIVE + i as f32 * 0.2, 1100.0 + 140.0 * (i % 2) as f32, 0.07);
    }
    for (v, n, l) in [(Pizz, "D4", 0.0), (Pizz, "G3", 0.2), (Bass, "G1", 0.2)] {
        s.play(v, ALIVE + 1.4 + l, n, 0.25, 0.7, 0.0);
    }
    s
}

fn main() {
    Film { width: W as usize, height: H as usize, fps: 60, seconds: END, look: look("painted") }.run(
        |t, scale| {
            let mut a = Art::new(W as usize, H as usize, scale);
            a.ambient = [0.5, 0.46, 0.54];
            a.lamps = vec![sun()];
            a.time = t;
            match t {
                t if t < RUN => one(&mut a, t),
                t if t < STOP => two(&mut a, t),
                t if t < SHOW => three(&mut a, t),
                t if t < LOOK => four(&mut a, t),
                t if t < OFF => five(&mut a, t),
                _ => six(&mut a, t),
            }
            a.bloom(0.86, 24.0, 0.22);
            a.finish(0.35, 0.035, 0.3, (t * 12.0) as i32);
            a
        },
        || Some(score()),
    );
}
