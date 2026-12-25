//! At home, at work, on the plate, in an advertisement, at a feast. Small things have their true size: enlarge them for a close-up.
use super::*;

// ---- home ----

pub fn window(t: &Prop) -> Solid {
    let frame = smoothly(t.c("#f6ecd8"));
    let sky = t.d("#8fd0e8");
    let (w, h, y) = (330.0, 760.0, 560.0);
    let curtain = Mat::new("#f0d8b8").round(20.0).rough(0.4).flow(PI / 2.0, 90.0, 8.0);
    let day = t.state;
    Solid::new()
        .block([-w, y, -20.0], [w, y + h, 0.0], &frame)
        .on(Side::Front, move |a, f| {
            let s = f.shape(&board(40.0, 40.0, f.wide - 80.0, f.high - 80.0, 0.0, 1));
            let [_, y0, _, y1] = s.bounds();
            let (up, low) = (mixc(hex("#1f2a58"), sky, day), mixc(hex("#4a4a80"), mixc(sky, hex("#fff2d0"), 0.6), day));
            a.fill(&s, |q| (mixc(up, low, clamp01((q[1] - y0) / (y1 - y0))), 1.0));
            a.clip(&s, |a| {
                if day > 0.5 {
                    for (x, y, r) in [(180.0, 250.0, 46.0), (240.0, 235.0, 60.0), (310.0, 255.0, 44.0), (470.0, 420.0, 40.0), (520.0, 415.0, 50.0)] {
                        f.tone(a, &oval(p(x, y), r, r * 0.6), "#ffffff", 0.85);
                    }
                } else {
                    for i in 0..18 {
                        f.tone(a, &oval(p(hash(i, 1, 3) * f.wide, hash(i, 2, 3) * f.high * 0.8), 3.5, 3.5), "#fff6d0", 0.9);
                    }
                }
                f.tone(a, &blob(&[p(-40.0, 640.0), p(170.0, 580.0), p(380.0, 625.0), p(700.0, 560.0), p(700.0, 800.0), p(-40.0, 800.0)]), if day > 0.5 { "#7cb46c" } else { "#2c3c58" }, 1.0);
            });
            f.obj(a, &board(f.wide / 2.0 - 16.0, 40.0, 32.0, f.high - 80.0, 0.0, 1), &frame, 3.5);
            f.obj(a, &board(40.0, f.high * 0.42, f.wide - 80.0, 28.0, 0.0, 1), &frame, 3.5);
            f.pen(a, &board(40.0, 40.0, f.wide - 80.0, f.high - 80.0, 0.0, 1), 5.0, "#3a2c40");
        })
        .block([-w - 50.0, y - 40.0, -20.0], [w + 50.0, y, 70.0], &frame)
        .cut(&blob(&[p(-w - 70.0, -y - h - 30.0), p(-w - 70.0, -y - h - 30.0), p(-w + 130.0, -y - h - 30.0), p(-w + 130.0, -y - h - 30.0), p(-w + 70.0, -y - 420.0), p(-w - 10.0, -y - 270.0), p(-w + 30.0, -y + 60.0), p(-w + 30.0, -y + 60.0), p(-w - 90.0, -y + 60.0), p(-w - 90.0, -y + 60.0)]), 6.0, 30.0, &curtain)
        .on(Side::Front, folds)
        .cut(&blob(&[p(w + 70.0, -y - h - 30.0), p(w + 70.0, -y - h - 30.0), p(w - 130.0, -y - h - 30.0), p(w - 130.0, -y - h - 30.0), p(w - 70.0, -y - 420.0), p(w + 10.0, -y - 270.0), p(w - 30.0, -y + 60.0), p(w - 30.0, -y + 60.0), p(w + 90.0, -y + 60.0), p(w + 90.0, -y + 60.0)]), 6.0, 30.0, &curtain)
        .on(Side::Front, folds)
        .pole([-w - 130.0, y + h + 34.0, 34.0], [w + 130.0, y + h + 34.0, 34.0], 13.0, &wood(hex("#8a5a44")))
        .shadow(0.0)
}
fn folds(a: &mut Art, f: &Pane) {
    for i in 1..5 {
        let x = f.wide * i as f32 / 5.0;
        f.pen(a, &line(&[p(x, 10.0), p(x + 8.0, f.high * 0.45), p(x - 4.0, f.high)]), 4.0, "#b48c74");
    }
}
pub fn door(t: &Prop) -> Solid {
    let m = upright(wood(t.c("#a8623e")));
    let frame = smoothly(t.d("#f0e4cc"));
    let (w, h) = (275.0, 1330.0);
    let (s, c) = (t.state * 1.9).sin_cos();
    let text = t.text.clone();
    let there = t.state > 0.02;
    let mut out = Solid::new()
        .block([-w - 60.0, 0.0, -30.0], [-w, h + 60.0, 10.0], &frame)
        .block([w, 0.0, -30.0], [w + 60.0, h + 60.0, 10.0], &frame)
        .block([-w, h, -30.0], [w, h + 60.0, 10.0], &frame);
    if there {
        out = out.block([-w, 0.0, -36.0], [w, h, -30.0], &Mat::new("#2a2036").round(2.0)).on(Side::Front, |a, f| {
            let s = f.shape(&board(0.0, 0.0, f.wide, f.high, 0.0, 1));
            let [_, y0, _, y1] = s.bounds();
            a.fill(&s, |q| (mixc(hex("#2a2036"), hex("#ffd890"), 0.25 + 0.6 * clamp01((q[1] - y0) / (y1 - y0))), 1.0));
        });
    }
    let leaf = move |a: &mut Art, f: &Pane, front: bool| {
        for (y, h) in [(80.0, 480.0), (640.0, 600.0)] {
            f.obj(a, &board(70.0, y, 175.0, h, 0.0, 1), &m.round(18.0), 4.0);
            f.obj(a, &board(305.0, y, 175.0, h, 0.0, 1), &m.round(18.0), 4.0);
        }
        f.obj(a, &oval(p(if front { 508.0 } else { 42.0 }, 690.0), 22.0, 22.0), &Mat::new("#f0c050").round(18.0).gloss(0.8), 4.0);
        if let (Some(t), true) = (&text, front) {
            f.obj(a, &card(150.0, 250.0, 250.0, 110.0, 12.0), &Mat::new("#f6ecd8").round(8.0), 4.0);
            let size = (210.0 / font().width(t, 100.0) * 100.0).min(80.0);
            f.words(a, font(), t, p(275.0, 305.0 + size * 0.36), size, "#4a2c38");
        }
    };
    let back = leaf.clone();
    // the hinge is on the left
    out.slat([-w, h, 0.0], [2.0 * w * c, 0.0, 2.0 * w * s], [0.0, -h, 0.0], [s * 24.0, 0.0, -c * 24.0], &m).on(Side::Front, move |a, f| leaf(a, f, true)).on(Side::Back, move |a, f| back(a, f, false))
}
pub fn picture(t: &Prop) -> Solid {
    let c = t.d("#f0a860");
    Solid::new().block([-260.0, 0.0, -14.0], [260.0, 380.0, 14.0], &wood(t.c("#8a5a3c")).round(16.0)).shadow(0.0).on(Side::Front, move |a, f| {
        let s = f.shape(&board(36.0, 36.0, f.wide - 72.0, f.high - 72.0, 0.0, 1));
        let [_, y0, _, y1] = s.bounds();
        a.fill(&s, |q| (mixc(hex("#7ec4d8"), hex("#ffe8c0"), clamp01((q[1] - y0) / (y1 - y0) * 1.5)), 1.0));
        a.clip(&s, |a| {
            f.tone(a, &oval(p(370.0, 130.0), 34.0, 34.0), "#fff4c0", 1.0);
            f.tone(a, &cut(&[p(20.0, 300.0), p(150.0, 130.0), p(250.0, 260.0), p(330.0, 180.0), p(500.0, 330.0), p(500.0, 380.0), p(20.0, 380.0)], 4.0, 2), "#7a7ca8", 1.0);
            a.tone(&f.shape(&blob(&[p(0.0, 290.0), p(180.0, 250.0), p(360.0, 290.0), p(540.0, 250.0), p(540.0, 400.0), p(0.0, 400.0)])), c, 1.0);
        });
        f.pen(a, &board(36.0, 36.0, f.wide - 72.0, f.high - 72.0, 0.0, 1), 4.0, "#3a2430");
    })
}
pub fn clock(t: &Prop) -> Solid {
    // `state` is the part of twelve hours that has passed: 0.25 is three o'clock
    let now = if t.state >= 1.0 { 0.848 } else { t.state };
    Solid::new().turned_along([0.0, 140.0, -20.0], [0.0, 0.0, 1.0], &[(0.0, 134.0), (20.0, 140.0), (40.0, 134.0)], &Mat::of(t.c("#e0503e")).round(16.0).gloss(0.6)).shadow(0.0).on(Side::Top, move |a, f| {
        let c = p(f.wide / 2.0, f.high / 2.0);
        f.obj(a, &oval(c, 112.0, 112.0), &Mat::new("#fff8ea").round(7.0), 4.0);
        let v = |u: f32, r: f32| p(c[0] + (u * 2.0 * PI).sin() * r, c[1] - (u * 2.0 * PI).cos() * r);
        for i in 0..12 {
            let u = i as f32 / 12.0;
            f.pen(a, &line(&[v(u, 98.0), v(u, if i % 3 == 0 { 78.0 } else { 88.0 })]), 6.0, "#3a3040");
        }
        f.pen(a, &line(&[c, v(now, 52.0)]), 10.0, "#2c2434");
        f.pen(a, &line(&[c, v((now * 12.0).fract(), 82.0)]), 7.0, "#2c2434");
        f.obj(a, &oval(c, 9.0, 9.0), &Mat::new("#e0503e").round(6.0), 2.0);
    })
}
pub fn fridge(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#e8f0f0")).round(24.0).rough(0.1).gloss(0.5);
    Solid::new().pillow([-200.0, 0.0, -200.0], [200.0, 1200.0, 200.0], 34.0, &m).on(Side::Front, |a, f| {
        f.pen(a, &line(&[p(0.0, 400.0), p(f.wide, 400.0)]), 9.0, "#4a5464");
        for (y, h) in [(250.0, 110.0), (450.0, 220.0)] {
            f.obj(a, &card(40.0, y, 24.0, h, 12.0), &Mat::new("#a8b0bc").round(10.0).gloss(0.8), 4.0);
        }
        for (x, y, c) in [(230.0, 520.0, "#f0b445"), (290.0, 590.0, "#e0503e"), (210.0, 640.0, "#4f8fb8")] {
            f.obj(a, &board(x, y, 60.0, 54.0, 3.0, 2), &Mat::new(c).round(4.0), 3.0);
        }
    })
}
pub fn rug(t: &Prop) -> Solid {
    let c = t.d("#f4dcb0");
    Solid::new().cut_flat(&oval(p(0.0, 0.0), 700.0, 420.0), 0.0, 6.0, &cloth(t.c("#c8584a"))).shadow(0.2).on(Side::Front, move |a, f| {
        for (k, w) in [(0.86, 26.0), (0.6, 14.0), (0.34, 20.0)] {
            let s = oval(p(700.0, 420.0), 700.0 * k, 420.0 * k);
            a.pen(&f.shape(&s), w * f.k, c);
        }
    })
}

