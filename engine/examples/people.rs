//! The cast: eight people walk down a sunny street, one of them is late and loses his hat. It flies through six portraits, and everybody
//! answers in their own way. Look here for hair, clothes, faces, moods, gestures, things in the hand, and for feet that stay where they are.
use dedraw::*;
use std::{f32::consts::PI, sync::OnceLock};

const TEMPO: f32 = 112.5;
const BEAT: f32 = 60.0 / TEMPO;
/// The street: two bars and a half. Every beat is a step.
const PASS: f32 = 10.0 * BEAT;
const END: f32 = 24.0 * BEAT;
/// The camera goes along, pixels a second at the wall. Nearer things pass faster, see `depth`.
const CAMERA: f32 = 132.0;
/// Where the wall meets the pavement.
const KERB: f32 = 806.0;
/// How they walk through the picture.
const YAW: f32 = 1.12;
/// The one who is late, when he looks at his watch, and when he runs.
const LATE: usize = 5;
const WATCH: f32 = 1.9;
const RUNS: f32 = 6.0 * BEAT;
/// The wind takes his hat, and it flies into the lens.
const OFF: f32 = 7.5 * BEAT;

/// How much bigger things are at this height of the picture: the pavement comes towards us.
fn depth(y: f32) -> f32 {
    0.92 + 0.42 * (y - KERB) / 274.0
}
/// Someone who walks: who, how big, where at the start, how many steps on a beat, and what they do on the way.
struct Walker {
    who: Person,
    size: f32,
    at: P,
    steps: f32,
    does: fn(&Person, &mut Pose, f32),
}
/// The way along the pavement in units of the figure. A step is 265 of them: one step on a beat, and every foot lands on a beat.
fn way(n: usize, t: f32) -> f32 {
    let walk = 265.0 * cast()[n].steps / BEAT;
    if n != LATE || t < RUNS {
        return walk * t;
    }
    // faster for half a second, then three steps of 575 on two beats
    let (more, z) = (575.0 * 1.5 / BEAT - walk, t - RUNS);
    walk * t + more * if z < 0.5 { z * z } else { z - 0.25 }
}
/// How many steps they have already gone.
const START: [f32; 8] = [0.35, 1.0, 0.0, 1.62, 0.2, 1.0, 0.0, 1.3];
/// Where they are in the picture. The ground under their feet passes with the camera, so the feet stay on it.
fn place(n: usize, t: f32) -> P {
    let w = &cast()[n];
    p(w.at[0] + way(n, t) * w.size * YAW.sin() - CAMERA * depth(w.at[1]) * t, w.at[1])
}
fn pose(n: usize, t: f32) -> Pose {
    let mut q = pose_of(n, t);
    if n != LATE {
        stare(n, &mut q, t);
    }
    q
}
fn pose_of(n: usize, t: f32) -> Pose {
    let w = &cast()[n];
    // everybody is somewhere else in the step, or it would be a parade
    let gone = way(n, t) + 265.0 * START[n];
    let mut q = Pose::walk(place(n, t), w.size, YAW, gone);
    if n == LATE && t > RUNS {
        q = q.to(&Pose::run(place(n, t), w.size, YAW, run_way(t)), seg(t, RUNS + 0.04, RUNS + 0.36));
    }
    (w.does)(&w.who, &mut q, t);
    q
}
/// The run takes over from the walk in the same place of the step.
fn run_way(t: f32) -> f32 {
    let same = way(LATE, RUNS + 0.2);
    way(LATE, t) - same + (same / 530.0 + 0.5 * START[LATE]).fract() * 1150.0
}
/// Somebody runs past: heads follow, hair and clothes fly after him.
fn stare(n: usize, q: &mut Pose, t: f32) {
    let ahead = place(LATE, t)[0] - place(n, t)[0];
    let on = smooth(-430.0, -210.0, ahead) * (1.0 - smooth(520.0, 900.0, ahead)) * smooth(RUNS, RUNS + 0.2, t) * if n < LATE { 1.0 } else { 0.0 };
    let past = smooth(-170.0, 330.0, ahead);
    q.head[0] = lerp(q.head[0], lerp(-1.15, 0.0, past), on);
    q.head[1] = lerp(q.head[1], 0.05, on);
    q.face = q.face.to(&Face { brow: 0.7, open: 0.16, eyes: 1.12, ..Face::CALM }.look(lerp(-0.7, 0.8, past), 0.1), on);
    // then they all see the hat
    let (up, me, hat) = (seg(t, OFF + 0.1, OFF + 0.45), who_at(n, q), thrown(t).0);
    let to = p(clamp1((hat[0] - me[0]) / 520.0), clamp1((hat[1] - me[1]) / 420.0));
    q.head[0] = lerp(q.head[0], 0.75 * to[0] - 0.35, up);
    q.head[1] = lerp(q.head[1], -0.3 * to[1], up);
    q.face = q.face.to(&Face { brow: 0.9, open: 0.35, eyes: 1.15, ..Face::JOY }.look(to[0], to[1]), up);
    q.wind = p(95.0 * smooth(-40.0, 90.0, ahead) * (1.0 - smooth(160.0, 620.0, ahead)), -8.0 * on);
}

fn who_at(n: usize, q: &Pose) -> P {
    cast()[n].who.face_at(q)
}
fn clamp1(v: f32) -> f32 {
    v.clamp(-1.0, 1.0)
}

/// A value that runs through `(moment, value)`, soft at every key.
fn keyed<const N: usize>(k: &[(f32, [f32; N])], t: f32) -> [f32; N] {
    let n = k.len();
    let i = k.iter().position(|q| q.0 > t).unwrap_or(n);
    if i == 0 || i == n {
        return k[i.min(n - 1)].1;
    }
    let (a, b) = (k[i - 1], k[i]);
    let (u, long) = ((t - a.0) / (b.0 - a.0), b.0 - a.0);
    // the speed at a key comes from its neighbours
    let slope = |j: usize| -> [f32; N] {
        std::array::from_fn(|z| if j == 0 || j == n - 1 { 0.0 } else { (k[j + 1].1[z] - k[j - 1].1[z]) / (k[j + 1].0 - k[j - 1].0) })
    };
    let (s, e) = (slope(i - 1), slope(i));
    let (u2, u3) = (u * u, u * u * u);
    std::array::from_fn(|z| {
        a.1[z] * (2.0 * u3 - 3.0 * u2 + 1.0) + s[z] * long * (u3 - 2.0 * u2 + u) + b.1[z] * (3.0 * u2 - 2.0 * u3) + e[z] * long * (u3 - u2)
    })
}

// ---- the hat ----

/// The hat as a thing: where the middle of its edge is, how large, and how it is turned (see `draw_hat`).
type Hats = (P, f32, [f32; 3]);
fn felt() -> Option<(Hat, Mat)> {
    Some((Hat::Brim, soft("#7a5c50")))
}
/// The hat alone, sitting on nobody. Its size counts for a head of 1.
fn free_hat(a: &mut Art, h: Hats) {
    let owner = Person { hat: felt(), head: 1.0, ..Person::new() };
    a.steady(90, |a| owner.draw_hat(a, h.0, h.1, h.2));
}
/// So large that its dark inside fills the picture.
const LENS: f32 = 13.0;
/// The wind takes it off his head: it stays behind him, turns over, and comes at us with the inside first.
fn thrown(t: f32) -> Hats {
    let u = (t - OFF).max(0.0);
    let (q, w) = (pose_of(LATE, OFF), &cast()[LATE]);
    let head = w.who.face_at(&q);
    let k = w.size * w.who.head;
    let long = PASS - OFF;
    let y = head[1] - 70.0 * k;
    let near = clamp01((u / long - 0.45) / 0.55).powi(3);
    let at = keyed(&[(0.0, [head[0], y]), (0.22, [head[0] + 150.0, y - 130.0]), (0.62, [head[0] + 20.0, y - 40.0]), (long, [960.0, 540.0])], u);
    let turn =
        keyed(&[(0.0, [YAW, 0.0, 0.1]), (0.25, [2.2, -0.9, -0.5]), (0.6, [4.4, 0.3, -0.2]), (0.9, [6.4, 1.0, 0.1]), (long, [7.4, 1.4, 0.0])], u);
    (p(at[0], at[1]), k * (LENS / k).powf(near), turn)
}

