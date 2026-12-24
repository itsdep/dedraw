//! Town and everything that drives, sails or flies.
use super::*;

const PLAIN: &str = "#f6ecd8";

/// Rows of windows on a wall: how many across and down, how wide the wall between them is.
fn windows(a: &mut Art, f: &Pane, n: usize, m: usize, gap: f32, top: f32, foot: f32, lit: f32, seed: i32) {
    let (w, h) = (f.wide / n as f32, (f.high - top - foot) / m as f32);
    for j in 0..m {
        for i in 0..n {
            let (x, y) = (i as f32 * w + w * gap / 2.0, top + j as f32 * h + h * gap / 2.0);
            let s = f.shape(&board(x, y, w * (1.0 - gap), h * (1.0 - gap), 0.0, 1));
            let v = hash(i as i32, j as i32, seed);
            let on = v < lit * 0.75;
            let [_, y0, _, y1] = s.bounds();
            let (c, d) = if on { (hex("#ffeeb4"), hex("#f6b45c")) } else { (f.color("#a8d4e0"), f.color("#4f7f9f")) };
            a.fill(&s, |q| (mixc(c, d, clamp01((q[1] - y0) / (y1 - y0).max(1.0))), 1.0));
            if !on && v > 0.6 {
                f.tone(a, &cut(&[p(x + w * 0.3, y), p(x + w * 0.5, y), p(x + w * 0.2, y + h * (1.0 - gap)), p(x, y + h * (1.0 - gap))], 0.0, 1), "#ffffff", 0.25);
            }
            f.pen(a, &board(x, y, w * (1.0 - gap), h * (1.0 - gap), 0.0, 1), w * 0.045, "#3a4458");
        }
    }
}
pub fn tower(t: &Prop) -> Solid {
    let wall = Mat::of(t.c("#c8b6a8")).round(8.0).rough(0.35).flow(PI / 2.0, 200.0, 14.0);
    let floors = 9 + (t.h(0, 1) * 8.0) as usize;
    let high = 700.0 + floors as f32 * 560.0;
    let (w, d) = (1500.0, 1200.0);
    let lit = 1.0 - t.state;
    let k = t.seed;
    let trim = smoothly(mixc(wall.base, wall.light, 0.5));
    let mut s = Solid::new()
        .block([-w, 0.0, -d], [w, high, d], &wall)
        .on(Side::Front, move |a, f| {
            windows(a, f, 7, floors, 0.36, 160.0, 760.0, lit + 0.2, k);
            f.obj(a, &board(0.0, f.high - 700.0, f.wide, 700.0, 0.0, 1), &Mat::new("#6d6478").round(8.0), 4.0);
            for i in 0..5 {
                let x = 120.0 + i as f32 * 580.0;
                f.obj(a, &board(x, f.high - 600.0, 440.0, 600.0, 0.0, 1), &Mat::new(if lit > 0.4 || i % 2 == 0 { "#ffdf98" } else { "#8fc0cc" }).round(6.0), 3.0);
            }
        })
        .on(Side::Right, move |a, f| windows(a, f, 5, floors, 0.36, 160.0, 760.0, lit + 0.1, k + 1))
        .on(Side::Left, move |a, f| windows(a, f, 5, floors, 0.36, 160.0, 760.0, lit + 0.1, k + 2))
        .block([-w - 50.0, high, -d - 50.0], [w + 50.0, high + 110.0, d + 50.0], &trim);
    if t.h(0, 2) < 0.6 {
        s = s.block([-w * 0.5, high + 110.0, -d * 0.4], [w * 0.4, high + 620.0, d * 0.4], &wall);
        s = s.pole([w * 0.1, high + 620.0, 0.0], [w * 0.1, high + 1500.0, 0.0], 22.0, &metal(hex("#6d6478")));
    } else {
        // a water tank on legs
        for (x, z) in [(-300.0, -200.0), (300.0, -200.0), (-300.0, 200.0), (300.0, 200.0)] {
            s = s.pole([x, high + 110.0, z], [x, high + 520.0, z], 26.0, &wood(hex("#6b4a42")));
        }
        s = s.turned([0.0, high + 520.0, 0.0], &[(0.0, 430.0), (560.0, 430.0), (561.0, 470.0), (900.0, 20.0)], &upright(wood(hex("#a8744c"))));
    }
    s
}
pub fn shop(t: &Prop) -> Solid {
    let wall = Mat::of(t.c("#e8c9a0")).round(9.0).rough(0.5).flow(0.0, 90.0, 12.0);
    let cloth = t.d("#d8503e");
    let text = t.text.clone().unwrap_or("SHOP".into());
    let (w, d, h) = (1150.0, 700.0, 2300.0);
    let k = t.seed;
    let mut stripes = Solid::new();
    let n = 9;
    for i in 0..n {
        let wide = 2.0 * (w - 60.0) / n as f32;
        let m = Mat::of(if i % 2 == 0 { cloth } else { hex("#fff4e2") }).round(8.0).rough(0.3);
        let x = -w + 60.0 + i as f32 * wide;
        stripes = stripes.slat([x, 1640.0, d], [wide, 0.0, 0.0], [0.0, -300.0, 480.0], [0.0, -30.0, -20.0], &m).line(3.0);
        let edge = blob(&[p(x, -1340.0), p(x, -1340.0), p(x + 4.0, -1260.0), p(x + wide / 2.0, -1215.0), p(x + wide - 4.0, -1260.0), p(x + wide, -1340.0), p(x + wide, -1340.0)]);
        stripes = stripes.cut(&edge, d + 470.0, d + 486.0, &m).line(3.0);
    }
    Solid::new()
        .block([-w, 0.0, -d], [w, h, d], &wall)
        .on(Side::Front, move |a, f| {
            let frame = Mat::of(mixc(cloth, hex("#2c1a34"), 0.45)).round(14.0).rough(0.4);
            f.obj(a, &board(60.0, 720.0, f.wide - 120.0, f.high - 720.0, 0.0, 1), &frame, 5.0);
            let glass = |a: &mut Art, x: f32, y: f32, w: f32, h: f32| {
                let s = f.shape(&board(x, y, w, h, 0.0, 1));
                let [_, y0, _, y1] = s.bounds();
                a.fill(&s, |q| (mixc(hex("#ffe7ac"), hex("#d08a54"), clamp01((q[1] - y0) / (y1 - y0))), 1.0));
                s
            };
            let s = glass(a, 160.0, 900.0, 1180.0, 960.0);
            a.clip(&s, |a| {
                // wares on two shelves
                for j in 0..2 {
                    let y = 1330.0 + j as f32 * 470.0;
                    f.tone(a, &board(160.0, y, 1180.0, 34.0, 0.0, 1), "#7c4a38", 1.0);
                    for i in 0..8 {
                        let v = |z: i32| hash(i, z + j * 10, k);
                        let (w, h) = (70.0 + 50.0 * v(1), 130.0 + 170.0 * v(2));
                        let c = ["#d8604a", "#4f8f9c", "#e8b44c", "#7a9c5a", "#a8648c", "#f0e4c8"][(v(3) * 5.99) as usize];
                        f.obj(a, &card(205.0 + i as f32 * 140.0, y - h, w, h, 20.0), &Mat::new(c).round(20.0), 3.0);
                    }
                }
                f.tone(a, &cut(&[p(700.0, 900.0), p(860.0, 900.0), p(520.0, 1860.0), p(360.0, 1860.0)], 0.0, 1), "#ffffff", 0.16);
            });
            f.pen(a, &board(160.0, 900.0, 1180.0, 960.0, 0.0, 1), 16.0, "#2c1a34");
            glass(a, 1530.0, 900.0, 500.0, 900.0);
            f.pen(a, &board(1530.0, 900.0, 500.0, 900.0, 0.0, 1), 16.0, "#2c1a34");
            f.obj(a, &board(1450.0, 860.0, 36.0, 1440.0, 0.0, 1), &frame, 3.0);
            f.obj(a, &card(1950.0, 1850.0, 40.0, 220.0, 20.0), &Mat::new("#f0c050").round(16.0), 3.0);
        })
        .on(Side::Right, move |a, f| windows(a, f, 2, 1, 0.5, 900.0, 500.0, 0.3, k))
        .on(Side::Left, move |a, f| windows(a, f, 2, 1, 0.5, 900.0, 500.0, 0.3, k))
        .block([-w - 60.0, h, -d - 60.0], [w + 60.0, h + 130.0, d + 90.0], &smoothly(hex(PLAIN)))
        .block([-w + 160.0, 1740.0, d], [w - 160.0, 2210.0, d + 60.0], &Mat::of(mixc(cloth, hex("#2c1a34"), 0.3)).round(14.0).rough(0.3))
        .on(Side::Front, move |a, f| {
            let size = (f.wide * 0.8 / font().width(&text, 100.0) * 100.0).min(330.0);
            f.words(a, font(), &text, p(f.wide / 2.0, f.high / 2.0 + size * 0.36), size, "#fff4dc");
        })
        .with(&stripes, [0.0; 3], 1.0)
}
pub fn street_lamp(t: &Prop) -> Solid {
    let on = t.state;
    let m = metal(t.c("#46545c"));
    let light = Mat::of(mixc(hex("#cfd8d4"), hex("#ffe49a"), on)).glow(0.7 * on).round(30.0).rough(0.1);
    Solid::new()
        .turned([0.0; 3], &[(0.0, 110.0), (60.0, 105.0), (110.0, 60.0), (330.0, 46.0), (360.0, 30.0)], &m)
        .turned([0.0, 360.0, 0.0], &[(0.0, 26.0), (1640.0, 20.0), (1641.0, 60.0), (1690.0, 60.0)], &m)
        .turned([0.0, 2050.0, 0.0], &[(0.0, 70.0), (300.0, 125.0)], &light)
        .on(Side::Skin, move |a, f| {
            if on > 0.01 {
                a.glow(f.go(p(f.eye_x(), f.high * 0.5)), 900.0 * f.k, [1.0, 0.75, 0.38], 0.4 * on);
            }
        })
        .turned([0.0, 2350.0, 0.0], &[(0.0, 165.0), (40.0, 160.0), (150.0, 40.0), (210.0, 14.0)], &m)
}
pub fn bench(t: &Prop) -> Solid {
    let m = wood(t.c("#b8744a"));
    let iron = metal(hex("#3f4650"));
    let mut s = Solid::new();
    for x in [-430.0, 400.0] {
        s = s.block([x, 0.0, -130.0], [x + 30.0, 270.0, -100.0], &iron).block([x, 0.0, 110.0], [x + 30.0, 270.0, 140.0], &iron);
        s = s.block([x, 270.0, -140.0], [x + 30.0, 290.0, 150.0], &iron).block([x, 290.0, -160.0], [x + 30.0, 560.0, -136.0], &iron);
    }
    for i in 0..3 {
        s = s.block([-500.0, 290.0, -110.0 + i as f32 * 92.0], [500.0, 314.0, -28.0 + i as f32 * 92.0], &m);
    }
    for i in 0..2 {
        s = s.block([-500.0, 360.0 + i as f32 * 112.0, -136.0], [500.0, 450.0 + i as f32 * 112.0, -114.0], &m);
    }
    s
}
pub fn fence(t: &Prop) -> Solid {
    let m = upright(wood(t.c("#f4ece0")));
    let mut s = Solid::new();
    for y in [170.0, 440.0] {
        s = s.block([-620.0, y, -14.0], [620.0, y + 56.0, 8.0], &wood(m.base));
    }
    for i in 0..8 {
        let x = -590.0 + i as f32 * 155.0;
        let h = 600.0 + 24.0 * (t.h(i, 1) - 0.5);
        s = s.cut(&cut(&[p(x, 0.0), p(x, -h), p(x + 50.0, -h - 76.0), p(x + 100.0, -h), p(x + 100.0, 0.0)], 0.0, 1), 8.0, 30.0, &m);
    }
    s
}
pub fn traffic_light(t: &Prop) -> Solid {
    let m = metal(hex("#3c424e"));
    // state: 1 green, 0.5 yellow, 0 red
    let now = if t.state > 0.75 { 2 } else if t.state > 0.25 { 1 } else { 0 };
    let mut s = Solid::new().turned([0.0; 3], &[(0.0, 90.0), (50.0, 84.0), (90.0, 34.0), (1500.0, 30.0)], &m).pillow([-165.0, 1500.0, -110.0], [165.0, 2420.0, 110.0], 40.0, &m);
    for i in 0..3 {
        let y = 2250.0 - i as f32 * 290.0;
        let c = ["#ff5040", "#ffc23a", "#54d678"][i];
        let on = i == now;
        let m = Mat::of(if on { hex(c) } else { mixc(hex(c), hex("#1c1a2c"), 0.72) }).round(50.0).glow(if on { 0.55 } else { 0.0 }).gloss(0.7);
        s = s.turned_along([0.0, y, 100.0], [0.0, 0.0, 1.0], &[(0.0, 118.0), (24.0, 118.0)], &Mat::new("#2a2e3a")).on(Side::Top, move |a, f| {
            f.obj(a, &oval(p(f.wide / 2.0, f.high / 2.0), 96.0, 96.0), &m, 4.0);
            if on {
                a.glow(f.go(p(f.wide / 2.0, f.high / 2.0)), 420.0 * f.k, m.light, 0.35);
            }
        });
    }
    s
}
pub fn sign(t: &Prop) -> Solid {
    let m = wood(t.c("#c08850"));
    let text = t.text.clone().unwrap_or("THIS WAY".into());
    let arrow = cut(&[p(-430.0, -1160.0), p(360.0, -1160.0), p(520.0, -1010.0), p(360.0, -860.0), p(-430.0, -860.0)], 0.0, 1);
    Solid::new().block([-34.0, 0.0, -40.0], [34.0, 1260.0, 24.0], &upright(wood(mixc(m.base, m.dark, 0.35)))).cut(&arrow, 24.0, 64.0, &m).on(Side::Front, move |a, f| {
        grain(a, f, 4);
        let size = (640.0 / font().width(&text, 100.0) * 100.0).min(170.0);
        f.words(a, font(), &text, p(f.wide * 0.45, f.high / 2.0 + size * 0.36), size, "#3f2430");
    })
}