// ---- work ----

pub fn monitor(t: &Prop) -> Solid {
    let m = smoothly(t.c("#2c2a36"));
    let (on, text) = (t.state, t.text.clone());
    Solid::new()
        .turned([0.0; 3], &[(0.0, 88.0), (8.0, 86.0), (14.0, 20.0)], &metal(hex("#a8acb8")))
        .block([-16.0, 10.0, -14.0], [16.0, 150.0, 2.0], &metal(hex("#a8acb8")))
        .block([-200.0, 90.0, 2.0], [200.0, 330.0, 22.0], &m)
        .on(Side::Front, move |a, f| {
            screen(a, f, &f.shape(&card(9.0, 9.0, f.wide - 18.0, f.high - 30.0, 3.0)), on);
            if let Some(t) = &text {
                f.words(a, font(), t, p(f.wide / 2.0, f.high * 0.54), 48.0, "#ffffff");
            }
        })
}
pub fn phone(t: &Prop) -> Solid {
    let (on, text) = (t.state, t.text.clone());
    Solid::new().pillow([-24.0, 0.0, -2.8], [24.0, 98.0, 2.8], 2.8, &smoothly(t.c("#2c2a36"))).shadow(0.3).on(Side::Front, move |a, f| {
        f.tone(a, &card(1.2, 1.2, f.wide - 2.4, f.high - 2.4, 6.0), "#14121c", 1.0);
        let s = f.shape(&card(2.6, 3.0, f.wide - 5.2, f.high - 6.0, 5.0));
        screen(a, f, &s, on);
        f.tone(a, &card(f.wide / 2.0 - 6.0, 5.0, 12.0, 3.2, 1.6), "#14121c", 1.0);
        match &text {
            Some(t) => {
                let size = (38.0 / font().width(t, 100.0) * 100.0).min(16.0);
                f.words(a, font(), t, p(f.wide / 2.0, f.high * 0.45), size, "#ffffff");
            }
            None if on > 0.5 => {
                for i in 0..12 {
                    let c = ["#ffffff", "#ffd05c", "#ff7a6a", "#7ce0b0", "#5c7cf0"][(i * 7 % 5) as usize];
                    f.tone(a, &card(6.6 + (i % 4) as f32 * 9.2, 20.0 + (i / 4) as f32 * 11.0, 7.0, 7.0, 2.0), c, 0.95);
                }
                f.tone(a, &card(5.0, f.high - 17.0, f.wide - 10.0, 11.0, 4.0), "#ffffff", 0.35);
            }
            _ => {}
        }
    })
}
pub fn book(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#3f6fa8")).round(6.0).rough(0.3);
    let paper = Mat::new("#fff6e0").round(5.0).rough(0.3);
    let (w, h) = (105.0, 150.0);
    if t.state < 0.5 {
        // it lies shut
        let text = t.text.clone();
        return Solid::new().block([-w, 0.0, -h / 2.0], [w - 10.0, 34.0, h / 2.0], &m).on(Side::Top, move |a, f| {
            f.pen(a, &board(14.0, 12.0, f.wide - 28.0, f.high - 24.0, 0.0, 1), 2.4, "#f4dc9a");
            if let Some(t) = &text {
                let size = (150.0 / font().width(t, 100.0) * 100.0).min(34.0);
                f.words(a, font(), t, p(f.wide / 2.0, f.high / 2.0 + size * 0.36), size, "#fff4dc");
            }
        }).block([-w + 5.0, 4.0, h / 2.0 - 4.0], [w - 14.0, 30.0, h / 2.0 + 0.8], &paper).line(2.0);
    }
    let page = |s: f32| blob(&[p(0.0, -14.0), p(0.0, -14.0), p(s * 45.0, -34.0), p(s * 112.0, -24.0), p(s * 112.0, -24.0), p(s * 112.0, -5.0), p(s * 112.0, -5.0), p(0.0, -5.0), p(0.0, -5.0)]);
    let mut s = Solid::new().cut(&board(-120.0, -5.0, 240.0, 5.0, 0.0, 1), -h / 2.0 - 4.0, h / 2.0 + 4.0, &m);
    s = s.cut(&page(-1.0), -h / 2.0, h / 2.0, &paper).cut(&page(1.0), -h / 2.0, h / 2.0, &paper);
    for (x, dx, dy) in [(-108.0, 100.0, 5.0), (8.0, 100.0, -5.0)] {
        s = s.sheet([x, 29.0, -h / 2.0 + 6.0], [dx, dy * 0.0, 0.0], [0.0, 0.0, h - 12.0]).on(Side::Front, |a, f| {
            for i in 0..9 {
                let l = if i % 4 == 3 { 0.5 } else { 0.84 };
                f.pen(a, &line(&[p(9.0, 14.0 + i as f32 * 14.0), p(9.0 + (f.wide - 18.0) * l, 14.0 + i as f32 * 14.0)]), 2.6, "#8a7c88");
            }
        });
    }
    s
}
pub fn paper(t: &Prop) -> Solid {
    let text = t.text.clone();
    Solid::new().cut(&board(-68.0, -192.0, 136.0, 192.0, 1.0, 2), -1.0, 1.0, &Mat::of(t.c("#fffaf0")).round(3.0).rough(0.2)).shadow(0.25).on(Side::Front, move |a, f| {
        if let Some(t) = &text {
            let size = (110.0 / font().width(t, 100.0) * 100.0).min(26.0);
            f.words(a, font(), t, p(f.wide / 2.0, 36.0), size, "#3a3040");
        } else {
            f.tone(a, &board(14.0, 18.0, 62.0, 9.0, 0.0, 1), "#4f7fb0", 1.0);
        }
        for i in 0..8 {
            let l = if i == 7 { 0.45 } else { 0.9 + 0.1 * hash(i, 1, 2) };
            f.pen(a, &line(&[p(14.0, 56.0 + i as f32 * 15.0), p(14.0 + (f.wide - 28.0) * l, 56.0 + i as f32 * 15.0)]), 2.8, "#a8a0ac");
        }
    })
}
pub fn board_(t: &Prop) -> Solid {
    let text = t.text.clone();
    let c = t.c("#2f5a4c");
    Solid::new()
        .pole([-330.0, 0.0, -60.0], [-250.0, 1050.0, -20.0], 14.0, &wood(hex("#a8703f")))
        .pole([330.0, 0.0, -60.0], [250.0, 1050.0, -20.0], 14.0, &wood(hex("#a8703f")))
        .block([-480.0, 400.0, 0.0], [480.0, 1080.0, 30.0], &wood(hex("#b87c48")))
        .on(Side::Front, move |a, f| {
            a.obj(&f.shape(&board(34.0, 34.0, f.wide - 68.0, f.high - 68.0, 0.0, 1)), &Mat::of(c).round(4.0 * f.k).rough(0.6), 3.0);
            if let Some(t) = &text {
                let lines = font().wrap(t, 110.0, f.wide - 140.0);
                let n = lines.lines().count() as f32;
                f.words(a, font(), &lines, p(f.wide / 2.0, f.high / 2.0 + 40.0 - (n - 1.0) * 66.0), 110.0, if crate::look::grey(c) > 0.55 { "#34384c" } else { "#f6f0e0" });
            }
        })
}
pub fn light_bulb(t: &Prop) -> Solid {
    let on = t.state;
    let glass = Mat::of(mixc(hex("#d4e4ea"), t.c("#ffdf6c"), on)).round(34.0).rough(0.1).gloss(1.0).glow(0.55 * on);
    Solid::new()
        .turned([0.0; 3], &[(0.0, 6.0), (6.0, 14.0), (10.0, 17.0), (40.0, 17.0)], &metal(hex("#a8acb8")))
        .on(Side::Skin, |a, f| {
            for i in 0..4 {
                f.pen(a, &line(&[p(-40.0, 5.0 + i as f32 * 8.0), p(0.0, 8.0 + i as f32 * 8.0), p(40.0, 5.0 + i as f32 * 8.0)]), 2.4, "#5a5c6c");
            }
        })
        .turned([0.0, 40.0, 0.0], &[(0.0, 18.0), (18.0, 24.0), (38.0, 38.0), (56.0, 43.0), (74.0, 40.0), (90.0, 27.0), (98.0, 9.0), (99.0, 1.0)], &glass).smooth()
        .on(Side::Skin, move |a, f| {
            let c = f.go(p(f.eye_x(), 46.0));
            if on > 0.01 {
                a.glow(c, 150.0 * f.k, [1.0, 0.85, 0.45], 0.5 * on);
            }
            let v = |x: f32, y: f32| p(c[0] + x * f.k, c[1] + y * f.k);
            a.pen(&line(&[v(-9.0, 48.0), v(-12.0, 8.0), v(-6.0, -4.0), v(0.0, 8.0), v(6.0, -4.0), v(12.0, 8.0), v(9.0, 48.0)]), 2.6 * f.k, mixc(hex("#6a5a5c"), hex("#ff9a2c"), on));
        })
        .shadow(0.35)
}
pub fn camera(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#3a3846")).round(9.0).rough(0.4);
    Solid::new()
        .pillow([-46.0, 0.0, -18.0], [46.0, 58.0, 18.0], 7.0, &m)
        .on(Side::Front, |a, f| f.tone(a, &board(0.0, 13.0, f.wide, 5.0, 0.0, 1), "#c8503e", 1.0))
        .cut(&cut(&[p(-19.0, -56.0), p(-13.0, -73.0), p(13.0, -73.0), p(19.0, -56.0)], 0.0, 1), -14.0, 14.0, &m)
        .turned([-33.0, 57.0, 0.0], &[(0.0, 9.0), (6.0, 9.0)], &metal(hex("#c8503e")))
        .turned_along([0.0, 28.0, 18.0], [0.0, 0.0, 1.0], &[(0.0, 25.0), (10.0, 25.0), (11.0, 22.0), (30.0, 23.0)], &m.gloss(0.5))
        .on(Side::Top, |a, f| {
            let c = p(f.wide / 2.0, f.high / 2.0);
            f.obj(a, &oval(c, 18.0, 18.0), &Mat::new("#4a7ca8").round(16.0).gloss(1.2), 2.4);
            f.tone(a, &oval(p(c[0] - 6.0, c[1] - 7.0), 4.4, 3.4), "#ffffff", 0.9);
        })
}
pub fn microphone(t: &Prop) -> Solid {
    let m = metal(t.c("#4a4858"));
    Solid::new()
        .turned([0.0; 3], &[(0.0, 58.0), (8.0, 56.0), (14.0, 14.0)], &m)
        .pole([0.0, 12.0, 0.0], [0.0, 130.0, 0.0], 5.0, &metal(hex("#a8acb8")))
        .turned([0.0, 124.0, 0.0], &[(0.0, 16.0), (8.0, 26.0), (46.0, 31.0), (50.0, 33.0), (56.0, 33.0)], &m)
        .turned([0.0, 180.0, 0.0], &[(0.0, 32.0), (30.0, 33.0), (48.0, 25.0), (58.0, 9.0), (59.0, 1.0)], &Mat::new("#b8bcc8").round(26.0).gloss(0.7)).smooth()
        .on(Side::Skin, |a, f| {
            let x = f.eye_x();
            for i in -6..=6 {
                let d = i as f32 * 7.5;
                f.pen(a, &line(&[p(x + d - 22.0, 0.0), p(x + d + 22.0, f.high)]), 1.6, "#5a5c6c");
                f.pen(a, &line(&[p(x + d + 22.0, 0.0), p(x + d - 22.0, f.high)]), 1.6, "#5a5c6c");
            }
        })
}
pub fn headphones(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#e0503e")).round(9.0).rough(0.15).gloss(0.6);
    let soft = Mat::new("#34323e").round(9.0).rough(0.4);
    let band = tube(&line(&(0..=12).map(|i| PI - i as f32 / 12.0 * PI).map(|a| p(a.cos() * 60.0, -52.0 - a.sin() * 78.0)).collect::<Vec<_>>()), |u| 8.0 + 7.0 * (u * PI).sin());
    let mut s = Solid::new().cut(&band, -9.0, 9.0, &m);
    for k in [-1.0, 1.0] {
        s = s.turned_along([k * 40.0, 40.0, 0.0], [k, 0.0, 0.0], &[(0.0, 26.0), (6.0, 32.0), (15.0, 32.0)], &soft).turned_along([k * 55.0, 40.0, 0.0], [k, 0.0, 0.0], &[(0.0, 31.0), (10.0, 29.0), (16.0, 20.0)], &m);
    }
    s.shadow(0.3)
}