/// She drinks: the middle of the cup and how far it is tilted. The rim comes to the lips, and the hand goes with the cup.
fn sip(who: &Person, q: &Pose, t: f32) -> (P, f32) {
    let (k, f, lips) = (q.size, who.face_at(q), who.mouth_at(q));
    let tilt = -seg(t, 1.6, 2.0) * (1.0 - seg(t, 2.55, 2.8));
    let up = seg(t, 1.15, 1.6) * (1.0 - seg(t, 2.75, 3.2));
    let rim = Aff::at(p(0.0, 0.0), tilt, k, k).go(p(-31.0, -70.0));
    (mix2(p(f[0] + 132.0 * k, f[1] + 226.0 * k), p(lips[0] - rim[0], lips[1] - rim[1]), up), tilt)
}
/// Mother and child hold hands here.
fn hands(t: f32) -> P {
    let (a, b) = (place(LATE + 1, t), place(LATE + 2, t));
    p((a[0] + b[0]) / 2.0 + 8.0 + 9.0 * (t * PI / BEAT).sin(), a[1] - 322.0)
}

fn soft(c: &str) -> Mat {
    Mat::new(c).rough(0.2)
}
fn cast() -> &'static [Walker] {
    static CAST: OnceLock<Vec<Walker>> = OnceLock::new();
    CAST.get_or_init(|| {
        let base = Person::new();
        // a grown man has smaller eyes, no lashes and more brow
        let man = Person { eyes: 0.87, lashes: 0.0, brows: 1.5, head: 0.92, nose: 1.4, ..base };
        let dark = Mat::new("#8c5438").shade("#5a2c30", "#30141e").lit("#c88a5a").rough(0.05);
        let tan = Mat::new("#c98a62").shade("#8c4e44", "#4a2430").lit("#efbd8c").rough(0.05);
        vec![
            Walker {
                // has time
                who: Person {
                    hair: Mat::new("#d9d4da").shade("#8f86a0", "#4a4262").lit("#ffffff"),
                    wear: Wear::Coat,
                    top: soft("#8c5a8c"),
                    shirt: soft("#f0dcc0"),
                    low: Low::Skirt,
                    legs: Mat::new("#5a4a5c"),
                    hose: Some(soft("#8a7a94")),
                    hat: Some((Hat::Beanie, soft("#e8b04c"))),
                    shoes: Mat::new("#4a3444").rough(0.15),
                    scarf: Some(soft("#e8b04c")),
                    glasses: true,
                    age: 1.0,
                    eyes: 0.84,
                    lashes: 0.3,
                    head: 0.95,
                    nose: 1.3,
                    ..base
                },
                size: 0.72,
                at: p(1670.0, 986.0),
                steps: 1.0,
                does: |_, q, t| {
                    q.lean += 0.17;
                    q.head[1] += 0.16;
                    q.face = Face::CALM.look(0.4 * (t * 0.98).sin(), 0.0);
                },
            },
            Walker {
                // sees nothing but his phone
                who: Person {
                    style: Hair::Short,
                    hair: Mat::new("#2c2838").lit("#6a6a96"),
                    wear: Wear::Hoodie,
                    top: soft("#5a7fc0"),
                    legs: Mat::new("#4a4048"),
                    shoes: Mat::new("#d8483c").rough(0.15),
                    hat: Some((Hat::Cap, soft("#d8483c"))),
                    eyes: 0.95,
                    lashes: 0.15,
                    brows: 1.25,
                    ..base
                },
                size: 0.8,
                at: p(1310.0, 1010.0),
                steps: 1.0,
                does: |who, q, t| {
                    q.head[1] = -0.26;
                    q.face = Face::CALM.to(&Face::JOY, 0.7 * seg(t, 0.9, 1.2) * (1.0 - seg(t, 2.4, 2.7))).look(0.2, 0.9);
                    // it lies in his palm: the thumb on this side, the fingers behind it
                    q.grip[0] = HOLD;
                    q.arms[0] = [0.8, 0.1, 1.6, 0.0, 0.0, -1.2];
                    let f = who.face_at(q);
                    who.touch(q, 0, p(f[0] + 150.0 * q.size, f[1] + 168.0 * q.size));
                },
            },
            Walker {
                // sings, the head goes along
                who: Person {
                    style: Hair::Bald,
                    skin: tan,
                    top: soft("#b8483c"),
                    legs: Mat::new("#4a5468"),
                    shoes: Mat::new("#5a4650").rough(0.15),
                    build: 1.2,
                    age: 0.45,
                    nose: 2.0,
                    beard: true,
                    hair: Mat::new("#3a3038"),
                    hat: Some((Hat::Helmet, Mat::new("#f0b428"))),
                    ..man
                },
                size: 0.84,
                at: p(955.0, 986.0),
                steps: 1.0,
                does: |_, q, t| {
                    let note = (t * PI / BEAT).sin();
                    q.head[2] += 0.09 * note;
                    q.head[0] -= 0.2;
                    q.face = Face { squint: 0.4, brow: 0.35 + 0.3 * note, open: 0.35 + 0.25 * note, smile: 0.8, wide: 0.5, ..Face::CALM };
                },
            },
            Walker {
                // warms her hands, and drinks
                who: Person {
                    style: Hair::Long,
                    hair: Mat::new("#c8703a").lit("#ffc070"),
                    top: soft("#4c8c7c"),
                    low: Low::Skirt,
                    legs: soft("#c8794c"),
                    hose: Some(soft("#54405c")),
                    shoes: Mat::new("#a8583c").rough(0.15),
                    freckles: true,
                    ..base
                },
                size: 0.79,
                at: p(600.0, 1010.0),
                steps: 1.0,
                does: |who, q, t| {
                    let up = seg(t, 1.25, 1.7) * (1.0 - seg(t, 2.6, 3.0));
                    q.head[1] += 0.2 * seg(t, 1.6, 2.0) * (1.0 - seg(t, 2.55, 2.8)) - 0.08 * up;
                    q.face = Face { eyes: 0.85 * (1.0 - up), squint: 0.2 + 0.4 * up, open: 0.05 * up, wide: 0.4 - 0.3 * up, ..Face::CALM };
                    q.grip[0] = HOLD;
                    q.arms[0] = [0.8, 0.1, 1.6, 0.0, 0.0, -1.1];
                    let (cup, tilt) = sip(who, q, t);
                    who.touch(q, 0, Aff::at(cup, tilt, q.size, q.size).go(p(4.0, 2.0)));
                },
            },
            Walker {
                // greets us
                who: Person { scarf: Some(soft("#d8483c")), bag: Some(soft("#8c5a3c")), ..base },
                size: 0.78,
                at: p(230.0, 986.0),
                steps: 1.0,
                does: |who, q, t| {
                    let u = seg(t, 0.5, 0.9) * (1.0 - seg(t, 2.1, 2.5));
                    q.head[0] -= 0.75 * u;
                    // the hand is beside the face, not in front of it
                    let (f, mut w) = (who.face_at(q), *q);
                    w.arms[0] = [1.3, 0.3, 1.0, 0.0, 0.0, 0.0];
                    who.touch(&mut w, 0, p(f[0] + 178.0 * q.size, f[1] - 12.0 * q.size));
                    w.arms[0][2] += 0.2 * (t * 15.0).sin();
                    w.arms[0][4] += 0.2 * (t * 15.0 - 0.9).sin();
                    q.arms[0] = mix_arm(q.arms[0], w.arms[0], u);
                    q.grip[0] = q.grip[0].to(&OPEN, u);
                    q.face = Face::CALM.to(&Face::JOY, u);
                },
            },
            Walker {
                // is late
                who: Person {
                    style: Hair::Short,
                    hair: Mat::new("#6a4028").lit("#b87a48"),
                    skin: tan,
                    wear: Wear::Coat,
                    top: soft("#2f6b5c"),
                    legs: Mat::new("#4c4450"),
                    shoes: Mat::new("#8a5638").rough(0.15),
                    beard: true,
                    age: 0.3,
                    head: 0.88,
                    build: 1.3,
                    nose: 1.6,
                    hat: felt(),
                    ..man
                },
                size: 0.88,
                at: p(-330.0, 1010.0),
                steps: 1.0,
                does: |who, q, t| {
                    let look = seg(t, WATCH, WATCH + 0.45) * (1.0 - seg(t, RUNS - 0.05, RUNS + 0.15));
                    let shock = seg(t, WATCH + 0.75, WATCH + 0.87);
                    let run = seg(t, RUNS, RUNS + 0.3);
                    q.head[1] += lerp(-0.24, 0.1, shock) * look + 0.12 * run;
                    q.face =
                        Face::CALM.look(0.3 * look, 0.85 * look).to(&Face::WOW.look(0.35, 0.5), shock * (1.0 - run)).to(&Face::EFFORT, 0.6 * run);
                    let mut w = *q;
                    w.arms[1] = [1.0, 0.2, 1.5, -0.2, 0.0, 0.0];
                    w.grip[1] = PINCH;
                    let f = who.face_at(q);
                    who.touch(&mut w, 1, p(f[0] + 158.0 * q.size, f[1] + 40.0 * q.size));
                    q.arms[1] = mix_arm(q.arms[1], w.arms[1], look);
                    q.grip[1] = q.grip[1].to(&PINCH, look);
                    // where is it?
                    let gone = seg(t, OFF + 0.12, OFF + 0.3);
                    let mut w = *q;
                    w.arms[0] = [1.6, 1.1, 2.1, 0.0, 0.0, 0.0];
                    who.touch(&mut w, 0, p(f[0] - 40.0 * q.size, f[1] - 104.0 * q.size));
                    q.arms[0] = mix_arm(q.arms[0], w.arms[0], gone);
                    q.grip[0] = q.grip[0].to(&OPEN, gone);
                    q.face = q.face.to(&Face::WOW, gone);
                },
            },
            Walker {
                // laughs about it
                who: Person {
                    style: Hair::Tail,
                    hair: Mat::new("#38262c").lit("#8c5a50"),
                    skin: dark,
                    wear: Wear::Dress,
                    top: soft("#f0c04c"),
                    shirt: soft("#c8503c"),
                    lips: Some(hex("#d0485c")),
                    ..base
                },
                size: 0.79,
                at: p(-640.0, 990.0),
                steps: 1.0,
                does: |who, q, t| {
                    let fun = seg(t, RUNS + 0.35, RUNS + 0.65);
                    q.head[0] -= 0.25 * fun;
                    q.head[2] += 0.05 * fun * (t * 14.0).sin();
                    q.face = Face { look: [0.4, 0.7], ..Face::CALM }.to(&Face::LAUGH, fun);
                    q.grip[0] = CUP;
                    who.touch(q, 0, hands(t));
                },
            },
            Walker {
                // goes by her hand: shorter legs, more steps
                who: Person {
                    style: Hair::Curly,
                    skin: dark,
                    wear: Wear::Tee,
                    top: soft("#e86a50"),
                    low: Low::Shorts,
                    legs: soft("#3c6a8c"),
                    shoes: Mat::new("#f0c040").rough(0.15),
                    head: 1.25,
                    eyes: 1.12,
                    lashes: 0.4,
                    ..base
                },
                size: 0.58,
                at: p(-475.0, 990.0),
                steps: 0.79 / 0.58,
                does: |who, q, t| {
                    who.touch(q, 1, hands(t));
                    let see = seg(t, RUNS + 0.2, RUNS + 0.5);
                    q.head[1] += 0.12 * (1.0 - see);
                    q.face = Face::CALM.to(&Face::JOY, see).look(0.4, 0.0);
                    let mut w = *q;
                    w.grip[0] = POINT;
                    w.arms[0] = [1.55 + 0.06 * (t * 9.0).sin(), 0.1, 0.15, 0.0, 0.0, 0.0];
                    q.arms[0] = mix_arm(q.arms[0], w.arms[0], see);
                    q.grip[0] = q.grip[0].to(&POINT, see);
                },
            },
        ]
    })
}
fn mix_arm(a: [f32; 6], b: [f32; 6], u: f32) -> [f32; 6] {
    std::array::from_fn(|i| lerp(a[i], b[i], u))
}

