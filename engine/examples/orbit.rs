//! A camera that goes all the way round somebody who walks: a loop without a seam. `references/space.md` explains the parts.
use dedraw::*;
use std::{f32::consts::PI, sync::OnceLock};

const W: f32 = 1920.0;
const H: f32 = 1080.0;
const BEAT: f32 = 60.0 / 96.0;
/// Four bars, one step a beat. The wood repeats after as many steps, so the last picture leads into the first.
const STEPS: f32 = 16.0;
const LOOP: f32 = STEPS * BEAT;
const TALL: f32 = 0.8;
const STEP: f32 = 265.0 * TALL;
const ROUND: f32 = STEPS * STEP;

fn way(t: f32) -> f32 {
    STEP * t / BEAT
}
/// Round her once, not evenly: slower when her face is to be seen, nearer and lower there too.
fn eye(t: f32) -> Eye {
    let u = 2.0 * PI * t / LOOP;
    let turn = 0.9 + u - 0.5 * u.sin();
    let front = 0.5 + 0.5 * (turn - 1.1).cos();
    let q = [way(t) + 60.0, lerp(520.0, 560.0, front), 0.0];
    Eye::round(q, lerp(2250.0, 1560.0, front.powf(1.4)), turn, lerp(330.0, 30.0, front), 1400.0, p(W / 2.0, lerp(600.0, 545.0, front)))
}
fn girl() -> Person {
    Person {
        wear: Wear::Jacket,
        top: Mat::new("#d8472f").rough(0.1).gloss(0.2),
        shirt: Mat::new("#8c2338").rough(0.1),
        low: Low::Cargo,
        legs: Mat::new("#33405e"),
        shoes: Mat::new("#e8a63c"),
        hat: Some((Hat::Beanie, Mat::new("#f0c04a"))),
        scarf: Some(Mat::new("#f6e8d0")),
        style: Hair::Long,
        hair: Mat::new("#6a3626"),
        mitts: true,
        tall: TALL,
        head: 1.22,
        build: 0.95,
        ..Person::new()
    }
}
/// The lantern is before her, to her left: in the room, and as an arm of the pose.
const LANTERN: V = [190.0, 400.0, -70.0];
fn walk(t: f32, e: &Eye, k: f32) -> Pose {
    let yaw = e.yaw(PI / 2.0);
    let mut q = Pose::walk(p(0.0, 0.0), k, yaw, way(t) / TALL);
    let b = t / BEAT;
    q.face = Face { smile: 0.5, ..Face::CALM };
    // she looks about her: up into the snow, then to the wood
    q.head[0] += 0.4 * (2.0 * PI * b / STEPS).sin();
    q.head[1] -= 0.14 + 0.1 * (4.0 * PI * b / STEPS).sin();
    q.arms[1] = [1.0, 0.3, 0.9, 0.0, 0.0, 0.0];
    q.grip[1] = FIST;
    q
}

// ---- the wood ----