// ---- food ----

pub fn glass(t: &Prop) -> Solid {
    let drink = t.c("#f29a3c");
    let level = 8.0 + 62.0 * t.state;
    let clear = Mat::new("#cfe4ea").lit("#ffffff").shade("#8fb0c0", "#6488a0").round(16.0).rough(0.05).gloss(0.9);
    let full = Mat::of(mixc(drink, hex("#ffffff"), 0.1)).round(20.0).rough(0.05).gloss(0.9);
    let r = |h: f32| lerp(21.0, 27.0, h / 88.0);
    Solid::new()
        .turned([0.0; 3], &[(0.0, r(0.0)), (level, r(level))], &if t.state > 0.02 { full } else { clear })
        .turned([0.0, level, 0.0], &[(0.0, r(level)), (88.0 - level, r(88.0))], &clear)
        .open(&Mat::new("#e4f2f4"), 0.5, (t.state > 0.02).then_some(&full))
        .pole([4.0, level - 2.0, 0.0], [26.0, 132.0, -4.0], 3.0, &Mat::of(t.d("#e0503e")).round(3.0))
}
pub fn bottle(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#3f8a5c")).round(20.0).rough(0.08).gloss(1.1);
    let label = t.d("#fff2d8");
    let text = t.text.clone().unwrap_or("fresh".into());
    Solid::new()
        .turned([0.0; 3], &[(0.0, 22.0), (4.0, 25.0), (104.0, 25.0), (128.0, 18.0), (146.0, 10.0), (172.0, 9.0)], &m)
        .on(Side::Skin, move |a, f| {
            let x = f.eye_x();
            a.obj(&f.shape(&board(x - 60.0, 84.0, 120.0, 58.0, 0.0, 1)), &Mat::of(label).round(3.0 * f.k), 2.5);
            let size = (34.0 / font().width(&text, 100.0) * 100.0).min(18.0);
            f.words(a, font(), &text, p(x, 113.0 + size * 0.36), size, "#c8503e");
        })
        .turned([0.0, 172.0, 0.0], &[(0.0, 11.0), (12.0, 11.0)], &Mat::of(t.d("#e0503e")).round(6.0))
}
pub fn coffee(t: &Prop) -> Solid {
    let sleeve = t.c("#c08a58");
    let text = t.text.clone();
    let r = |h: f32| lerp(20.0, 28.0, h / 92.0);
    Solid::new()
        .turned([0.0; 3], &[(0.0, r(0.0)), (92.0, r(92.0))], &Mat::new("#fffaf0").round(22.0).rough(0.1))
        .turned([0.0, 28.0, 0.0], &[(0.0, r(28.0) + 1.4), (38.0, r(66.0) + 1.4)], &Mat::of(sleeve).round(24.0).rough(0.5))
        .on(Side::Skin, move |a, f| match &text {
            Some(t) => {
                let size = (38.0 / font().width(t, 100.0) * 100.0).min(16.0);
                f.words(a, font(), t, p(f.eye_x(), 19.0 + size * 0.36), size, "#4a2c24");
            }
            None => {
                let x = f.eye_x();
                f.obj(a, &oval(p(x, 19.0), 8.5, 11.5), &Mat::new("#6b3f2c").round(7.0), 2.0);
                f.pen(a, &line(&[p(x + 2.0, 9.0), p(x - 2.5, 16.0), p(x + 2.5, 22.0), p(x - 2.0, 29.0)]), 1.8, "#d8a878");
            }
        })
        .turned([0.0, 92.0, 0.0], &[(0.0, 30.5), (6.0, 30.5), (7.0, 27.0), (15.0, 25.0)], &Mat::of(t.d("#4a3a3c")).round(6.0).gloss(0.4))
}
pub fn bowl(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#4f8fb8")).round(34.0).rough(0.12).gloss(0.8);
    let soup = Mat::of(t.d("#e8803c")).round(4.0);
    Solid::new().turned([0.0; 3], &[(0.0, 24.0), (6.0, 24.0), (14.0, 40.0), (32.0, 54.0), (50.0, 60.0)], &m).on(Side::Skin, |a, f| {
        f.pen(a, &line(&[p(f.eye_x() - 200.0, 9.0), p(f.eye_x(), 9.0), p(f.eye_x() + 200.0, 9.0)]), 3.0, "#ffffff");
    }).open(&Mat::new("#f4ece0"), 14.0 + 28.0 * t.state, (t.state > 0.02).then_some(&soup))
}
pub fn apple(t: &Prop) -> Solid {
    let c = t.c("#d8402f");
    Solid::new().card([0.0, 33.0, 0.0], 74.0, 82.0).on(Side::Front, move |a, f| {
        let m = Mat::of(c).round(24.0 * f.k).rough(0.25).gloss(0.9).flow(PI / 2.0, 30.0 * f.k, 5.0 * f.k);
        let v = |x: f32, y: f32| p(37.0 + x, 78.0 + y);
        let s = f.shape(&blob(&[v(0.0, -50.0), v(-16.0, -56.0), v(-33.0, -42.0), v(-31.0, -16.0), v(-15.0, 1.0), v(0.0, -3.0), v(15.0, 1.0), v(31.0, -16.0), v(33.0, -42.0), v(16.0, -56.0)]));
        a.obj(&s, &m, 5.0);
        a.obj(&f.shape(&tube(&line(&[v(0.0, -48.0), v(1.0, -60.0), v(6.0, -70.0)]), |_| 3.6)), &Mat::new("#6b4a34").round(2.0), 3.0);
        a.obj(&f.shape(&blob(&[v(3.0, -60.0), v(3.0, -60.0), v(14.0, -74.0), v(31.0, -72.0), v(31.0, -72.0), v(20.0, -59.0)])), &Mat::new("#6fae4c").round(6.0 * f.k), 3.5);
        a.pen(&f.shape(&line(&[v(-9.0, -51.0), v(0.0, -46.0), v(9.0, -51.0)])), 3.0, m.deep);
    }).turned([0.0; 3], &[(0.0, 14.0), (1.0, 14.0)], &Mat::of(c)).line(0.0)
}
pub fn pizza(t: &Prop) -> Solid {
    let k = t.seed;
    let red = t.c("#c8402c");
    // `state` is how much of it is left
    let left = t.state;
    let slice = move |r: f32| -> Shape {
        let n = 40;
        if left > 0.99 {
            return oval(p(0.0, 0.0), r, r);
        }
        let from = 0.35;
        let to = from + (1.0 - left).max(0.02) * 2.0 * PI;
        let mut pts = vec![p(0.0, 0.0)];
        pts.extend((0..=n).map(|i| to + (from + 2.0 * PI - to) * i as f32 / n as f32).map(|a| p(a.cos() * r, a.sin() * r)));
        Shape { pts, closed: true }
    };
    Solid::new()
        .cut_flat(&slice(105.0), 0.0, 11.0, &Mat::new("#e0a45c").round(12.0).rough(0.5))
        .on(Side::Front, move |a, f| {
            let [x0, y0, ..] = slice(105.0).bounds();
            let v = |x: f32, y: f32| p(x - x0, y - y0);
            f.obj(a, &slice(92.0).mv(-x0, -y0), &Mat::new("#f4c04c").round(7.0).rough(0.6).flow(0.6, 26.0, 7.0), 2.0);
            for i in 0..70 {
                let (an, r) = (hash(i, 1, k) * 2.0 * PI, hash(i, 2, k).sqrt() * 86.0);
                f.tone(a, &oval(v(an.cos() * r, an.sin() * r), 5.0, 3.0), if i % 2 == 0 { "#fbe08c" } else { "#dc8a34" }, 0.7);
            }
            for i in 0..11 {
                let (an, r) = (i as f32 * 2.4, ((i as f32 + 0.6) / 11.0).sqrt() * 74.0);
                let q = v(an.cos() * r, an.sin() * r);
                f.obj(a, &oval(q, 13.5, 13.5), &Mat::of(red).round(3.0).rough(0.4), 2.4);
                f.tone(a, &oval(p(q[0] - 3.0, q[1] - 3.0), 3.0, 3.0), "#f08a6c", 0.8);
            }
            for i in 0..12 {
                let (an, r) = (i as f32 * 2.4 + 1.1, ((i as f32 + 0.5) / 12.0).sqrt() * 82.0);
                let q = v(an.cos() * r, an.sin() * r);
                let b = blob(&[p(-8.0, 0.0), p(-8.0, 0.0), p(0.0, -4.6), p(8.0, 0.0), p(8.0, 0.0), p(0.0, 4.6)]).aff(Aff::at(q, an * 1.7, 1.0, 1.0));
                f.obj(a, &b, &Mat::new("#4f9a44").round(3.0), 1.8);
            }
        })
        .shadow(0.4)
}
pub fn burger(t: &Prop) -> Solid {
    let bun = Mat::of(t.c("#dc9444")).round(26.0).rough(0.3).gloss(0.4);
    let wave = |n: i32, r: f32, d: f32| Shape { pts: (0..n * 6).map(|i| i as f32 / (n * 6) as f32 * 2.0 * PI).map(|a| p(a.cos() * (r + d * (a * n as f32).sin()), a.sin() * (r + d * (a * n as f32).sin()))).collect(), closed: true };
    Solid::new()
        .turned([0.0; 3], &[(0.0, 46.0), (4.0, 52.0), (16.0, 53.0), (20.0, 50.0)], &bun).smooth()
        .turned([0.0, 20.0, 0.0], &[(0.0, 54.0), (4.0, 57.0), (13.0, 57.0), (17.0, 53.0)], &Mat::new("#7c4630").round(12.0).rough(0.9)).smooth()
        .cut_flat(&cut(&[p(-54.0, -54.0), p(54.0, -54.0), p(54.0, 54.0), p(-54.0, 54.0)], 0.0, 1).aff(Aff::at(p(0.0, 0.0), 0.7, 0.82, 0.82)), 37.0, 40.0, &Mat::new("#f8bc3c").round(3.0))
        .turned([0.0, 40.0, 0.0], &[(0.0, 50.0), (7.0, 50.0)], &Mat::of(t.d("#dc4a38")).round(6.0).gloss(0.5))
        .cut_flat(&wave(13, 57.0, 3.6), 47.0, 51.0, &Mat::new("#7cb84c").round(4.0))
        .turned([0.0, 51.0, 0.0], &[(0.0, 53.0), (5.0, 56.0), (18.0, 53.0), (32.0, 41.0), (41.0, 22.0), (44.0, 1.0)], &bun).smooth()
        .on(Side::Skin, |a, f| {
            for i in 0..26 {
                let q = p((i as f32 * 0.618).fract() * f.wide - f.wide / 2.0, 3.0 + 22.0 * hash(i, 2, 3));
                f.tone(a, &oval(q, 2.6, 1.7), "#fff2cc", 1.0);
            }
        })
}
pub fn cake(t: &Prop) -> Solid {
    let cream = Mat::of(t.c("#fff0e4")).round(14.0).rough(0.2);
    let base = Mat::of(t.d("#f08aa0")).round(20.0).rough(0.3);
    let plate = Mat::new("#e4ecf0").round(6.0).gloss(0.6);
    let lit = t.state;
    let drip = move |a: &mut Art, f: &Pane| {
        let n = 16;
        let r = f.round_at(f.high);
        for i in 0..n {
            let an = i as f32 / n as f32 * 2.0 * PI;
            let l = 16.0 + 20.0 * hash(i, 1, 5);
            let w = PI * r / n as f32;
            f.obj(a, &blob(&[p(an * r - w * 1.1, -8.0), p(an * r - w * 1.1, -8.0), p(an * r - w * 0.7, l * 0.6), p(an * r, l), p(an * r + w * 0.7, l * 0.6), p(an * r + w * 1.1, -8.0), p(an * r + w * 1.1, -8.0)]), &cream, 2.6);
        }
    };
    let mut s = Solid::new()
        .turned([0.0; 3], &[(0.0, 60.0), (5.0, 122.0), (8.0, 122.0)], &plate)
        .turned([0.0, 8.0, 0.0], &[(0.0, 100.0), (62.0, 100.0)], &base)
        .on(Side::Skin, drip)
        .on(Side::Top, move |a, f| f.obj(a, &oval(p(f.wide / 2.0, f.high / 2.0), 98.0, 98.0), &cream, 2.0))
        .turned([0.0, 70.0, 0.0], &[(0.0, 66.0), (50.0, 66.0)], &base)
        .on(Side::Skin, drip)
        .on(Side::Top, move |a, f| f.obj(a, &oval(p(f.wide / 2.0, f.high / 2.0), 64.0, 64.0), &cream, 2.0));
    for i in 0..5 {
        let an = i as f32 / 5.0 * 2.0 * PI + 0.5;
        s = candle_on(s, [an.cos() * 42.0, 120.0, an.sin() * 42.0], 4.4, 40.0, ["#f0b445", "#5fa8d8", "#7cc46c"][i % 3], lit);
    }
    s
}
fn candle_on(s: Solid, at: [f32; 3], r: f32, high: f32, c: &str, lit: f32) -> Solid {
    let s = s.pole(at, [at[0], at[1] + high, at[2]], r, &Mat::new(c).round(r).rough(0.2));
    if lit < 0.02 {
        return s;
    }
    s.card([at[0], at[1] + high + r * 3.2, at[2]], r * 5.0, r * 7.0).on(Side::Front, move |a, f| {
        let (w, h) = (f.wide / 2.0, f.high);
        a.glow(f.go(p(w, h * 0.5)), 12.0 * r * f.k, [1.0, 0.7, 0.3], 0.4 * lit);
        f.pen(a, &line(&[p(w, h), p(w, h * 0.72)]), r * 0.4, "#3a2c34");
        for (k, c) in [(1.0, "#ff9a34"), (0.55, "#fff0a8")] {
            let v = |x: f32, y: f32| p(w + x * w * k * lit, h * 0.9 - y * h * 0.85 * k * lit);
            a.obj(&f.shape(&blob(&[v(0.0, 0.0), v(0.55, 0.25), v(0.3, 0.62), v(0.0, 1.0), v(0.0, 1.0), v(-0.3, 0.62), v(-0.55, 0.25)])), &Mat::new(c).round(r * f.k).glow(0.8), if k == 1.0 { 2.0 } else { 0.0 });
        }
    })
}
pub fn ice_cream(t: &Prop) -> Solid {
    let cone = Mat::new("#e0a458").round(22.0).rough(0.3);
    let ball = |c: C| Mat::of(c).round(26.0).rough(0.5).gloss(0.3);
    Solid::new()
        .turned([0.0; 3], &[(0.0, 2.0), (92.0, 27.0), (98.0, 29.0)], &cone)
        .on(Side::Skin, |a, f| {
            let x = f.eye_x();
            for i in -5..=5 {
                let d = i as f32 * 11.0;
                f.pen(a, &line(&[p(x + d - 26.0, 0.0), p(x + d + 26.0, 92.0)]), 1.8, "#9c6430");
                f.pen(a, &line(&[p(x + d + 26.0, 0.0), p(x + d - 26.0, 92.0)]), 1.8, "#9c6430");
            }
        })
        .ball([0.0, 116.0, 0.0], 32.0, &ball(t.c("#f7a8bc")))
        .ball([2.0, 158.0, 0.0], 27.0, &ball(t.d("#fff2d4")))
        .ball([0.0, 190.0, 4.0], 9.0, &Mat::new("#d8303c").round(8.0).gloss(0.9))
}
pub fn donut(t: &Prop) -> Solid {
    let ice = t.c("#f28ab0");
    Solid::new().turned([0.0; 3], &[(0.0, 40.0), (8.0, 54.0), (20.0, 57.0), (32.0, 50.0), (38.0, 36.0), (38.6, 1.0)], &Mat::new("#dc9a50").round(20.0).rough(0.3)).smooth().on(Side::Skin, move |a, f| {
        // the icing hangs over the edge
        let n = 90;
        let mut pts = vec![];
        for i in 0..n {
            let an = i as f32 / n as f32 * 2.0 * PI;
            let y = 17.0 + 4.5 * (an * 7.0).sin() + 2.0 * (an * 3.0 + 1.0).sin();
            pts.push(f.go(p(an * f.round_at(y), y)));
        }
        let mut all = pts.clone();
        all.extend((0..n).map(|i| i as f32 / n as f32 * 2.0 * PI).map(|an| f.go(p(an * f.round_at(0.0), 0.0))));
        a.obj(&hull(all), &Mat::of(ice).round(13.0 * f.k).rough(0.15).gloss(0.6), 3.0);
        let c = f.go(p(0.0, 0.0));
        let b = f.go(p(PI * f.round_at(0.0), 0.0));
        let m = mix2(c, b, 0.5);
        let tilt = (c[1] - b[1]).abs().max(2.0) / (72.0 * f.k);
        for i in 0..34 {
            let (an, r) = (i as f32 * 2.4, 24.0 + 25.0 * hash(i, 1, 2));
            let q = p(m[0] + an.cos() * r * f.k, m[1] + an.sin() * r * tilt * f.k + 3.0 * f.k * (r / 30.0));
            let (s, k) = (hash(i, 2, 2) * 6.0).sin_cos();
            let c = ["#ffffff", "#ffe05c", "#6cc4f0", "#8ce08c", "#fff0c0"][i as usize % 5];
            a.pen(&line(&[p(q[0] - k * 2.8 * f.k, q[1] - s * 1.6 * f.k), p(q[0] + k * 2.8 * f.k, q[1] + s * 1.6 * f.k)]), 2.4 * f.k, hex(c));
        }
        let hole = oval(p(m[0], m[1] + 2.0 * f.k), 15.0 * f.k, 15.0 * tilt.max(0.12) * f.k);
        a.obj(&hole, &Mat::new("#8a5430").round(4.0 * f.k), 3.0);
    })
}