/// Everything on the wall repeats after this many pixels.
const HOUSE: f32 = 1500.0;
/// The wall: painted once, wide enough for the whole way of the camera.
fn wall(a: &mut Art, long: f32) {
    a.style.ink = mixc(a.style.ink, hex("#c08a70"), 0.72); // far things have a pale outline, so that people stand out
    a.fill(&board(-10.0, -10.0, long + 20.0, KERB + 14.0, 0.0, 1), |q| (mixc(hex("#f7e3bb"), hex("#efc79a"), smooth(0.0, KERB, q[1])), 1.0));
    let mut r = Rng::new(4);
    for i in 0..(long / 9.0) as i32 {
        let (x, y) = (r.r(0.0, long), r.r(0.0, KERB - 90.0));
        let c = mixc(hex("#f3d5a6"), hex(["#fff0cc", "#e9bd92", "#f6dcae"][i as usize % 3]), 0.8);
        a.brush(
            &line(&[p(x, y), p(x + 60.0, y + r.r(-8.0, 8.0)), p(x + r.r(90.0, 190.0), y + r.r(-9.0, 9.0))]),
            &Brush::of(c, r.r(18.0, 44.0)).a(0.3).dry(0.4).seed(i),
        );
    }
    // a plinth along the ground
    a.obj(&board(-10.0, KERB - 84.0, long + 20.0, 90.0, 0.0, 1), &Mat::new("#dba888").round(9.0).rough(0.4), 3.0);
    for n in 0..=(long / HOUSE) as i32 {
        let x = n as f32 * HOUSE;
        let c = [["#6fa39a", "#d98a70"], ["#d9a050", "#7f9ac0"]][n as usize % 2];
        // a door under an arch
        let arch = |g: f32| {
            let mut v = vec![p(x + 120.0 - g, KERB + 4.0)];
            v.extend(arc(p(x + 245.0, 330.0), 125.0 + g, 125.0 + g, PI, 2.0 * PI).pts);
            v.push(p(x + 370.0 + g, KERB + 4.0));
            Shape { pts: v, closed: true }
        };
        a.obj(&arch(24.0), &Mat::new("#f3e4c8").round(12.0).rough(0.3), 3.5);
        a.obj(&arch(0.0), &Mat::new(c[0]).round(10.0).rough(0.35).flow(PI / 2.0, 90.0, 6.0), 3.5);
        a.clip(&arch(0.0), |a| {
            a.fill(&arc(p(x + 245.0, 330.0), 104.0, 104.0, PI, 2.0 * PI), |q| {
                (mixc(hex("#bfd8d4"), hex("#fff4d4"), (q[0] - x - 141.0) / 208.0), 1.0)
            });
            for k in 0..5 {
                let an = PI + PI * k as f32 / 4.0;
                a.pen(&line(&[p(x + 245.0, 330.0), p(x + 245.0 + 104.0 * an.cos(), 330.0 + 104.0 * an.sin())]), 7.0, hex(c[0]));
            }
            a.pen(&line(&[p(x + 120.0, 336.0), p(x + 370.0, 336.0)]), 9.0, hex(c[0]));
            for (dx, y, h) in [(26.0, 366.0, 180.0), (138.0, 366.0, 180.0), (26.0, 580.0, 170.0), (138.0, 580.0, 170.0)] {
                a.obj(&board(x + 120.0 + dx, y, 86.0, h, 0.0, 1), &Mat::new(c[0]).round(7.0), 3.0);
            }
        });
        a.obj(&oval(p(x + 245.0, 566.0), 8.0, 8.0), &Mat::new("#e8c060").round(6.0).gloss(0.6), 2.5);
        // a window with shutters and flowers
        let (wx, wy) = (x + 640.0, 250.0);
        for s in [-1.0f32, 1.0] {
            let sx = if s < 0.0 { wx - 122.0 } else { wx + 222.0 };
            a.soft(&board(sx + 6.0, wy + 8.0, 100.0, 300.0, 0.0, 1), hex("#b06a5a"), 0.4, 6.0);
            a.obj(&board(sx, wy, 100.0, 300.0, 1.0, n), &Mat::new(c[1]).round(7.0).rough(0.3), 3.2);
            for k in 1..11 {
                let y = wy + k as f32 * 27.0;
                a.pen(&line(&[p(sx + 13.0, y), p(sx + 87.0, y)]), 2.4, mixc(hex(c[1]), hex("#5a3444"), 0.4));
            }
        }
        let pane = board(wx, wy, 200.0, 300.0, 1.0, n + 5);
        a.obj(&board(wx - 14.0, wy - 14.0, 228.0, 328.0, 1.0, n), &Mat::new("#f7ead0").round(8.0), 3.2);
        a.fill(&pane, |q| (mixc(hex("#8fb4bc"), hex("#e6efdc"), clamp01((q[1] - wy) / 300.0 + (q[0] - wx) / 400.0)), 1.0));
        a.clip(&pane, |a| {
            for s in [-1.0f32, 1.0] {
                let e = wx + 100.0 + 100.0 * s;
                let curtain =
                    blob(&[p(e, wy - 10.0), p(e - s * 84.0, wy - 10.0), p(e - s * 40.0, wy + 170.0), p(e - s * 62.0, wy + 310.0), p(e, wy + 310.0)]);
                a.obj(&curtain, &Mat::new("#fbf0dc").shade("#d8b8b4", "#b08ea0").round(12.0).flow(PI / 2.0, 90.0, 7.0), 2.0);
            }
        });
        a.pen(&line(&[p(wx + 100.0, wy), p(wx + 100.0, wy + 300.0)]), 9.0, hex("#f7ead0"));
        a.pen(&line(&[p(wx, wy + 120.0), p(wx + 200.0, wy + 120.0)]), 9.0, hex("#f7ead0"));
        a.obj(&board(wx - 26.0, wy + 306.0, 252.0, 40.0, 1.0, n), &Mat::new("#c87858").round(9.0), 3.2);
        for k in 0..46 {
            let q = p(wx - 18.0 + 236.0 * r.f(), wy + 306.0 - 44.0 * r.f());
            a.brush(
                &line(&[q, p(q[0] + r.r(-9.0, 9.0), q[1] - 13.0), p(q[0] + r.r(-16.0, 16.0), q[1] - 19.0)]),
                &Brush::new(["#7fa468", "#9cb870", "#6a9470"][k % 3], 10.0).dry(0.1).seed(k as i32),
            );
        }
        for k in 0..15 {
            let q = p(wx - 12.0 + 226.0 * r.f(), wy + 300.0 - 42.0 * r.f());
            a.obj(&oval(q, 9.0, 8.5), &Mat::new(["#e8705c", "#f5a0a0", "#ffe0a0"][k % 3]).round(6.0), 1.6);
        }
        // two posters, one hangs a little askew
        for (dx, y, turn, k) in [(1010.0, 270.0, -0.02, 0), (1250.0, 296.0, 0.045, 1)] {
            a.with(Aff::at(p(x + dx + 90.0, y + 125.0), turn, 1.0, 1.0), |a| {
                a.soft(&board(-84.0, -116.0, 180.0, 250.0, 0.0, 1), hex("#b06a5a"), 0.35, 5.0);
                a.obj(&board(-90.0, -125.0, 180.0, 250.0, 0.6, k), &Mat::new(["#f6d98c", "#a8ccc4"][k as usize]).round(3.0), 3.0);
                if k == 0 {
                    let bowl = blob(&[p(-58.0, 6.0), p(-58.0, 6.0), p(58.0, 6.0), p(58.0, 6.0), p(34.0, 58.0), p(-34.0, 58.0)]);
                    a.obj(&bowl, &Mat::new("#c85c4c").round(20.0), 3.0);
                    for z in 0..3 {
                        let sx = -26.0 + 26.0 * z as f32;
                        a.pen(&line(&[p(sx, -14.0), p(sx + 9.0, -34.0), p(sx - 7.0, -54.0), p(sx + 4.0, -76.0)]), 5.0, hex("#fff6e0"));
                    }
                } else {
                    let leaf = blob(&[p(0.0, -76.0), p(44.0, -26.0), p(34.0, 34.0), p(0.0, 62.0), p(-34.0, 34.0), p(-44.0, -26.0)]);
                    a.obj(&leaf, &Mat::new("#e08848").round(16.0), 3.0);
                    a.pen(&line(&[p(0.0, -60.0), p(2.0, 10.0), p(-6.0, 92.0)]), 4.0, hex("#8c4a34"));
                }
                a.pen(&line(&[p(-60.0, 92.0), p(0.0, 93.0), p(60.0, 92.0)]), 6.0, hex("#b08c70"));
            });
        }
    }
    a.style.line = 0.0;
    a.soft(&board(-20.0, KERB - 10.0, long + 40.0, 30.0, 0.0, 1), hex("#8c5048"), 0.5, 10.0);
}