struct Tree {
    x: f32,
    z: f32,
    size: f32,
    kind: usize,
}
/// Trees of one round of the wood. Between the path and the camera only a few thin ones: they pass by, the thick ones would hide her.
fn trees() -> &'static [Tree] {
    static ALL: OnceLock<Vec<Tree>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all: Vec<Tree> = vec![];
        for i in 0..500 {
            let h = |k: i32| hash(i, k, 5);
            let (x, z) = (h(1) * ROUND, (h(2) - 0.5) * 9000.0);
            let deep = z.abs() > 2500.0;
            let far = |t: &Tree| ((t.x - x + ROUND / 2.0).rem_euclid(ROUND) - ROUND / 2.0).hypot(t.z - z);
            if z.abs() > 520.0 && all.iter().all(|t| far(t) > if deep { 420.0 } else { 900.0 }) {
                all.push(Tree { x, z, size: 1.5 + 0.7 * h(3), kind: if deep { (h(4) * 5.0) as usize } else { 3 + (h(4) * 2.0) as usize } });
            }
        }
        all
    })
}
fn spruce(a: &mut Art, seed: i32) {
    let h = |i: i32, k: i32| hash(i, k, seed);
    a.obj(&tube(&line(&[p(350.0, 1222.0), p(350.0, 300.0)]), |u| lerp(44.0, 8.0, u)), &Mat::new("#4a3a52").round(18.0), 5.0);
    drift(a, 170.0);
    let green = Mat::new("#2f5560").lit("#4f8480").shade("#1f3650", "#14223c").rough(0.6);
    for i in (0..8).rev() {
        let u = i as f32 / 7.0;
        let (y, wide) = (lerp(190.0, 1090.0, u), lerp(60.0, 285.0, u) * (0.9 + 0.2 * h(i, 1)));
        let mut pts = vec![p(350.0, y - 170.0), p(350.0, y - 170.0)];
        let mut snow = pts.clone();
        for j in 0..=(5 + i) {
            let x = 1.0 - 2.0 * j as f32 / (5 + i) as f32;
            let tip = p(350.0 + x * wide, y + 60.0 * x.abs() + 24.0 * h(i * 31 + j, 3));
            pts.extend([tip, tip, p(tip[0] - 0.8 * wide / (5 + i) as f32, tip[1] - 34.0)]);
            snow.push(p(350.0 + x * wide * 0.86, y - 52.0 + 66.0 * x.abs() + 40.0 * h(i * 31 + j, 4)));
        }
        let s = blob(&pts);
        a.obj(&s, &green.round(50.0).seed(seed * 7 + i), 5.0);
        a.clip(&s, |a| {
            a.soft(&oval(p(350.0, y - 120.0), wide * 0.8, 44.0), hex("#101c34"), 0.6, 20.0);
            a.obj(&blob(&snow), &Mat::new("#a9bfe0").lit("#dfeaf8").shade("#7f98c8", "#5f78ac").round(26.0).seed(i), 0.0)
        });
    }
}
fn birch(a: &mut Art, seed: i32) {
    let h = |i: i32, k: i32| hash(i, k, seed);
    let trunk = line(&[p(350.0, 1222.0), p(338.0 + 24.0 * h(0, 1), 900.0), p(362.0, 500.0), p(350.0 + 60.0 * (h(0, 2) - 0.5), 40.0)]);
    for i in 0..13 {
        let u = 0.42 + 0.56 * i as f32 / 13.0;
        let (q, s) = (trunk.at(u), if i % 2 == 0 { 1.0 } else { -1.0 });
        let long = 240.0 * (1.15 - u) * (0.7 + 0.6 * h(i, 3)) + 40.0;
        let e = p(q[0] + s * long, q[1] - long * 0.75);
        let bough = line(&[q, mix2(q, e, 0.5), e]);
        a.obj(&tube(&bough, |v| lerp(13.0, 3.0, v)), &Mat::new("#6d6a8a"), 3.0);
        for j in 0..4 {
            let from = bough.at(0.35 + 0.2 * j as f32);
            a.pen(
                &line(&[from, p(from[0] + s * 34.0, from[1] + 30.0), p(from[0] + s * 46.0, from[1] + 90.0 + 50.0 * h(i * 5 + j, 4))]),
                2.6,
                hex("#4a4668"),
            );
        }
    }
    let body = tube(&trunk, |u| lerp(58.0, 10.0, u));
    a.obj(&body, &Mat::new("#b9bcd6").lit("#eceaf2").shade("#7f84ae", "#565c8c").round(22.0).rough(0.3), 5.0);
    a.clip(&body, |a| {
        for i in 0..26 {
            let q = trunk.at(h(i, 5));
            let x = q[0] + 44.0 * (h(i, 6) - 0.5);
            a.tone(&oval(p(x, q[1]), 8.0 + 16.0 * h(i, 7), 3.0 + 4.0 * h(i, 8)), hex("#2c2a44"), 0.9);
        }
    });
    drift(a, 120.0);
}
/// The snow a trunk stands in.
fn drift(a: &mut Art, wide: f32) {
    let s = blob(&[
        p(350.0 - wide, 1268.0),
        p(350.0 - wide * 0.5, 1240.0),
        p(350.0, 1222.0),
        p(350.0 + wide * 0.6, 1242.0),
        p(350.0 + wide, 1268.0),
        p(350.0, 1278.0),
    ]);
    a.soft(&s, hex("#6a86c8"), 1.0, 6.0);
}
/// Stars, northern lights, a moon and the far wood: a round picture, `x` is the direction.
const SKY: f32 = 1400.0;
fn sky(a: &mut Art) {
    let ring = |x: f32, cells: f32, seed: i32| {
        let (s, c) = (x / SKY).sin_cos();
        noise(40.0 + c * cells, 40.0 + s * cells, seed)
    };
    let all = board(-2.0, 0.0, 2.0 * PI * SKY + 12.0, 1500.0, 0.0, 1);
    a.fill(&all, |q| {
        let up = (1000.0 - q[1]) / 1000.0;
        let mut c = mixc(hex("#4d6aa6"), hex("#141c48"), smooth(0.0, 0.75, up));
        // curtains: a wavy lower edge, rays that fade upwards
        for (i, (y, col)) in [(0.3, "#58e0b0"), (0.42, "#8a7af0")].into_iter().enumerate() {
            let edge = y + 0.3 * (ring(q[0], 1.6, 3 + i as i32) - 0.5) + 0.05 * (ring(q[0], 6.0, 8) - 0.5);
            let rays = 0.35 + 0.65 * ring(q[0], 34.0, 12 + i as i32);
            let glow =
                smooth(edge, edge + 0.04, up) * (1.0 - smooth(edge, edge + 0.42, up)) * rays * smooth(0.36, 0.6, ring(q[0], 1.1, 20 + i as i32));
            c = mixc(c, hex(col), 0.75 * glow);
        }
        (c, 1.0)
    });
    for i in 0..420 {
        let h = |k: i32| hash(i, k, 31);
        a.tone(&oval(p(h(1) * 2.0 * PI * SKY, 760.0 * h(2)), 1.0 + 2.4 * h(3).powi(3), 1.0 + 2.4 * h(3).powi(3)), [1.0, 0.97, 0.9], 0.4 + 0.6 * h(4));
    }
    let moon = p(6900.0, 330.0);
    a.glow(moon, 420.0, [0.8, 0.85, 1.0], 0.5);
    a.obj(&oval(moon, 62.0, 62.0), &Mat::new("#f4eed8").glow(0.7), 0.0);
    for (row, c) in ["#5b78b0", "#3f5a92", "#2c4476"].into_iter().enumerate() {
        let r = row as f32;
        let mut pts = vec![p(2.0 * PI * SKY + 40.0, 1500.0), p(-40.0, 1500.0)];
        let n = 420 - 90 * row;
        for i in 0..=n * 2 + 2 {
            let x = i as f32 / (n * 2) as f32 * 2.0 * PI * SKY;
            let tall = 60.0
                + 34.0 * r
                + 90.0 * ring(x, 3.0, 40 + row as i32)
                + if i % 2 == 0 { 0.0 } else { (26.0 + 14.0 * r) * (0.5 + hash(i as i32 % (2 * n as i32), 1, row as i32)) };
            pts.push(p(x, 1000.0 + 14.0 * r - tall));
        }
        a.tone(&cut(&pts, 0.0, 1), hex(c), 1.0);
    }
}
struct Set {
    sky: Art,
    trees: Vec<Stamp>,
}
fn set(scale: f32) -> &'static Set {
    static SET: OnceLock<Set> = OnceLock::new();
    SET.get_or_init(|| {
        let mut far = Art::new((2.0 * PI * SKY) as usize + 8, 1500, 0.8 * scale);
        sky(&mut far);
        let mut like = Art::new(W as usize, H as usize, scale);
        like.ambient = [0.36, 0.42, 0.72];
        like.lamps = vec![Lamp { at: [900.0, -300.0, 900.0], color: [0.7, 0.82, 1.0], power: 0.5, reach: 9000.0 }];
        Set {
            sky: far,
            trees: (0..5).map(|i| Stamp::new(&like, 700.0, 1300.0, 1.1 * scale, |a| if i < 3 { spruce(a, i) } else { birch(a, i) })).collect(),
        }
    })
}