// ---- what drives ----

/// A wheel that stands `z` from the middle and is `thick` of its radius.
pub(super) fn wheel(s: Solid, x: f32, r: f32, z: f32, out: f32, thick: f32) -> Solid {
    s.turned_along([x, r, z], [0.0, 0.0, out], &[(0.0, r * 0.94), (r * thick * 0.2, r), (r * thick * 0.75, r), (r * thick, r * 0.92)], &Mat::new("#34323e").round(r * 0.08).rough(0.4)).on(Side::Top, |a, f| {
        let c = p(f.wide / 2.0, f.high / 2.0);
        let r = f.wide / 2.0;
        f.obj(a, &oval(c, r * 0.64, r * 0.64), &Mat::new("#c9ccd6").round(r * 0.09).gloss(0.8), 4.0);
        for i in 0..5 {
            let an = i as f32 / 5.0 * 2.0 * PI + 0.3;
            f.tone(a, &oval(p(c[0] + an.cos() * r * 0.38, c[1] + an.sin() * r * 0.38), r * 0.13, r * 0.13), "#4a4a58", 1.0);
        }
        f.obj(a, &oval(c, r * 0.15, r * 0.15), &Mat::new("#e8eaf0").round(r * 0.08), 3.0);
    })
}
fn pane_mat() -> Mat {
    Mat::new("#8fc4d4").lit("#e4f6f4").shade("#4c7c98", "#2c4a68").round(8.0).rough(0.1).gloss(0.8)
}
pub fn bus(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#f0b030")).round(30.0).rough(0.15).gloss(0.6).flow(0.0, 200.0, 20.0);
    let text = t.text.clone();
    let (l, w) = (2700.0, 640.0);
    let mut s = Solid::new().block([-l + 150.0, 160.0, -w + 60.0], [l - 150.0, 420.0, w - 60.0], &Mat::new("#2e2c38"));
    for x in [-1650.0, 1750.0] {
        s = wheel(s, x, 260.0, w, 1.0, 0.2);
        s = wheel(s, x, 260.0, -w, -1.0, 0.2);
    }
    let side = move |a: &mut Art, f: &Pane, front: f32| {
        let x = |v: f32| f.wide / 2.0 + v * front;
        let from = |v: f32, w: f32| if front > 0.0 { x(v) } else { x(v) - w };
        f.tone(a, &board(0.0, 900.0, f.wide, 70.0, 0.0, 1), "#3a3040", 1.0);
        for i in 0..6 {
            f.obj(a, &card(from(-2480.0 + i as f32 * 660.0, 600.0), 230.0, 600.0, 560.0, 60.0), &pane_mat(), 5.0);
        }
        f.obj(a, &card(from(1560.0, 620.0), 230.0, 620.0, 1370.0, 40.0), &pane_mat(), 5.0);
        f.obj(a, &board(from(1850.0, 34.0), 230.0, 34.0, 1370.0, 0.0, 1), &Mat::new("#3a3040").round(6.0), 2.0);
        for v in [-1650.0, 1750.0] {
            a.tone(&f.shape(&oval(p(x(v), f.high + 80.0), 330.0, 330.0)), hex("#1f1c2a"), 1.0);
        }
        if let Some(t) = &text {
            f.words(a, font(), t, p(f.wide * 0.5 - 300.0 * front, 1330.0), 300.0, "#3a2430");
        }
    };
    let side2 = side.clone();
    s.pillow([-l, 240.0, -w], [l, 1960.0, w], 130.0, &m)
        .on(Side::Front, move |a, f| side(a, f, 1.0))
        .on(Side::Back, move |a, f| side2(a, f, -1.0))
        .on(Side::Right, |a, f| {
            f.obj(a, &card(110.0, 210.0, f.wide - 220.0, 720.0, 90.0), &pane_mat(), 5.0);
            for x in [150.0, f.wide - 330.0] {
                f.obj(a, &card(x, 1230.0, 180.0, 130.0, 60.0), &Mat::new("#fff2c0").round(40.0).gloss(0.8), 4.0);
            }
            f.obj(a, &card(80.0, f.high - 200.0, f.wide - 160.0, 130.0, 60.0), &Mat::new("#4a4654").round(30.0), 4.0);
        })
        .on(Side::Left, |a, f| f.obj(a, &card(140.0, 230.0, f.wide - 280.0, 560.0, 80.0), &pane_mat(), 5.0))
}
pub fn truck(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#3f86b8")).round(26.0).rough(0.15).gloss(0.7);
    let load = smoothly(t.d("#f4ecdc"));
    let text = t.text.clone();
    let w = 620.0;
    let mut s = Solid::new().block([-2200.0, 260.0, -w + 90.0], [2100.0, 440.0, w - 90.0], &Mat::new("#2e2c38"));
    for x in [-1500.0, -900.0, 1500.0] {
        s = wheel(s, x, 250.0, w, 1.0, 0.2);
        s = wheel(s, x, 250.0, -w, -1.0, 0.2);
    }
    let write = move |a: &mut Art, f: &Pane| {
        for i in 1..6 {
            f.pen(a, &line(&[p(f.wide * i as f32 / 6.0, 20.0), p(f.wide * i as f32 / 6.0, f.high - 20.0)]), 6.0, "#b9ab98");
        }
        if let Some(t) = &text {
            let size = (f.wide * 0.8 / font().width(t, 100.0) * 100.0).min(560.0);
            f.words(a, font(), t, p(f.wide / 2.0, f.high / 2.0 + size * 0.36), size, "#c8503e");
        }
    };
    let write2 = write.clone();
    let cab = blob(&[p(1010.0, -440.0), p(1010.0, -440.0), p(1010.0, -1640.0), p(1010.0, -1640.0), p(1620.0, -1660.0), p(1780.0, -1600.0), p(1990.0, -1020.0), p(2170.0, -930.0), p(2190.0, -440.0), p(2190.0, -440.0)]);
    let door = |a: &mut Art, f: &Pane, front: f32| {
        let x = |v: f32| if front > 0.0 { v } else { f.wide - v };
        f.obj(a, &cut(&[p(x(170.0), 160.0), p(x(620.0), 160.0), p(x(850.0), 640.0), p(x(170.0), 640.0)], 0.0, 1), &pane_mat(), 5.0);
        f.pen(a, &line(&[p(x(120.0), 100.0), p(x(120.0), f.high - 60.0)]), 8.0, "#1c3050");
        f.pen(a, &line(&[p(x(890.0), 700.0), p(x(890.0), f.high - 260.0)]), 8.0, "#1c3050");
        f.obj(a, &card(x(260.0) - 60.0, 760.0, 120.0, 34.0, 16.0), &Mat::new("#e8eaf0").round(12.0), 3.0);
    };
    s.block([-2300.0, 440.0, -w], [930.0, 2080.0, w], &load)
        .on(Side::Front, write)
        .on(Side::Back, write2)
        .cut(&cab, -w + 20.0, w - 20.0, &m)
        .on(Side::Front, move |a, f| door(a, f, 1.0))
        .on(Side::Back, move |a, f| door(a, f, -1.0))
        .block([2160.0, 330.0, -w + 10.0], [2240.0, 520.0, w - 10.0], &metal(hex("#8a8c98")))
        .on(Side::Right, |a, f| {
            for x in [60.0, f.wide - 220.0] {
                f.obj(a, &card(x, 30.0, 160.0, 110.0, 40.0), &Mat::new("#fff2c0").round(30.0).gloss(0.8), 4.0);
            }
        })
}
pub fn bicycle(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#e0503e")).round(9.0).rough(0.1).gloss(0.8);
    let dark = Mat::new("#3a3642").round(8.0);
    let mut s = Solid::new();
    for x in [-340.0, 340.0] {
        s = s.sheet([x - 230.0, 460.0, 0.0], [460.0, 0.0, 0.0], [0.0, -460.0, 0.0]).on(Side::Front, |a, f| {
            let c = p(230.0, 230.0);
            for i in 0..14 {
                let an = i as f32 / 14.0 * 2.0 * PI;
                f.pen(a, &line(&[c, p(c[0] + an.cos() * 212.0, c[1] + an.sin() * 212.0)]), 3.0, "#8a8c98");
            }
            f.pen(a, &oval(c, 216.0, 216.0), 26.0, "#2e2c38");
            f.pen(a, &oval(c, 200.0, 200.0), 8.0, "#c9ccd6");
            f.obj(a, &oval(c, 22.0, 22.0), &Mat::new("#c9ccd6").round(16.0), 3.0);
        });
    }
    let v = |x: f32, y: f32| [x, y, 0.0];
    let (rear, crank, seat, head, front) = (v(-340.0, 230.0), v(-60.0, 215.0), v(-150.0, 560.0), v(210.0, 590.0), v(340.0, 230.0));
    for (a, b, r) in [(rear, crank, 11.0), (rear, seat, 10.0), (crank, seat, 15.0), (crank, head, 17.0), (seat, head, 15.0), (head, front, 14.0)] {
        s = s.pole(a, b, r, &m);
    }
    s.pole(seat, v(-172.0, 640.0), 11.0, &metal(hex("#c9ccd6")))
        .pole(head, v(180.0, 700.0), 11.0, &metal(hex("#c9ccd6")))
        .pole([180.0, 700.0, -170.0], [180.0, 700.0, 170.0], 11.0, &metal(hex("#c9ccd6")))
        .pole([170.0, 700.0, 110.0], [120.0, 690.0, 190.0], 15.0, &dark)
        .pole([170.0, 700.0, -110.0], [120.0, 690.0, -190.0], 15.0, &dark)
        .pillow([-270.0, 636.0, -46.0], [-90.0, 676.0, 46.0], 20.0, &dark)
        .turned_along([-60.0, 215.0, 14.0], [0.0, 0.0, 1.0], &[(0.0, 62.0), (8.0, 62.0)], &metal(hex("#c9ccd6")))
        .pole([-60.0, 215.0, 26.0], [10.0, 90.0, 26.0], 9.0, &dark)
        .block([-24.0, 74.0, 26.0], [46.0, 92.0, 90.0], &dark)
}
pub fn plane(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#f4f0ea")).round(120.0).rough(0.15).gloss(0.6).flow(0.0, 200.0, 20.0);
    let c = Mat::of(t.d("#e0503e")).round(14.0).rough(0.2);
    // it flies to the right, its middle stands at 700
    let y = 700.0;
    let wing = |s: f32| cut(&[p(260.0, s * 150.0), p(-120.0, s * 1700.0), p(-430.0, s * 1700.0), p(-330.0, s * 150.0)], 0.0, 1);
    let tail = |s: f32| cut(&[p(-1230.0, s * 60.0), p(-1460.0, s * 640.0), p(-1650.0, s * 640.0), p(-1560.0, s * 60.0)], 0.0, 1);
    let fin = cut(&[p(-1130.0, -y - 150.0), p(-1480.0, -y - 760.0), p(-1700.0, -y - 760.0), p(-1590.0, -y - 100.0)], 0.0, 1);
    let engine = |s: Solid, z: f32| s.turned_along([-240.0, y - 220.0, z], [1.0, 0.0, 0.0], &[(0.0, 80.0), (120.0, 120.0), (440.0, 128.0), (470.0, 110.0)], &c).open(&Mat::new("#4a4a5c"), 400.0, None);
    let mut s = Solid::new().shadow(0.0);
    s = s.cut_flat(&wing(-1.0), y - 110.0, y - 60.0, &m.round(14.0));
    s = s.cut_flat(&tail(-1.0), y + 60.0, y + 90.0, &c);
    s = engine(s, -700.0);
    let s = s
        .turned_along([-1750.0, y + 70.0, 0.0], [1.0, -0.02, 0.0], &[(0.0, 40.0), (260.0, 120.0), (720.0, 212.0), (2500.0, 215.0), (2900.0, 180.0), (3120.0, 105.0), (3200.0, 30.0)], &m).smooth()
        .on(Side::Skin, |a, f| {
            let r = 215.0;
            for side in [0.0, PI] {
                let x = side * r;
                for i in 0..13 {
                    f.obj(a, &oval(p(x, 700.0 + i as f32 * 130.0), 34.0, 26.0), &pane_mat(), 3.0);
                }
            }
        })
        .cut(&fin, -16.0, 16.0, &c)
        .cut_flat(&wing(1.0), y - 110.0, y - 60.0, &m.round(14.0))
        .cut_flat(&tail(1.0), y + 60.0, y + 90.0, &c);
    engine(s, 700.0)
}
pub fn boat(t: &Prop) -> Solid {
    let m = wood(t.c("#a8583c")).round(26.0);
    let sail = Mat::of(t.d("#fff4e0")).round(40.0).rough(0.4).flow(PI / 2.0, 120.0, 10.0);
    let hull = blob(&[p(-620.0, -260.0), p(-620.0, -260.0), p(0.0, -225.0), p(760.0, -300.0), p(760.0, -300.0), p(560.0, -80.0), p(330.0, 0.0), p(-420.0, 0.0), p(-560.0, -90.0)]);
    let main = blob(&[p(-20.0, -390.0), p(-20.0, -390.0), p(-20.0, -1530.0), p(-20.0, -1530.0), p(-330.0, -1060.0), p(-560.0, -420.0), p(-560.0, -420.0), p(-280.0, -360.0)]);
    let jib = blob(&[p(60.0, -1400.0), p(60.0, -1400.0), p(420.0, -860.0), p(690.0, -390.0), p(690.0, -390.0), p(380.0, -360.0), p(60.0, -400.0), p(60.0, -400.0), p(110.0, -900.0)]);
    Solid::new()
        .cut(&hull, -170.0, 170.0, &m)
        .on(Side::Front, |a, f| {
            f.pen(a, &line(&[p(20.0, 90.0), p(f.wide * 0.5, 120.0), p(f.wide - 60.0, 60.0)]), 16.0, "#fff0d4");
            for i in 0..3 {
                f.obj(a, &oval(p(470.0 + i as f32 * 210.0, 175.0), 32.0, 32.0), &pane_mat(), 4.0);
            }
        })
        .pole([10.0, 250.0, 0.0], [10.0, 1600.0, 0.0], 18.0, &wood(hex("#8a5a44")))
        .cut(&main, -8.0, 8.0, &sail)
        .cut(&jib, -8.0, 8.0, &sail)
        .cut(&cut(&[p(20.0, -1690.0), p(20.0, -1600.0), p(-170.0, -1645.0)], 0.0, 1), -4.0, 4.0, &Mat::of(t.c("#d8503e")).round(6.0))
        .shadow(0.0)
}
pub fn rocket(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#f4f0ea")).round(80.0).rough(0.15).gloss(0.8);
    let c = Mat::of(t.d("#e0503e")).round(20.0).rough(0.2).gloss(0.6);
    let fire = 1.0 - t.state;
    let lift = 260.0;
    let fin = |s: f32| blob(&[p(s * 214.0, -lift - 420.0), p(s * 214.0, -lift - 420.0), p(s * 366.0, -lift - 190.0), p(s * 400.0, -lift + 90.0), p(s * 400.0, -lift + 90.0), p(s * 300.0, -lift - 20.0), p(s * 214.0, -lift - 60.0), p(s * 214.0, -lift - 60.0)]);
    let mut s = Solid::new().cut(&fin(-1.0), -16.0, 16.0, &c).cut(&fin(1.0), -16.0, 16.0, &c).cut_across(&fin(1.0), -16.0, 16.0, &c);
    if fire > 0.01 {
        s = s.card([0.0, lift - 330.0 * fire, 0.0], 360.0, 760.0 * fire + 60.0).on(Side::Front, |a, f| {
            let (w, h) = (f.wide / 2.0, f.high);
            a.glow(f.go(p(w, h * 0.3)), 420.0 * f.k, [1.0, 0.6, 0.25], 0.5);
            for (k, c) in [(1.0, "#ff7a30"), (0.68, "#ffc03c"), (0.36, "#fff6c8")] {
                let s = blob(&[p(w - 110.0 * k, 0.0), p(w - 130.0 * k, h * 0.26 * k), p(w - 40.0 * k, h * 0.66 * k), p(w, h * k), p(w, h * k), p(w + 40.0 * k, h * 0.66 * k), p(w + 130.0 * k, h * 0.26 * k), p(w + 110.0 * k, 0.0)]);
                a.obj(&f.shape(&s), &Mat::new(c).round(30.0 * f.k).glow(0.6), if k == 1.0 { 4.0 } else { 0.0 });
            }
        });
    }
    s.turned([0.0, lift - 60.0, 0.0], &[(0.0, 120.0), (60.0, 150.0)], &metal(hex("#6d6a7c")))
        .turned([0.0, lift, 0.0], &[(0.0, 206.0), (120.0, 214.0), (560.0, 214.0), (800.0, 190.0), (930.0, 160.0)], &m)
        .on(Side::Skin, |a, f| {
            for r in [(96.0, "#5a586c"), (72.0, "")] {
                let s = oval(p(0.0, 330.0), r.0, r.0);
                f.obj(a, &s, &if r.1.is_empty() { pane_mat() } else { Mat::new(r.1).round(16.0).gloss(0.6) }, 4.0);
            }
            f.pen(a, &line(&[p(-330.0, 700.0), p(0.0, 700.0), p(330.0, 700.0)]), 14.0, "#8a8898");
        })
        .turned([0.0, lift + 930.0, 0.0], &[(0.0, 162.0), (130.0, 126.0), (260.0, 70.0), (350.0, 6.0)], &c)
        .cut_across(&fin(-1.0), -16.0, 16.0, &c)
        .shadow(if fire > 0.01 { 0.0 } else { 0.5 })
}
pub fn hot_air_balloon(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#e0503e")).round(500.0).rough(0.25).flow(PI / 2.0, 160.0, 16.0);
    let c = t.d("#ffd05c");
    let straw = wood(hex("#b8824c"));
    let mut s = Solid::new().block([-190.0, 0.0, -170.0], [190.0, 300.0, 170.0], &straw).on(Side::Front, weave).on(Side::Right, weave).on(Side::Left, weave);
    for (x, z) in [(-170.0, -150.0), (170.0, -150.0), (-170.0, 150.0), (170.0, 150.0)] {
        s = s.pole([x, 300.0, z], [x * 1.5, 900.0, z * 1.5], 9.0, &Mat::new("#6b4a42")).line(3.0);
    }
    s.turned([0.0, 860.0, 0.0], &[(0.0, 270.0), (260.0, 520.0), (620.0, 850.0), (1000.0, 1010.0), (1350.0, 990.0), (1650.0, 800.0), (1850.0, 500.0), (1930.0, 200.0), (1940.0, 2.0)], &m).smooth()
        .on(Side::Skin, move |a, f| {
            // stripes that run from the mouth to the top
            let r = |y: f32| f.round_at(y);
            for i in 0..6 {
                let an = i as f32 / 6.0 * 2.0 * PI;
                let (mut l, mut q) = (vec![], vec![]);
                for j in 0..=24 {
                    let y = f.high * j as f32 / 24.0;
                    l.push(p((an - 0.26) * r(y), y));
                    q.push(p((an + 0.26) * r(y), y));
                }
                l.extend(q.into_iter().rev());
                let s = f.gore(&l, an);
                a.obj(&s, &Mat::of(c).round(60.0 * f.k).rough(0.3), 4.0);
            }
        })
        .shadow(0.0)
}
fn weave(a: &mut Art, f: &Pane) {
    for j in 0..5 {
        for i in 0..9 {
            let (w, h) = (f.wide / 9.0, f.high / 5.0);
            let x = i as f32 * w + if j % 2 == 0 { 0.0 } else { w / 2.0 };
            f.pen(a, &line(&[p(x, (j as f32 + 0.3) * h), p(x + w * 0.4, (j as f32 + 0.6) * h), p(x + w * 0.8, (j as f32 + 0.35) * h)]), 7.0, "#7c5038");
        }
    }
}