fn street(a: &mut Art, t: f32, scale: f32) {
    let cam = CAMERA * t;
    // the wall is farther away than the people, so it passes more slowly
    static WALL: OnceLock<Art> = OnceLock::new();
    let far = WALL.get_or_init(|| {
        let long = 1960.0 + CAMERA * PASS;
        let mut w = Art::new(long as usize, 1080, scale);
        w.ambient = a.ambient;
        w.lamps = vec![Lamp { at: [-9000.0, -9000.0, 12000.0], color: [1.0, 0.93, 0.8], power: 0.95, reach: 1.0e9 }];
        wall(&mut w, long);
        w
    });
    a.lay_at(far, |q| p(q[0] + cam * 0.92, q[1]));
    // a tree we do not see throws its shadow on the wall, and the shadow moves
    for i in 0..34 {
        let h = |k: i32| hash(i, k, 21);
        let x = (h(1) * 2700.0 - cam * 0.92).rem_euclid(2700.0) - 300.0;
        let y = 20.0 + 330.0 * h(2) * h(3);
        let sway = (t * 1.6 + x * 0.002).sin() * 9.0 + (t * 3.1 + h(4) * 6.0).sin() * 4.0;
        for k in 0..7 {
            let g = |z: i32| hash(i * 7 + k, z, 22);
            let c = p(x + sway + 130.0 * (g(1) - 0.5), y + 0.4 * sway + 90.0 * (g(2) - 0.5));
            let (an, l) = (0.5 + 0.9 * g(3) + 0.02 * sway, 26.0 + 16.0 * g(4));
            let leaf = blob(&[p(-l, 0.0), p(-l, 0.0), p(-l * 0.2, -l * 0.42), p(l, 0.0), p(l, 0.0), p(-l * 0.2, l * 0.42)]);
            a.soft(&leaf.aff(Aff::at(c, an, 1.0, 1.0)), hex("#c08a66"), 0.32, 4.0);
        }
    }
    // pavement: slabs that run away from us
    a.fill(&board(-10.0, KERB, 1940.0, 290.0, 0.0, 1), |q| (mixc(hex("#e6c49c"), hex("#c99a78"), (q[1] - KERB) / 274.0), 1.0));
    let rows = [KERB, KERB + 26.0, KERB + 76.0, KERB + 158.0, KERB + 290.0];
    for (n, y) in rows.windows(2).enumerate() {
        for i in -1..12 {
            let wide = 260.0;
            let at = |y: f32| {
                let k = depth(y);
                960.0 + ((i as f32 + n as f32 * 0.5) * wide - 1300.0 - (cam % wide)) * k
            };
            let c = mixc(hex("#f0d4ac"), hex("#c08c6c"), hash(i + (cam / wide).floor() as i32, n as i32, 8) * 0.5);
            let slab = Shape {
                pts: vec![p(at(y[0]), y[0]), p(at(y[0]) + wide * depth(y[0]), y[0]), p(at(y[1]) + wide * depth(y[1]), y[1]), p(at(y[1]), y[1])],
                closed: true,
            };
            a.fill(&slab, |_| (c, 0.45));
            a.pen(&line(&[p(at(y[0]), y[0]), p(at(y[1]), y[1])]), 2.6, hex("#9c6c58"));
        }
        a.pen(&line(&[p(-10.0, y[0]), p(960.0, y[0]), p(1930.0, y[0])]), if n == 0 { 5.0 } else { 2.6 }, hex("#9c6c58"));
    }
    for (n, w) in cast().iter().enumerate() {
        let at = place(n, t);
        if at[0] < -360.0 || at[0] > 2280.0 {
            continue;
        }
        a.soft(&oval(p(at[0] + 60.0 * w.size, at[1] + 5.0), 200.0 * w.size, 15.0 * w.size), hex("#6a3444"), 0.42, 9.0);
        a.steady(n as i32, |a| {
            let (q, swing) = (pose(n, t), seg(t, RUNS, RUNS + 0.25));
            // the watch is in front of him, and flies behind when he runs
            if n == LATE && swing > 0.5 {
                watch(a, w.who.hand(&q, 1), 1.1 * swing + 0.2 * (t * 17.0).sin(), q.size, 1.0);
            }
            let who = Person { hat: if n == LATE && t > OFF { None } else { w.who.hat }, ..w.who };
            who.draw_holding(a, t, |z| pose(n, z), |a| in_hand(a, n, &q, t));
            if n == LATE && swing <= 0.5 {
                watch(a, w.who.hand(&q, 1), 0.12 * (t * 7.0).sin() + 1.1 * swing, q.size, seg(t, WATCH + 0.1, WATCH + 0.25));
            }
        });
    }
    if t > OFF {
        free_hat(a, thrown(t));
    }
}

