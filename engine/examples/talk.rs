//! Somebody who talks: lips, gestures and captions follow a voice. `render out.mp4 --voice me.m4a --text "What I say in it"` puts your own voice in,
//! `--text "Anything"` alone lets her murmur it. When she says the name of a look, everything is painted in it.
use dedraw::*;
use std::{
    f32::consts::PI,
    sync::{Mutex, OnceLock},
};

const W: f32 = 1080.0;
const H: f32 = 1920.0;
const TEXT: &str = "Hi! I am not a video of a person. I am a drawing. I can be paper, chalk, neon, or pixels. \
                    Somebody wrote me in code, and I say whatever you record. Now you!";
/// The voice begins a moment after the picture.
const START: f32 = 0.35;
const SIZE: f32 = 1.78;
const FEET: f32 = 2640.0;
const DESK: f32 = 1610.0;

static TALK: OnceLock<Talk> = OnceLock::new();
static FONT: OnceLock<Font> = OnceLock::new();
fn talk() -> &'static Talk {
    TALK.get_or_init(|| Talk::asked(TEXT).mumble(215.0))
}
fn who() -> Person {
    Person {
        style: Hair::Curly,
        hair: Mat::new("#a8441f").shade("#6a2430", "#3a1630").lit("#e47c3a").rough(0.35).flow(1.3, 60.0, 6.0),
        wear: Wear::Hoodie,
        top: Mat::new("#2f8a86").shade("#1f5a6c", "#1a2c4c").lit("#7fd0b4").rough(0.22).flow(1.2, 80.0, 9.0),
        iris: hex("#4a7a4c"),
        freckles: true,
        glasses: true,
        head: 0.98,
        ..Person::new()
    }
}

// ---- what she does ----