// ---- signs ----

pub fn coin(t: &Prop) -> Solid {
    let gold = Mat::of(t.c("#f4b83c")).round(9.0).rough(0.12).gloss(0.9);
    let text = t.text.clone().unwrap_or("$".into());
    let face = move |a: &mut Art, f: &Pane| {
        let c = p(f.wide / 2.0, f.high / 2.0);
        f.obj(a, &oval(c, 78.0, 78.0), &toned(&gold, -0.15).round(6.0), 3.0);
        let size = (96.0 / font().width(&text, 100.0) * 100.0).min(112.0);
        f.words(a, font(), &text, p(c[0] + 2.5, c[1] + size * 0.36 + 3.0), size, "#9c5a1c");
        f.words(a, font(), &text, p(c[0], c[1] + size * 0.36), size, "#fff0b0");
    };
    let back = face.clone();
    Solid::new().turned_along([0.0, 100.0, -11.0], [0.0, 0.0, 1.0], &[(0.0, 98.0), (22.0, 98.0)], &gold).on(Side::Top, face).on(Side::Bottom, back).shadow(0.3)
}
pub fn money(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#7cb07c")).round(4.0).rough(0.3);
    let text = t.text.clone().unwrap_or("$".into());
    let mut s = Solid::new();
    for i in 0..3 {
        let (y, x) = (i as f32 * 30.0, 12.0 * (t.h(i, 1) - 0.5));
        let text = text.clone();
        s = s
            .block([-150.0 + x, y, -66.0], [150.0 + x, y + 29.0, 66.0], &m)
            .on(Side::Front, |a, f| {
                for j in 1..5 {
                    f.pen(a, &line(&[p(0.0, j as f32 * 5.8), p(f.wide, j as f32 * 5.8)]), 1.2, "#3f6a50");
                }
            })
            .on(Side::Top, move |a, f| {
                f.pen(a, &board(12.0, 10.0, f.wide - 24.0, f.high - 20.0, 0.0, 1), 2.6, "#3f6a50");
                f.obj(a, &oval(p(f.wide / 2.0, f.high / 2.0), 44.0, 44.0), &Mat::new("#d4e8c4").round(4.0), 2.4);
                f.words(a, font(), &text, p(f.wide / 2.0, f.high / 2.0 + 24.0), 68.0, "#3f6a50");
            })
            .block([-22.0 + x, y - 0.2, -67.2], [22.0 + x, y + 29.8, 67.2], &Mat::of(t.d("#f4e2b0")).round(3.0))
            .line(3.0);
        if i == 2 {
            break;
        }
    }
    s
}
pub fn gift(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#e0503e")).round(8.0).rough(0.3);
    let r = Mat::of(t.d("#ffd05c")).round(10.0).rough(0.25).gloss(0.4);
    let up = 90.0 * (1.0 - t.state);
    let band = move |a: &mut Art, f: &Pane| f.obj(a, &board(f.wide / 2.0 - 20.0, -5.0, 40.0, f.high + 10.0, 0.0, 1), &r, 3.0);
    let both = move |a: &mut Art, f: &Pane| {
        f.obj(a, &board(-5.0, f.high / 2.0 - 20.0, f.wide + 10.0, 40.0, 0.0, 1), &r, 3.0);
        band(a, f);
    };
    let bow = |s: f32| blob(&[p(0.0, -240.0 - up), p(0.0, -240.0 - up), p(s * 50.0, -308.0 - up), p(s * 108.0, -318.0 - up), p(s * 112.0, -262.0 - up), p(s * 60.0, -238.0 - up)]);
    let mut s = Solid::new().block([-120.0, 0.0, -120.0], [120.0, 180.0, 120.0], &m).on(Side::Front, band).on(Side::Right, band).on(Side::Left, band).on(Side::Back, band);
    if up > 1.0 {
        s = s.card([0.0, 260.0, 0.0], 420.0, 420.0).on(Side::Front, |a, f| a.glow(f.go(p(210.0, 210.0)), 230.0 * f.k, [1.0, 0.85, 0.45], 0.8));
    }
    s.block([-134.0, 180.0 + up, -134.0], [134.0, 232.0 + up, 134.0], &toned(&m, 0.15)).on(Side::Front, band).on(Side::Right, band).on(Side::Left, band).on(Side::Back, band).on(Side::Top, both).cut(&bow(-1.0), -16.0, 16.0, &r).cut(&bow(1.0), -16.0, 16.0, &r).egg([0.0, 248.0 + up, 6.0], [20.0, 18.0, 20.0], &r)
}
pub fn heart(t: &Prop) -> Solid {
    let s = blob(&[p(0.0, -150.0), p(0.0, -150.0), p(-34.0, -190.0), p(-82.0, -186.0), p(-106.0, -142.0), p(-92.0, -86.0), p(-48.0, -38.0), p(0.0, 0.0), p(0.0, 0.0), p(48.0, -38.0), p(92.0, -86.0), p(106.0, -142.0), p(82.0, -186.0), p(34.0, -190.0)]);
    Solid::new().cut(&s, -26.0, 26.0, &Mat::of(t.c("#e8384c")).round(44.0).rough(0.15).gloss(1.0)).shadow(0.3)
}
pub fn star(t: &Prop) -> Solid {
    let pts: Vec<P> = (0..10).map(|i| (i as f32 * PI / 5.0 - PI / 2.0, if i % 2 == 0 { 116.0 } else { 56.0 })).map(|(a, r)| p(a.cos() * r, a.sin() * r - 96.0)).collect();
    // round points
    let soft: Vec<P> = (0..10).flat_map(|i| [mix2(pts[(i + 9) % 10], pts[i], 0.82), mix2(pts[i], pts[(i + 1) % 10], 0.18)]).collect();
    Solid::new().cut(&blob(&soft), -24.0, 24.0, &Mat::of(t.c("#ffc93c")).round(34.0).rough(0.15).gloss(0.9)).shadow(0.3)
}
pub fn trophy(t: &Prop) -> Solid {
    let gold = Mat::of(t.c("#f4b83c")).round(40.0).rough(0.12).gloss(1.1);
    let dark = smoothly(hex("#4a3440"));
    let text = t.text.clone().unwrap_or("1".into());
    let ear = |s: f32| tube(&line(&[p(s * 74.0, -330.0), p(s * 140.0, -326.0), p(s * 142.0, -250.0), p(s * 62.0, -208.0)]), |_| 17.0);
    Solid::new()
        .block([-70.0, 0.0, -70.0], [70.0, 62.0, 70.0], &dark)
        .on(Side::Front, |a, f| f.obj(a, &card(26.0, 16.0, 88.0, 30.0, 4.0), &Mat::new("#f4c95c").round(4.0), 2.4))
        .cut(&ear(-1.0), -9.0, 9.0, &gold.round(9.0))
        .cut(&ear(1.0), -9.0, 9.0, &gold.round(9.0))
        .turned([0.0, 62.0, 0.0], &[(0.0, 50.0), (12.0, 46.0), (26.0, 16.0), (70.0, 14.0), (90.0, 24.0), (118.0, 56.0), (170.0, 82.0), (280.0, 92.0), (290.0, 97.0)], &gold)
        .on(Side::Skin, move |a, f| {
            let x = f.eye_x();
            f.words(a, font(), &text, p(x, 128.0), 92.0, "#a8641c");
        })
        .open(&toned(&gold, -0.2), 0.0, None)
}
pub fn key(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#f0b445")).round(8.0).rough(0.12).gloss(0.9);
    let ring = blob(&(0..16).map(|i| i as f32 / 16.0 * 2.0 * PI).map(|a| p(-92.0 + a.cos() * 50.0, -50.0 + a.sin() * 50.0)).collect::<Vec<_>>());
    let bit = cut(&[p(-46.0, -62.0), p(136.0, -62.0), p(146.0, -50.0), p(136.0, -38.0), p(122.0, -38.0), p(122.0, -8.0), p(100.0, -8.0), p(100.0, -26.0), p(86.0, -26.0), p(86.0, -4.0), p(62.0, -4.0), p(62.0, -38.0), p(-46.0, -38.0)], 0.0, 1);
    Solid::new().cut(&bit, -8.0, 8.0, &m).cut(&ring, -11.0, 11.0, &m).shadow(0.25).on(Side::Front, |a, f| {
        f.obj(a, &oval(p(f.wide / 2.0, f.high / 2.0), 24.0, 24.0), &Mat::new("#5a3c34").round(4.0), 3.0);
    })
}
pub fn lock(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#f0b445")).round(18.0).rough(0.15).gloss(0.8);
    let up = 46.0 * (1.0 - t.state);
    let bow: Vec<P> = [p(-52.0, -110.0 - up), p(-52.0, -190.0 - up), p(-34.0, -232.0 - up), p(0.0, -246.0 - up), p(34.0, -232.0 - up), p(52.0, -190.0 - up), p(52.0, -110.0 - up * 2.2)].to_vec();
    Solid::new().cut(&tube(&line(&bow), |_| 24.0), -12.0, 12.0, &metal(hex("#b0b4c0"))).pillow([-90.0, 0.0, -34.0], [90.0, 140.0, 34.0], 18.0, &m).on(Side::Front, |a, f| {
        let c = p(f.wide / 2.0, 62.0);
        f.tone(a, &oval(c, 17.0, 17.0), "#4a2c34", 1.0);
        f.tone(a, &cut(&[p(c[0] - 8.0, c[1]), p(c[0] + 8.0, c[1]), p(c[0] + 14.0, c[1] + 44.0), p(c[0] - 14.0, c[1] + 44.0)], 0.0, 1), "#4a2c34", 1.0);
    })
}
pub fn cart(t: &Prop) -> Solid {
    let m = metal(t.c("#8a90a0"));
    let red = Mat::of(t.d("#e0503e")).round(9.0);
    let mut s = Solid::new();
    for (x, z) in [(-170.0, -120.0), (150.0, -120.0), (-170.0, 120.0), (150.0, 120.0)] {
        s = s.turned_along([x, 34.0, z - 10.0], [0.0, 0.0, 1.0], &[(0.0, 34.0), (20.0, 34.0)], &Mat::new("#34323e").round(9.0));
    }
    for z in [-130.0, 130.0] {
        s = s.pole([-190.0, 80.0, z], [180.0, 80.0, z], 9.0, &m).pole([-180.0, 80.0, z], [-240.0, 330.0, z], 9.0, &m);
    }
    let net = |a: &mut Art, f: &Pane| {
        for i in 0..=8 {
            let x = f.wide * i as f32 / 8.0;
            f.pen(a, &line(&[p(x, 0.0), p(lerp(f.wide * 0.09, f.wide * 0.96, i as f32 / 8.0), f.high)]), 6.0, "#6a7084");
        }
        for i in 0..=4 {
            let y = f.high * i as f32 / 4.0;
            f.pen(a, &line(&[p(f.wide * 0.09 * i as f32 / 4.0, y), p(f.wide * (1.0 - 0.04 * i as f32 / 4.0), y)]), if i % 4 == 0 { 13.0 } else { 6.0 }, "#6a7084");
        }
    };
    s = s.sheet([-300.0, 580.0, -165.0], [640.0, 0.0, 0.0], [0.0, -290.0, 0.0]).on(Side::Front, net);
    let goods = [(-180.0, 210.0, "#e8a83c"), (-20.0, 280.0, "#5f9fc8"), (140.0, 190.0, "#7cb46c")];
    if t.state > 0.1 {
        for (x, h, c) in goods {
            s = s.block([x - 62.0, 300.0, -70.0], [x + 62.0, 330.0 + h * 1.3 * t.state, 60.0], &Mat::new(c).round(8.0).rough(0.3));
        }
    }
    s.sheet([-300.0, 580.0, 165.0], [640.0, 0.0, 0.0], [0.0, -290.0, 0.0]).on(Side::Front, net).pole([-318.0, 660.0, -170.0], [-318.0, 660.0, 170.0], 17.0, &red).pole([-300.0, 580.0, 165.0], [-318.0, 660.0, 165.0], 9.0, &m).pole([-300.0, 580.0, -165.0], [-318.0, 660.0, -165.0], 9.0, &m)
}
pub fn bag(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#e8604a")).round(6.0).rough(0.3);
    let text = t.text.clone().unwrap_or("SALE".into());
    let handle = |z: f32| tube(&line(&[p(-52.0, -250.0), p(-46.0, -330.0), p(0.0, -356.0), p(46.0, -330.0), p(52.0, -250.0)]), |_| 9.0).mv(z * 0.0, 0.0);
    Solid::new().cut(&handle(0.0), -48.0, -42.0, &m).block([-120.0, 0.0, -50.0], [120.0, 270.0, 50.0], &m).on(Side::Front, move |a, f| {
        let size = (180.0 / font().width(&text, 100.0) * 100.0).min(84.0);
        f.words(a, font(), &text, p(f.wide / 2.0, f.high * 0.55 + size * 0.36), size, "#fff4dc");
    }).on(Side::Right, |a, f| f.pen(a, &line(&[p(f.wide / 2.0, 0.0), p(f.wide / 2.0, f.high * 0.7)]), 3.0, "#5c1c28")).cut(&handle(1.0), 50.0, 56.0, &m)
}
pub fn magnifier(t: &Prop) -> Solid {
    let m = metal(t.c("#4a4858"));
    Solid::new().pole([44.0, 88.0, 0.0], [116.0, 12.0, 0.0], 14.0, &wood(t.d("#b8663c"))).turned_along([0.0, 150.0, -9.0], [0.0, 0.0, 1.0], &[(0.0, 82.0), (18.0, 82.0)], &m).shadow(0.25).on(Side::Top, |a, f| {
        let c = p(f.wide / 2.0, f.high / 2.0);
        f.obj(a, &oval(c, 66.0, 66.0), &Mat::new("#a8dcec").lit("#f0fcff").round(20.0).rough(0.05).gloss(0.9), 4.0);
        f.pen(a, &arc(c, 48.0, 48.0, 3.5, 4.6), 7.0, "#ffffff");
    })
}
pub fn gear(t: &Prop) -> Solid {
    let n = 10;
    let turn = (1.0 - t.state) * 2.0 * PI / n as f32;
    let pts: Vec<P> = (0..n).flat_map(|i| {
        let b = i as f32 / n as f32 * 2.0 * PI + turn;
        [(-0.2, 84.0), (-0.12, 108.0), (0.12, 108.0), (0.2, 84.0)].map(|(d, r)| p((b + d).cos() * r, (b + d).sin() * r - 108.0))
    }).collect();
    let m = metal(t.c("#8f9ab0")).round(10.0);
    Solid::new().cut(&cut(&pts, 0.0, 1), -18.0, 18.0, &m).shadow(0.3).on(Side::Front, move |a, f| {
        let c = p(f.wide / 2.0, f.high / 2.0);
        f.obj(a, &oval(c, 58.0, 58.0), &toned(&m, -0.25).round(6.0), 3.0);
        f.obj(a, &oval(c, 28.0, 28.0), &Mat::new("#4a4458").round(5.0), 4.0);
    })
}
pub fn target(t: &Prop) -> Solid {
    let c = t.c("#e0403c");
    let hit = t.state > 0.5;
    let mut s = Solid::new().pole([-90.0, 0.0, -40.0], [-20.0, 230.0, -20.0], 10.0, &wood(hex("#a8703f"))).pole([90.0, 0.0, -40.0], [20.0, 230.0, -20.0], 10.0, &wood(hex("#a8703f"))).turned_along([0.0, 200.0, -14.0], [0.0, 0.0, 1.0], &[(0.0, 150.0), (28.0, 150.0)], &Mat::of(c).round(6.0)).on(Side::Top, move |a, f| {
        let q = p(f.wide / 2.0, f.high / 2.0);
        for (i, r) in [142.0, 112.0, 82.0, 52.0, 24.0].into_iter().enumerate() {
            a.obj(&f.shape(&oval(q, r, r)), &f.mat(&Mat::of(if i % 2 == 0 { c } else { hex("#fff6ea") }).round(4.0)), 2.0);
        }
    });
    if hit {
        s = s.pole([0.0, 200.0, 14.0], [54.0, 246.0, 190.0], 5.0, &wood(hex("#6b4a42"))).cut(&cut(&[p(46.0, -238.0), p(62.0, -282.0), p(90.0, -270.0), p(66.0, -246.0)], 0.0, 1), 176.0, 180.0, &Mat::of(t.d("#4f8fc8")).round(4.0));
    }
    s
}
pub fn chart(t: &Prop) -> Solid {
    let k = t.state;
    let c = t.c("#4f8fd8");
    let up = t.d("#54b878");
    let mut s = Solid::new().block([-210.0, 0.0, -50.0], [210.0, 14.0, 50.0], &smoothly(hex("#f4ecdc")));
    let n = 5;
    for i in 0..n {
        let h = (60.0 + 46.0 * i as f32 + 24.0 * (t.h(i, 1) - 0.5)) * smooth(i as f32 * 0.12, i as f32 * 0.12 + 0.52, k).max(0.02);
        let x = -184.0 + i as f32 * 76.0;
        s = s.block([x, 14.0, -28.0], [x + 56.0, 14.0 + h, 28.0], &Mat::of(if i == n - 1 { up } else { c }).round(7.0).rough(0.2).gloss(0.3));
    }
    s
}
pub fn pin(t: &Prop) -> Solid {
    let c = Mat::of(t.c("#e8403c")).round(40.0).rough(0.12).gloss(1.0);
    Solid::new().turned([0.0; 3], &[(0.0, 1.0), (60.0, 22.0), (110.0, 52.0), (150.0, 72.0), (190.0, 78.0), (230.0, 68.0), (258.0, 42.0), (268.0, 2.0)], &c).smooth().on(Side::Skin, |a, f| {
        let q = f.go(p(f.eye_x(), 84.0));
        a.obj(&oval(q, 31.0 * f.k, 31.0 * f.k), &Mat::new("#fffaf0").round(10.0 * f.k), 4.0);
    })
}
pub fn letter(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#fff4e0")).round(5.0).rough(0.2);
    let c = t.d("#e0503e");
    Solid::new().block([-130.0, 0.0, -5.0], [130.0, 170.0, 5.0], &m).shadow(0.3).on(Side::Front, move |a, f| {
        f.pen(a, &line(&[p(0.0, f.high), p(100.0, 76.0)]), 4.0, "#a88c78");
        f.pen(a, &line(&[p(f.wide, f.high), p(160.0, 76.0)]), 4.0, "#a88c78");
        f.obj(a, &cut(&[p(-2.0, -2.0), p(f.wide + 2.0, -2.0), p(f.wide / 2.0, 104.0)], 0.0, 1), &m.round(8.0), 4.0);
        a.obj(&f.shape(&oval(p(f.wide / 2.0, 98.0), 21.0, 21.0)), &Mat::of(c).round(8.0 * f.k).gloss(0.5), 3.0);
    })
}
pub fn bell(t: &Prop) -> Solid {
    let gold = Mat::of(t.c("#f4b83c")).round(50.0).rough(0.12).gloss(1.0);
    Solid::new().ball([0.0, 20.0, 0.0], 24.0, &Mat::of(t.d("#b8702c")).round(18.0)).turned([0.0, 26.0, 0.0], &[(0.0, 104.0), (12.0, 102.0), (34.0, 80.0), (100.0, 66.0), (140.0, 50.0), (164.0, 24.0), (170.0, 2.0)], &gold).smooth().ball([0.0, 206.0, 0.0], 15.0, &gold.round(12.0)).shadow(0.3)
}
pub fn megaphone(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#e8503e")).round(50.0).rough(0.15).gloss(0.6);
    let white = Mat::new("#fff6ea").round(30.0).rough(0.15);
    Solid::new()
        .slat([-70.0, 96.0, 14.0], [34.0, 0.0, 0.0], [-14.0, -96.0, 0.0], [0.0, 0.0, -28.0], &Mat::new("#4a4458").round(8.0))
        .turned_along([-130.0, 116.0, 0.0], [1.0, 0.16, 0.0], &[(0.0, 26.0), (40.0, 34.0)], &Mat::new("#4a4458").round(16.0))
        .turned_along([-91.0, 122.0, 0.0], [1.0, 0.16, 0.0], &[(0.0, 36.0), (70.0, 48.0)], &white)
        .turned_along([-22.0, 133.0, 0.0], [1.0, 0.16, 0.0], &[(0.0, 48.0), (120.0, 92.0), (150.0, 112.0)], &m)
        .open(&Mat::new("#8a2c34"), 0.0, None)
}
pub fn calendar(t: &Prop) -> Solid {
    let c = t.c("#e0503e");
    let text = t.text.clone().unwrap_or("31".into());
    let mut s = Solid::new().block([-110.0, 0.0, -14.0], [110.0, 220.0, 14.0], &Mat::new("#fffaf0").round(5.0)).on(Side::Front, move |a, f| {
        a.obj(&f.shape(&board(0.0, 0.0, f.wide, 62.0, 0.0, 1)), &Mat::of(c).round(7.0 * f.k), 3.0);
        let size = (170.0 / font().width(&text, 100.0) * 100.0).min(120.0);
        f.words(a, font(), &text, p(f.wide / 2.0, 142.0 + size * 0.36), size, "#3a3040");
    });
    for x in [-62.0, 0.0, 62.0] {
        s = s.pole([x, 198.0, 17.0], [x, 238.0, 17.0], 6.0, &metal(hex("#a8acb8")));
    }
    s
}