/// A watch on a short chain: `k` is its size, `out` how much of it has come out of the pocket.
fn watch(a: &mut Art, at: P, swing: f32, k: f32, out: f32) {
    if out <= 0.0 {
        return;
    }
    let gold = Mat::new("#e0a83c").shade("#9c5c34", "#5a2c30").lit("#fff0a8").round(10.0).gloss(0.6);
    a.with(Aff::at(at, swing, k * out, k * out), |a| {
        for i in 0..3 {
            a.obj(&oval(p(0.0, 4.0 + 13.0 * i as f32), 5.0, 8.0), &gold, 3.0);
        }
        a.obj(&oval(p(0.0, 88.0), 42.0, 46.0), &gold, 5.0);
        a.tone(&oval(p(0.0, 88.0), 31.0, 35.0), hex("#fff6e0"), 1.0);
        for i in 0..12 {
            let (s, c) = (i as f32 * PI / 6.0).sin_cos();
            a.tone(&oval(p(24.0 * s, 88.0 - 28.0 * c), 2.4, 2.6), hex("#5a3434"), 1.0);
        }
        a.pen(&line(&[p(0.0, 88.0), p(0.0, 64.0)]), 5.0, hex("#3a2030"));
        a.pen(&line(&[p(0.0, 88.0), p(15.0, 95.0)]), 5.5, hex("#3a2030"));
    });
}
/// Phone and cup.
fn in_hand(a: &mut Art, n: usize, q: &Pose, t: f32) {
    let (who, k) = (&cast()[n].who, q.size);
    match n {
        1 => {
            let at = who.hand(q, 0);
            a.with(Aff::at(p(at[0] + 2.0 * k, at[1] - 26.0 * k), 0.3, k, k), |a| {
                a.glow(p(-20.0, -10.0), 130.0, [0.5, 0.75, 1.0], 0.3 + 0.04 * (t * 9.0).sin());
                a.obj(&board(-11.0, -66.0, 22.0, 122.0, 1.0, 1), &Mat::new("#2c2c3c").round(6.0).gloss(0.6), 5.0);
                a.tone(&board(-14.0, -57.0, 7.0, 104.0, 0.0, 1), hex("#c8ecff"), 1.0);
            })
        }
        3 => {
            let (cup, tilt) = sip(who, q, t);
            let warm = 1.0 - seg(t, 1.05, 1.4) + seg(t, 3.1, 3.8);
            for z in 0..3 {
                // steam, but not in her face
                let u = (t * 0.7 + z as f32 / 3.0).fract();
                let q = p(cup[0] + 6.0 * (t * 3.0 + z as f32 * 2.0).sin() - 40.0 * u, cup[1] - (76.0 + 90.0 * u) * k);
                a.soft(&oval(q, 9.0 + 15.0 * u, 12.0 + 16.0 * u), hex("#fffaf0"), 0.5 * warm * (1.0 - u) * smooth(0.0, 0.2, u), 6.0);
            }
            a.with(Aff::at(cup, tilt, k, k), |a| {
                a.obj(&cut(&[p(-30.0, -62.0), p(30.0, -62.0), p(22.0, 56.0), p(-22.0, 56.0)], 1.0, 2), &Mat::new("#f6ecd8").round(20.0), 5.0);
                a.obj(&cut(&[p(-28.0, -30.0), p(28.0, -30.0), p(25.0, 22.0), p(-25.0, 22.0)], 1.0, 4), &Mat::new("#c87858").round(18.0), 3.0);
                a.obj(&board(-33.0, -74.0, 66.0, 15.0, 1.0, 3), &Mat::new("#8c5038").round(5.0), 4.5);
            })
        }
        _ => {}
    }
}

// ---- six portraits, and the hat flies through all of them; times are in beats from here on ----

const HER: usize = 0;
const HIM: usize = 1;
const KID: usize = 2;
const GRAN: usize = 3;
const BOY: usize = 4;
/// It sits on the child from here to there, the grandmother hits it, and it comes down on the girl.
const ON_KID: [f32; 2] = [2.0, 3.4];
const HIT: f32 = 6.5;
const LANDS: f32 = 8.0;
/// She throws it back, and it is home.
const THROW: f32 = 11.0;
const HOME: f32 = 12.0;