/// When a new gesture begins: with a phrase, but none sooner than half a second after the one before.
fn cues() -> &'static Vec<f32> {
    static CUES: OnceLock<Vec<f32>> = OnceLock::new();
    CUES.get_or_init(|| {
        let mut all: Vec<f32> = vec![];
        for (from, _) in &talk().phrases {
            if all.last().is_none_or(|l| from - l > 0.5) {
                all.push(*from);
            }
        }
        if all.is_empty() {
            all.push(0.0);
        }
        all
    })
}
/// The gestures in which she has the microphone.
fn mike(n: usize) -> bool {
    n % 10 > 7
}
/// The microphone at `t`: where the hand is, where its head is, and how big that is because it comes towards us.
fn microphone(a: &mut Art, t: f32) {
    let n = cues().iter().rposition(|c| t - START >= c - 0.02).unwrap_or(0);
    if !mike(n) {
        return;
    }
    let q = act(t);
    let hand = who().hand(&q, 0);
    // from her lips to ours
    let out = if n % 10 == 9 { smooth(-0.02, 0.24, t - START - cues()[n]) } else { 0.0 };
    let out = out + 0.12 * (out * PI).sin();
    let tilt = lerp(0.3, 0.05, out);
    let (long, big) = (lerp(150.0, 96.0, out), lerp(1.0, 1.9, out));
    let d = p(tilt.sin(), -tilt.cos());
    let head = p(hand[0] + d[0] * long, hand[1] + d[1] * long);
    let tail = p(hand[0] - d[0] * lerp(120.0, 50.0, out), hand[1] - d[1] * lerp(120.0, 50.0, out));
    let body = Mat::new("#4a4a66").shade("#2c2848", "#181430").lit("#a8b4dc").round(18.0).gloss(0.5);
    a.obj(&limb(&line(&[tail, mix2(tail, head, 0.5), head]), |u| lerp(34.0, 52.0 * lerp(1.0, 1.5, out), u), 0.3, 0.0), &body, 7.0);
    a.with(Aff::at(head, tilt, big, big), |a| {
        let w = 7.0 / big.sqrt();
        a.obj(&board(-33.0, -6.0, 66.0, 26.0, 1.0, 2), &Mat::new("#f0c04c").shade("#b8703c", "#5e2c3c").round(9.0), w);
        let ball = oval(p(0.0, -42.0), 46.0, 47.0);
        a.obj(&ball, &Mat::new("#8c92b4").shade("#54567c", "#2c2a4c").lit("#e4eaff").round(44.0).gloss(0.4), w);
        // the wire over it, bent like the ball
        a.clip(&ball, |a| {
            for i in -3..=3 {
                let x = i as f32 * 15.0;
                let c = hex("#3a3a5c");
                a.pen(&line(&[p(x * 0.35, -92.0), p(x * 1.05, -42.0), p(x * 0.35, 8.0)]), 3.0, c);
                a.pen(&line(&[p(-50.0, -42.0 + x * 0.8), p(0.0, -42.0 + x * 1.05 + 5.0), p(50.0, -42.0 + x * 0.8)]), 3.0, c);
            }
        });
    });
}
/// The gestures, one after the other. In a longer speech they come round again.
fn gesture(n: usize) -> Pose {
    let who = who();
    let base = |yaw: f32| Pose::stand(p(W / 2.0, FEET), SIZE, yaw);
    let f = who.face_at(&base(0.0));
    let at = |x: f32, y: f32| p(f[0] + x * SIZE, f[1] + y * SIZE);
    let mut q = base([0.16, -0.22, 0.2, 0.3, -0.3, 0.1, 0.24, -0.24, 0.2, -0.12][n % 10]);
    q.arms = [[0.7, 0.25, 1.3, -0.2, 0.0, 0.0]; 2];
    q.face = Face { smile: 0.6, brow: 0.2, ..Face::CALM };
    let put = |q: &mut Pose, i: usize, to: P, grip: Hand| {
        q.grip[i] = grip;
        who.touch(q, i, to);
    };
    // a hand that has nothing to do leans on the desk, behind its edge
    let low = [at(-175.0, 480.0), at(175.0, 480.0)];
    match n % 10 {
        // hello
        0 => {
            q.face = Face { open: 0.3, ..Face::JOY };
            q.head = [-0.1, 0.03, 0.12];
            put(&mut q, 0, at(-215.0, 20.0), OPEN);
            put(&mut q, 1, low[1], REST);
        }
        // not that
        1 => {
            q.face = Face { smile: 0.2, brow: 0.5, ..Face::CALM };
            q.head = [0.16, 0.02, -0.1];
            put(&mut q, 0, at(-190.0, 250.0), OPEN);
            put(&mut q, 1, at(200.0, 240.0), OPEN);
        }
        // me
        2 => {
            q.head = [-0.12, -0.05, 0.1];
            put(&mut q, 0, at(-42.0, 285.0), OPEN.to(&REST, 0.4));
            put(&mut q, 1, low[1], REST);
        }
        // one thing after the other
        3 => {
            q.head = [0.1, -0.03, 0.08];
            q.face = Face { brow: 0.6, ..q.face };
            put(&mut q, 0, at(-196.0, 96.0), POINT);
            put(&mut q, 1, low[1], REST);
        }
        // writes on a board
        4 => {
            q.head = [-0.1, 0.06, -0.08];
            q.face = Face { smile: 0.5, ..q.face }.look(-0.7, -0.4);
            put(&mut q, 0, at(-220.0, 60.0), PINCH);
            put(&mut q, 1, low[1], REST);
        }
        // shines
        5 => {
            q.head = [0.0, 0.08, 0.05];
            q.face = Face { open: 0.4, eyes: 1.15, ..Face::JOY };
            put(&mut q, 0, at(-220.0, 70.0), OPEN);
            put(&mut q, 1, at(220.0, 70.0), OPEN);
        }
        // yes!
        6 => {
            q.head = [-0.1, 0.04, -0.1];
            q.face = Face { squint: 0.4, ..Face::JOY };
            put(&mut q, 0, low[0], REST);
            put(&mut q, 1, at(205.0, 90.0), FIST);
        }
        // types
        7 => {
            q.lean = 0.05;
            q.head = [0.12, -0.16, 0.05];
            q.face = Face { ..q.face }.look(0.0, 0.7);
            q.arms[0][4] = -0.5;
            q.arms[1][4] = -0.3;
            put(&mut q, 0, at(-95.0, 405.0), REST);
            put(&mut q, 1, at(95.0, 375.0), REST);
        }
        // into the microphone
        8 => {
            q.head = [-0.1, -0.02, 0.1];
            q.face = Face { smile: 0.8, ..q.face };
            put(&mut q, 0, at(-88.0, 225.0), FIST);
            put(&mut q, 1, low[1], REST);
        }
        // and now you: the microphone goes to the one who watches
        _ => {
            q.lean = 0.07;
            q.head = [0.06, -0.03, -0.14];
            q.face = Face { brow: 0.8, smile: 0.9, eyes: 1.1, ..Face::CALM };
            put(&mut q, 0, at(-70.0, 330.0), FIST);
            put(&mut q, 1, low[1], REST);
        }
    }
    q
}
fn act(t: f32) -> Pose {
    static KEYS: OnceLock<Vec<(f32, Pose)>> = OnceLock::new();
    let keys = KEYS.get_or_init(|| {
        let mut keys: Vec<(f32, Pose)> = vec![];
        let last = cues().len() - 1;
        for (n, from) in cues().iter().enumerate() {
            let q = gesture(n);
            let next = if n < last { cues()[n + 1] } else { talk().seconds() + 9.0 };
            // it is there with the first loud syllable and stays until shortly before the next one begins
            let mut there = START + from + 0.16;
            if n > 0 && mike(n) != mike(n - 1) {
                // the microphone lies behind the edge of the desk
                let mut down = keys[keys.len() - 1].1;
                down.head[1] -= 0.08;
                down.face = down.face.look(-0.3, 0.6);
                down.grip[0] = FIST;
                let f = who().face_at(&down);
                who().touch(&mut down, 0, p(f[0] - 120.0 * SIZE, f[1] + 520.0 * SIZE));
                keys.push((START + from - 0.02, down));
                there += 0.16;
            }
            keys.push((there, q));
            if n % 10 == 8 && next - from > 1.6 {
                // in a longer phrase she looks at it once
                let mut at_it = q;
                at_it.head = [-0.22, -0.1, 0.14];
                at_it.face = Face { brow: 0.7, ..q.face }.look(-0.3, 0.7);
                keys.push((START + lerp(*from, next, 0.42), q));
                keys.push((START + lerp(*from, next, 0.56), at_it));
                keys.push((START + lerp(*from, next, 0.66), at_it));
                keys.push((START + lerp(*from, next, 0.8), q));
            } else {
                keys.push(((START + next - 0.3).max(there + 0.35 * (START + next - there)), q));
            }
        }
        keys
    });
    let mut q = play(keys, t).alive(t, 0.0);
    let t = t - START;
    let n = cues().iter().rposition(|c| t >= c - 0.1).unwrap_or(0);
    let u = (t - cues()[n]).max(0.0);
    match n % 10 {
        // the hand waves from the elbow, the wrist comes a little later
        0 => {
            q.arms[0][3] += 0.22 * (u * 17.0).sin();
            q.arms[0][4] += 0.2 * (u * 17.0 - 0.9).sin();
        }
        1 => q.head[0] += 0.13 * (u * 11.0).sin() * (-u * 1.6).exp(),
        4 => {
            q.arms[0][2] += 0.1 * (u * 13.0).sin();
            q.arms[0][3] += 0.1 * (u * 21.0).cos();
        }
        7 => {
            for i in 0..2 {
                q.arms[i][2] += 0.07 * ((u * 15.0 + i as f32 * PI).sin()).max(0.0);
            }
        }
        _ => {}
    }
    talk().on(q, t)
}