// ---- a feast ----

pub fn christmas_tree(t: &Prop) -> Solid {
    let mut green = t.clone();
    green.color = Some(t.c("#3f7a4c"));
    let c = t.seed;
    let on = t.state;
    // the tree of the wood, half as large, with balls and lights
    let wood = nature::spruce(&green);
    Solid::new().with(&wood, [0.0, 60.0, 0.0], 0.2).turned([0.0; 3], &[(0.0, 90.0), (110.0, 118.0)], &Mat::of(t.d("#b8443c")).round(40.0).rough(0.3)).card([0.0, 770.0, 0.0], 800.0, 1480.0).on(Side::Front, move |a, f| {
        for i in 0..7 {
            // chains of lights that hang from side to side
            let y = 330.0 + i as f32 * 150.0;
            let w = 40.0 + (y - 200.0) * 0.24;
            for j in 0..=(4 + i) {
                let u = j as f32 / (4 + i) as f32 * 2.0 - 1.0;
                let q = p(400.0 + u * w, y + 34.0 * (1.0 - u * u) + 10.0 * (hash(i, j, c) - 0.5));
                let col = ["#ffe07a", "#ff6a5c", "#6cc8ff", "#9cf08c"][((i + j) % 4) as usize];
                let r = if (i + j) % 3 == 0 { 21.0 } else { 9.0 };
                if r < 10.0 {
                    a.glow(f.go(q), 60.0 * f.k, hex(col), 0.55 * on);
                }
                a.obj(&f.shape(&oval(q, r, r)), &Mat::new(col).round(r * 0.8 * f.k).gloss(0.9).glow(if r < 10.0 { 0.7 * on } else { 0.0 }), if r < 10.0 { 0.0 } else { 2.0 });
            }
        }
        let q = p(400.0, 140.0);
        a.glow(f.go(q), 170.0 * f.k, [1.0, 0.85, 0.4], 0.5 * on);
        let pts: Vec<P> = (0..10).map(|i| (i as f32 * PI / 5.0 - PI / 2.0, if i % 2 == 0 { 62.0 } else { 27.0 })).map(|(b, r)| p(q[0] + b.cos() * r, q[1] + b.sin() * r)).collect();
        a.obj(&f.shape(&cut(&pts, 0.0, 1)), &Mat::new("#ffd24a").round(12.0 * f.k).glow(0.3 * on), 4.0);
    })
}
pub fn balloon(t: &Prop) -> Solid {
    let c = t.c("#e8483f");
    Solid::new().card([0.0, 430.0, 0.0], 240.0, 860.0).shadow(0.0).on(Side::Front, move |a, f| {
        a.pen(&f.shape(&line(&[p(120.0, 300.0), p(132.0, 480.0), p(108.0, 660.0), p(122.0, 856.0)])), 3.4 * f.k.max(0.4), hex("#6a5c68"));
        let m = Mat::of(c).round(74.0 * f.k).rough(0.08).gloss(1.1);
        a.obj(&f.shape(&cut(&[p(120.0, 280.0), p(106.0, 306.0), p(134.0, 306.0)], 0.0, 1)), &m.round(5.0), 4.0);
        a.obj(&f.shape(&blob(&[p(120.0, 12.0), p(38.0, 48.0), p(12.0, 134.0), p(50.0, 232.0), p(120.0, 290.0), p(190.0, 232.0), p(228.0, 134.0), p(202.0, 48.0)])), &m, 6.0);
    })
}
pub fn candle(t: &Prop) -> Solid {
    let s = Solid::new().turned([0.0; 3], &[(0.0, 44.0), (4.0, 50.0), (10.0, 48.0)], &metal(t.d("#c8a050")));
    let c = t.c("#fff0d8");
    let s = s.pole([0.0, 10.0, 0.0], [0.0, 14.0, 0.0], 20.0, &Mat::of(c));
    let c = format!("#{:02x}{:02x}{:02x}", (c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8);
    candle_on(s, [0.0, 14.0, 0.0], 17.0, 130.0, &c, t.state)
}
pub fn snowman(t: &Prop) -> Solid {
    let snow = Mat::of(t.c("#f0f5fb")).shade("#a9b8dc", "#7c8cc0").lit("#ffffff").round(140.0).rough(0.35);
    let scarf = Mat::of(t.d("#e0503e")).round(26.0).rough(0.5);
    let coal = Mat::new("#2c2838").round(10.0).gloss(0.4);
    let stick = wood(hex("#6b4a3c"));
    let mut s = Solid::new()
        .pole([-150.0, 560.0, 0.0], [-420.0, 700.0, 30.0], 11.0, &stick)
        .pole([150.0, 560.0, 0.0], [420.0, 740.0, 30.0], 11.0, &stick)
        .egg([0.0, 210.0, 0.0], [270.0, 225.0, 260.0], &snow)
        .egg([0.0, 510.0, 0.0], [200.0, 175.0, 195.0], &snow)
        .egg([0.0, 770.0, 0.0], [150.0, 140.0, 148.0], &snow);
    for (x, y, z, r) in [(-52.0, 812.0, 136.0, 15.0), (52.0, 812.0, 136.0, 15.0), (0.0, 560.0, 194.0, 16.0), (0.0, 470.0, 196.0, 16.0)] {
        s = s.ball([x, y, z], r, &coal);
    }
    for i in 0..5 {
        let u = i as f32 / 4.0 * 2.0 - 1.0;
        s = s.ball([u * 58.0, 712.0 + 24.0 * u * u, 142.0], 8.0, &coal);
    }
    s.turned_along([0.0, 768.0, 140.0], [0.12, -0.02, 1.0], &[(0.0, 20.0), (130.0, 2.0)], &Mat::new("#f08a34").round(16.0))
        .turned([0.0, 622.0, 0.0], &[(0.0, 128.0), (18.0, 150.0), (48.0, 146.0), (62.0, 126.0)], &scarf).smooth()
        .cut(&blob(&[p(40.0, -640.0), p(100.0, -640.0), p(118.0, -420.0), p(118.0, -420.0), p(50.0, -410.0), p(50.0, -410.0)]), 190.0, 206.0, &scarf)
        .turned([0.0, 878.0, 0.0], &[(0.0, 158.0), (14.0, 158.0)], &smoothly(hex("#34303e")))
        .turned([0.0, 892.0, 0.0], &[(0.0, 104.0), (150.0, 112.0)], &smoothly(hex("#34303e")))
        .on(Side::Skin, |a, f| {
            let x = f.eye_x();
            f.obj(a, &board(x - 170.0, f.high - 40.0, 340.0, 36.0, 0.0, 1), &Mat::new("#e0503e").round(8.0), 3.0);
        })
}
pub fn pumpkin(t: &Prop) -> Solid {
    let c = t.c("#ee8230");
    let lit = t.state;
    Solid::new().card([0.0, 130.0, 0.0], 360.0, 300.0).on(Side::Front, move |a, f| {
        let m = Mat::of(c).round(40.0 * f.k).rough(0.3).gloss(0.4).flow(PI / 2.0, 60.0, 8.0);
        let v = |x: f32, y: f32| p(180.0 + x, 280.0 + y);
        a.obj(&f.shape(&tube(&line(&[v(0.0, -205.0), v(6.0, -240.0), v(34.0, -266.0)]), |u| 26.0 - 6.0 * u)), &Mat::new("#6a8a44").round(9.0 * f.k), 5.0);
        for (x, w) in [(-104.0, 58.0), (104.0, 58.0), (-60.0, 66.0), (60.0, 66.0), (0.0, 68.0)] {
            a.obj(&f.shape(&oval(v(x, -106.0), w, 108.0 - x.abs() * 0.12)), &m, 5.0);
        }
        let inside = Mat::of(mixc(hex("#4a2430"), hex("#ffdf6c"), lit)).round(6.0 * f.k).glow(0.6 * lit);
        for s in [vec![v(-84.0, -112.0), v(-52.0, -160.0), v(-24.0, -112.0)], vec![v(84.0, -112.0), v(52.0, -160.0), v(24.0, -112.0)], vec![v(-12.0, -84.0), v(0.0, -106.0), v(12.0, -84.0)], vec![v(-98.0, -78.0), v(-60.0, -62.0), v(-46.0, -48.0), v(-34.0, -58.0), v(0.0, -52.0), v(16.0, -40.0), v(30.0, -55.0), v(60.0, -62.0), v(98.0, -78.0), v(74.0, -34.0), v(42.0, -18.0), v(26.0, -30.0), v(10.0, -14.0), v(-40.0, -18.0), v(-74.0, -34.0)]] {
            a.obj(&f.shape(&cut(&s, 1.0, 2)), &inside, 4.5);
        }
        if lit > 0.01 {
            a.glow(f.go(v(0.0, -90.0)), 210.0 * f.k, [1.0, 0.6, 0.2], 0.3 * lit);
        }
    })
}
pub fn firework(t: &Prop) -> Solid {
    let c = [t.c("#ff6a5c"), t.d("#ffd86c")];
    let (u, seed) = (t.state, t.seed);
    // `state` runs from the bang (0) to the last spark (1); half of it is the fullest picture
    let u = if u >= 1.0 { 0.5 } else { u };
    Solid::new().card([0.0, 500.0, 0.0], 1000.0, 1000.0).shadow(0.0).on(Side::Front, move |a, f| {
        let far = 1.0 - (1.0 - u).powi(3);
        let gone = smooth(1.0, 0.55, u);
        a.glow(f.go(p(500.0, 500.0)), 480.0 * f.k, mixc(c[0], c[1], 0.5), 0.35 * gone);
        // the bang itself, white and hot, gone in the first fifth
        let hot = 1.0 - smooth(0.0, 0.2, u);
        if hot > 0.0 {
            for (r, col) in [(130.0, c[1]), (80.0, hex("#fffbe0"))] {
                a.tone(&f.shape(&oval(p(500.0, 500.0), r * hot, r * hot)), col, 1.0);
            }
        }
        for ring in 0..3 {
            let n = 14 + ring * 6;
            for i in 0..n {
                let h = hash(i, ring, seed);
                let an = (i as f32 + 0.4 * h) / n as f32 * 2.0 * PI;
                let r = (150.0 + 150.0 * ring as f32) * (0.9 + 0.2 * h) * far;
                let drop = 90.0 * u * u;
                let q = |k: f32| p(500.0 + an.cos() * r * k, 500.0 + an.sin() * r * k + drop * k * k);
                let col = mixc(c[(ring % 2) as usize], hex("#ffffff"), 0.25);
                let l = (0.5 + 0.4 * u).min(0.86);
                a.fade(gone, |a| {
                    a.tone(&f.shape(&tube(&line(&[q(l), q((l + 1.0) / 2.0), q(1.0)]), |v| 2.0 + 9.0 * v)), col, 1.0);
                    a.tone(&f.shape(&oval(q(1.0), 9.0, 9.0)), hex("#fffbe0"), 1.0);
                });
            }
        }
    })
}

// ---- sport and games ----

/// Two sizes of plates on a bar as long as in a gym. It lies on the ground.
pub fn barbell(t: &Prop) -> Solid {
    let steel = metal(hex("#c3ccd8")).round(10.0);
    let (red, dark) = (Mat::of(t.c("#e03c4c")).round(14.0).rough(0.15), Mat::of(t.d("#474563")).round(12.0).rough(0.15));
    let y = 146.0;
    let mut out = Solid::new().pole([-560.0, y, 0.0], [560.0, y, 0.0], 10.0, &steel);
    for s in [-1.0f32, 1.0] {
        let at = |x: f32| [s * x, y, 0.0];
        let plate = |o: Solid, x: f32, r: f32, wide: f32, m: &Mat| {
            let hub = toned(m, -0.25);
            o.turned_along(at(x), [s, 0.0, 0.0], &[(0.0, r - 6.0), (5.0, r), (wide - 5.0, r), (wide, r - 6.0)], m).on(Side::Top, move |a, f| {
                let q = p(f.wide / 2.0, f.high / 2.0);
                f.pen(a, &oval(q, r * 0.74, r * 0.74), 6.0, "#2c1a30");
                f.obj(a, &oval(q, r * 0.32, r * 0.32), &hub, 3.0);
            })
        };
        out = out.pole(at(540.0), at(560.0), 26.0, &dark);
        out = plate(out, 562.0, y, 44.0, &red);
        out = plate(out, 608.0, 104.0, 30.0, &dark);
        out = out.pole(at(638.0), at(715.0), 17.0, &steel);
    }
    out
}
pub fn dumbbell(t: &Prop) -> Solid {
    let (m, steel) = (Mat::of(t.c("#3c7ab8")).round(12.0).rough(0.15), metal(hex("#c3ccd8")));
    let y = 46.0;
    let mut out = Solid::new().pole([-60.0, y, 0.0], [60.0, y, 0.0], 11.0, &steel);
    for s in [-1.0f32, 1.0] {
        out = out.turned_along([s * 58.0, y, 0.0], [s, 0.0, 0.0], &[(0.0, 38.0), (8.0, 46.0), (44.0, 46.0), (52.0, 38.0)], &m);
    }
    out
}
/// A football: `color` the leather, `second` its patches.
pub fn ball(t: &Prop) -> Solid {
    let (m, spot) = (Mat::of(t.c("#f6f2ea")).round(60.0).rough(0.1), t.d("#33304a"));
    let r = 72.0;
    // the twelve patches sit where a ball has its corners
    let g = (1.0 + 5f32.sqrt()) / 2.0;
    let mut at: Vec<[f32; 3]> = vec![];
    for a in [-1.0f32, 1.0] {
        for b in [-g, g] {
            at.extend([[0.0, a, b], [a, b, 0.0], [b, 0.0, a]]);
        }
    }
    let mut out = Solid::new().ball([0.0, r, 0.0], r, &m);
    for v in at {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let n = v.map(|c| c / l);
        // flush with the leather
        let k = r * 0.942;
        out = out.turned_along([n[0] * k, r + n[1] * k, n[2] * k], n, &[(0.0, 24.0), (1.8, 19.0), (3.2, 12.0), (3.9, 7.0)], &Mat::of(spot).round(3.0).rough(0.1)).smooth().line(0.0);
    }
    out
}
/// The whistle of a coach. It lies on its side, the mouthpiece to the left.
pub fn whistle(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#1fb88e")).round(8.0).rough(0.05).gloss(0.9);
    let body = blob(&[p(-34.0, -36.0), p(-34.0, -36.0), p(4.0, -38.0), p(26.0, -30.0), p(31.0, -16.0), p(20.0, -2.0), p(2.0, -4.0), p(-6.0, -20.0), p(-34.0, -22.0), p(-34.0, -22.0)]);
    Solid::new().cut(&body, -11.0, 11.0, &m).line(3.0).on(Side::Front, |a, f| {
        f.tone(a, &oval(p(f.wide * 0.72, f.high * 0.58), 7.0, 7.0), "#0d4650", 1.0);
        f.pen(a, &line(&[p(f.wide * 0.4, 2.0), p(f.wide * 0.52, 10.0)]), 5.0, "#0d4650");
    })
}
/// The pad of a game console, seen from the side of its buttons. `color` the body, `second` the light of its buttons.
pub fn gamepad(t: &Prop) -> Solid {
    let (m, light) = (Mat::of(t.c("#ece8f2")).round(16.0).rough(0.08), t.d("#5ad0ff"));
    let body = blob(&[p(-52.0, -92.0), p(0.0, -88.0), p(52.0, -92.0), p(84.0, -68.0), p(98.0, -14.0), p(78.0, 0.0), p(44.0, -32.0), p(0.0, -36.0), p(-44.0, -32.0), p(-78.0, 0.0), p(-98.0, -14.0), p(-84.0, -68.0)]);
    Solid::new().cut(&body, -13.0, 13.0, &m).line(4.0).on(Side::Front, move |a, f| {
        let q = |x: f32, y: f32| p(f.wide / 2.0 + x, f.high * 0.37 + y);
        for (x, y) in [(-26.0, 14.0), (26.0, 14.0)] {
            f.obj(a, &oval(q(x, y), 13.0, 13.0), &Mat::new("#3a3650").round(8.0), 2.5);
        }
        f.tone(a, &board(q(-66.0, -10.0)[0], q(0.0, -10.0)[1], 24.0, 8.0, 0.0, 1), "#3a3650", 1.0);
        f.tone(a, &board(q(-58.0, 0.0)[0], q(0.0, -18.0)[1], 8.0, 24.0, 0.0, 1), "#3a3650", 1.0);
        for (i, (x, y)) in [(54.0, -17.0), (65.0, -6.0), (54.0, 5.0), (43.0, -6.0)].into_iter().enumerate() {
            f.tone(a, &oval(q(x, y), 5.5, 5.5), ["#f0b030", "#e0506a", "#48b878", "#4a86e0"][i], 1.0);
        }
        a.glow(f.go(q(0.0, -14.0)), 26.0, light, 0.7);
        f.tone(a, &card(q(-12.0, 0.0)[0], q(0.0, -18.0)[1], 24.0, 7.0, 3.0), "#c8f4ff", 1.0);
    })
}
/// A keyboard with its lights on (`state` 0: off). `color` the case, `second` the light under the keys.
pub fn keyboard(t: &Prop) -> Solid {
    let (m, light, on) = (Mat::of(t.c("#34304a")).round(5.0).rough(0.1), t.d("#7a6cf0"), t.state);
    Solid::new().block([-145.0, 0.0, -46.0], [145.0, 16.0, 46.0], &m).line(4.0).on(Side::Top, move |a, f| {
        let glow = mixc(hex("#201c30"), light, on);
        a.tone(&f.shape(&card(7.0, 6.0, f.wide - 14.0, f.high - 12.0, 4.0)), glow, 1.0);
        let key = Mat::new("#4c4766").round(3.0);
        for r in 0..5 {
            // nobody counts them, but the long one in the last row everybody knows
            let widths: Vec<f32> = match r {
                4 => vec![1.3, 1.3, 1.3, 6.2, 1.3, 1.3, 1.3],
                _ => vec![1.0 + 0.3 * r as f32; 1].into_iter().chain(vec![1.0; 12 - (r > 1) as usize]).chain([1.6]).collect(),
            };
            let one = (f.wide - 20.0) / widths.iter().sum::<f32>();
            let mut x = 10.0;
            for w in widths {
                f.obj(a, &card(x + 1.2, 9.0 + r as f32 * 15.2, one * w - 2.4, 12.6, 2.5), &key, 1.0);
                x += one * w;
            }
        }
    })
}