/// Snow in the air: a box that repeats like the wood does.
fn snow(a: &mut Art, e: &Eye, mid: f32, near: bool) {
    let t = a.time;
    let size = [ROUND, 2000.0, ROUND];
    for i in 0..420 {
        let h = |k: i32| hash(i, k, 71);
        let sway = 2.0 * PI * (t / LOOP * (2.0 + (h(4) * 3.0).floor()) + h(5));
        let own = [
            h(1) * size[0] + 60.0 * sway.sin(),
            h(2) * size[1] - 2000.0 * t / LOOP * (1.0 + (h(6) * 2.0).floor()),
            h(3) * size[2] + 60.0 * sway.cos(),
        ];
        let from = [e.at[0] - size[0] / 2.0, -60.0, e.at[2] - size[2] / 2.0];
        let q: V = std::array::from_fn(|z| from[z] + (own[z] - from[z]).rem_euclid(size[z]));
        let d = e.depth(q);
        let (true, Some((c, k))) = (d > 200.0 && (d < mid) == near, e.see(q)) else { continue };
        let glow = (1.0 - dist3(q, light(t)) / 900.0).max(0.0);
        let r = (7.0 * k * (0.6 + 0.8 * h(8))).max(1.2);
        let out = smooth(mid * 0.7, 260.0, d);
        a.soft(&oval(c, r, r), mixc([0.86, 0.91, 1.0], [1.3, 1.0, 0.6], glow), lerp(0.9, 0.5, out), 0.6 + 8.0 * out);
    }
}
fn dist3(a: V, b: V) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}
/// Where the lantern is in the room.
fn light(t: f32) -> V {
    [way(t) + LANTERN[0], LANTERN[1], LANTERN[2]]
}