// ---- where she is ----

/// A sheet of the size of the film in some look, with the light of the room.
fn sheet(l: Look, scale: f32) -> Art {
    let mut a = Art::styled(l, W as usize, H as usize, scale);
    a.ambient = [0.34, 0.33, 0.46];
    a.lamps = vec![
        Lamp { at: [150.0, 420.0, 620.0], color: [1.0, 0.86, 0.64], power: 1.15, reach: 1500.0 },
        Lamp { at: [1040.0, 900.0, 260.0], color: [0.5, 0.66, 1.0], power: 0.55, reach: 700.0 },
    ];
    a
}
const PANE: [f32; 4] = [690.0, 560.0, 375.0, 560.0];
fn room(a: &mut Art) {
    let ink = a.style.ink;
    a.style.ink = mixc(ink, hex("#4a4468"), 0.5);
    a.fill(&board(-20.0, -20.0, W + 40.0, H + 40.0, 0.0, 1), |q| {
        let lamp = 1.0 - smooth(0.0, 900.0, dist(q, p(180.0, 560.0)));
        (mixc(hex("#3a3f63"), hex("#8c6a78"), lamp * 0.85), 1.0)
    });
    let mut r = Rng::new(3);
    for i in 0..220 {
        let q = p(r.r(0.0, W), r.r(0.0, DESK));
        let l = line(&[q, p(q[0] + r.r(20.0, 60.0), q[1] + r.r(-8.0, 8.0)), p(q[0] + r.r(80.0, 130.0), q[1] + r.r(-14.0, 14.0))]);
        a.brush(&l, &Brush::new(["#5a5478", "#4a4a70", "#7a6078"][i as usize % 3], 22.0).a(0.16).dry(0.7).seed(i));
    }
    if a.style.shade == Shade::Paper {
        // here the wall is what it would be on a table: sheets of card, one over the other, each with a torn edge
        for (i, (c, y0, dip)) in
            [("#5c5480", 250.0, 90.0), ("#4c4a76", 640.0, -110.0), ("#3e4068", 1040.0, 130.0), ("#33365c", 1330.0, -60.0)].into_iter().enumerate()
        {
            let i = i as i32;
            let mut rim: Vec<P> = (0..=60)
                .map(|k| {
                    let x = -30.0 + k as f32 * 19.0;
                    p(x, y0 + dip * (x / W * PI).sin() + 26.0 * (fbm(x / 60.0, i as f32 * 7.0, 3) - 0.5) + 9.0 * (hash(k, i, 4) - 0.5))
                })
                .collect();
            rim.extend([p(W + 30.0, H + 30.0), p(-30.0, H + 30.0)]);
            let s = Shape { pts: rim, closed: true };
            a.soft(&s.mv(0.0, -16.0), hex("#120c24"), 0.6, 16.0);
            a.tone(&s.mv(0.0, -7.0), hex("#cfc4d8"), 1.0);
            a.paint(&s, &Mat::new(c).seed(i));
        }
    }
    // the window: roofs under the evening sky
    let [x, y, w, h] = PANE;
    a.soft(&board(x - 26.0, y - 20.0, w + 64.0, h + 60.0, 0.0, 1), hex("#1c1838"), 0.5, 22.0);
    a.obj(&board(x - 22.0, y - 22.0, w + 44.0, h + 44.0, 1.5, 4), &Mat::new("#c9b49a").round(8.0), 6.0);
    let pane = board(x, y, w, h, 0.0, 1);
    a.fill(&pane, |q| (mixc(hex("#28386e"), hex("#e8a07c"), smooth(0.25, 1.0, (q[1] - y) / h).powf(1.6)), 1.0));
    a.clip(&pane, |a| {
        for (i, (rx, ry, rw)) in [(690.0, 960.0, 130.0), (800.0, 900.0, 120.0), (900.0, 985.0, 150.0)].into_iter().enumerate() {
            let roof = cut(&[p(rx - 14.0, ry), p(rx + rw * 0.5, ry - 74.0), p(rx + rw + 14.0, ry)], 1.0, i as i32);
            a.obj(&board(rx, ry, rw, 300.0, 1.0, i as i32), &Mat::new(["#5a4a78", "#4a4270", "#66507c"][i]).round(6.0), 3.0);
            a.obj(&roof, &Mat::new("#e6e4f2").shade("#a8a8d0", "#7a78a8").round(8.0), 3.0);
            for k in 0..4 {
                let c = p(rx + rw * (0.28 + 0.42 * (k % 2) as f32), ry + 44.0 + 66.0 * (k / 2) as f32);
                if (k + i) % 3 != 0 {
                    a.obj(&board(c[0] - 13.0, c[1] - 17.0, 26.0, 34.0, 0.5, 1), &Mat::new("#ffd27a").glow(0.7), 2.4);
                }
            }
        }
    });
    for l in [[p(x + w * 0.5, y), p(x + w * 0.5, y + h)], [p(x, y + h * 0.42), p(x + w, y + h * 0.42)]] {
        a.pen(&line(&l), 15.0, ink);
        a.pen(&line(&l), 10.0, hex("#d8c4a8"));
    }
    a.obj(&board(x - 44.0, y + h + 18.0, w + 88.0, 30.0, 1.5, 4), &Mat::new("#dcc8aa").round(9.0), 6.0);
    // drawings on the wall
    let sketches = [(150.0, 660.0, -0.05), (375.0, 720.0, 0.04), (120.0, 930.0, 0.03)];
    for (i, (sx, sy, turn)) in sketches.into_iter().enumerate() {
        a.with(Aff::at(p(sx, sy), turn, 1.0, 1.0), |a| {
            let s = board(-78.0, -100.0, 156.0, 200.0, 2.0, i as i32);
            a.soft(&s.mv(8.0, 10.0), hex("#1c1838"), 0.45, 9.0);
            a.obj(&s, &Mat::new("#f6ead2").shade("#cdb79a", "#8f7a78").round(4.0).seed(i as i32), 4.0);
            let c = hex("#3a3040");
            match i {
                0 => {
                    let head =
                        blob(&[p(-44.0, -20.0), p(-40.0, -56.0), p(-18.0, -36.0), p(18.0, -36.0), p(40.0, -56.0), p(44.0, -20.0), p(0.0, 34.0)]);
                    a.pen(&head, 5.0, c);
                    a.tone(&oval(p(-17.0, -12.0), 5.0, 7.0), c, 1.0);
                    a.tone(&oval(p(17.0, -12.0), 5.0, 7.0), c, 1.0);
                    a.pen(&line(&[p(-8.0, 9.0), p(0.0, 14.0), p(8.0, 9.0)]), 4.0, c);
                }
                1 => {
                    a.soft(&oval(p(24.0, -44.0), 22.0, 22.0), hex("#e8684c"), 0.9, 2.0);
                    for (k, dy) in [0.0, 34.0].into_iter().enumerate() {
                        let k = k as f32;
                        a.pen(&line(&[p(-62.0, 30.0 + dy), p(-20.0 + 20.0 * k, -16.0 + dy), p(20.0, 24.0 + dy), p(62.0, 6.0 + dy)]), 5.0, c);
                    }
                }
                _ => {
                    a.pen(&line(&[p(0.0, 66.0), p(-4.0, 10.0), p(3.0, -30.0)]), 5.0, c);
                    for (k, s) in [(-20.0, -1.0), (0.0, 1.0), (24.0, -1.0)] {
                        let l = blob(&[p(0.0, k), p(s * 30.0, k - 26.0), p(s * 50.0, k - 22.0), p(s * 28.0, k)]);
                        a.tone(&l, hex("#5a9a6c"), 0.85);
                        a.pen(&l, 3.6, c);
                    }
                }
            }
            a.obj(&oval(p(0.0, -88.0), 8.0, 8.0), &Mat::new("#e0503c").round(8.0), 3.0);
        });
    }
    // a shelf with paint and books
    a.soft(&board(30.0, 1206.0, 375.0, 40.0, 0.0, 1), hex("#1c1838"), 0.5, 16.0);
    let mut bx = 60.0;
    for (i, (bw, bh, c)) in
        [(34.0, 150.0, "#c8503c"), (26.0, 168.0, "#e0b45a"), (40.0, 138.0, "#4a7a8c"), (30.0, 158.0, "#8a5a8c")].into_iter().enumerate()
    {
        a.obj(&board(bx, 1180.0 - bh, bw, bh, 1.5, i as i32), &Mat::new(c).round(9.0).seed(i as i32), 4.5);
        a.pen(&line(&[p(bx + 6.0, 1206.0 - bh), p(bx + bw - 6.0, 1206.0 - bh)]), 4.0, hex("#f6e6c0"));
        bx += bw + 3.0;
    }
    let pot = cut(&[p(238.0, 1110.0), p(375.0, 1110.0), p(316.0, 1180.0), p(252.0, 1180.0)], 1.0, 2);
    for (k, (dx, dy)) in [(-66.0, -70.0), (-34.0, -118.0), (8.0, -136.0), (46.0, -110.0), (72.0, -58.0)].into_iter().enumerate() {
        let (r, e) = (p(284.0, 1112.0), p(284.0 + dx, 1112.0 + dy));
        let m = mix2(r, e, 0.55);
        let n = p(-dy * 0.17, dx * 0.17);
        let l = blob(&[r, p(m[0] + n[0], m[1] + n[1]), e, p(m[0] - n[0], m[1] - n[1])]);
        a.obj(&l, &Mat::new(["#4f8f5c", "#6faa62"][k % 2]).round(12.0).seed(k as i32), 4.0);
    }
    a.obj(&pot, &Mat::new("#c8694a").round(26.0), 5.0);
    a.obj(&board(24.0, 1180.0, 350.0, 26.0, 1.5, 5), &Mat::new("#a8744c").round(8.0).flow(0.0, 120.0, 5.0), 5.5);
    a.style.ink = ink;
}
/// Paper lamps on a string, each breathing in its own time.
fn garland(a: &mut Art, t: f32) {
    let string = line(&[p(-60.0, 60.0), p(160.0, 128.0), p(420.0, 150.0), p(640.0, 122.0), p(830.0, 150.0), p(1140.0, 40.0)]);
    a.pen(&string, 5.0, mixc(a.style.ink, hex("#4a4468"), 0.4));
    for i in 0..8 {
        let q = string.at(0.07 + 0.123 * i as f32);
        let on = 0.72 + 0.28 * (t * (1.1 + 0.3 * hash(i, 1, 4)) + i as f32 * 1.7).sin();
        let c = ["#ffb84a", "#ff7a5a", "#ffe08a", "#7fd0c0"][i as usize % 4];
        a.glow(p(q[0], q[1] + 30.0), 130.0, hex(c), 0.34 * on);
        a.with(Aff::at(q, 0.05 * (t * 1.3 + i as f32).sin(), 1.0, 1.0), |a| {
            a.obj(&board(-8.0, 0.0, 16.0, 14.0, 0.5, i), &Mat::new("#4a4468").round(4.0), 3.0);
            let bulb = blob(&[p(-9.0, 12.0), p(9.0, 12.0), p(17.0, 34.0), p(0.0, 54.0), p(-17.0, 34.0)]);
            a.obj(&bulb, &Mat::new(c).round(14.0).glow(0.35 + 0.6 * on), 4.0);
        });
    }
}
/// The desk is in front of her.
fn desk(a: &mut Art) {
    let top = cut(&[p(-30.0, DESK + 26.0), p(W + 30.0, DESK), p(W + 30.0, H + 30.0), p(-30.0, H + 30.0)], 2.0, 3);
    a.obj(&top, &Mat::new("#a86a44").shade("#6e3c3c", "#3e2238").lit("#e8b078").round(20.0).flow(0.0, 260.0, 7.0).rough(0.5), 8.0);
    let mut r = Rng::new(9);
    for i in 0..26 {
        let q = p(r.r(-40.0, W), r.r(DESK + 60.0, H));
        let l = line(&[q, p(q[0] + 160.0, q[1] + r.r(-7.0, 7.0)), p(q[0] + r.r(240.0, 420.0), q[1] + r.r(-5.0, 5.0))]);
        a.brush(&l, &Brush::new("#6e3c3c", r.r(2.5, 6.0)).a(0.5).dry(0.4).seed(i));
    }
    // a sheet with the plan of a face
    a.with(Aff::at(p(600.0, 1770.0), -0.05, 1.0, 1.0), |a| {
        let s = cut(&[p(-210.0, -90.0), p(180.0, -90.0), p(250.0, 190.0), p(-280.0, 190.0)], 1.5, 2);
        a.soft(&s.mv(8.0, 14.0), hex("#2a1430"), 0.5, 10.0);
        a.obj(&s, &Mat::new("#f8eed8").shade("#d3bda4", "#94808a").round(4.0), 5.0);
        let c = hex("#4a6a9c");
        a.pen(&oval(p(-20.0, 26.0), 92.0, 76.0), 4.0, c);
        a.pen(&line(&[p(-20.0, -64.0), p(-24.0, 26.0), p(-22.0, 118.0)]), 3.0, c);
        a.pen(&line(&[p(-124.0, 30.0), p(-20.0, 42.0), p(84.0, 30.0)]), 3.0, c);
    });
    // brushes in a jar
    a.soft(&oval(p(930.0, 1800.0), 100.0, 22.0), hex("#2a1430"), 0.55, 12.0);
    for (i, (dx, dy, c)) in
        [(-52.0, -190.0, "#e0b45a"), (-12.0, -236.0, "#c8503c"), (28.0, -204.0, "#4a8a8c"), (62.0, -170.0, "#e8d8b8")].into_iter().enumerate()
    {
        let (from, to) = (p(930.0 + dx * 0.3, 1720.0), p(930.0 + dx, 1700.0 + dy));
        a.obj(&limb(&line(&[from, mix2(from, to, 0.5), to]), |_| 7.0, 0.0, 0.0), &Mat::new(c).round(6.0), 4.5);
        let n = [(to[0] - from[0]) / 240.0, (to[1] - from[1]) / 240.0];
        let tip = blob(&[p(to[0] - 11.0, to[1] + 4.0), p(to[0] + n[0] * 46.0, to[1] + n[1] * 46.0), p(to[0] + 11.0, to[1] + 4.0)]);
        a.obj(&tip, &Mat::new(["#5a3434", "#2f6b8c", "#e8a02c", "#7a3a5c"][i]).round(8.0), 4.0);
    }
    let jar = cut(&[p(862.0, 1650.0), p(998.0, 1650.0), p(986.0, 1804.0), p(874.0, 1804.0)], 1.5, 3);
    a.obj(&jar, &Mat::new("#d8dce4").shade("#8f96b4", "#565a84").round(40.0), 6.5);
    a.obj(&cut(&[p(866.0, 1700.0), p(994.0, 1700.0), p(990.0, 1750.0), p(870.0, 1750.0)], 1.0, 3), &Mat::new("#c8503c").round(40.0), 4.5);
    // a mug
    a.soft(&oval(p(170.0, 1830.0), 130.0, 24.0), hex("#2a1430"), 0.55, 12.0);
    a.obj(&tube(&arc(p(262.0, 1748.0), 44.0, 46.0, -1.4, 1.5), |_| 11.0), &Mat::new("#f0c04c").round(9.0), 6.0);
    a.obj(
        &cut(&[p(76.0, 1660.0), p(262.0, 1660.0), p(250.0, 1836.0), p(90.0, 1836.0)], 1.5, 3),
        &Mat::new("#f0c04c").shade("#b8703c", "#5e2c3c").round(56.0),
        6.5,
    );
    a.obj(&oval(p(169.0, 1661.0), 93.0, 21.0), &Mat::new("#8a4a34").shade("#54283a", "#2e1630").round(10.0), 6.0);
}
/// The two sheets of a look, painted when it is needed for the first time.
fn sheets(l: Look, scale: f32) -> &'static (Art, Art) {
    static ALL: Mutex<Vec<(&str, &(Art, Art))>> = Mutex::new(vec![]);
    let mut all = ALL.lock().unwrap();
    if let Some(s) = all.iter().find(|s| s.0 == l.name) {
        return s.1;
    }
    let mut back = sheet(l, scale);
    room(&mut back);
    // paper and pixels are sharp everywhere
    back.defocus(if ["papercut", "pixel"].contains(&l.name) { 0.0 } else { 3.0 });
    let mut front = sheet(l, scale);
    front.track();
    desk(&mut front);
    let new: &'static (Art, Art) = Box::leak(Box::new((back, front)));
    all.push((l.name, new));
    new
}