fn card(i: usize) -> P {
    p(320.0 + (i % 3) as f32 * 640.0, 270.0 + (i / 3) as f32 * 540.0)
}
fn portrait(i: usize) -> (Person, f32) {
    let who = Person { bag: None, hat: None, ..cast()[[4, 5, 7, 0, 1, 6][i]].who };
    (who, 1.45 / who.head.max(0.9))
}
fn sitter(i: usize, yaw: f32) -> Pose {
    let (c, k) = (card(i), portrait(i).1);
    Pose::stand(p(c[0], c[1] + 985.0 * k), k, yaw)
}
/// Where the hat is when it sits on this head.
fn worn(i: usize, b: f32) -> Hats {
    let ((who, k), q) = (portrait(i), act(i, b));
    let f = who.face_at(&q);
    (p(f[0], f[1] - 74.0 * k * who.head), k * who.head, [q.yaw + q.head[0], q.head[1], q.head[2]])
}
fn flight(b: f32) -> Hats {
    let k = 1.3;
    let on = |i: usize| {
        let ((who, k), q) = (portrait(i), sitter(i, 0.0));
        let f = who.face_at(&q);
        [f[0], f[1] - 74.0 * k * who.head, k * who.head]
    };
    let (kid, her) = (on(KID), on(HER));
    let way = [
        // out of the lens, up in front of him and over his hands
        (0.0, [960.0, 540.0, LENS, 1.1, 1.4, 0.0]),
        (0.62, [905.0, 330.0, 2.6, 2.4, 0.9, -0.3]),
        (1.05, [1030.0, 96.0, k, 4.0, -0.5, -0.5]),
        (1.5, [1330.0, 60.0, k, 5.4, -0.8, 0.35]),
        (ON_KID[0], [kid[0], kid[1], kid[2], 6.3, 0.0, 0.0]),
        (ON_KID[1], [kid[0], kid[1], kid[2], 6.3, 0.0, 0.0]),
        // down past his mother
        (3.9, [kid[0] - 120.0, kid[1] - 150.0, k, 7.6, 0.6, -0.7]),
        (4.5, [kid[0] - 60.0, 560.0, k, 9.0, -0.7, 0.5]),
        (4.95, [1490.0, 730.0, k, 10.4, 0.4, 0.2]),
        // by the nose of the one who notices nothing
        (5.6, [1060.0, 690.0, k, 12.0, -0.6, -0.4]),
        (6.05, [770.0, 800.0, k, 13.4, 0.5, 0.3]),
        (HIT, [455.0, 830.0, k, 14.6, -0.3, 0.2]),
        // up again, over everything, and down
        (7.2, [300.0, 330.0, k, 17.4, 0.9, -0.5]),
        (7.55, [318.0, 40.0, k, 18.6, -0.6, 0.3]),
        (LANDS, [her[0], her[1], her[2], 18.9, 0.0, 0.0]),
    ];
    let him = on(HIM);
    let back = [
        (THROW, [her[0] + 210.0, her[1] + 60.0, her[2], 0.3, -0.3, 0.3]),
        (THROW + 0.45, [650.0, 96.0, k, 4.0, -0.7, -0.3]),
        (HOME, [him[0], him[1], him[2], 6.1, 0.0, 0.0]),
    ];
    let v = if b < THROW { keyed(&way, b) } else { keyed(&back, b) };
    (p(v[0], v[1]), v[2].max(0.4), [v[3], v[4], v[5]])
}
/// Where the hat is, also while it sits on a head: she takes it off and throws it, it does not jump into her hand.
fn hat_at(b: f32) -> P {
    mix2(flight(b.min(LANDS)).0, flight(b.clamp(THROW, HOME)).0, smooth(THROW - 0.2, THROW + 0.35, b))
}
/// Where everybody looks: at the hat, wherever it is.
fn seen(b: f32) -> P {
    hat_at(b)
}