fn picture(t: f32, scale: f32) -> Art {
    let mut a = Art::new(W as usize, H as usize, scale);
    a.time = t;
    a.around = LOOP;
    let (e, set, lamp) = (eye(t), set(scale), light(t));
    let whole = board(-4.0, -4.0, W + 8.0, H + 8.0, 0.0, 1);
    let haze = hex("#36508c");
    let thick = |d: f32| 0.9 * (1.0 - (-(d - 1200.0).max(0.0) / 3600.0).exp());
    a.lay_at(&set.sky, |q| {
        let r = e.ray(q);
        p(r[0].atan2(r[2]).rem_euclid(2.0 * PI) * SKY + 2.0, 1000.0 - SKY * r[1] / r[0].hypot(r[2]))
    });
    // all trees one may see, from far to near
    let mut all: Vec<(f32, V, &Tree)> = vec![];
    let here = (way(t) / ROUND).floor();
    for i in -2..=2 {
        all.extend(trees().iter().map(|w| [w.x + (here + i as f32) * ROUND, 0.0, w.z]).zip(trees()).map(|(q, w)| (e.depth(q), q, w)));
    }
    let close: Vec<(P, f32)> = all.iter().map(|w| (p(w.1[0], w.1[2]), 26.0 * w.2.size)).filter(|w| dist(w.0, p(lamp[0], lamp[2])) < 1900.0).collect();
    // the ground: snow, her steps, the light of the lantern and the shadows of the trunks in it
    a.fill(&whole, |q| {
        let Some(g) = e.plane(q, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]) else { return ([0.0; 3], 0.0) };
        let (x, z) = (g[0], g[1]);
        let d = e.depth([x, 0.0, z]);
        if d > 14000.0 {
            return ([0.0; 3], 0.0);
        }
        let turn = 2.0 * PI * x / ROUND;
        let soft = fbm(60.0 + 3.0 * turn.cos() + z / 700.0, 60.0 + 3.0 * turn.sin() + z / 1500.0, 9);
        let mut c = mixc(hex("#4a66a8"), hex("#6c88c6"), smooth(0.4, 0.62, soft));
        // a trodden path, deeper where she has just stepped
        c = mixc(c, hex("#3f5a9c"), 0.6 * (1.0 - smooth(70.0, 130.0, z.abs() + 40.0 * (soft - 0.5))));
        let n = (x / STEP).round();
        let foot = p((x - n * STEP - 20.0) / 58.0, (z - if n.rem_euclid(2.0) < 0.5 { 34.0 } else { -34.0 }) / 24.0);
        if n * STEP < way(t) - 0.4 * STEP {
            c = mixc(c, hex("#2c4280"), 0.8 * (1.0 - smooth(0.7, 1.1, dist(foot, p(0.0, 0.0)))));
        }
        let (o, s) = (p(lamp[0], lamp[2]), p(x, z));
        let far = dist(o, s);
        let mut warm = (1.15 * (1.0 - far / 1900.0).max(0.0).powi(2)).min(1.0);
        if warm > 0.0 {
            for (w, r) in &close {
                let v = ((w[0] - o[0]) * (s[0] - o[0]) + (w[1] - o[1]) * (s[1] - o[1])) / (far * far).max(1.0);
                if (0.0..1.0).contains(&v) {
                    warm *= lerp(0.1, 1.0, smooth(0.6 * r, 1.4 * r, dist(*w, mix2(o, s, v))));
                }
            }
        }
        let c = mixc(mixc(c, haze, thick(d)), hex("#ffca7a"), 0.85 * warm);
        (c, 1.0 - smooth(9000.0, 14000.0, d))
    });
    let hero = [way(t), 0.0, 0.0];
    let mid = e.depth(hero);
    all.retain(|w| w.0 > 170.0 && w.0 < 9000.0);
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let show = |a: &mut Art, (d, q, w): &(f32, V, &Tree)| {
        let Some((at, k)) = e.see(*q) else { return };
        let k = k * w.size;
        if at[0] < -350.0 * k || at[0] > W + 350.0 * k {
            return;
        }
        // the lantern warms what stands near it, distance cools it
        let warm = (1.0 - dist3(*q, [lamp[0], 0.0, lamp[2]]) / 1300.0).max(0.0);
        let air = if warm > 0.0 { (hex("#ffb964"), 0.42 * warm) } else { (haze, thick(*d)) };
        let blur = (2.4 * (1.0 - d / (mid * 0.8))).clamp(0.0, 2.0);
        a.stamp(&set.trees[w.kind], Aff::at(at, 0.0, k, k).mul(Aff::at(p(-350.0, -1245.0), 0.0, 1.0, 1.0)), air, blur);
    };
    all.iter().filter(|w| w.0 >= mid).for_each(|w| show(&mut a, w));
    snow(&mut a, &e, mid, false);

    // she: lit by what she carries, wherever it is as seen from here
    let (feet, k) = e.see(hero).unwrap();
    let (glow, _) = e.see(lamp).unwrap();
    let toward = LANTERN[0] * e.turn.sin() + LANTERN[2] * e.turn.cos();
    a.ambient = [0.5, 0.54, 0.8];
    a.lamps = vec![
        Lamp { at: [glow[0], glow[1], (toward * k * 1.6).max(70.0)], color: [1.0, 0.72, 0.36], power: 1.35, reach: 900.0 * k },
        Lamp { at: [feet[0] - 700.0, feet[1] - 1500.0, 500.0], color: [0.6, 0.72, 1.0], power: 0.4, reach: 6000.0 },
    ];
    a.soft(&oval(feet, 150.0 * k, 26.0 * k), hex("#26386e"), 0.55, 14.0 * k);
    let who = girl();
    let pose = |s: f32| {
        let mut q = walk(s, &e, k);
        q.at = p(feet[0] + (way(s) - way(t)) * e.turn.cos() * k, feet[1] + q.at[1]);
        let swing = 14.0 * (PI * s / BEAT).sin();
        let hand = e.see([light(s)[0] - way(s) + way(t), LANTERN[1] + 110.0 + swing, LANTERN[2]]).unwrap().0;
        who.touch(&mut q, 1, p(hand[0] + (way(s) - way(t)) * e.turn.cos() * k, hand[1]));
        q
    };
    // seen from behind she covers it, else it is in her hand
    let hang = |a: &mut Art| a.with(Aff::at(who.hand(&pose(t), 1), 0.09 * (PI * t / BEAT + 0.6).sin(), k, k), lantern);
    if toward < -90.0 {
        hang(&mut a);
        who.draw(&mut a, t, pose);
    } else {
        who.draw_holding(&mut a, t, pose, hang);
    }
    a.glow(glow, 420.0 * k, [1.0, 0.66, 0.3], 0.34);
    all.iter().filter(|w| w.0 < mid).for_each(|w| show(&mut a, w));
    snow(&mut a, &e, mid, true);
    a.finish(0.6, 0.04, 0.4, (t * 12.0) as i32);
    a
}
/// Hangs from (0, 0).
fn lantern(a: &mut Art) {
    a.pen(&line(&[p(-34.0, 58.0), p(-26.0, 18.0), p(0.0, 4.0), p(26.0, 18.0), p(34.0, 58.0)]), 5.0, hex("#3a2a3c"));
    let iron = Mat::new("#5a4a5c").gloss(0.4);
    a.obj(&board(-34.0, 66.0, 68.0, 84.0, 14.0, 1), &Mat::new("#ffd98a").glow(1.0), 4.0);
    a.tone(&blob(&[p(0.0, 78.0), p(13.0, 112.0), p(0.0, 134.0), p(-13.0, 112.0)]), [1.5, 1.4, 1.1], 1.0);
    a.obj(&cut(&[p(-42.0, 70.0), p(-20.0, 44.0), p(20.0, 44.0), p(42.0, 70.0)], 5.0, 2), &iron, 4.0);
    a.obj(&board(-42.0, 144.0, 84.0, 18.0, 5.0, 3), &iron, 4.0);
}

fn main() {
    cast(&[("girl", girl(), 0.9)]);
    Film { width: W as usize, height: H as usize, fps: 60, seconds: LOOP, look: look("painted") }.run(picture, || {
        let mut s = Sound::around(LOOP);
        s.band(Feel::Dream, 0.0, 96.0, "Am9 Fmaj7 C G", 0.8);
        s.tune(Voice::Flute, 0.0, 96.0, "E5:1.5 G5:.5 A5:2 | G5:1 E5:1 C5:2 | E5:1.5 D5:.5 C5:2 | D5:1 B4:3", 0.6);
        s.wind(0.0, LOOP, 0.12);
        for i in 0..STEPS as i32 {
            s.foot(i as f32 * BEAT, 0.12, 0.5, if i % 2 == 0 { -0.15 } else { 0.15 });
        }
        Some(s)
    });
}