// ---- the look follows the words ----

/// Which look it is at `t`, and when it came. Who says "neon" is neon until the sentence is over.
fn look_at(t: f32) -> (Look, f32) {
    let names = [
        ("paper", "papercut"),
        ("clay", "clay"),
        ("flat", "flat"),
        ("watercolo", "watercolor"),
        ("comic", "comic"),
        ("engrav", "engraving"),
        ("print", "print"),
        ("chalk", "chalk"),
        ("neon", "neon"),
        ("pixel", "pixel"),
        ("cartoon", "cartoon"),
        ("бумаг", "papercut"),
        ("мелом", "chalk"),
        ("неон", "neon"),
        ("пиксел", "pixel"),
    ];
    let (mut is, mut since, mut over) = (now(), -9.0, false);
    for (from, _, word) in talk().text.iter().take_while(|w| w.0 + START <= t) {
        if over {
            (is, since) = (now(), if is.name == now().name { since } else { from + START });
        }
        let plain = word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        if let Some(n) = names.iter().find(|n| plain.starts_with(n.0)) {
            (is, since) = (look(n.1), from + START);
        }
        over = word.ends_with(['.', '!', '?', '…']);
    }
    (is, since)
}
/// The moments when the look changes.
fn changes() -> Vec<f32> {
    let mut all = vec![];
    for w in &talk().text {
        let (_, since) = look_at(w.0 + START + 0.001);
        if since > 0.0 && all.last() != Some(&since) {
            all.push(since);
        }
    }
    all
}