/// What everybody does, pose by pose. Points are measured from the face, in units of the head.
fn part(i: usize) -> Vec<(f32, Pose)> {
    let (who, k) = portrait(i);
    let put = |q: &mut Pose, hand: usize, x: f32, y: f32, grip: Hand| {
        let f = who.face_at(q);
        q.grip[hand] = grip;
        if q.arms[hand][0] < 0.5 {
            q.arms[hand] = [0.9, 0.35, 1.7, 0.0, 0.0, 0.0];
        }
        who.touch(q, hand, p(f[0] + x * k * who.head, f[1] + y * k * who.head));
    };
    let new = |yaw: f32, face: Face, head: [f32; 3]| {
        let mut q = sitter(i, yaw);
        (q.face, q.head) = (face, head);
        q
    };
    // a pose is reached at one beat and left at another
    let mut all: Vec<(f32, Pose)> = vec![];
    let mut hold = |from: f32, to: f32, q: Pose| all.extend([(from, q), (to, q)]);
    let curious = Face { smile: 0.3, brow: 0.4, ..Face::CALM };
    match i {
        HER => {
            hold(0.0, 6.2, new(0.35, curious, [0.0, 0.0, 0.06]));
            hold(6.7, 7.5, new(0.1, Face { open: 0.45, ..Face::WOW }, [0.0, 0.04, 0.0]));
            // plop
            hold(
                LANDS + 0.08,
                LANDS + 0.45,
                new(0.05, Face { eyes: 0.0, squint: 0.5, brow: -0.2, open: 0.0, smile: -0.2, ..Face::CALM }, [0.0, -0.26, 0.05]),
            );
            hold(LANDS + 0.7, LANDS + 1.15, new(0.1, Face { smile: 0.3, open: 0.3, ..Face::WOW }.look(0.1, -1.0), [0.0, 0.1, -0.05]));
            let mut hers = new(0.2, Face::JOY, [-0.1, 0.02, 0.14]);
            put(&mut hers, 1, 118.0, -58.0, PINCH);
            hold(LANDS + 1.5, LANDS + 1.6, hers);
            let mut hello = hers;
            hello.head = [-0.1, 0.03, 0.1];
            put(&mut hello, 0, -176.0, 22.0, OPEN);
            hold(LANDS + 2.0, THROW - 0.75, hello);
            // here, catch!
            let mut take = new(0.55, Face { open: 0.2, ..Face::JOY }.look(0.9, 0.0), [0.15, -0.04, 0.1]);
            put(&mut take, 1, 128.0, -50.0, PINCH);
            hold(THROW - 0.35, THROW - 0.12, take);
            let mut toss = new(0.7, Face::JOY.look(1.0, -0.2), [0.12, 0.04, 0.12]);
            put(&mut toss, 1, 205.0, 40.0, OPEN);
            hold(THROW + 0.12, THROW + 0.6, toss);
            hold(HOME + 0.3, 20.0, new(0.4, Face::LAUGH, [0.05, 0.08, 0.1]));
        }
        HIM => {
            let mut bare = new(-0.1, Face::WOW, [0.0, 0.05, 0.05]);
            put(&mut bare, 0, -84.0, -78.0, OPEN);
            put(&mut bare, 1, 84.0, -78.0, OPEN);
            hold(0.0, 0.7, bare);
            let mut grab = new(0.2, Face { brow: 0.6, ..Face::EFFORT }, [0.1, 0.24, 0.05]);
            put(&mut grab, 0, -40.0, -150.0, OPEN);
            put(&mut grab, 1, 104.0, -140.0, OPEN);
            hold(1.0, 1.15, grab);
            grab.grip = [FIST; 2];
            hold(1.35, 1.6, grab);
            hold(2.2, 4.6, new(0.5, Face { brow: 0.4, ..Face::SAD }, [0.1, 0.0, 0.0]));
            hold(5.2, 7.6, new(-0.2, Face { open: 0.3, ..Face::WOW }, [0.0, 0.0, 0.0]));
            hold(LANDS + 0.3, LANDS + 1.2, new(-0.45, Face { open: 0.1, smile: 0.2, ..Face::WOW }, [-0.1, 0.0, 0.0]));
            let mut please = new(-0.5, Face { open: 0.3, brow: 0.7, ..Face::JOY }, [-0.12, 0.0, -0.1]);
            put(&mut please, 0, -150.0, 96.0, OPEN);
            hold(LANDS + 1.7, THROW - 0.2, please);
            let mut catch = new(-0.35, Face { open: 0.5, ..Face::WOW }, [0.0, 0.14, 0.0]);
            put(&mut catch, 0, -120.0, -60.0, OPEN);
            put(&mut catch, 1, 110.0, -70.0, OPEN);
            hold(THROW + 0.45, HOME - 0.05, catch);
            hold(HOME + 0.1, HOME + 0.28, new(-0.1, Face { eyes: 0.0, squint: 0.6, open: 0.2, ..Face::JOY }, [0.0, -0.2, 0.0]));
            let mut thanks = new(-0.12, Face { squint: 0.4, ..Face::JOY }, [0.0, -0.06, -0.1]);
            put(&mut thanks, 1, 124.0, -56.0, PINCH);
            hold(HOME + 0.75, 20.0, thanks);
        }
        KID => {
            hold(0.0, 0.8, new(-0.5, curious, [0.0, 0.0, 0.0]));
            let mut mine = new(-0.3, Face { eyes: 1.1, ..Face::JOY }, [0.0, 0.12, 0.0]);
            put(&mut mine, 0, -140.0, -40.0, OPEN);
            put(&mut mine, 1, 130.0, -40.0, OPEN);
            hold(1.2, ON_KID[0] - 0.05, mine);
            hold(ON_KID[0] + 0.12, ON_KID[0] + 0.3, new(0.0, Face { eyes: 0.0, squint: 0.6, open: 0.2, ..Face::JOY }, [0.0, -0.24, 0.0]));
            let mut proud = new(0.0, Face { squint: 0.3, ..Face::JOY }, [0.0, 0.05, 0.1]);
            put(&mut proud, 0, -132.0, -62.0, PINCH);
            put(&mut proud, 1, 132.0, -62.0, PINCH);
            hold(ON_KID[0] + 0.65, ON_KID[1] - 0.05, proud);
            let mut lost = new(-0.1, Face::WOW, [0.0, 0.2, 0.0]);
            put(&mut lost, 0, -110.0, -110.0, OPEN);
            put(&mut lost, 1, 100.0, -110.0, OPEN);
            hold(ON_KID[1] + 0.35, ON_KID[1] + 0.7, lost);
            hold(4.7, LANDS, new(-0.3, Face { open: 0.2, ..Face::SAD }, [0.0, -0.05, 0.0]));
            hold(LANDS + 0.6, 20.0, new(-0.55, Face::LAUGH, [0.0, 0.08, 0.08]));
        }
        GRAN => {
            hold(0.0, 4.6, new(0.25, Face { smile: -0.35, frown: 0.5, brow: -0.1, ..Face::CALM }, [0.0, 0.0, 0.0]));
            let mut wait = new(0.45, Face { smile: -0.4, squint: 0.4, frown: 0.9, brow: -0.2, ..Face::CALM }, [0.0, -0.05, -0.05]);
            put(&mut wait, 1, 150.0, 160.0, OPEN);
            hold(5.3, HIT - 0.3, wait);
            let mut hit = new(0.2, Face { brow: 0.1, ..Face::EFFORT }, [0.0, 0.05, 0.1]);
            put(&mut hit, 1, 142.0, 20.0, OPEN);
            hold(HIT, HIT + 0.04, hit);
            put(&mut hit, 1, 70.0, -150.0, OPEN);
            hold(HIT + 0.32, HIT + 0.55, hit);
            hold(HIT + 1.0, LANDS + 0.2, new(0.1, Face { smile: 0.5, squint: 0.4, brow: 0.3, ..Face::CALM }, [0.0, 0.02, 0.06]));
            hold(LANDS + 0.8, 20.0, new(0.15, Face { open: 0.5, ..Face::JOY }, [0.0, 0.1, 0.05]));
        }
        BOY => {
            let song = Face { eyes: 0.0, squint: 0.2, smile: 0.7, brow: 0.3, open: 0.0, ..Face::CALM };
            hold(0.0, 6.0, new(-0.15, song, [0.0, 0.0, 0.0]));
            // it is long gone when he opens his eyes, and he looks the wrong way
            hold(6.35, 6.6, new(0.1, Face { open: 0.3, ..Face::WOW }, [0.0, 0.04, 0.0]));
            hold(6.95, 7.5, new(0.35, Face { brow: 0.6, smile: -0.1, ..Face::CALM }.look(0.9, 0.0), [0.35, 0.0, 0.1]));
            hold(7.9, 8.4, new(-0.2, Face { brow: 0.6, smile: 0.0, open: 0.1, ..Face::CALM }.look(-0.9, 0.0), [-0.35, 0.0, -0.1]));
            hold(9.0, 20.0, new(-0.35, Face::LAUGH, [-0.05, 0.1, -0.08]));
        }
        _ => {
            hold(0.0, 3.2, new(-0.3, curious, [0.0, 0.02, 0.0]));
            hold(3.6, 4.1, new(-0.1, Face { open: 0.4, ..Face::WOW }, [0.0, 0.18, 0.0]));
            let mut duck = new(-0.25, Face { eyes: 0.0, squint: 0.8, ..Face::EFFORT }, [-0.1, -0.16, 0.16]);
            put(&mut duck, 0, -105.0, 6.0, OPEN);
            put(&mut duck, 1, 112.0, 12.0, OPEN);
            hold(4.45, 5.1, duck);
            hold(5.7, LANDS, new(-0.45, Face { brow: 0.6, open: 0.2, ..Face::JOY }, [0.0, 0.0, 0.0]));
            hold(LANDS + 0.7, 20.0, new(-0.5, Face::LAUGH, [-0.05, 0.1, 0.1]));
        }
    }
    all.iter_mut().for_each(|q| q.0 *= BEAT);
    all
}
/// How somebody sits there at a beat.
fn act(i: usize, b: f32) -> Pose {
    static PARTS: OnceLock<Vec<Vec<(f32, Pose)>>> = OnceLock::new();
    let t = b * BEAT;
    let mut q = play(&PARTS.get_or_init(|| (0..6).map(part).collect())[i], t).alive(t, i as f32);
    // eyes and heads go after the hat, at the end she looks at us
    let follow = match i {
        HER => 1.0 - seg(b, LANDS - 0.1, LANDS) + seg(b, THROW + 0.1, THROW + 0.3),
        HIM => 1.0 - seg(b, HOME, HOME + 0.2),
        BOY => seg(b, 8.6, 9.0),
        _ => 1.0,
    };
    let (f, h) = (portrait(i).0.face_at(&q), seen(b - 0.12));
    let to = p(clamp1((h[0] - f[0]) / 420.0), clamp1((h[1] - f[1]) / 360.0));
    q.face.look = [lerp(q.face.look[0], to[0], follow), lerp(q.face.look[1], to[1], follow)];
    let slow = seen(b - 0.35);
    q.head[0] += 0.4 * follow * clamp1((slow[0] - f[0]) / 700.0);
    q.head[1] -= 0.14 * follow * clamp1((slow[1] - f[1]) / 500.0);
    // the air it brings along
    let (now, before) = (hat_at(b), hat_at(b - 0.15));
    let near = 1.0 - smooth(120.0, 460.0, dist(now, f));
    q.wind = p((now[0] - before[0]) * 0.9 * near, (now[1] - before[1]) * 0.4 * near);
    if i == BOY {
        // he nods to a song nobody else hears
        let on = 1.0 - seg(b, 5.9, 6.2);
        q.head[1] -= 0.07 * on * (b * PI).sin().abs();
        q.head[2] += 0.05 * on * (b * PI).sin();
    }
    if i == HER {
        let u = seg(b, LANDS + 1.9, LANDS + 2.1) * (1.0 - seg(b, THROW - 0.8, THROW - 0.6));
        q.arms[0][3] += 0.24 * u * (t * 17.0).sin();
        q.arms[0][4] += 0.2 * u * (t * 17.0 - 0.9).sin();
    }
    // who laughs, shakes
    let ha = q.face.open * (1.0 - q.face.eyes).max(0.0) * (t * 23.0).sin();
    q.at[1] += 9.0 * q.size * ha;
    q.head[1] += 0.045 * ha;
    q
}