/// The words, the one that is spoken now in another colour.
fn captions(a: &mut Art, t: f32) {
    let f = FONT.get_or_init(|| Font::find("sans bold"));
    let Some(l) = talk().line(t - START, 24) else { return };
    let text = l.words.iter().map(|w| w.2.as_str()).collect::<Vec<_>>().join(" ");
    let mut size = 104.0;
    while f.wrap(&text, size, 900.0).lines().any(|l| f.width(l, size) > 930.0) || (size > 70.0 && f.wrap(&text, size, 900.0).lines().count() > 2) {
        size *= 0.94;
    }
    let text = f.wrap(&text, size, 900.0);
    let show = lerp(0.8, 1.0, 1.0 - (-(t - START - l.from) * 22.0).exp());
    let top = 375.0 - (text.lines().count() as f32 - 1.0) * size * 0.58;
    let letters = f.letters(&text, p(W / 2.0, top), size);
    // where only lines shine a dark edge would shine as well
    let old = a.style;
    if old.shade == Shade::Neon {
        a.style = look("flat");
    }
    let whole = Aff::at(p(W / 2.0, 375.0), 0.0, show, show).mul(Aff::at(p(-W / 2.0, -375.0), 0.0, 1.0, 1.0));
    // the letters word by word
    let mut k = 0;
    for (n, w) in l.words.iter().enumerate() {
        let long = w.2.chars().filter(|c| !c.is_whitespace()).count();
        let mine = &letters[k.min(letters.len())..(k + long).min(letters.len())];
        k += long;
        if mine.is_empty() {
            continue;
        }
        let next = l.words.get(n + 1).map_or(w.1 + 0.15, |w| w.0);
        let since = t - START - w.0;
        let on = since >= 0.0 && t - START < next;
        let jump = if since > 0.0 { 0.13 * (-since * 9.0).exp() * (since * 20.0).sin().max(-0.4) } else { 0.0 };
        let mid = p((mine[0].at[0] + mine[mine.len() - 1].at[0]) / 2.0, mine[0].at[1] - size * 0.35);
        let m = if on { Mat::new("#ffcf3c").lit("#fff0a0") } else { Mat::new("#fff6e4") };
        let grow = 1.0 + 0.8 * jump;
        a.with(whole.mul(Aff::at(mid, 0.0, grow, grow)), |a| {
            for (i, l) in mine.iter().enumerate() {
                let s = l.body.mv(l.at[0] - mid[0], l.at[1] - mid[1]);
                a.soft(&s.mv(0.0, 8.0), hex("#140c22"), 0.55, 9.0);
                a.with(Aff::at(p(l.at[0] - mid[0], l.at[1] - mid[1]), 0.0, 1.0, 1.0), |a| {
                    for s in &l.lines {
                        a.pen(s, 17.0, hex("#1a1028"));
                    }
                    a.steady(700 + i as i32, |a| a.glyph(l, &m.round(10.0), 0.0))
                });
            }
        });
    }
    a.style = old;
}

fn paint(l: Look, t: f32, scale: f32) -> Art {
    let (back, front) = sheets(l, scale);
    let mut a = sheet(l, scale);
    a.time = t;
    // the camera comes a little nearer with every sentence
    let n = cues().iter().rposition(|c| t - START >= c - 0.02).unwrap_or(0);
    let near = [1.0, 1.0, 1.12, 1.12, 1.04, 1.04, 1.04, 1.0, 1.0, 1.14][n % 10];
    let zoom = near * (1.0 + 0.012 * (t - cues()[n]).clamp(0.0, 4.0));
    let at = p(W / 2.0, H / 2.0);
    a.camera(p(W / 2.0, H / 2.0), zoom);
    a.lay_at(back, |q| mix2(at, q, lerp(1.0, zoom, 0.45)));
    // it snows behind the glass
    let [x, y, w, h] = PANE;
    let far = zoom / lerp(1.0, zoom, 0.45);
    a.with(Aff::at(mix2(at, p(0.0, 0.0), 1.0 / far), 0.0, 1.0 / far, 1.0 / far), |a| {
        a.clip(&board(x, y, w, h, 0.0, 1), |a| {
            for i in 0..46 {
                let r = |k: i32| hash(i, k, 21);
                let v = (r(1) + t * (0.1 + 0.08 * r(2))).fract();
                let q = p(x + (r(3) * w + (t * 0.9 + r(4) * 9.0).sin() * 14.0 + v * 40.0).rem_euclid(w), y - 12.0 + v * (h + 24.0));
                let bar = (q[0] - x - w * 0.5).abs() < 9.0 || (q[1] - y - h * 0.42).abs() < 9.0;
                if !bar {
                    a.soft(&oval(q, 3.0 + 4.0 * r(5), 3.0 + 4.0 * r(5)), hex("#f4f4ff"), 0.85, 2.0);
                }
            }
        });
    });
    garland(&mut a, t);
    who().draw_holding(&mut a, t, act, |a| microphone(a, t));
    a.lay_at(front, |q| mix2(at, q, 1.0 / lerp(1.0, zoom, 0.25)));
    // steam: two ribbons that rise out of the mug and thin out
    let mug = mix2(at, p(169.0, 1652.0), lerp(1.0, zoom, 1.25) / zoom);
    for i in 0..2 {
        let i = i as f32;
        let q = |v: f32| p(mug[0] - 26.0 + 52.0 * i + (v * 5.0 - t * 2.3 + i * 2.4).sin() * (6.0 + 30.0 * v), mug[1] - v * (210.0 + 50.0 * i));
        let l = line(&(0..7).map(|k| q(k as f32 / 6.0)).collect::<Vec<_>>());
        for (part, k) in [(0.0, 0.4), (0.3, 0.3), (0.55, 0.18)] {
            a.soft(&tube(&l.part(part, part + 0.45), |v| (9.0 + 20.0 * part) * (v * PI).sin().max(0.05)), hex("#fff0dc"), k, 7.0);
        }
    }
    a.camera(p(W / 2.0, H / 2.0), 1.0);
    captions(&mut a, t);
    a.bloom(0.75, 26.0, 0.35);
    a.finish(0.45, 0.04, 0.35, (t * 12.0) as i32);
    a
}