fn faces(a: &mut Art, t: f32) {
    let b = t / BEAT;
    for i in 0..6 {
        let c = card(i);
        let sheet = board(c[0] - 320.0, c[1] - 270.0, 640.0, 540.0, 0.0, i as i32);
        a.clip(&sheet, |a| {
            let back = [["#f2c58c", "#a9d0c4", "#e8a898"], ["#b8c4e0", "#f0d890", "#c8d8a0"]][i / 3][i % 3];
            a.fill(&sheet, |q| (mixc(hex(back), hex("#fff4dc"), 0.35 * (1.0 - dist(q, c) / 420.0).max(0.0)), 1.0));
            let has = (i == KID && (ON_KID[0]..ON_KID[1]).contains(&b)) || (i == HER && (LANDS..THROW).contains(&b)) || (i == HIM && b >= HOME);
            let who = Person { hat: if has { felt() } else { None }, ..portrait(i).0 };
            a.steady(40 + i as i32, |a| who.draw(a, t, |z| act(i, z / BEAT)));
        });
    }
    for x in [640.0, 1280.0] {
        a.pen(&line(&[p(x, -10.0), p(x, 540.0), p(x, 1090.0)]), 9.0, a.ink);
    }
    a.pen(&line(&[p(-10.0, 540.0), p(960.0, 540.0), p(1930.0, 540.0)]), 9.0, a.ink);
    if b < ON_KID[0] || (ON_KID[1]..LANDS).contains(&b) || (THROW..HOME).contains(&b) {
        // it leaves a head and comes to it where it really is
        let mut h = flight(b);
        for (i, from, to) in [
            (KID, ON_KID[0] - 0.3, ON_KID[0]),
            (KID, ON_KID[1] + 0.3, ON_KID[1]),
            (HER, LANDS - 0.3, LANDS),
            (HER, THROW + 0.35, THROW),
            (HIM, HOME - 0.3, HOME),
        ] {
            if (from.min(to)..=from.max(to)).contains(&b) {
                let (on, u) = (worn(i, b), seg(b, from.min(to), from.max(to)));
                let u = if to > from { u } else { 1.0 - u };
                // it turns the shorter way round
                let round = ((h.2[0] - on.2[0]) / (2.0 * PI)).round() * 2.0 * PI;
                h.0 = mix2(h.0, on.0, u);
                h.1 = lerp(h.1, on.1, u);
                h.2 = [lerp(h.2[0], on.2[0] + round, u), lerp(h.2[1], on.2[1], u), lerp(h.2[2], on.2[2], u)];
            }
        }
        free_hat(a, h);
    }
}

fn main() {
    Film { width: 1920, height: 1080, fps: 60, seconds: END, look: look("painted") }.run(
        |t, scale| {
            let mut a = Art::new(1920, 1080, scale);
            a.time = t;
            a.ambient = [0.42, 0.4, 0.46];
            a.lamps = vec![Lamp { at: [-900.0, -700.0, 2100.0], color: [1.0, 0.93, 0.8], power: 0.95, reach: 24000.0 }];
            if t < PASS {
                street(&mut a, t, scale);
            } else {
                faces(&mut a, t - PASS);
            }
            a.finish(0.3, 0.03, 0.2, (t * 12.0) as i32);
            a
        },
        || {
            let mut s = Sound::new(END);
            s.band(Feel::Stroll, 0.0, TEMPO, "G D/F# Em7:2 Cmaj7 Am7+D7", 0.95);
            s.tune(Voice::Clarinet, 0.0, TEMPO, "D5:.5 G5:.5 B5:1 A5:.5 G5:.5 E5:1 | D5:.5 F#5:.5 A5:1", 0.78);
            for i in 0..10 {
                s.foot(i as f32 * BEAT, 0.6, 0.6, 0.5 * (i as f32 * 1.9).sin());
            }
            // the watch ticks, and then every one of his feet is heard where it lands
            for i in 0..5 {
                s.knock(WATCH + 0.25 + 0.25 * i as f32, [2300.0, 1900.0][i % 2], 0.10);
            }
            s.tune(
                Voice::Pizz,
                RUNS,
                TEMPO,
                "D4:.25 F#4:.25 A4:.25 D5:.25 F#4:.25 A4:.25 D5:.25 F#5:.25 | B4:.25 E5:.25 G4:.25 B4:.25 E5:.25 G5:.25 B5:.25 E6:.25",
                0.6,
            );
            s.whoosh(RUNS, 1.5, 260.0, 1200.0, 0.10, [-0.6, 0.9]);
            let pace = |t: f32| (run_way(t) / 575.0).floor();
            for i in 0..360 {
                let t = RUNS + 0.2 + i as f32 / 240.0;
                if pace(t) != pace(t - 1.0 / 240.0) {
                    s.foot(t, 0.9, 1.0, place(LATE, t)[0] / 960.0 - 1.0);
                }
            }
            // the hat: off, into the lens, and then from one to the next
            let at = |b: f32| PASS + b * BEAT;
            s.whoosh(OFF - 0.1, 0.5, 500.0, 1700.0, 0.35, [0.2, 0.4]);
            s.whoosh(PASS - 0.55, 0.75, 1500.0, 220.0, 0.55, [0.0, 0.0]);
            for (from, long, side) in [(0.7, 1.1, [0.0, 0.6]), (3.4, 1.5, [0.7, 0.3]), (5.1, 1.2, [0.4, -0.5]), (HIT + 0.1, 1.2, [-0.6, -0.6])] {
                s.whoosh(at(from), long * BEAT, 420.0, 1500.0, 0.26, side);
            }
            s.tune(Voice::Clarinet, PASS, TEMPO, "-:.75 G5:.25 A5:.25 B5:.25 C6:.25 -:.25 E5:1 G5:.5 -:.5 | C6:.5 A5:.5 F#5:.5 -:1", 0.74);
            s.drop(at(ON_KID[0]), 520.0, 260.0, 0.12, 0.5);
            s.slap(at(HIT), 0.8, -0.5);
            s.tune(Voice::MusicBox, at(HIT), TEMPO, "D5:.25 F#5:.25 A5:.25 C6:.25 D6:.5", 0.6);
            // it lands, and for one beat nobody plays
            s.drop(at(LANDS), 440.0, 190.0, 0.16, 0.9);
            s.foot(at(LANDS), 0.0, 0.8, -0.5);
            let end = s.band(Feel::Stroll, at(LANDS + 1.0), TEMPO, "C+D7:3", 0.95);
            s.tune(Voice::Clarinet, at(LANDS + 1.0), TEMPO, "E5:.5 G5:.5 C6:.5 B5:.5 A5:.5 F#5:.5 | G5:1.5", 0.78);
            s.whoosh(at(THROW), 0.5, 500.0, 1500.0, 0.3, [-0.5, 0.0]);
            s.drop(at(HOME), 440.0, 190.0, 0.16, 0.8);
            s.play(Voice::Guitar, end, "G3", 1.0, 0.8, -0.1);
            for (i, n) in ["B3", "D4", "G4", "B4"].iter().enumerate() {
                s.play(Voice::Guitar, end + 0.02 * (i + 1) as f32, n, 1.0, 0.6, 0.0);
            }
            s.play(Voice::Bass, end, "G2", 0.8, 0.8, 0.0);
            Some(s)
        },
    );
}