/// The new look comes in its own way: paper is torn, chalk is rubbed on, neon flashes up, pixels fall into place, paint comes with a broad brush.
/// `a` is the new picture, `b` the old one, `u` how far it is.
fn arrive(a: &mut Art, b: &Art, l: Look, u: f32) {
    let (w, h) = (a.w, a.h);
    for i in 0..a.px.len() {
        // the picture is one wide, and as high as it is
        let (x, y) = ((i % w) as f32 / w as f32, (i / w) as f32 / w as f32);
        let high = h as f32 / w as f32;
        let down = (0.85 * y / high + 0.15 * x).clamp(0.0, 1.0);
        // how long ago the edge went over this place; the light it brings
        let (past, shine) = match l.name {
            "papercut" => {
                let torn = 0.05 * (fbm(x * 5.0, y * 1.6, 5) - 0.5) + 0.012 * (noise(x * 60.0, y * 60.0, 6) - 0.5);
                let past = u * 1.25 - 0.1 - (down + torn);
                // the white core of the sheet, and its shadow on what lies below
                let core = 0.012 + 0.012 * noise(x * 24.0, y * 24.0, 7);
                if (0.0..core).contains(&past) {
                    a.px[i] = [0.97, 0.95, 0.9];
                    continue;
                }
                (past, if past < 0.0 { -0.55 * smooth(-0.045, 0.0, past) } else { 0.0 })
            }
            "chalk" => {
                // strokes to and fro, one below the other
                let row = (y * 13.0 - x * 2.2).floor();
                let along = if row as i32 % 2 == 0 { x } else { 1.0 - x };
                let when = (row + 2.2 + along) / (13.0 * high + 2.2);
                let rub = 0.1 * (fbm(x * 9.0 + y * 20.0, y * 70.0 - x * 12.0, 8) - 0.5);
                (u * 1.15 - (when + rub), 0.0)
            }
            "neon" => {
                let far = ((x - 0.5).powi(2) + (y - high * 0.45).powi(2)).sqrt();
                let past = u * 1.35 - far;
                (past, 0.9 * smooth(0.22, 0.0, past) * (1.0 - u * 0.6))
            }
            "pixel" => {
                let (cx, cy) = ((x * 12.0).floor(), (y * 12.0).floor());
                let late = 0.45 * hash(cx as i32, cy as i32, 9) + 0.55 * cy / (12.0 * high);
                (u * 1.05 - late, 0.0)
            }
            _ => {
                let hair = 0.12 * (noise(x * 26.0, 0.5, 5) - 0.5) + 0.05 * (noise(x * 110.0, y * 5.0, 6) - 0.5);
                (u * 1.25 - 0.12 - (down + hair), 0.0)
            }
        };
        if past < 0.0 {
            a.px[i] = b.px[i];
        }
        if shine < 0.0 {
            a.px[i] = a.px[i].map(|v| v * (1.0 + shine));
        } else if past >= 0.0 && shine > 0.0 {
            let c = hex("#9af4ff");
            a.px[i] = std::array::from_fn(|z| a.px[i][z] + c[z] * shine);
        }
    }
}

fn main() {
    Film { width: W as usize, height: H as usize, fps: 60, seconds: talk().seconds() + START + 1.2, look: look("painted") }.run(
        |t, scale| {
            let (l, since) = look_at(t);
            let mut a = paint(l, t, scale);
            let old = look_at(since - 0.01).0;
            let u = (t - since) / 0.26;
            if u < 1.0 && old.name != l.name {
                let b = paint(old, t, scale);
                arrive(&mut a, &b, l, u);
            }
            a
        },
        || {
            let long = talk().seconds() + START + 1.2;
            let mut s = Sound::new(long);
            const TEMPO: f32 = 100.0;
            let bar = 240.0 / TEMPO;
            let mut at = 0.0;
            for chords in ["Fmaj7 Dm7", "Bbmaj7 C7"].iter().cycle() {
                if at + bar * 2.0 > long {
                    break;
                }
                at = s.band(Feel::Stroll, at, TEMPO, chords, 0.8);
            }
            s.band(Feel::Stroll, at, TEMPO, "F:4", 0.8);
            s.voice(talk(), START);
            for c in changes() {
                s.whoosh(c - 0.12, 0.34, 500.0, 2600.0, 0.35, [-0.4, 0.4]);
            }
            Some(s)
        },
    );
}
